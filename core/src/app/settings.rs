// * settings by name, the same on the command line and in the page URL
use super::App;
use crate::env::{Season, Weather};

impl App {
    pub(super) fn set_live(&mut self, live: bool) {
        self.live = live;
        if live {
            self.hour = self.now.hour;
            self.paused = false;
            self.speed = 1.0;
        }
    }

    pub(super) fn set_speed(&mut self, speed: f64) {
        self.live = false;
        self.speed = speed.clamp(0.0, 7200.0);
    }

    pub(super) fn set_weather(&mut self, weather: Weather) {
        self.weather = weather;
        self.auto = false;
    }

    // * one setting by name, shared by the command line and the URL
    pub fn set(&mut self, key: &str, value: &str) -> Result<(), String> {
        let key = key.trim().to_lowercase();
        let value = value.trim();
        let flag = || match value.to_lowercase().as_str() {
            "" | "1" | "on" | "true" | "yes" => Ok(true),
            "0" | "off" | "false" | "no" => Ok(false),
            _ => Err(format!("{key}: expected on or off, got {value}")),
        };
        match key.as_str() {
            "scene" => {
                let names = self.scene_names();
                self.scene = value
                    .parse::<usize>()
                    .ok()
                    .and_then(|number| number.checked_sub(1))
                    .filter(|&i| i < names.len())
                    .or_else(|| pick(&names, value))
                    .ok_or_else(|| format!("unknown scene: {value} (have {})", names.join(", ")))?;
            }
            "weather" => {
                let weather = Weather::parse(value).ok_or_else(|| format!("unknown weather: {value}"))?;
                self.set_weather(weather);
            }
            "season" => {
                let season = Season::ALL
                    .into_iter()
                    .find(|season| season.name().eq_ignore_ascii_case(value));
                self.season = Some(season.ok_or_else(|| format!("unknown season: {value}"))?);
                if self.auto {
                    self.weather = self.season().weather();
                }
            }
            "time" if value.eq_ignore_ascii_case("live") => self.set_live(true),
            "time" => {
                self.hour = parse_time(value).ok_or_else(|| format!("bad time: {value} (use HH:MM or live)"))?;
                self.live = false;
            }
            "live" => self.set_live(flag()?),
            "speed" => {
                let speed = value.parse().ok().filter(|speed: &f64| speed.is_finite());
                self.set_speed(speed.ok_or_else(|| format!("bad speed: {value}"))?);
            }
            "scale" => {
                let scale: i32 = value.parse().map_err(|_| format!("bad scale: {value}"))?;
                self.scale = scale.clamp(1, 6);
            }
            "ascii" => self.ascii = flag()?,
            "auto" => self.auto = flag()?,
            "paused" => {
                self.paused = flag()?;
                self.live &= !self.paused;
            }
            "hud" => self.hud_pinned = flag()?,
            "hide" | "show" => {
                let objects = self.scenes[self.scene].objects();
                for name in value.split(',').map(str::trim).filter(|name| !name.is_empty()) {
                    let i = pick(objects, name)
                        .ok_or_else(|| format!("no object {name} here (have {})", objects.join(", ")))?;
                    if key == "hide" {
                        self.visible[self.scene] &= !(1 << i);
                    } else {
                        self.visible[self.scene] |= 1 << i;
                    }
                }
            }
            _ => {
                let order = std::iter::once(self.scene).chain(0..self.scenes.len());
                let (scene, option) = order
                    .filter_map(|scene| {
                        let option = self.scenes[scene]
                            .options()
                            .iter()
                            .position(|option| option.id == key)?;
                        Some((scene, option))
                    })
                    .next()
                    .ok_or_else(|| format!("unknown setting: {key}"))?;
                let choices = self.scenes[scene].options()[option].choices;
                self.options[scene][option] =
                    pick(choices, value).ok_or_else(|| format!("{key}: no {value} (have {})", choices.join(", ")))?;
            }
        }
        Ok(())
    }

    // * everything that differs from a fresh start, one `key=value` to a line, for a front end to keep between runs
    // * the lines of a scene follow its name; the scene on show comes last, so it is the one left open
    // ? the hour and the pause are left out: every start is at the real time, and a speed that was picked goes on from there
    pub fn settings(&self) -> String {
        let mut lines: Vec<(&str, String)> = Vec::new();
        if let Some(season) = self.season {
            lines.push(("season", season.name().into()));
        }
        if !self.auto {
            lines.push(("auto", "off".into()));
            lines.push(("weather", self.weather.name().into()));
        }
        if !self.live && self.speed != 1.0 {
            lines.push(("speed", self.speed.to_string()));
        }
        if self.scale != 1 {
            lines.push(("scale", self.scale.to_string()));
        }
        for (key, on) in [("ascii", self.ascii), ("hud", self.hud_pinned)] {
            if on {
                lines.push((key, "on".into()));
            }
        }
        for (i, scene) in self.scenes.iter().enumerate() {
            let hidden: Vec<&str> = scene
                .objects()
                .iter()
                .enumerate()
                .filter(|(object, _)| self.visible[i] >> object & 1 == 0)
                .map(|(_, name)| *name)
                .collect();
            let changed: Vec<(&str, String)> = scene
                .options()
                .iter()
                .zip(&self.options[i])
                .filter(|(option, choice)| option.default != **choice)
                .map(|(option, choice)| (option.id, option.choices[*choice].into()))
                .collect();
            if hidden.is_empty() && changed.is_empty() {
                continue;
            }
            lines.push(("scene", scene.name().into()));
            if !hidden.is_empty() {
                lines.push(("hide", hidden.join(",")));
            }
            lines.extend(changed);
        }
        lines.push(("scene", self.scenes[self.scene].name().into()));
        lines.iter().map(|(key, value)| format!("{key}={value}\n")).collect()
    }

