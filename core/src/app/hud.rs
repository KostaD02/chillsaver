// * the on-screen controls: what is showing and which key changes it; all of it can be clicked or tapped
use super::keys::{Key, OPTION_KEYS};
use super::{App, downsample};
use crate::frame::glyph;
use crate::util::Rgb;

// * what each key does, and the key a click on it presses
const HELP: [(&str, Key); 11] = [
    ("</> scene", Key::Right),
    ("1-9 objects", Key::Char('0')),
    ("w weather", Key::Char('w')),
    ("up/dn time (hold: faster)", Key::Up),
    ("l live (real time)", Key::Char('l')),
    ("space pause", Key::Char(' ')),
    ("+/- speed", Key::Char('+')),
    ("m ascii", Key::Char('m')),
    ("z/x scale", Key::Char('x')),
    ("a auto (weather changes by itself)", Key::Char('a')),
    ("h hud", Key::Char('h')),
];

// * the same for touch: one button for each thing a key would do
const BUTTONS: [(&str, Key); 14] = [
    ("< scene", Key::Left),
    ("scene >", Key::Right),
    ("weather", Key::Char('w')),
    ("- time", Key::Down),
    ("time +", Key::Up),
    ("pause", Key::Char(' ')),
    ("slower", Key::Char('-')),
    ("faster", Key::Char('+')),
    ("auto weather", Key::Char('a')),
    ("show all", Key::Char('0')),
    ("text", Key::Char('m')),
    ("smaller", Key::Char('z')),
    ("bigger", Key::Char('x')),
    ("keep controls", Key::Char('h')),
];

// * what a click does
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Tap {
    Press(Key),
    // * on the line of the day: the hour is read off where it landed
    Day,
}

// * something in the controls that can be clicked: its first column, the one after its last, and its line
#[derive(Clone, Copy)]
pub(super) struct Target {
    pub from: i32,
    pub to: i32,
    pub line: i32,
    pub tap: Tap,
}

