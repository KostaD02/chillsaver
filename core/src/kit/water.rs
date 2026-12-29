// * still water: mirrors what stands above the waterline, broken by ripples; rings, wakes and floaters go on top
use crate::canvas::Canvas;
use crate::env::{Env, Weather};
use crate::kit::figure::{Drawn, Figure};
use crate::kit::light::Stage;
use crate::kit::sky;
use crate::util::{NoiseRow, Rgb, Wash, hash2, random, random2, smooth};

// * where the water lies: below the far shore, around what stands in it, short of the near bank
pub struct Wet<'a> {
    pub width: i32,
    // * pixels per unit of the scene
    pub unit: f32,
    // * the far waterline: sky and far shore are mirrored about this row
    pub shore: i32,
    // * a nearer waterline for things standing closer; same as `shore` if there is none
    pub point: i32,
    // * pixels of those nearer things: mirrored about `point`, not water themselves
    pub land: &'a [bool],
    // * the row where the near bank begins, per column
    pub edge: &'a [i32],
}

impl Wet<'_> {
    pub fn at(&self, x: i32, y: i32) -> bool {
        x >= 0
            && x < self.width
            && y >= self.shore
            && y < self.edge[x as usize]
            && !self.land[(y * self.width + x) as usize]
    }

    // * one past the lowest row with any water
    pub fn end(&self) -> i32 {
        self.edge.iter().copied().max().unwrap_or(0)
    }
}

// * how the water looks just now
pub struct Surface {
    // * how much the wind has roughened it: 0 is glass
    pub rough: f32,
    // * its own color, which shows more the steeper one looks down into it
    pub deep: Rgb,
    // * the light of the sky on the back of a ripple
    pub gleam: Rgb,
    // * the bottom showing through where it is shallow
    pub shallow: Rgb,
}

// * `above` is kept between frames to save allocating: the picture down to the nearer waterline, before the water
pub fn paint(canvas: &mut Canvas, above: &mut Vec<Rgb>, wet: &Wet, time: f32, look: &Surface) {
    let (width, unit) = (canvas.width as usize, wet.unit);
    let (shore, point) = (wet.shore, wet.point.min(canvas.height));
    above.clear();
    above.extend_from_slice(&canvas.pixels[..point as usize * width]);
    let span = (canvas.height - shore).max(1) as f32;
    // nearer water shows more of its own color: a few strengths, each worked out once
    const STEPS: usize = 8;
    let far: Vec<Wash> = (0..=STEPS)
        .map(|i| Wash::new(look.deep, 0.2 + 0.34 * i as f32 / STEPS as f32))
        .collect();
    let near = Wash::new(look.deep, 0.4);
    let shelf = (4.0 * unit).max(2.0);
    for y in shore..wet.end().min(canvas.height) {
        let below = (y - shore) as f32;
        let down = below / span;
        let wash = &far[((down * STEPS as f32) as usize).min(STEPS)];
        // the far shore is mirrored about its waterline, the spit about its own
        let from_far = (shore - 1 - (below * 0.94) as i32).max(0) as usize * width;
        let from_near = (y >= point && 2 * point - 1 - y >= 0).then(|| (2 * point - 1 - y) as usize * width);
        // ripples are short and fine far out, long and slow up close; each is one flat dash
        let step = (((1.4 + 4.6 * down) * unit) as usize).max(1);
        let reach = look.rough * (0.5 + 5.5 * down) * unit;
        let mut swell = NoiseRow::new(below / ((1.0 + 2.6 * down) * 1.3 * unit) - time * 0.55, 771);
        let row = y as usize * width;
        for x in (0..width).step_by(step) {
            let wave = swell.at(x as f32 / ((1.0 + 3.0 * down) * 6.0 * unit) + time * 0.14);
            let shift = ((wave - 0.5) * 2.0 * reach).round() as i32;
            let (crest, trough) = (wave > 0.7, wave < 0.3);
            for pixel_x in x..(x + step).min(width) {
                let left = wet.edge[pixel_x] - y;
                if left <= 0 || wet.land[row + pixel_x] {
                    continue;
                }
                let source_x = (pixel_x as i32 + shift).clamp(0, width as i32 - 1) as usize;
                let mut color = match from_near {
                    Some(from) if wet.land[from + source_x] => near.on(above[from + source_x]),
                    _ => wash.on(above[from_far + source_x]),
                };
                if crest {
                    color = color.lerp(look.gleam, 0.1 + 0.14 * down);
                } else if trough {
                    color = color.lerp(look.deep, 0.24);
                }
                if (left as f32) < shelf {
                    color = color.lerp(look.shallow, 0.42 * (1.0 - left as f32 / shelf));
                }
                canvas.pixels[row + pixel_x] = color;
            }
        }
    }
    // a thin line of light along the far shore, where one looks across the water, not into it
    for y in shore..(shore + (1.2 * unit).max(1.0) as i32).min(canvas.height) {
        for x in 0..canvas.width {
            if wet.at(x, y) {
                canvas.blend(x, y, look.gleam, 0.3);
            }
        }
    }
}

