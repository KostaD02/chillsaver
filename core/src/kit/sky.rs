// * the sky and what is in it: the color of the hour, stars, sun and moon, drifting clouds, specks in the air
use crate::canvas::{Canvas, bands, quantize};
use crate::env::{Env, Weather};
use crate::kit::wind::Wind;
use crate::util::{FbmRow, NoiseRow, Rgb, noise, random, random2, smooth};
use std::f32::consts::PI;

pub fn sky(canvas: &mut Canvas, env: &Env, to: i32) {
    sky_with(canvas, env.sky_top, env.sky_low, to);
}

pub fn sky_with(canvas: &mut Canvas, top: Rgb, low: Rgb, to: i32) {
    let width = canvas.width as usize;
    for y in 0..to.min(canvas.height) {
        let share = y as f32 / to.max(1) as f32;
        // a row has at most two colors: its band's, and the next band's on every other pixel of a seam
        let pair = [0, 1].map(|x| top.lerp(low, quantize(share, 8.0, x, y)));
        for (x, color) in canvas.pixels[y as usize * width..][..width].iter_mut().enumerate() {
            *color = pair[x & 1];
        }
    }
}

pub fn stars(canvas: &mut Canvas, env: &Env, to: i32) {
    let visible = env.night().powf(1.5) * (1.0 - env.overcast * 1.3).max(0.0);
    if visible < 0.02 {
        return;
    }
    let count = (canvas.width * to / 40).max(0) as u32;
    for i in 0..count {
        let x = (random(i * 5) * canvas.width as f32) as i32;
        let y = (random(i * 5 + 1).powf(1.3) * to as f32) as i32;
        let twinkle = 0.6 + 0.4 * (env.time * (1.0 + random(i * 5 + 2) * 3.0) + random(i * 5 + 3) * 6.3).sin();
        let alpha = visible * twinkle * (0.35 + 0.65 * random(i * 5 + 4));
        let star = Rgb(255, 250, 236);
        canvas.blend(x, y, star, alpha);
        if random(i * 5 + 6) < 0.08 {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                canvas.blend(x + dx, y + dy, star, alpha * 0.45);
            }
        }
    }
}

// * northern lights above row `to`: drifting green curtains that fade to violet upward; `strength` is 0-1
pub fn aurora(canvas: &mut Canvas, to: i32, unit: f32, time: f32, strength: f32) {
    if strength < 0.02 {
        return;
    }
    let height = to.max(1) as f32;
    let (green, violet) = (Rgb(84, 255, 168), Rgb(150, 92, 232));
    for (i, (row, tall, seed)) in [(0.3f32, 0.5f32, 880u32), (0.5, 0.4, 890)].into_iter().enumerate() {
        for x in 0..canvas.width {
            let across = x as f32 / (100.0 * unit) + i as f32 * 7.3;
            // the curtain's foot wanders, and its folds brighten and fade as they pass
            let foot = height
                * (row
                    + 0.3 * (noise(across * 0.8 + time * 0.012, seed) - 0.5)
                    + 0.04 * (across * 2.6 + time * 0.06).sin());
            let fold = smooth(0.2, 0.7, noise(across * 2.3 - time * 0.035, seed + 1));
            if fold <= 0.0 {
                continue;
            }
            // every column is a ray of its own length
            let ray = 0.5 + 0.5 * noise(x as f32 / (2.4 * unit) + time * 0.5, seed + 2);
            let long = (height * tall * (0.45 + 0.75 * noise(across * 3.1 + time * 0.02, seed + 3)) * ray).max(1.0);
            for j in 0..long as i32 {
                let share = j as f32 / long;
                let alpha = fold * strength * (1.0 - share).powf(1.7) * (j as f32 / (1.2 * unit).max(1.0)).min(1.0);
                let y = foot as i32 - j;
                canvas.blend(
                    x,
                    y,
                    green.lerp(violet, smooth(0.2, 0.85, share)),
                    bands(alpha, 7.0, x, y, 0.3) * 0.74,
                );
            }
        }
    }
}

// * where the sun or the moon stands at this hour: x, y, radius and height above the horizon (-1 to 1)
pub fn orbit(canvas: &Canvas, env: &Env, clip: i32, moon: bool) -> Option<(f32, f32, f32, f32)> {
    let hour = if moon { env.hour + 12.0 } else { env.hour };
    let along = (hour.rem_euclid(24.0) - 6.0) / 12.0;
    let elevation = (along * PI).sin();
    let radius = canvas.height as f32 * if moon { 0.04 } else { 0.05 };
    let y = clip as f32 - elevation * clip as f32 * 0.9 + radius;
    (elevation >= -0.1).then_some((along * canvas.width as f32, y, radius, elevation))
}

