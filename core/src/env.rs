// * the hour, the season and the weather, and the light they make
use crate::util::{Rgb, random, smooth};
use std::f32::consts::PI;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weather {
    Clear,
    Cloudy,
    Rain,
    Storm,
    Snow,
    Fog,
}

impl Weather {
    pub const ALL: [Weather; 6] = [
        Weather::Clear,
        Weather::Cloudy,
        Weather::Rain,
        Weather::Storm,
        Weather::Snow,
        Weather::Fog,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Weather::Clear => "Clear",
            Weather::Cloudy => "Cloudy",
            Weather::Rain => "Rain",
            Weather::Storm => "Storm",
            Weather::Snow => "Snow",
            Weather::Fog => "Fog",
        }
    }

    pub fn parse(text: &str) -> Option<Weather> {
        Self::ALL
            .into_iter()
            .find(|weather| weather.name().eq_ignore_ascii_case(text))
    }

    pub fn step(self, delta: i32) -> Weather {
        let i = Self::ALL.iter().position(|&weather| weather == self).unwrap_or(0) as i32;
        Self::ALL[(i + delta).rem_euclid(Self::ALL.len() as i32) as usize]
    }

    pub fn overcast(self) -> f32 {
        match self {
            Weather::Clear => 0.0,
            Weather::Cloudy => 0.45,
            Weather::Rain => 0.65,
            Weather::Storm => 0.8,
            Weather::Snow => 0.55,
            Weather::Fog => 0.5,
        }
    }

    pub fn clouds(self) -> u32 {
        match self {
            Weather::Clear => 3,
            Weather::Cloudy => 9,
            Weather::Rain => 11,
            Weather::Storm => 13,
            Weather::Snow => 9,
            Weather::Fog => 5,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Season {
    Winter,
    Spring,
    Summer,
    Autumn,
}

impl Season {
    pub const ALL: [Season; 4] = [Season::Winter, Season::Spring, Season::Summer, Season::Autumn];

    // * northern hemisphere; `--set season=...` overrides it elsewhere
    pub fn of_month(month: u32) -> Season {
        Self::ALL[(month % 12 / 3) as usize]
    }

    pub fn name(self) -> &'static str {
        match self {
            Season::Winter => "Winter",
            Season::Spring => "Spring",
            Season::Summer => "Summer",
            Season::Autumn => "Autumn",
        }
    }

    // * the weather a season starts with
    pub fn weather(self) -> Weather {
        match self {
            Season::Winter => Weather::Snow,
            Season::Spring => Weather::Rain,
            Season::Summer => Weather::Clear,
            Season::Autumn => Weather::Cloudy,
        }
    }

    // * a random change of weather that suits the season and differs from `now`; `roll` is 0-1
    pub fn next(self, now: Weather, roll: f32) -> Weather {
        // clear, cloudy, rain, storm, snow, fog
        let odds: [u32; 6] = match self {
            Season::Winter => [2, 3, 0, 0, 5, 1],
            Season::Spring => [4, 3, 4, 1, 0, 1],
            Season::Summer => [6, 3, 1, 2, 0, 0],
            Season::Autumn => [2, 4, 4, 1, 0, 3],
        };
        let open = || {
            Weather::ALL
                .into_iter()
                .zip(odds)
                .filter(|&(weather, chance)| weather != now && chance > 0)
        };
        let mut left = roll * open().map(|(_, chance)| chance as f32).sum::<f32>();
        for (weather, chance) in open() {
            left -= chance as f32;
            if left < 0.0 {
                return weather;
            }
        }
        self.weather()
    }
}

const SKY: [(f32, Rgb, Rgb); 10] = [
    (0.0, Rgb(6, 8, 24), Rgb(18, 22, 52)),
    (4.5, Rgb(10, 12, 34), Rgb(30, 30, 66)),
    (5.8, Rgb(40, 44, 100), Rgb(220, 120, 100)),
    (7.0, Rgb(70, 130, 210), Rgb(250, 190, 140)),
    (9.0, Rgb(50, 120, 220), Rgb(160, 200, 240)),
    (16.0, Rgb(55, 120, 215), Rgb(170, 200, 235)),
    (18.0, Rgb(60, 70, 150), Rgb(250, 140, 80)),
    (19.2, Rgb(35, 30, 80), Rgb(170, 70, 90)),
    (20.5, Rgb(10, 12, 36), Rgb(30, 30, 70)),
    (24.0, Rgb(6, 8, 24), Rgb(18, 22, 52)),
];

fn sky_at_hour(hour: f32) -> (Rgb, Rgb) {
    for pair in SKY.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        if hour <= to.0 {
            let share = (hour - from.0) / (to.0 - from.0);
            return (from.1.lerp(to.1, share), from.2.lerp(to.2, share));
        }
    }
    (SKY[0].1, SKY[0].2)
}