// * the broken path of light the sun or moon lays on the water
pub fn glitter(canvas: &mut Canvas, env: &Env, wet: &Wet, time: f32) {
    let unit = wet.unit;
    let span = (canvas.height - wet.shore).max(1) as f32;
    for moon in [false, true] {
        let Some((center_x, _, radius, elevation)) = sky::orbit(canvas, env, wet.shore, moon) else {
            continue;
        };
        // in a tall picture the disc is big; its path must not be as wide as the lake
        let radius = radius.min(9.0 * unit);
        let clear = (1.0 - env.overcast * 1.2).max(0.0);
        let strength = clear
            * if moon {
                env.night() * 0.8
            } else {
                smooth(0.0, 0.22, elevation)
            };
        if strength < 0.05 {
            continue;
        }
        let color = if moon {
            Rgb(226, 234, 244)
        } else {
            Rgb(255, 176, 104).lerp(Rgb(255, 246, 214), smooth(0.05, 0.45, elevation))
        };
        for y in wet.shore + 1..wet.end().min(canvas.height) {
            let down = (y - wet.shore) as f32 / span;
            let half = radius * (0.9 + 5.0 * down);
            let long = (1.0 + 2.6 * down * unit) as i32;
            for j in 0..1 + (half / (5.0 * unit)) as u32 {
                let hash = hash2(y as u32, j + if moon { 9000 } else { 8000 });
                // a spark lives a third of a second, then another lights up elsewhere
                let turn = (time * 3.0 + random(hash) * 7.0) as u32;
                if random2(hash, turn) > 0.36 {
                    continue;
                }
                // the sum of two rolls puts most of them down the middle
                let offset = (random2(hash ^ 1, turn) + random2(hash ^ 2, turn) - 1.0) * half;
                // in a small picture each spark is a big square, so it has to be fainter
                let alpha = strength * (0.5 + 0.4 * random2(hash ^ 3, turn)) * (0.45 + 0.55 * unit.min(1.0));
                for x in 0..long {
                    let x = (center_x + offset) as i32 + x;
                    if wet.at(x, y) {
                        canvas.blend(x, y, color, alpha);
                    }
                }
            }
        }
    }
}

// * a ring spreading on the water, seen from the side: light far edge, dark near edge
pub fn ring(canvas: &mut Canvas, wet: &Wet, at: (f32, f32), radius: f32, alpha: f32, look: &Surface) {
    ring_where(
        canvas,
        |x, y| wet.at(x, y),
        at,
        (radius, 0.36),
        alpha,
        (look.gleam, look.deep),
    );
}

// * the same on any water: `wet` says where water is, `flat` is height over width, colors are far edge then near edge
pub fn ring_where(
    canvas: &mut Canvas,
    wet: impl Fn(i32, i32) -> bool,
    (x, y): (f32, f32),
    (radius, flat): (f32, f32),
    alpha: f32,
    (gleam, deep): (Rgb, Rgb),
) {
    let radius_y = (radius * flat).max(0.6);
    for dx in -radius as i32..=radius as i32 {
        let up = radius_y * (1.0 - (dx as f32 / radius.max(1.0)).powi(2)).max(0.0).sqrt();
        let pixel_x = x as i32 + dx;
        for (pixel_y, color, alpha) in [
            ((y - up) as i32, gleam, alpha),
            ((y + up) as i32 + 1, deep, alpha * 0.8),
        ] {
            if wet(pixel_x, pixel_y) {
                canvas.blend(pixel_x, pixel_y, color, alpha);
            }
        }
    }
}

// * rain on the water: each drop leaves a spreading ring
pub fn rain(canvas: &mut Canvas, env: &Env, wet: &Wet, look: &Surface) {
    let per = match env.weather {
        Weather::Storm => 520,
        Weather::Rain => 900,
        _ => return,
    };
    let (first, last) = (wet.shore, wet.end().min(canvas.height));
    let span = (canvas.height - first).max(1) as f32;
    for i in 0..(canvas.width * (last - first) / per).max(0) as u32 {
        let beat = env.time / 0.8 + random(i + 4000);
        let (turn, age) = (beat as u32, beat.fract());
        let x = random2(i, turn) * canvas.width as f32;
        let y = first as f32 + random2(i + 1000, turn) * (last - first) as f32;
        let down = (y - first as f32) / span;
        let radius = (0.6 + age * 5.0) * wet.unit * (0.35 + down);
        ring(canvas, wet, (x, y), radius, (1.0 - age) * 0.5, look);
    }
}

