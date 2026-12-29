// * the app shared by both front ends: keeps the time, weather and settings, and paints the scene every frame
use crate::canvas::Canvas;
use crate::env::{Env, Season, Weather};
use crate::frame::{Cell, Frame, glyph};
use crate::kit::weather;
use crate::scenes::{self, Look, Scene};
use crate::util::{Rgb, random2};

mod hud;
mod keys;
mod settings;

pub use keys::Key;
pub use settings::parse_time;

// * the wall clock, handed in by the front end every frame
#[derive(Clone, Copy, Debug)]
pub struct Now {
    // * local time of day in hours, 0-24
    pub hour: f64,
    // * 1-12
    pub month: u32,
    // * anything that differs between runs, so the weather does too
    pub seed: u32,
}

const HUD_SECONDS: f64 = 5.0;
// * the frame rate is averaged over this long, so the number holds still
const FPS_SECONDS: f64 = 0.5;
// * the weather lasts between these two, in seconds
const WEATHER_SECONDS: (f64, f64) = (300.0, 600.0);
// ? scenes animate with f32 seconds, which get too coarse after some hours, so they see time modulo this
const ANIMATION_WRAP: f64 = 14400.0;

pub struct App {
    pub frame: Frame,
    scenes: Vec<Box<dyn Scene>>,
    visible: Vec<u32>,
    options: Vec<Vec<usize>>,
    pub scene: usize,
    pub hour: f64,
    // * follow the wall clock; any change of time by hand turns it off
    pub live: bool,
    now: Now,
    synced: bool,
    hold: Option<keys::Hold>,
    pub speed: f64,
    pub paused: bool,
    season: Option<Season>,
    pub weather: Weather,
    pub auto: bool,
    pub hud_pinned: bool,
    // * one more key the front end handles itself, as key and label: "q quit"; empty for none
    pub extra_help: &'static str,
    // * a touch screen with no keys: the controls are laid out as buttons
    pub touch: bool,
    // * empty cells kept around the controls: columns at each side, rows above and below
    pub padding: (i32, i32),
    pub ascii: bool,
    pub scale: i32,
    pub canvas: Canvas,
    pub pixel_base: Option<(i32, i32)>,
    pixel_out: bool,
    terminal: Frame,
    time: f64,
    hud_until: f64,
    // * what can be clicked in the controls, as laid out for the last frame
    targets: Vec<hud::Target>,
    next_auto: f64,
    auto_count: u32,
    // * frames and seconds counted toward the next frame rate reading, and the last reading
    counted: (u32, f64),
    fps: Option<f64>,
}

impl App {
    pub fn new(width: i32, height: i32) -> App {
        let scenes = scenes::all();
        App {
            frame: Frame::new(width, height),
            visible: vec![u32::MAX; scenes.len()],
            options: scenes
                .iter()
                .map(|scene| scene.options().iter().map(|option| option.default).collect())
                .collect(),
            scenes,
            scene: 0,
            hour: 12.0,
            live: true,
            now: Now {
                hour: 12.0,
                month: 6,
                seed: 0,
            },
            synced: false,
            hold: None,
            speed: 1.0,
            paused: false,
            season: None,
            weather: Weather::Clear,
            auto: true,
            hud_pinned: false,
            extra_help: "q quit",
            touch: false,
            padding: (0, 0),
            ascii: false,
            scale: 1,
            canvas: Canvas::default(),
            pixel_base: None,
            pixel_out: false,
            terminal: Frame::new(1, 1),
            time: 0.0,
            hud_until: HUD_SECONDS + 1.0,
            targets: Vec::new(),
            next_auto: WEATHER_SECONDS.0,
            auto_count: 0,
            counted: (0, 0.0),
            fps: None,
        }
    }