pub fn sun_elevation(hour: f32) -> f32 {
    ((hour - 6.0) / 12.0 * PI).sin()
}

fn lightning(time: f32) -> (f32, u32) {
    let slot = (time / 5.0).floor();
    let seed = slot as i32 as u32;
    let since = time - (slot * 5.0 + random(seed) * 4.0);
    if random(seed ^ 0x5BD1) > 0.7 || !(0.0..0.45).contains(&since) {
        return (0.0, seed);
    }
    let flicker = if ((since * 25.0) as i32) % 3 == 1 { 0.25 } else { 1.0 };
    ((1.0 - since / 0.45) * flicker, seed)
}

pub struct Env {
    pub hour: f32,
    pub time: f32,
    pub weather: Weather,
    pub day: f32,
    pub light: f32,
    pub overcast: f32,
    pub warm: f32,
    pub sky_top: Rgb,
    pub sky_low: Rgb,
    pub flash: f32,
    pub bolt: u32,
}

impl Env {
    pub fn new(hour: f32, time: f32, weather: Weather) -> Env {
        let elevation = sun_elevation(hour);
        let day = smooth(-0.12, 0.3, elevation);
        let overcast = weather.overcast();
        let warm = (1.0 - elevation.abs() / 0.3).max(0.0) * (1.0 - overcast);
        let dim = if weather == Weather::Storm { 0.6 } else { 0.9 };
        let gray = |color: Rgb| {
            let luma = (color.luma() * dim + 8.0).min(240.0);
            Rgb(luma as u8, luma as u8, (luma * 1.06) as u8)
        };
        let (flash, bolt) = if weather == Weather::Storm {
            lightning(time)
        } else {
            (0.0, 0)
        };
        let (top, low) = sky_at_hour(hour);
        let flash_color = Rgb(200, 205, 235);
        Env {
            hour,
            time,
            weather,
            day,
            light: (0.2 + 0.8 * day) * (1.0 - overcast * 0.35) + flash * 0.4,
            overcast,
            warm,
            sky_top: top.lerp(gray(top), overcast).lerp(flash_color, flash * 0.6),
            sky_low: low.lerp(gray(low), overcast).lerp(flash_color, flash * 0.6),
            flash,
            bolt,
        }
    }

    pub fn lit(&self, color: Rgb) -> Rgb {
        color
            .scale(self.light)
            .lerp(Rgb(14, 18, 44), (1.0 - self.day) * 0.3)
            .lerp(Rgb(255, 150, 90).scale(self.light), self.warm * 0.18)
    }

    pub fn night(&self) -> f32 {
        1.0 - self.day
    }

    pub fn snowy(&self) -> bool {
        self.weather == Weather::Snow
    }

    pub fn calm(&self) -> bool {
        !matches!(self.weather, Weather::Rain | Weather::Storm)
    }

    pub fn sky(&self, y: i32, horizon: i32) -> Rgb {
        self.sky_top.lerp(self.sky_low, y as f32 / horizon.max(1) as f32)
    }
}