// * a lamp's light on the water below it, broken into dashes; `long` is its reach, the lamp is (color, strength)
pub fn streak(
    canvas: &mut Canvas,
    wet: &Wet,
    (x, line): (f32, i32),
    long: f32,
    unit: f32,
    (color, alpha): (Rgb, f32),
    time: f32,
) {
    for depth in 0..long as i32 {
        let along = depth as f32 / long;
        let seed = hash2(depth as u32, x as u32);
        let turn = (time * 2.4 + random(seed) * 5.0) as u32;
        if random2(seed, turn) < 0.25 + 0.5 * along {
            continue;
        }
        let half = ((0.7 + 1.6 * along) * unit * (0.6 + 0.8 * random2(seed ^ 5, turn))) as i32;
        let lean = ((random2(seed ^ 9, turn) - 0.5) * 2.0 * along * 2.4 * unit) as i32;
        for dx in -half..=half {
            let (pixel_x, pixel_y) = (x as i32 + lean + dx, line + depth);
            if wet.at(pixel_x, pixel_y) {
                canvas.blend(pixel_x, pixel_y, color, alpha * (1.0 - along) * (1.0 - along));
            }
        }
    }
}

// * the reflection of what floats or stands in the water; `body` is its pixels in canvas colors,
// * `line` the row of its waterline
pub fn mirror(
    canvas: &mut Canvas,
    wet: &Wet,
    body: &[(i32, i32, Rgb)],
    line: i32,
    unit: f32,
    time: f32,
    look: &Surface,
) {
    for &(x, y, color) in body {
        if y >= line {
            continue;
        }
        let down = 2 * line - 1 - y;
        let sway =
            ((down as f32 / (1.6 * unit).max(1.0) + time * 2.2).sin() * (0.4 + (down - line) as f32 * 0.07)).round();
        let x = x + sway as i32;
        if wet.at(x, down) {
            canvas.set(x, down, color.lerp(look.deep, 0.46));
        }
    }
}

// * the two ripple lines behind a swimmer; `heading` is 1 to the right, -1 to the left
pub fn wake(canvas: &mut Canvas, wet: &Wet, (x, y): (f32, f32), heading: f32, long: f32, time: f32, look: &Surface) {
    for j in 2..long as i32 {
        // dashes that drop back as the swimmer moves on
        if (j + (time * 5.0) as i32).rem_euclid(4) == 0 {
            continue;
        }
        let along = j as f32 / long;
        let pixel_x = (x - heading * j as f32) as i32;
        for side in [-1.0f32, 1.0] {
            let pixel_y = (y + side * j as f32 * 0.2 + if side > 0.0 { 1.0 } else { 0.0 }) as i32;
            if wet.at(pixel_x, pixel_y) {
                canvas.blend(
                    pixel_x,
                    pixel_y,
                    if side < 0.0 { look.gleam } else { look.deep },
                    (1.0 - along) * 0.4,
                );
            }
        }
    }
}

// * what a frame needs to set a figure on the water with its reflection
pub struct Afloat<'a> {
    pub stage: &'a Stage,
    pub wet: &'a Wet<'a>,
    pub look: &'a Surface,
    // * a light on whatever is out on open water, such as the moon's
    pub wash: Option<&'a Wash>,
    pub unit: f32,
    pub time: f32,
}

impl Afloat<'_> {
    // * paints a figure floating at its own row, and its reflection
    pub fn set(&self, canvas: &mut Canvas, figure: &Figure, at: (f32, f32), scale: f32, flip: bool) -> Drawn {
        self.set_on(canvas, figure, at, at.1 as i32, scale, flip)
    }

    // * the same for something on a pier or in a boat; `line` is the row of the water under it
    pub fn set_on(
        &self,
        canvas: &mut Canvas,
        figure: &Figure,
        at: (f32, f32),
        line: i32,
        scale: f32,
        flip: bool,
    ) -> Drawn {
        let drawn = self.stage.place(canvas, figure, at, scale, flip, 0);
        let seen: Vec<_> = drawn
            .body
            .iter()
            .map(|&(x, y, _)| {
                let mut color = canvas.get(x, y);
                if let Some(wash) = self.wash {
                    color = wash.on(color);
                    canvas.set(x, y, color);
                }
                (x, y, color)
            })
            .collect();
        mirror(canvas, self.wet, &seen, line, self.unit, self.time, self.look);
        drawn
    }
}
