// * open fires: ash heap, embers, flames, sparks and smoke
use crate::canvas::Canvas;
use crate::env::{Env, Weather};
use crate::kit::light::glow;
use crate::util::{Rgb, at, noise, noise2, random, random2};

#[derive(Clone, Copy)]
pub struct Fire {
    pub x: f32,
    pub y: f32,
    // * pixels per unit
    pub unit: f32,
    // * 0 embers only, 1 blazing
    pub heat: f32,
}

// * how much rain takes out of a fire
pub fn damp(env: &Env) -> f32 {
    if matches!(env.weather, Weather::Rain | Weather::Storm) {
        0.7
    } else {
        1.0
    }
}

const HEAP: (f32, f32) = (23.0, 9.0);

// * height of the ash heap above the ground at `dx`, in units
fn heap(dx: f32) -> f32 {
    let across = (dx / HEAP.0).abs();
    if across >= 1.0 {
        0.0
    } else {
        HEAP.1 * (1.0 - across * across).powf(1.3) * (0.8 + 0.4 * noise(dx * 0.35 + 40.0, 171))
    }
}

// * the still part, painted into a stage: ash over charred wood
pub fn ash(canvas: &mut Canvas, x: f32, y: f32, unit: f32) {
    let ramp = [
        Rgb(38, 34, 36),
        Rgb(72, 66, 64),
        Rgb(112, 104, 96),
        Rgb(158, 148, 130),
        Rgb(206, 196, 170),
    ];
    let foot = 5.0 * unit;
    for pixel_y in (y - 10.0 * unit) as i32..=(y + foot) as i32 {
        for pixel_x in (x - HEAP.0 * unit) as i32..=(x + HEAP.0 * unit) as i32 {
            let dx = (pixel_x as f32 + 0.5 - x) / unit;
            let up = (y - pixel_y as f32) / unit;
            let round = (1.0 - (dx / HEAP.0).powi(2)).max(0.0).sqrt();
            if up > heap(dx) || -up * unit > foot * round {
                continue;
            }
            let lump = noise2(dx * 0.55, up * 0.9, 172);
            let fine = random2(at(pixel_x, pixel_y), 173);
            let shade = 1.4 + up * 0.22 + (lump - 0.5) * 3.2 + (fine - 0.5) * 1.1 - dx * 0.03;
            canvas.set(pixel_x, pixel_y, ramp[shade.clamp(0.0, 4.0) as usize]);
        }
    }
    // burnt ends half buried in the ash
    for (dx, up, angle, length) in [
        (-20.0f32, -1.5f32, 0.3f32, 10.0f32),
        (21.0, -0.5, 2.7, 11.0),
        (13.0, -3.6, 2.95, 9.0),
        (-9.0, 4.0, 1.9, 7.0),
    ] {
        let point = |along: f32| {
            (
                x + (dx + angle.cos() * length * along) * unit,
                y - (up + angle.sin() * length * along) * unit,
            )
        };
        let (start, end) = (point(0.0), point(1.0));
        canvas.line(start.0, start.1, end.0, end.1, 1.0 * unit, 0.6 * unit, Rgb(30, 23, 24));
        canvas.line(
            start.0,
            start.1 - 0.7 * unit,
            end.0,
            end.1 - 0.5 * unit,
            0.5,
            0.5,
            Rgb(94, 72, 58),
        );
    }
}

impl Fire {
    // * the living part, in front of the lit stage
    pub fn paint(&self, canvas: &mut Canvas, env: &Env) {
        self.embers(canvas, env.time);
        if self.heat > 0.05 {
            self.flames(canvas, env.time);
        }
        self.sparks(canvas, env);
        self.smoke(canvas, env);
    }