// * painted over the clouds: the disc stays a bright patch while they drift across it
pub fn shine_through(canvas: &mut Canvas, env: &Env, clip: i32) {
    for moon in [false, true] {
        let Some((center_x, center_y, radius, elevation)) = orbit(canvas, env, clip, moon) else {
            continue;
        };
        let color = if moon {
            Rgb(226, 232, 238)
        } else {
            Rgb(255, 150, 84).lerp(Rgb(255, 248, 220), smooth(0.0, 0.4, elevation))
        };
        let seen = (1.0 - env.overcast * 0.7) * if moon { env.night() } else { 1.0 };
        for y in (center_y - radius * 2.6) as i32..=((center_y + radius * 2.6) as i32).min(clip - 1) {
            for x in (center_x - radius * 2.6) as i32..=(center_x + radius * 2.6) as i32 {
                let distance =
                    ((x as f32 + 0.5 - center_x).powi(2) + (y as f32 + 0.5 - center_y).powi(2)).sqrt() / radius;
                let alpha = if distance <= 1.0 {
                    0.62
                } else {
                    0.26 * bands(1.0 - (distance - 1.0) / 1.6, 4.0, x, y, 0.1)
                };
                canvas.blend(x, y, color, alpha * seen);
            }
        }
    }
}

pub fn celestial(canvas: &mut Canvas, env: &Env, clip: i32) {
    let clear = 1.0 - env.overcast * 0.85;
    for moon in [false, true] {
        let Some((center_x, center_y, radius, elevation)) = orbit(canvas, env, clip, moon) else {
            continue;
        };
        let (bright, dark) = if moon {
            (Rgb(236, 236, 222), Rgb(170, 176, 182))
        } else {
            let color = Rgb(255, 120, 60).lerp(Rgb(255, 246, 210), smooth(0.0, 0.4, elevation));
            (color, color.scale(0.92))
        };
        let halo = if moon { Rgb(170, 186, 220) } else { bright };
        let halo_alpha = if moon { 0.35 * env.night() } else { 0.4 } * clear;
        for y in (center_y - radius * 4.0) as i32..=(center_y + radius * 4.0) as i32 {
            if y >= clip {
                break;
            }
            for x in (center_x - radius * 4.0) as i32..=(center_x + radius * 4.0) as i32 {
                let (dx, dy) = (x as f32 + 0.5 - center_x, y as f32 + 0.5 - center_y);
                let distance = (dx * dx + dy * dy).sqrt();
                if distance <= radius {
                    let shade = smooth(-0.3, 1.0, (dx + dy * 0.4) / radius);
                    let mut color = bright.lerp(dark, quantize(shade, 3.0, x, y));
                    if moon
                        && random2(
                            (((x as f32 - center_x) / 2.0) as i32 as u32).wrapping_add(50),
                            ((y as f32 - center_y) / 2.0) as i32 as u32,
                        ) < 0.12
                    {
                        color = color.scale(0.86);
                    }
                    canvas.blend(x, y, color, clear);
                } else if distance < radius * 4.0 {
                    let fade = 1.0 - (distance - radius) / (radius * 3.0);
                    canvas.blend(x, y, halo, quantize(fade * fade, 4.0, x, y) * halo_alpha);
                }
            }
        }
    }
}

// * drifting clouds are one long strip: when it moves on, only the new columns are computed
#[derive(Default)]
pub struct Clouds {
    width: i32,
    rows: i32,
    height: f32,
    at: i32,
    field: Vec<f32>,
}

impl Clouds {
    pub fn scroll(&mut self, width: i32, height: i32, rows: i32, time: f32) {
        let height = height as f32;
        let at = (time * height * 0.005) as i32;
        let fresh = self.width != width || self.rows != rows || self.height != height;
        let step = at.wrapping_sub(self.at);
        let from = if fresh || step < 0 || step >= width {
            0
        } else {
            width - step
        };
        (self.width, self.rows, self.height, self.at) = (width, rows, height, at);
        self.field.resize((width * rows) as usize, 0.0);
        for y in 0..rows {
            let row = &mut self.field[(y * width) as usize..((y + 1) * width) as usize];
            if from > 0 {
                row.copy_within((width - from) as usize.., 0);
            }
            let noise_y = y as f32 / height;
            let (mut wide, mut fine) = (NoiseRow::new(noise_y * 38.0, 9), NoiseRow::new(noise_y * 70.0, 10));
            let mut mass = FbmRow::new(noise_y * 4.6, 5);
            for x in from..width {
                let noise_x = (x + at) as f32 / height;
                let puff = wide.at(noise_x * 26.0) * 0.6 + fine.at(noise_x * 55.0) * 0.4;
                row[x as usize] = mass.at(noise_x * 2.4) + (puff - 0.5) * 0.2 - (noise_y - 0.24).abs() * 0.35 + 0.06;
            }
        }
    }

