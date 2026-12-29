// * what the keys and the mouse do
use super::hud::Tap;
use super::{App, HUD_SECONDS};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Char(char),
    Left,
    Right,
    Up,
    Down,
}

impl Key {
    // * shared numeric encoding for the wasm boundary
    pub fn from_code(code: u32) -> Option<Key> {
        match code {
            1 => Some(Key::Left),
            2 => Some(Key::Right),
            3 => Some(Key::Up),
            4 => Some(Key::Down),
            other => char::from_u32(other).map(Key::Char),
        }
    }

    pub fn code(self) -> u32 {
        match self {
            Key::Left => 1,
            Key::Right => 2,
            Key::Up => 3,
            Key::Down => 4,
            Key::Char(character) => character as u32,
        }
    }
}

// * a time key being held down: when that began, and when it last did something
#[derive(Clone, Copy)]
pub(super) struct Hold {
    direction: f64,
    since: f64,
    seen: f64,
    stepped: f64,
}

// * key repeats closer together than this count as holding the key
const HOLD_GAP: f64 = 0.12;
const HOLD_STEP: f64 = 0.25;
// * the n-th option of a scene cycles with the n-th key; shift goes back
pub(super) const OPTION_KEYS: [char; 9] = ['c', 'v', 'b', 'g', 'j', 'k', 'u', 'i', 'o'];

impl App {
    // * a click or tap on a cell: wakes the controls; once they show, it presses what it hit or sets the hour
    // * returns the key it pressed, for the ones the front end handles itself
    pub fn click(&mut self, x: i32, y: i32) -> Option<Key> {
        let shown = self.hud_pinned || self.time < self.hud_until;
        self.hud_until = self.time + HUD_SECONDS;
        if !shown {
            return None;
        }
        // a finger is less exact than a mouse
        let slack = self.touch as i32;
        let hit = *self
            .targets
            .iter()
            .find(|target| target.line == y && (target.from - slack..target.to + slack).contains(&x))?;
        match hit.tap {
            Tap::Press(key) => {
                self.key(key);
                Some(key)
            }
            Tap::Day => {
                let along = ((x - hit.from) as f64 + 0.5) / (hit.to - hit.from).max(1) as f64;
                self.live = false;
                self.hour = (along * 24.0).clamp(0.0, 23.99);
                None
            }
        }
    }

    pub fn key(&mut self, key: Key) {
        self.hud_until = self.time + HUD_SECONDS;
        if let Key::Char(character) = key
            && let Some(i) = OPTION_KEYS
                .iter()
                .position(|&option_key| option_key == character.to_ascii_lowercase())
            && let Some(option) = self.scenes[self.scene].options().get(i)
        {
            let count = option.choices.len();
            let step = if character.is_ascii_uppercase() { count - 1 } else { 1 };
            let choice = &mut self.options[self.scene][i];
            *choice = (*choice + step) % count;
            return;
        }
        let count = self.scenes.len();
        match key {
            Key::Right | Key::Char('n') => self.scene = (self.scene + 1) % count,
            Key::Left | Key::Char('p') => self.scene = (self.scene + count - 1) % count,
            Key::Up | Key::Char(']') => self.nudge(1.0),
            Key::Down | Key::Char('[') => self.nudge(-1.0),
            Key::Char('l' | 'L') => self.set_live(!self.live),
            Key::Char(' ') => {
                self.live = false;
                self.paused = !self.paused;
            }
            Key::Char('+' | '=') => self.set_speed((self.speed * 2.0).max(1.0)),
            Key::Char('-' | '_') => self.set_speed((self.speed / 2.0).max(1.0)),
            Key::Char('w') => self.set_weather(self.weather.step(1)),
            Key::Char('W') => self.set_weather(self.weather.step(-1)),
            Key::Char('a') => {
                self.auto = !self.auto;
                self.next_auto = self.time + self.weather_seconds();
            }
            Key::Char('h') => {
                self.hud_pinned = !self.hud_pinned;
                if !self.hud_pinned {
                    self.hud_until = self.time;
                }
            }
            Key::Char('m') => self.ascii = !self.ascii,
            Key::Char('x') => self.scale = (self.scale + 1).min(6),
            Key::Char('z') => self.scale = (self.scale - 1).max(1),
            Key::Char('0') => self.visible[self.scene] = u32::MAX,
            Key::Char(character @ '1'..='9') => {
                let i = character as u32 - '1' as u32;
                if (i as usize) < self.scenes[self.scene].objects().len() {
                    self.visible[self.scene] ^= 1 << i;
                }
            }
            _ => {}
        }
    }