    // * cracks of light between the ashes
    fn embers(&self, canvas: &mut Canvas, time: f32) {
        let Fire { x, y, unit, heat } = *self;
        for pixel_y in (y - 8.0 * unit) as i32..=(y + 3.0 * unit) as i32 {
            for pixel_x in (x - 15.0 * unit) as i32..=(x + 15.0 * unit) as i32 {
                let (dx, up) = ((pixel_x as f32 + 0.5 - x) / unit, (y - pixel_y as f32) / unit);
                if up > heap(dx) - 0.4 {
                    continue;
                }
                let near = 1.0 - (dx / 15.0).powi(2) - ((up - 1.5) / 6.0).powi(2);
                let vein = 1.0 - (noise2(dx * 0.5, up * 0.8, 174) - 0.5).abs() * 5.5;
                let brightness = near * 0.75
                    + vein * 0.5
                    + (noise2(dx * 0.4 + time * 0.5, up * 0.5, 175) - 0.5) * 0.7
                    + (heat - 1.0) * 0.12;
                let color = if brightness > 1.16 {
                    Rgb(255, 224, 130)
                } else if brightness > 0.98 {
                    Rgb(248, 132, 40)
                } else if brightness > 0.82 {
                    Rgb(176, 50, 26)
                } else {
                    continue;
                };
                canvas.set(pixel_x, pixel_y, color);
            }
        }
    }

    // * separate tongues, each rising and dying on its own beat
    fn flames(&self, canvas: &mut Canvas, time: f32) {
        let Fire { x, y, unit, heat } = *self;
        let tall = 41.0 * unit * heat;
        let foot = y - 3.0 * unit;
        glow(
            canvas,
            x,
            foot - tall * 0.4,
            tall * 1.1,
            Rgb(255, 150, 60),
            0.26 * heat,
            7.0,
        );
        // offset, height, half width
        let tongues = [
            (0.0f32, 1.0f32, 6.4f32),
            (-4.6, 0.74, 5.0),
            (4.8, 0.7, 5.0),
            (-8.8, 0.44, 3.8),
            (9.0, 0.42, 3.8),
            (1.8, 0.86, 4.0),
        ];
        let beat: Vec<(f32, f32, f32, f32)> = tongues
            .iter()
            .enumerate()
            .map(|(i, &(dx, height, width))| {
                let i = i as f32;
                let height = tall * height * (0.7 + 0.5 * noise(time * 3.4 + i * 17.0, 78));
                (
                    x + dx * unit * (0.75 + 0.25 * heat),
                    height,
                    width * unit * (0.7 + 0.3 * heat),
                    time * 6.0 - i * 1.9,
                )
            })
            .collect();
        for pixel_y in (foot - tall * 1.2) as i32..=foot as i32 {
            for pixel_x in (x - 14.0 * unit) as i32..=(x + 14.0 * unit) as i32 {
                let (mut best, mut sum) = (0.0f32, 0.0f32);
                for &(center_x, height, width, phase) in &beat {
                    let along = (foot - pixel_y as f32) / height;
                    if along >= 1.0 || (y - pixel_y as f32) / unit < heap((pixel_x as f32 - x) / unit) * 0.62 {
                        continue;
                    }
                    let lean = (along * 4.2 - phase).sin() * 2.3 * unit * along;
                    let half = width * (1.0 - along).powf(0.85) * (0.8 + 0.6 * along * (1.0 - along) * 2.0);
                    let distance = (pixel_x as f32 + 0.5 - center_x - lean).abs() / half.max(0.4);
                    if distance < 1.0 {
                        let light = (1.0 - distance * distance) * (1.0 - along * 0.72);
                        best = best.max(light);
                        sum += light;
                    }
                }
                if best <= 0.0 {
                    continue;
                }
                let lick = noise2(
                    pixel_x as f32 * 0.4 / unit,
                    pixel_y as f32 * 0.16 / unit + time * 6.0,
                    77,
                ) - 0.5;
                let brightness = best + (sum - best) * 0.12 + lick * 0.34;
                let color = if brightness > 0.78 {
                    Rgb(255, 248, 212)
                } else if brightness > 0.56 {
                    Rgb(255, 214, 92)
                } else if brightness > 0.32 {
                    Rgb(252, 146, 38)
                } else if brightness > 0.08 {
                    Rgb(214, 74, 26)
                } else {
                    continue;
                };
                canvas.set(pixel_x, pixel_y, color);
            }
        }
    }

