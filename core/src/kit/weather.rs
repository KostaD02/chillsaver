// * the weather that lies over a finished picture
use crate::canvas::Canvas;
use crate::env::{Env, Weather};
use crate::util::{NoiseRow, Rgb, Wash, random, random2};

// * rain, snow, lightning, and the gray that comes with them
pub fn paint(canvas: &mut Canvas, env: &Env) {
    let (columns, rows) = (canvas.width, canvas.height);
    let (width, height) = (columns as f32, rows as f32);
    let unit = height / 180.0;
    let time = env.time;
    let light = env.light.min(1.0);
    match env.weather {
        Weather::Rain | Weather::Storm => {
            let storm = env.weather == Weather::Storm;
            let count = (columns * rows / if storm { 60 } else { 110 }) as u32;
            let (speed, slant) = if storm {
                (height * 2.2, 0.5)
            } else {
                (height * 1.5, 0.25)
            };
            let length = (5.0 * unit).max(2.0);
            let color = Rgb(176, 190, 220).scale(0.45 + 0.55 * light);
            let span = height + length;
            for i in 0..count {
                let pace = speed * (0.7 + 0.6 * random(i * 3 + 2));
                let y = (random(i * 3 + 1) * span + time * pace).rem_euclid(span) - length;
                let x = random(i * 3) * (width + span * slant) - y * slant;
                for j in 0..length as i32 {
                    let alpha = 0.55 * (1.0 - j as f32 / length);
                    canvas.blend((x + j as f32 * slant) as i32, (y - j as f32) as i32, color, alpha);
                }
            }
        }
        Weather::Snow => {
            let count = (columns * rows / 70) as u32;
            let color = Rgb(244, 246, 252).scale(0.4 + 0.6 * light);
            let span = height + 2.0;
            for i in 0..count {
                let roll = random(i * 3 + 2);
                let y = (random(i * 3 + 1) * span + time * height * 0.1 * (0.6 + 0.8 * roll)).rem_euclid(span) - 1.0;
                let x = (random(i * 3) * width + (time * 0.9 + roll * 6.3).sin() * 3.0 * unit + time * 4.0 * unit)
                    .rem_euclid(width);
                let size = if roll < 0.2 && unit >= 1.5 { 2 } else { 1 };
                for dy in 0..size {
                    for dx in 0..size {
                        canvas.blend(x as i32 + dx, y as i32 + dy, color, 0.9);
                    }
                }
            }
        }
        _ => {}
    }

    if env.flash > 0.0 {
        let flash = Wash::new(Rgb(200, 206, 232), env.flash * 0.3);
        for color in canvas.pixels.iter_mut() {
            *color = flash.on(*color);
        }
        if env.flash > 0.3 {
            let mut x = random(env.bolt + 5) * width;
            for y in 0..(height * 0.5) as i32 {
                x += (random2(env.bolt, (y as f32 / (2.0 * unit).max(1.0)) as u32) * 2.0 - 1.0) * 1.4 * unit.max(0.6);
                canvas.set(x as i32, y, Rgb(255, 255, 245));
                canvas.blend(x as i32 - 1, y, Rgb(220, 225, 255), 0.4);
                canvas.blend(x as i32 + 1, y, Rgb(220, 225, 255), 0.4);
            }
        }
    }

    let base = match env.weather {
        Weather::Fog => 0.55,
        Weather::Rain | Weather::Storm => 0.12,
        Weather::Snow => 0.1,
        _ => 0.0,
    };
    if base > 0.0 {
        let mist = Rgb(170, 176, 188).scale(light * 0.9 + 0.1);
        for (y, line) in canvas.pixels.chunks_mut(columns.max(1) as usize).enumerate() {
            let row = 0.55 + 0.45 * y as f32 / height;
            let mut noise = NoiseRow::new(y as f32 / (20.0 * unit), 3);
            // ? mist is soft: one noise sample serves four pixels in a row
            for (i, four) in line.chunks_mut(4).enumerate() {
                let density = noise.at((i * 4) as f32 / (50.0 * unit) + time * 0.1);
                let alpha = base * row * (0.7 + 0.3 * density);
                if alpha > 0.0 {
                    for color in four {
                        *color = color.lerp(mist, alpha);
                    }
                }
            }
        }
    }
}