    pub fn paint(&self, canvas: &mut Canvas, env: &Env) {
        let height = self.height;
        let threshold = match env.weather {
            Weather::Clear => 0.585,
            Weather::Fog | Weather::Snow | Weather::Cloudy => 0.47,
            Weather::Rain | Weather::Storm => 0.4,
        };
        let storm = if env.weather == Weather::Storm { 0.6 } else { 1.0 };
        let night = env.night();
        let tone = |color: Rgb, sky: f32| {
            let color = env.lit(color.scale(storm)).lerp(env.sky_low, sky);
            // moonlit clouds are blue, not gray
            color.lerp(
                Rgb(
                    (color.0 as f32 * 0.62) as u8,
                    (color.1 as f32 * 0.86) as u8,
                    color.2.saturating_add(26),
                ),
                night,
            )
        };
        let sun = Rgb(255, 180, 140).scale(env.light);
        let bright = tone(Rgb(248, 252, 250), 0.0).lerp(sun, env.warm * 0.5);
        let body = tone(Rgb(196, 230, 238), 0.1).lerp(sun, env.warm * 0.2);
        let middle = tone(Rgb(140, 196, 220), 0.2);
        let shade = tone(Rgb(92, 150, 188), 0.25 + 0.4 * night);
        let step = (2.0 * height / 180.0).max(1.0) as i32;
        let width = self.width;
        let get = |x: i32, y: i32| {
            let y = y.clamp(0, self.rows - 1);
            self.field[(y * width + x.clamp(0, width - 1)) as usize]
        };
        for y in 0..self.rows.min(canvas.height) {
            let row = &self.field[(y * width) as usize..((y + 1) * width) as usize];
            for (x, &density) in (0..width).zip(row) {
                // most of the sky is open: skip it
                if density < threshold {
                    continue;
                }
                let color = if get(x + step, y - step) < threshold {
                    bright
                } else if get(x - step, y + step * 2) < threshold {
                    shade
                } else if density > threshold + 0.11 {
                    bright
                } else if density > threshold + 0.05 {
                    body
                } else {
                    middle
                };
                // ? a little see-through, so the sun and moon glow behind them
                let pixel = &mut canvas.pixels[(y * width + x) as usize];
                let blend = |cloud: u8, behind: u8| ((cloud as u32 * 210 + behind as u32 * 46) >> 8) as u8;
                *pixel = Rgb(
                    blend(color.0, pixel.0),
                    blend(color.1, pixel.1),
                    blend(color.2, pixel.2),
                );
            }
        }
    }
}

// * drifting pollen by day, fireflies by night
pub fn motes(canvas: &mut Canvas, env: &Env, width: f32, height: f32, unit: f32, time: f32) {
    if !env.calm() || env.snowy() {
        return;
    }
    let night = env.night();
    let color = Rgb(236, 246, 200).lerp(Rgb(206, 255, 120), night);
    let size = (0.7 * unit).max(1.0) as i32;
    for i in 0..34u32 {
        let x = (random(i + 30) * width + (time * 0.25 + i as f32).sin() * 12.0 * unit + time * 1.5 * unit)
            .rem_euclid(width);
        let y = height * (0.4 + 0.5 * random(i + 31)) + (time * 0.4 + i as f32 * 2.0).cos() * 6.0 * unit;
        let alpha = (time * (0.6 + random(i + 32)) + i as f32).sin().max(0.0);
        for dy in 0..size {
            for dx in 0..size {
                canvas.blend(x as i32 + dx, y as i32 + dy, color, alpha * (0.35 + 0.5 * night));
            }
        }
    }
}

// * how loose leaves come down
pub struct Litter {
    seed: u32,
    // * how fast a leaf falls, and how much faster the quickest do
    pace: (f32, f32),
    // * rows, as shares of the picture: where the highest start, how far below the lowest start, how far each falls
    rows: (f32, f32, f32),
    // * across, as shares of the picture: how far left the first start, how far each drifts, how much more in wind
    drift: (f32, f32, f32),
    // * half the length of a leaf, in units
    long: f32,
}