    pub fn sparks(&self, canvas: &mut Canvas, env: &Env) {
        let Fire { x, y, unit, heat } = *self;
        let count = (6.0 + 36.0 * heat) as u32;
        let wind = if env.calm() { 1.0 } else { 3.0 };
        for i in 0..count {
            let age = (env.time * 0.4 + i as f32 / count as f32 + random(i + 90) * 0.05).fract();
            let drift = (age * 6.0 + i as f32).sin() * 4.0 * unit * age + age * wind * 7.0 * unit;
            let spark_x = x + (random(i + 91) - 0.5) * 12.0 * unit + drift;
            let spark_y = y - 10.0 * unit - age * canvas.height as f32 * 0.42;
            let color = Rgb(255, 196, 96).lerp(Rgb(170, 44, 20), age);
            canvas.blend(spark_x as i32, spark_y as i32, color, 1.0 - age * age);
        }
    }

    pub fn smoke(&self, canvas: &mut Canvas, env: &Env) {
        let Fire { x, y, unit, heat } = *self;
        let color = env.lit(Rgb(120, 122, 130)).lerp(Rgb(60, 56, 60), 0.3);
        let wind = if env.calm() { 1.0 } else { 3.0 };
        let amount = 0.1 + (1.0 - heat) * 0.08;
        for i in 0..10u32 {
            let age = (env.time * 0.1 + i as f32 / 10.0).fract();
            let center_x = x + (age * 5.0 + i as f32 * 1.7).sin() * 5.0 * unit * age + age * wind * 16.0 * unit;
            let center_y = y - (26.0 * heat + 12.0) * unit - age * canvas.height as f32 * 0.34;
            let radius = (2.0 + age * 7.0) * unit;
            let alpha = amount * (1.0 - age) * (0.3 + age).min(1.0);
            for pixel_y in (center_y - radius) as i32..=(center_y + radius) as i32 {
                for pixel_x in (center_x - radius) as i32..=(center_x + radius) as i32 {
                    let (dx, dy) = (
                        (pixel_x as f32 - center_x) / radius,
                        (pixel_y as f32 - center_y) / radius,
                    );
                    let distance = dx * dx + dy * dy;
                    if distance < 1.0 {
                        canvas.blend(pixel_x, pixel_y, color, alpha * if distance < 0.45 { 1.0 } else { 0.5 });
                    }
                }
            }
        }
    }
}

// * chimney smoke; `lean` is how hard the wind blows, about 0-2
pub fn chimney(canvas: &mut Canvas, env: &Env, (x, y): (f32, f32), unit: f32, lean: f32) {
    let color = env.lit(Rgb(198, 202, 208));
    for i in 0..9u32 {
        let age = (env.time * 0.07 + i as f32 / 9.0).fract();
        let center_x = x + (age * 5.0 + i as f32 * 1.7).sin() * 2.5 * unit * age + age * age * lean * 30.0 * unit;
        let center_y = y - age * 44.0 * unit;
        let radius = (1.2 + age * 5.5) * unit;
        let alpha = 0.4 * (1.0 - age).powf(1.5) * (age * 8.0).min(1.0);
        for pixel_y in (center_y - radius) as i32..=(center_y + radius) as i32 {
            for pixel_x in (center_x - radius) as i32..=(center_x + radius) as i32 {
                let (dx, dy) = (
                    (pixel_x as f32 + 0.5 - center_x) / radius,
                    (pixel_y as f32 + 0.5 - center_y) / radius,
                );
                let distance = dx * dx + dy * dy;
                if distance < 1.0 {
                    canvas.blend(
                        pixel_x,
                        pixel_y,
                        color,
                        alpha * if distance < 0.45 { 1.0 } else { 0.55 },
                    );
                }
            }
        }
    }
}

// * steam off something hot: a few rising specks
pub fn steam(canvas: &mut Canvas, env: &Env, (x, y): (f32, f32), unit: f32) {
    let color = env.lit(Rgb(232, 236, 240));
    let size = (0.6 * unit).max(1.0) as i32;
    for i in 0..4u32 {
        let age = (env.time * 0.45 + i as f32 / 4.0).fract();
        let speck_x = x + (age * 5.0 + i as f32 * 2.0).sin() * 1.2 * unit * age;
        let speck_y = y - age * 6.0 * unit;
        canvas.rect(
            speck_x as i32,
            speck_y as i32,
            speck_x as i32 + size,
            speck_y as i32 + size,
            {
                canvas
                    .get(speck_x as i32, speck_y as i32)
                    .lerp(color, 0.5 * (1.0 - age))
            },
        );
    }
}