impl App {
    // * drawn at the top, where no window edge or taskbar can cover it
    pub(super) fn hud(&mut self) {
        let white = Rgb(235, 235, 235);
        let dim = Rgb(110, 110, 115);
        let accent = Rgb(255, 200, 90);

        let scene = &self.scenes[self.scene];
        // the last column of a browser window may be cut off, and a button must not end there
        let mut lines = Lines::new(self.frame.width - self.touch as i32);
        let minutes = (self.hour * 60.0) as i32;
        let touch = self.touch;
        let count = format!(" {}/{}", self.scene + 1, self.scenes.len());
        lines.button(0, &[(scene.name(), accent), (&count, dim)], Key::Right);
        lines.item(3, &[(&format!("{:02}:{:02}", minutes / 60, minutes % 60), white)]);
        // * lit up while live; click it or press l to go back to live time
        let live = if self.live { Rgb(120, 230, 130) } else { dim };
        lines.button(2, &[("LIVE", live)], Key::Char('l'));
        match (self.live, self.paused) {
            (true, _) => {}
            (_, true) => _ = lines.item(1, &[("paused", dim)]),
            _ if self.speed != 1.0 => _ = lines.item(1, &[(&format!("custom x{}", self.speed), dim)]),
            _ => _ = lines.item(1, &[("custom", dim)]),
        }
        lines.button(
            2,
            &[(self.season().name(), dim), (" ", dim), (self.weather.name(), white)],
            Key::Char('w'),
        );
        for (show, label, key) in [
            (self.auto, "auto", 'a'),
            (self.ascii, "ascii", 'm'),
            (self.scale > 1, &format!("scale {}", self.scale), 'z'),
        ] {
            if show {
                lines.button(2, &[(label, dim)], Key::Char(key));
            }
        }
        // the frames really shown, not the number asked for
        let fps = self.fps.map_or("--".to_string(), |rate| format!("{rate:.0}"));
        lines.item(2, &[(&fps, white), (" fps", dim)]);

        lines.next();
        let visible = self.visible[self.scene];
        for (i, name) in scene.objects().iter().enumerate() {
            let lit = if visible >> i & 1 == 1 { white } else { dim };
            let number = (i + 1).to_string();
            let key = Key::Char((b'1' + i as u8) as char);
            // on touch the number of the key is left out
            let parts = [(number.as_str(), accent), (" ", dim), (*name, lit)];
            lines.button(2 + touch as i32, &parts[if touch { 2 } else { 0 }..], key);
        }
        if !scene.options().is_empty() {
            lines.next();
        }
        for ((option, key), &choice) in scene.options().iter().zip(OPTION_KEYS).zip(&self.options[self.scene]) {
            let key = key.to_string();
            let parts = [
                (key.as_str(), accent),
                (" ", dim),
                (option.name, dim),
                (" ", dim),
                (option.choices[choice], white),
            ];
            lines.button(
                3,
                &parts[if touch { 2 } else { 0 }..],
                Key::Char(key.chars().next().unwrap_or(' ')),
            );
        }
        lines.next();
        let day = lines.y;
        lines.next();
        // the front end's extra: its key and a word for it
        let extra = self.extra_help.chars().next().map(Key::Char);
        if touch {
            let word = self.extra_help.split_once(' ').map_or("", |(_, word)| word);
            for (label, key) in BUTTONS.into_iter().chain(extra.map(|key| (word, key))) {
                lines.button(2, &[("[", dim), (label, white), ("]", dim)], key);
            }
        } else {
            for (help, key) in HELP.into_iter().chain(extra.map(|key| (self.extra_help, key))) {
                lines.button(2, &[(help, dim)], key);
            }
        }

        let frame = &mut self.frame;
        let (width, rows) = (frame.width, (lines.y + 1).min(frame.height));
        if self.pixel_out {
            downsample(&self.canvas, frame, 0..rows);
        }
        for cell in &mut frame.cells[..(width * rows) as usize] {
            cell.glyph = b' ';
            cell.background = cell.background.lerp(Rgb::BLACK, 0.7);
        }
        for (x, y, text, color) in &lines.placed {
            frame.text(*x, *y, text, *color);
        }
        // the day as a line, with a mark at the present hour
        let bar = (width - 8).clamp(4, 48);
        let x = frame.text(1, day, "00 ", dim);
        let cursor = (self.hour / 24.0 * bar as f64) as i32;
        for i in 0..bar {
            let (mark, color) = match i {
                _ if i == cursor => (glyph::FULL, accent),
                _ if i % (bar / 4) == 0 => (b'|', dim),
                _ => (b'-', dim),
            };
            frame.put(x + i, day, mark, color);
        }
        frame.text(x + bar, day, " 24", dim);
        lines.targets.push(Target {
            from: x,
            to: x + bar,
            line: day,
            tap: Tap::Day,
        });
        self.targets = lines.targets;
    }
}

// * the HUD text while it is laid out; an item that does not fit goes to the next line
struct Lines {
    width: i32,
    x: i32,
    y: i32,
    placed: Vec<(i32, i32, String, Rgb)>,
    targets: Vec<Target>,
}

impl Lines {
    fn new(width: i32) -> Lines {
        Lines {
            width,
            x: 1,
            y: 0,
            placed: Vec::new(),
            targets: Vec::new(),
        }
    }

    // * places an item `gap` columns after the one before it
    // * returns its first column, the one after its last, and its line
    fn item(&mut self, gap: i32, parts: &[(&str, Rgb)]) -> (i32, i32, i32) {
        let length: i32 = parts.iter().map(|part| part.0.len() as i32).sum();
        if self.x > 1 {
            self.x += gap;
            if self.x + length > self.width {
                self.next();
            }
        }
        let from = self.x;
        for &(text, color) in parts {
            self.placed.push((self.x, self.y, text.to_string(), color));
            self.x += text.len() as i32;
        }
        (from, self.x, self.y)
    }

    // * an item that presses `key` when clicked
    fn button(&mut self, gap: i32, parts: &[(&str, Rgb)], key: Key) {
        let (from, to, line) = self.item(gap, parts);
        self.targets.push(Target {
            from,
            to,
            line,
            tap: Tap::Press(key),
        });
    }