    // * takes back what `settings` wrote; a line that no longer means anything is skipped
    pub fn restore(&mut self, text: &str) {
        let first = self.scene;
        // the lines after a scene belong to it, so they go with a scene that is no longer there
        let mut known = true;
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            if key.trim().eq_ignore_ascii_case("scene") {
                known = self.set(key, value).is_ok();
            } else if known {
                _ = self.set(key, value);
            }
        }
        if !known {
            self.scene = first;
        }
    }

    // * every scene with its objects and options, for --list
    pub fn describe(&self) -> String {
        let mut out = String::new();
        for (i, scene) in self.scenes.iter().enumerate() {
            out += &format!(
                "{} {}\n    objects: {}\n",
                i + 1,
                scene.name(),
                scene.objects().join(", ")
            );
            for (option_index, option) in scene.options().iter().enumerate() {
                let choices: Vec<String> = option
                    .choices
                    .iter()
                    .enumerate()
                    .map(|(choice, name)| {
                        if choice == self.options[i][option_index] {
                            format!("[{name}]")
                        } else {
                            name.to_string()
                        }
                    })
                    .collect();
                out += &format!("    {}: {}\n", option.id, choices.join(", "));
            }
        }
        out
    }
}

// * exact name first, then anything that starts with or contains the text
fn pick(names: &[&str], text: &str) -> Option<usize> {
    let wanted = text.to_lowercase();
    let find = |test: &dyn Fn(&str) -> bool| names.iter().position(|name| test(&name.to_lowercase()));
    find(&|name| name == wanted)
        .or_else(|| find(&|name| name.starts_with(&wanted)))
        .or_else(|| find(&|name| name.contains(&wanted)))
}

pub fn parse_time(text: &str) -> Option<f64> {
    let (hours, minutes) = text.split_once(':').unwrap_or((text, "0"));
    let (hours, minutes): (f64, f64) = (hours.trim().parse().ok()?, minutes.trim().parse().ok()?);
    ((0.0..24.0).contains(&hours) && (0.0..60.0).contains(&minutes)).then_some(hours + minutes / 60.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Key;

    #[test]
    fn settings_by_name() {
        let mut app = App::new(80, 24);
        app.set("scene", "firelink").unwrap();
        assert_eq!(app.scene_names()[app.scene], "Firelink Shrine");
        app.set("company", "solaire").unwrap();
        assert_eq!(app.options[app.scene][..3], [2, 0, 0]);
        app.set("hide", "plants, ruins").unwrap();
        assert_eq!(app.visible[app.scene] & 0b1_0000_0001, 0);
        app.set("time", "18:30").unwrap();
        assert_eq!(app.hour, 18.5);
        assert!(app.set("company", "dragon").is_err());
        assert!(app.set("nonsense", "1").is_err());
        assert!(app.set("speed", "nan").is_err());
    }

    #[test]
    fn settings_come_back_after_a_restart() {
        let mut app = App::new(80, 24);
        assert_eq!(app.settings(), "scene=Firelink Shrine\n");
        for key in ["b", "7", "n", "n", "n", "3", "9", "v", "v", "w", "x", "m", "h", " "] {
            app.key(Key::Char(key.chars().next().unwrap()));
        }
        app.set("time", "21:30").unwrap();
        app.key(Key::Char('+'));
        app.key(Key::Char('+'));
        app.set("season", "autumn").unwrap();
        let kept = app.settings();
        assert_eq!(
            kept,
            "season=Autumn\nauto=off\nweather=Cloudy\nspeed=4\nscale=2\nascii=on\nhud=on\n\
             scene=Firelink Shrine\nhide=Crow\nbonfire=Low\n\
             scene=Old Town\nhide=Tower,Plants\nwind=Still\nscene=Old Town\n"
        );

        let mut again = App::new(80, 24);
        again.restore(&kept);
        assert_eq!(again.settings(), kept);
        assert_eq!(again.scene_names()[again.scene], "Old Town");
        // the hour set by hand and the pause stay behind, the speed goes on from the hour it is now
        assert_eq!(
            (again.hour, again.speed, again.paused, again.auto),
            (12.0, 4.0, false, false)
        );
        assert_eq!(again.visible[again.scene] & 0b1_0000_0100, 0);
    }

    #[test]
    fn a_scene_that_is_gone_takes_its_lines_with_it() {
        let mut app = App::new(80, 24);
        app.restore("scale=3\nscene=Atlantis\nhide=Ruins\nwind=Still\nscene=Lake\nangler=Boat\nscene=Atlantis\n");
        assert_eq!(
            app.settings(),
            "scale=3\nscene=Lake\nangler=Boat\nscene=Firelink Shrine\n"
        );
    }
}