    pub fn scene_names(&self) -> Vec<&'static str> {
        self.scenes.iter().map(|scene| scene.name()).collect()
    }

    // * the first call also picks the opening weather from the season
    pub fn sync(&mut self, now: Now) {
        self.now = Now {
            hour: now.hour.rem_euclid(24.0),
            ..now
        };
        if self.live {
            self.hour = self.now.hour;
        }
        if !self.synced {
            self.synced = true;
            self.next_auto = self.time + self.weather_seconds();
            if self.auto {
                self.weather = self.season().weather();
            }
        }
    }

    pub fn season(&self) -> Season {
        self.season.unwrap_or(Season::of_month(self.now.month))
    }

    fn roll(&self, salt: u32) -> f32 {
        random2(self.now.seed ^ salt.wrapping_mul(0x9E37), self.auto_count)
    }

    fn weather_seconds(&self) -> f64 {
        WEATHER_SECONDS.0 + (WEATHER_SECONDS.1 - WEATHER_SECONDS.0) * self.roll(2) as f64
    }

    pub fn resize(&mut self, width: i32, height: i32) {
        self.frame.resize(width, height);
    }

    pub fn tick(&mut self, elapsed: f32) {
        let elapsed = elapsed as f64;
        self.time += elapsed;
        let (frames, seconds) = (self.counted.0 + 1, self.counted.1 + elapsed);
        self.counted = (frames, seconds);
        if seconds >= FPS_SECONDS {
            self.fps = Some(frames as f64 / seconds);
            self.counted = (0, 0.0);
        }
        if self.live {
            self.hour = self.now.hour;
        } else if !self.paused {
            self.hour = (self.hour + elapsed * self.speed / 3600.0).rem_euclid(24.0);
        }
        if self.auto && self.time >= self.next_auto {
            self.auto_count += 1;
            self.next_auto = self.time + self.weather_seconds();
            self.weather = self.season().next(self.weather, self.roll(1));
            if self.auto_count.is_multiple_of(4) {
                self.scene = (self.scene + 1) % self.scenes.len();
            }
        }

        let env = Env::new(self.hour as f32, (self.time % ANIMATION_WRAP) as f32, self.weather);
        let look = Look::new(self.visible[self.scene], &self.options[self.scene]);
        let scale = self.scale.max(1);
        let (base_width, base_height) = self.pixel_base.unwrap_or((self.frame.width, self.frame.height * 2));
        self.canvas
            .resize((base_width + scale - 1) / scale, (base_height + scale - 1) / scale);
        if self.canvas.width >= 16 && self.canvas.height >= 16 {
            self.scenes[self.scene].paint(&mut self.canvas, &env, &look);
            weather::paint(&mut self.canvas, &env);
        }
        // the picture goes out as pixels; only ASCII mode turns it into cells here
        self.pixel_out = !self.ascii;
        if self.ascii {
            let height = self.frame.height;
            downsample(&self.canvas, &mut self.frame, 0..height);
            self.frame.asciify();
        } else {
            self.frame.cells.fill(Cell::new(0, Rgb::BLACK, Rgb::BLACK));
        }
        if self.hud_pinned || self.time < self.hud_until {
            self.hud();
        }
    }

    // * cells for a terminal: canvas pixels become half blocks, two per cell
    pub fn terminal_frame(&mut self) -> &Frame {
        if !self.pixel_out {
            return &self.frame;
        }
        let (width, height) = (self.frame.width, self.frame.height);
        if self.terminal.width != width || self.terminal.height != height {
            self.terminal.resize(width, height);
        }
        let (canvas_width, canvas_height) = (self.canvas.width, self.canvas.height);
        for y in 0..height {
            for x in 0..width {
                let i = (y * width + x) as usize;
                let cell = self.frame.cells[i];
                self.terminal.cells[i] = if cell.glyph != 0 {
                    cell
                } else {
                    let pixel_x = x * canvas_width / width;
                    let top = self.canvas.get(pixel_x, 2 * y * canvas_height / (2 * height));
                    let bottom = self.canvas.get(pixel_x, (2 * y + 1) * canvas_height / (2 * height));
                    if top == bottom {
                        Cell::new(b' ', top, top)
                    } else {
                        Cell::new(glyph::UPPER, top, bottom)
                    }
                };
            }
        }
        &self.terminal
    }
}

fn downsample(canvas: &Canvas, frame: &mut Frame, rows: std::ops::Range<i32>) {
    let (width, height) = (frame.width, frame.height);
    let (canvas_width, canvas_height) = (canvas.width, canvas.height);
    for y in rows {
        for x in 0..width {
            let color = canvas.average(
                x * canvas_width / width,
                y * canvas_height / height,
                (x + 1) * canvas_width / width,
                (y + 1) * canvas_height / height,
            );
            if let Some(cell) = frame.at(x, y) {
                *cell = Cell::new(b' ', color, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synced(hour: f64, month: u32) -> App {
        let mut app = App::new(80, 24);
        app.sync(Now { hour, month, seed: 7 });
        app
    }

    #[test]
    fn every_scene_renders_at_odd_sizes() {
        for (width, height) in [(1, 1), (9, 9), (40, 12), (200, 60)] {
            let mut app = App::new(width, height);
            for scene in 0..app.scene_names().len() {
                app.scene = scene;
                app.tick(0.1);
                app.terminal_frame();
            }
        }
    }

    #[test]
    fn weather_starts_with_the_season_and_changes_every_5_to_10_minutes() {
        for (month, first) in [
            (1, Weather::Snow),
            (4, Weather::Rain),
            (7, Weather::Clear),
            (10, Weather::Cloudy),
            (12, Weather::Snow),
        ] {
            let mut app = synced(12.0, month);
            // ? too small to draw: this is about the timer, not the picture
            app.resize(1, 1);
            assert_eq!(app.weather, first);
            let (mut since, mut changes) = (0, 0);
            for _ in 0..7200 {
                let before = app.weather;
                app.tick(1.0);
                since += 1;
                if app.weather != before {
                    assert!((299..=601).contains(&since), "changed after {since} s");
                    assert!(app.weather != Weather::Snow || matches!(month, 12 | 1));
                    (since, changes) = (0, changes + 1);
                }
            }
            assert!((11..=24).contains(&changes));
        }
    }

    // * f32 seconds used to round small steps away after a day or two
    #[test]
    fn animation_keeps_moving_after_months() {
        let mut app = synced(12.0, 6);
        app.time = 100.0 * 86400.0;
        let before = Env::new(12.0, (app.time % ANIMATION_WRAP) as f32, Weather::Clear).time;
        app.tick(1.0 / 144.0);
        let after = Env::new(12.0, (app.time % ANIMATION_WRAP) as f32, Weather::Clear).time;
        assert!((after - before - 1.0 / 144.0).abs() < 0.001);
    }
}
