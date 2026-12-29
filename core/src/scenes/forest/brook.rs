// * the stream, painted every frame: dashes of light and dark, white where it falls, churn and rings below
use super::Place;
use crate::canvas::{Canvas, bands};
use crate::env::{Env, Weather};
use crate::kit::water;
use crate::util::{Rgb, hash2, noise, noise2, random, random2};

// * how the water looks just now
pub struct Water {
    // * its own color, in the shade of the banks
    pub deep: Rgb,
    // * its open middle, which holds the light of the glade
    pub body: Rgb,
    // * the light on the back of a ripple
    pub gleam: Rgb,
    pub foam: Rgb,
    // * how much the sun or the moon glints off it, 0-1
    pub sparkle: f32,
}

pub fn paint(canvas: &mut Canvas, place: &Place, env: &Env, look: &Water) {
    let (unit, time) = (place.unit, env.time);
    let (top, foot) = place.fall();
    let width = canvas.width;
    for y in place.floor.max(0)..canvas.height {
        let (x0, x1) = place.span(y);
        let (middle, half) = place.brook(y as f32 + 0.5);
        let half = half.max(0.5);
        let depth = place.depth(y as f32);
        // nearer water is seen more steeply, so its ripples stand farther apart
        let scale = (0.3 + 1.9 * depth) * unit;
        let falling = y >= top && y < foot;
        // it runs faster above the fall than in the pool under it
        let along = y as f32 / scale - time * if y < top { 5.0 } else { 2.4 };
        for x in x0.max(0)..x1.min(width) {
            let across = (x as f32 + 0.5 - middle) / half;
            let color = if falling {
                // fixed strands of white water, with the fall running down through them
                let strand = noise(x as f32 / (1.3 * unit).max(0.8), 780);
                let run = noise2(
                    x as f32 / (1.6 * unit).max(0.8),
                    (y as f32 - time * 34.0 * unit) / (3.0 * unit),
                    781,
                );
                let froth = strand * 0.55 + run * 0.65;
                if froth > 0.66 {
                    look.foam
                } else if froth > 0.5 {
                    look.foam.lerp(look.body, 0.4)
                } else {
                    look.body.lerp(look.deep, 0.25)
                }
            } else if x1 - x0 < 3 {
                // far off it is one bright thread
                look.body.lerp(look.gleam, 0.45 + 0.3 * noise(along * 0.5, 783))
            } else {
                let ripple = noise2(across * 2.2 + (along * 0.11).sin(), along * 0.42, 782);
                let open = 1.0 - across * across;
                let mut color = look
                    .deep
                    .lerp(look.body, bands(open * 0.9 + (ripple - 0.5) * 0.8, 3.0, x, y, 0.12));
                if ripple > 0.7 {
                    color = color.lerp(look.gleam, 0.3 + 0.4 * open);
                } else if ripple < 0.27 {
                    color = color.lerp(look.deep, 0.5);
                }
                color
            };
            canvas.pixels[(y * width + x) as usize] = color;
        }
    }

    // the churn at the foot of the fall
    let (fall_x, fall_half) = place.brook(foot as f32);
    let reach = (7.0 * unit).max(2.0);
    for y in foot..(foot + reach as i32).min(canvas.height) {
        let fade = 1.0 - (y - foot) as f32 / reach;
        let (x0, x1) = place.span(y);
        for x in x0.max(0)..x1.min(width) {
            let churn = noise2(
                x as f32 / (2.0 * unit).max(0.8),
                (y as f32 - time * 9.0 * unit) / (1.6 * unit).max(0.8),
                784,
            );
            if churn * fade > 0.3 {
                canvas.blend(x, y, look.foam, (0.5 + fade * 0.5).min(1.0));
            }
        }
    }
    // the rings it sends down the pool
    for i in 0..3 {
        let age = (time * 0.33 + i as f32 / 3.0).fract();
        let y = foot as f32 + (4.0 + age * 26.0) * unit;
        water::ring_where(
            canvas,
            |x, y| place.wet(x, y),
            (fall_x, y),
            (fall_half * (0.5 + age), 0.3),
            (1.0 - age) * 0.5,
            (look.gleam, look.deep),
        );
    }

    // rain leaves its own rings all over it
    let per = match env.weather {
        Weather::Storm => 260.0,
        Weather::Rain => 420.0,
        _ => 0.0,
    };
    if per > 0.0 {
        let (height, span) = (canvas.height as f32, (canvas.height - foot).max(1) as f32);
        for i in 0..(place.width * span / (per * unit)) as u32 {
            let beat = time / 0.7 + random(i + 4000);
            let (turn, age) = (beat as u32, beat.fract());
            let y = foot as f32 + random2(i, turn) * span;
            let (middle, half) = place.brook(y);
            let x = middle + (random2(i + 1000, turn) * 2.0 - 1.0) * half;
            let radius = (0.5 + age * 4.0) * unit * (0.4 + 1.2 * (y / height - 0.5));
            water::ring_where(
                canvas,
                |x, y| place.wet(x, y),
                (x, y),
                (radius, 0.3),
                (1.0 - age) * 0.5,
                (look.gleam, look.deep),
            );
        }
    }

    // glints where the light finds it
    if look.sparkle > 0.03 {
        let rows = (canvas.height - place.floor).max(1) as u32;
        for i in 0..rows / 2 {
            let seed = hash2(i, 786);
            let turn = (time * 3.0 + random(seed) * 7.0) as u32;
            if random2(seed, turn) > 0.4 {
                continue;
            }
            let y = place.floor + (random2(seed ^ 1, turn) * rows as f32) as i32;
            let (x0, x1) = place.span(y);
            let x = x0 + (random2(seed ^ 2, turn) * (x1 - x0) as f32) as i32;
            let long = 1 + (place.depth(y as f32) * 2.4 * unit) as i32;
            for dx in 0..long {
                if place.wet(x + dx, y) {
                    canvas.blend(
                        x + dx,
                        y,
                        look.gleam,
                        look.sparkle * (0.5 + 0.5 * random2(seed ^ 3, turn)),
                    );
                }
            }
        }
    }
}

// * the lantern's light on the water near it, broken into dashes by the ripples
pub fn lamplight(canvas: &mut Canvas, place: &Place, time: f32, (lamp_x, lamp_y): (f32, f32), color: Rgb, alpha: f32) {
    let unit = place.unit;
    let reach = 34.0 * unit;
    for i in 0..40u32 {
        let seed = hash2(i, 787);
        let turn = (time * 2.4 + random(seed) * 5.0) as u32;
        if random2(seed, turn) > 0.5 {
            continue;
        }
        let y = lamp_y + (random2(seed ^ 1, turn) - 0.45) * reach * 0.7;
        let (middle, half) = place.brook(y);
        // they gather on the lantern's side of the stream
        let x = middle + half * (1.0 - 1.5 * random2(seed ^ 2, turn).powi(2));
        let far = ((x - lamp_x) / reach).powi(2) + ((y - lamp_y) / (reach * 0.5)).powi(2);
        if far >= 1.0 {
            continue;
        }
        let long = (1.0 + 2.0 * unit * random2(seed ^ 3, turn)) as i32;
        for dx in 0..long {
            if place.wet(x as i32 + dx, y as i32) {
                canvas.blend(x as i32 + dx, y as i32, color, alpha * (1.0 - far));
            }
        }
    }
}