    // * a tap moves time by 15 minutes; holding the key grows the steps to 30 and then 60
    fn nudge(&mut self, direction: f64) {
        let time = self.time;
        let mut minutes = 15.0;
        match &mut self.hold {
            Some(hold) if hold.direction == direction && time - hold.seen < HOLD_GAP => {
                hold.seen = time;
                if time - hold.stepped < HOLD_STEP {
                    return;
                }
                hold.stepped = time;
                minutes = match time - hold.since {
                    held if held < 1.5 => 15.0,
                    held if held < 3.0 => 30.0,
                    _ => 60.0,
                };
            }
            hold => {
                *hold = Some(Hold {
                    direction,
                    since: time,
                    seen: time,
                    stepped: time,
                })
            }
        }
        self.live = false;
        self.hour = (self.hour + direction * minutes / 60.0).rem_euclid(24.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Now;

    fn synced(hour: f64, month: u32) -> App {
        let mut app = App::new(80, 24);
        app.sync(Now { hour, month, seed: 7 });
        app
    }

    #[test]
    fn option_keys_cycle_both_ways() {
        let mut app = App::new(80, 24);
        app.key(Key::Char('b'));
        assert_eq!(app.options[app.scene][2], 1);
        app.key(Key::Char('B'));
        app.key(Key::Char('B'));
        assert_eq!(app.options[app.scene][2], 2);
    }

    #[test]
    fn speed_comes_back_from_zero() {
        let mut app = App::new(80, 24);
        app.set("speed", "0").unwrap();
        app.key(Key::Char('+'));
        assert_eq!(app.speed, 1.0);
    }

    #[test]
    fn live_time_follows_the_clock_until_changed_by_hand() {
        let mut app = synced(16.0 + 53.0 / 60.0, 12);
        app.tick(0.1);
        assert_eq!((app.hour * 60.0).round(), 1013.0);
        app.sync(Now {
            hour: 17.0,
            month: 12,
            seed: 7,
        });
        app.tick(0.1);
        assert_eq!(app.hour, 17.0);

        app.key(Key::Up);
        assert!(!app.live);
        assert_eq!(app.hour, 17.25);
        app.sync(Now {
            hour: 18.0,
            month: 12,
            seed: 7,
        });
        app.tick(0.1);
        // custom time still runs one second per second
        assert!((app.hour - 17.25 - 0.1 / 3600.0).abs() < 1e-6);

        app.key(Key::Char('l'));
        assert!(app.live);
        assert_eq!(app.hour, 18.0);
    }

    #[test]
    fn clicking_the_live_label_returns_to_live_time() {
        let mut app = synced(10.0, 6);
        app.key(Key::Down);
        app.tick(0.03);
        assert_eq!(app.hour.floor(), 9.0);
        let live = *app
            .targets
            .iter()
            .find(|target| target.tap == Tap::Press(Key::Char('l')))
            .unwrap();
        assert_eq!(app.click(live.from, live.line), Some(Key::Char('l')));
        assert!(app.live);
        assert_eq!(app.hour, 10.0);
    }

    #[test]
    fn holding_a_time_key_takes_bigger_steps() {
        let mut app = synced(0.0, 6);
        app.set("paused", "on").unwrap();
        let (mut steps, mut last) = (Vec::new(), app.hour);
        for _ in 0..150 {
            app.key(Key::Up);
            let step = ((app.hour - last).rem_euclid(24.0) * 60.0).round() as i32;
            if step > 0 {
                steps.push(step);
            }
            last = app.hour;
            app.time += 1.0 / 30.0;
        }
        assert!(steps.is_sorted());
        assert_eq!((steps[0], steps[steps.len() - 1]), (15, 60));
        assert!(steps.contains(&30));
        // letting go starts over
        app.time += 1.0;
        app.key(Key::Up);
        assert_eq!(((app.hour - last).rem_euclid(24.0) * 60.0).round(), 15.0);
    }
}