    fn next(&mut self) {
        self.x = 1;
        self.y += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hud_shows_the_frame_rate() {
        let mut app = App::new(120, 40);
        let shown = |app: &App| {
            (0..120)
                .map(|x| app.frame.get(x, 0).unwrap().glyph as char)
                .collect::<String>()
        };
        app.tick(0.04);
        assert!(shown(&app).contains(" -- fps"));
        for (elapsed, text) in [(1.0 / 24.0, " 24 fps"), (1.0 / 60.0, " 60 fps"), (0.2, " 5 fps")] {
            // long enough for a reading that is all at this rate
            for _ in 0..(1.2 / elapsed) as i32 {
                app.tick(elapsed);
            }
            assert!(shown(&app).contains(text), "no {text} in {}", shown(&app));
        }
    }

    #[test]
    fn the_hud_is_at_the_top_and_wraps() {
        for width in [44, 80, 160] {
            let mut app = App::new(width, 40);
            app.tick(0.1);
            let line = |y: i32| -> String { (0..width).map(|x| app.frame.get(x, y).unwrap().glyph as char).collect() };
            let lines: Vec<String> = (0..40).map(line).collect();
            let rows = lines.iter().position(|line| line.starts_with('\0')).unwrap();
            assert!(rows <= 14, "{rows} lines at {width} columns");
            assert!(
                lines[rows..]
                    .iter()
                    .flat_map(|line| line.chars())
                    .all(|character| character == '\0')
            );
            for text in HELP.into_iter().map(|(help, _)| help).chain([
                "Firelink Shrine",
                "9 Plants",
                "g Air Misty",
                " 24",
                "q quit",
            ]) {
                assert!(
                    lines.iter().any(|line| line.contains(text)),
                    "no {text} at {width} columns"
                );
            }
        }
    }

    fn find(app: &App, key: Key) -> Target {
        *app.targets.iter().find(|target| target.tap == Tap::Press(key)).unwrap()
    }

    #[test]
    fn everything_in_the_controls_can_be_clicked() {
        let mut app = App::new(120, 40);
        app.tick(0.1);
        // an object, an option, the weather and the scene
        let plants = find(&app, Key::Char('9'));
        app.click(plants.from + 2, plants.line);
        assert_eq!(app.visible[app.scene] >> 8 & 1, 0);
        let air = find(&app, Key::Char('g'));
        app.click(air.from, air.line);
        assert_eq!(app.options[app.scene][3], 1);
        let (before, weather) = (app.weather, find(&app, Key::Char('w')));
        app.click(weather.from, weather.line);
        assert_ne!(app.weather, before);
        let scene = find(&app, Key::Right);
        app.click(scene.from, scene.line);
        // on to the next scene, which is the same one if there is no other
        assert_eq!(app.scene, 1 % app.scene_names().len());
        // the front end's own key comes back to it
        let quit = find(&app, Key::Char('q'));
        assert_eq!(app.click(quit.from, quit.line), Some(Key::Char('q')));
    }

    #[test]
    fn a_click_on_the_line_of_the_day_sets_the_hour() {
        let mut app = App::new(120, 40);
        app.tick(0.1);
        let day = *app.targets.iter().find(|target| target.tap == Tap::Day).unwrap();
        app.click(day.from + (day.to - day.from) * 3 / 4, day.line);
        assert!(!app.live && (app.hour - 18.0).abs() < 0.5, "{}", app.hour);
        // and a click while the controls are hidden only brings them back
        let mut app = App::new(120, 40);
        app.tick(0.1);
        app.tick(super::super::HUD_SECONDS as f32 + 2.0);
        app.tick(0.1);
        let (scene, at) = (app.scene, find(&app, Key::Right));
        assert_eq!(app.click(at.from, at.line), None);
        assert_eq!(app.scene, scene);
    }

    #[test]
    fn touch_controls_are_buttons_without_key_names() {
        let mut app = App::new(44, 60);
        app.touch = true;
        app.extra_help = "f fullscreen";
        app.tick(0.1);
        let text: String = (0..60)
            .flat_map(|y| (0..44).map(move |x| (x, y)))
            .map(|(x, y)| app.frame.get(x, y).unwrap().glyph as char)
            .collect();
        for label in ["[weather]", "[time +]", "[fullscreen]", "Plants", "Air Misty"] {
            assert!(text.contains(label), "no {label}");
        }
        assert!(!text.contains("9 Plants") && !text.contains("g Air"));
        // a finger that lands one column off still presses the button
        let weather = find(&app, Key::Char('w'));
        let before = app.weather;
        app.click(weather.to, weather.line);
        assert_ne!(app.weather, before);
    }
}