// * out in the open, where the wind takes them a long way
pub const BLOWN: Litter = Litter {
    seed: 9100,
    pace: (0.05, 0.04),
    rows: (0.12, 0.3, 0.6),
    drift: (-0.3, 0.3, 0.35),
    long: 1.2,
};
// * under trees, where they mostly fall
pub const SHED: Litter = Litter {
    seed: 9300,
    pace: (0.04, 0.035),
    rows: (0.1, 0.25, 0.72),
    drift: (-0.25, 0.1, 0.3),
    long: 1.3,
};

// * loose leaves tumbling along with the wind
pub fn leaves(canvas: &mut Canvas, env: &Env, wind: &Wind, unit: f32, count: u32) {
    let tones = [Rgb(150, 150, 60), Rgb(176, 122, 52), Rgb(98, 124, 52)].map(|color| env.lit(color));
    litter(canvas, env, wind, unit, count, tones, &BLOWN);
}

// * the same in the scene's own colors, already lit, falling the way `how` says
pub fn litter(canvas: &mut Canvas, env: &Env, wind: &Wind, unit: f32, count: u32, tones: [Rgb; 3], how: &Litter) {
    let (width, height) = (canvas.width as f32, canvas.height as f32);
    let (pace, rows, drift) = (how.pace, how.rows, how.drift);
    for i in 0..count {
        let roll = |j: u32| random(i * 7 + j + how.seed);
        let life = (env.time * (pace.0 + pace.1 * roll(0)) + roll(1)).fract();
        let y =
            height * (rows.0 + rows.1 * roll(2) + life * rows.2) + (env.time * 1.7 + roll(3) * 6.3).sin() * 3.0 * unit;
        let x = width * (roll(4) * 1.2 + drift.0 + life * (drift.1 + drift.2 * wind.force))
            + (env.time * 1.1 + roll(5) * 6.3).sin() * 8.0 * unit;
        // turning over, a leaf is a dash, a dot, then a dash the other way
        let turn = (env.time * (3.0 + 2.0 * roll(6)) + i as f32).sin();
        let half = (turn.abs() * how.long * unit) as i32;
        let alpha = (life * (1.0 - life) * 8.0).min(1.0);
        for dx in -half..=half {
            let dy = if turn > 0.0 { dx / 2 } else { -dx / 2 };
            canvas.blend(x as i32 + dx, y as i32 + dy, tones[i as usize % 3], alpha);
        }
    }
}

// * a far-off bird circling a point in the sky
pub fn circling(canvas: &mut Canvas, env: &Env, (center_x, center_y): (f32, f32), unit: f32) {
    let time = env.time;
    let crow = env.lit(Rgb(22, 26, 36));
    let turn = time * 0.45;
    let (x, y) = (center_x + turn.cos() * 44.0 * unit, center_y + turn.sin() * 8.0 * unit);
    let wings: [&str; 3] = match (time * 7.0) as i32 % 3 {
        0 => ["kk...kk", ".kkkkk.", "...k..."],
        1 => [".......", "kkkkkkk", "...k..."],
        _ => ["...k...", ".kkkkk.", "kk...kk"],
    };
    let scale = (unit * 0.6).round().max(1.0) as i32;
    canvas.sprite(x as i32, y as i32, &wings, scale, false, 0, |letter| {
        (letter == b'k').then_some(crow)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    // * scrolling the cloud strip must match computing it from scratch
    #[test]
    fn clouds_do_not_depend_on_history() {
        let (mut scrolled, mut fresh) = (Clouds::default(), Clouds::default());
        for time in [0.0, 1.0, 2.5, 9.0, 40.0] {
            scrolled.scroll(120, 200, 40, time);
        }
        fresh.scroll(120, 200, 40, 40.0);
        assert!(scrolled.field == fresh.field);
    }

    #[test]
    fn sun_and_moon_cross_the_sky_with_the_hours() {
        let mut canvas = Canvas::default();
        canvas.resize(640, 360);
        let at = |hour: f32, moon| orbit(&canvas, &Env::new(hour, 0.0, Weather::Clear), 150, moon);
        let (morning, noon, evening) = (
            at(8.0, false).unwrap(),
            at(12.0, false).unwrap(),
            at(16.0, false).unwrap(),
        );
        assert!(morning.0 < noon.0 && noon.0 < evening.0);
        assert!(noon.1 < morning.1 && noon.1 < evening.1);
        assert!(at(0.0, false).is_none() && at(12.0, true).is_none());
        assert!(at(22.0, true).unwrap().0 < at(2.0, true).unwrap().0);
    }
}
