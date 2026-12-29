// * light and air shared by every scene: a stage of still layers relit by the hour, firelight, mist, sunbeams, glows
use crate::canvas::{Canvas, bands, quantize};
use crate::env::Env;
use crate::kit::figure::{self, Drawn, Figure};
use crate::util::{NoiseRow, Rgb, Wash, noise, smooth};

// * marks pixels a layer leaves open
pub const HOLE: Rgb = Rgb(255, 0, 255);

pub fn blank(width: i32, height: i32) -> Canvas {
    let mut canvas = Canvas::default();
    canvas.resize(width, height);
    canvas.pixels.fill(HOLE);
    canvas
}

// * everything a layer painted, laid onto another canvas
pub fn stamp(canvas: &mut Canvas, from: &Canvas) {
    for (to, color) in canvas.pixels.iter_mut().zip(&from.pixels) {
        if *color != HOLE {
            *to = *color;
        }
    }
}

#[derive(Clone, Copy)]
pub struct Actor {
    pub center_x: f32,
    pub base: f32,
    pub half: f32,
}

// * things a fire lights up: their pixels in true color, the edges facing it, and who casts shadows
#[derive(Default)]
pub struct Props {
    pub rims: Vec<(i32, i32)>,
    pub bodies: Vec<(i32, i32, Rgb)>,
    pub actors: Vec<Actor>,
    pub lamps: Vec<(f32, f32)>,
}

impl Props {
    pub fn add(&mut self, drawn: Drawn, actor: Actor) {
        self.bodies.extend(drawn.body);
        self.rims.extend(drawn.rim);
        self.lamps.extend(drawn.lamp);
        self.actors.push(actor);
    }
}

// * a fire on flat ground: its center, and how far its light reaches across and into the picture
#[derive(Clone, Copy)]
pub struct Hearth {
    pub x: f32,
    pub y: f32,
    pub radius_x: f32,
    pub radius_y: f32,
}

// * the light of the hour: brightness, haze, the teal grade and a little moonlight
#[derive(Default)]
struct Grade {
    ramp: Vec<Rgb>,
    teal: Vec<f32>,
    moon: f32,
}

impl Grade {
    // * `plain` is for finished pictures with their own colors: no teal, and dark tones lifted at night
    fn new(env: &Env, plain: bool) -> Grade {
        let night = if plain { 1.5 * env.night() } else { 0.0 };
        let teal = if plain { 0.0 } else { 0.6 };
        let lit = |value: u8| {
            env.lit(Rgb(value, value, value))
                .scale(1.0 + night * (1.0 - value as f32 / 255.0))
        };
        Grade {
            ramp: (0..=255u8).map(lit).collect(),
            teal: (0..256)
                .map(|luma| (1.0 - luma as f32 / 255.0).powf(1.4) * teal)
                .collect(),
            moon: 0.12 * env.night(),
        }
    }

    fn apply(&self, color: Rgb, haze: Rgb, far: f32) -> Rgb {
        let ramp = &self.ramp;
        let color = Rgb(
            ramp[color.0 as usize].0,
            ramp[color.1 as usize].1,
            ramp[color.2 as usize].2,
        );
        let color = if far > 0.0 { color.lerp(haze, far) } else { color };
        let cool = Rgb(
            (color.0 as f32 * 0.7) as u8,
            (color.1 as f32 * 0.97 + 6.0).min(255.0) as u8,
            (color.2 as f32 + 18.0).min(255.0) as u8,
        );
        let color = color.lerp(cool, self.teal[color.luma() as usize]);
        // ? moonlit air: a touch of blue keeps silhouettes readable at night
        if self.moon > 0.0 {
            color.lerp(Rgb(40, 56, 92), self.moon)
        } else {
            color
        }
    }
}

// * the still parts of a scene, painted in daylight colors
#[derive(Default)]
pub struct Stage {
    width: i32,
    height: i32,
    pixels: Vec<Rgb>,
    // * how much horizon haze each pixel gets, 0-255
    haze: Vec<u8>,
    near: Vec<bool>,
    vignette: Vec<u8>,
    pool: Vec<u8>,
    pub props: Props,
    // * what `lit` was made for: weather, hour (in 3-minute steps) and air
    lit_key: Option<(u8, i32, usize)>,
    lit: Vec<Rgb>,
    // * where `lit` holds something, as stretches of pixels: from, to
    runs: Vec<(usize, usize)>,
    grade: Grade,
    ungraded: bool,
}

impl Stage {
    pub fn new(width: i32, height: i32, vignette: f32) -> Stage {
        let size = (width * height) as usize;
        let dark = |i: i32| {
            let (across, down) = (
                (i % width) as f32 / width as f32 - 0.5,
                (i / width) as f32 / height as f32 - 0.5,
            );
            (255.0 * (1.0 - smooth(0.14, 0.52, across * across * 1.1 + down * down) * vignette)) as u8
        };
        Stage {
            width,
            height,
            pixels: vec![HOLE; size],
            haze: vec![0; size],
            near: vec![false; size],
            vignette: (0..width * height).map(dark).collect(),
            ..Stage::default()
        }
    }

    pub fn ungraded(mut self) -> Stage {
        self.ungraded = true;
        self
    }

    // * back to front; `haze` gives how far away each row is, 0-1; mist drifts behind `near` layers
    pub fn layer(&mut self, near: bool, haze: impl Fn(f32) -> f32, paint: impl FnOnce(&mut Canvas)) {
        let mut canvas = blank(self.width, self.height);
        paint(&mut canvas);
        let rows: Vec<u8> = (0..self.height).map(|y| (haze(y as f32) * 255.0) as u8).collect();
        for (i, color) in canvas.pixels.iter().enumerate() {
            if *color != HOLE {
                self.pixels[i] = *color;
                self.haze[i] = rows[i / self.width as usize];
                self.near[i] = near;
            }
        }
    }

    // * how much firelight reaches each pixel; it climbs whatever stands behind the horizon
    pub fn set_hearth(&mut self, fire: &Hearth, horizon: i32) {
        let level = |x: i32, y: i32| {
            // it climbs gradually, or the foot of a wall would show as a line
            let climb = ((horizon - y) as f32 / (fire.radius_y * 0.5)).clamp(0.0, 1.0);
            let radius_y = fire.radius_y * (1.0 + 0.6 * climb);
            let (dx, dy) = ((x as f32 - fire.x) / fire.radius_x, (y as f32 - fire.y) / radius_y);
            let near = (1.0 - (dx * dx + dy * dy).sqrt()).max(0.0);
            // most of the picture is out of the fire's reach: skip the math
            if near == 0.0 {
                return 0;
            }
            (bands(near.powf(1.7), 12.0, x, y, 0.3) * 255.0) as u8
        };
        self.pool = (0..self.width * self.height)
            .map(|i| level(i % self.width, i / self.width))
            .collect();
    }

    // * `air` numbers the hazes a scene can switch between, so a switch shows at once
    pub fn show(&mut self, canvas: &mut Canvas, env: &Env, haze: Rgb, air: usize) {
        let key = (env.weather as u8, (env.hour * 20.0) as i32, air);
        if self.lit_key != Some(key) || env.flash > 0.0 {
            self.relight(env, haze);
            self.lit_key = (env.flash <= 0.0).then_some(key);
        }
        // the layers leave long runs open or filled, so copy a run at a time
        for &(from, to) in &self.runs {
            if let Some(pixels) = canvas.pixels.get_mut(from..to) {
                pixels.copy_from_slice(&self.lit[from..to]);
            }
        }
    }

    pub fn mask(&self) -> &[bool] {
        &self.near
    }

    // * the daylight color the layers left at a pixel, or None where none painted
    pub fn painted(&self, x: i32, y: i32) -> Option<Rgb> {
        let inside = x >= 0 && y >= 0 && x < self.width && y < self.height;
        inside
            .then(|| self.pixels[(y * self.width + x) as usize])
            .filter(|color| *color != HOLE)
    }

    pub fn vignette(&self, canvas: &mut Canvas) {
        for (color, factor) in canvas.pixels.iter_mut().zip(&self.vignette) {
            let dim = |value: u8| ((value as u32 * *factor as u32) >> 8) as u8;
            *color = Rgb(dim(color.0), dim(color.1), dim(color.2));
        }
    }

    fn relight(&mut self, env: &Env, haze: Rgb) {
        self.grade = Grade::new(env, self.ungraded);
        self.lit.clear();
        // layers are flat colors, so a pixel is often lit just like the one before it
        let mut last = (HOLE, 0, HOLE);
        self.lit.extend(self.pixels.iter().zip(&self.haze).map(|(color, far)| {
            if (*color, *far) != (last.0, last.1) {
                let lit = if *color == HOLE {
                    HOLE
                } else {
                    self.grade.apply(*color, haze, *far as f32 / 255.0)
                };
                last = (*color, *far, lit);
            }
            last.2
        }));
        self.runs.clear();
        let mut from = None;
        for (i, color) in self.lit.iter().enumerate() {
            match (from, *color != HOLE) {
                (None, true) => from = Some(i),
                (Some(start), false) => {
                    self.runs.push((start, i));
                    from = None;
                }
                _ => {}
            }
        }
        self.runs.extend(from.map(|start| (start, self.lit.len())));
    }

    // * a daylight color as it looks right now, for things painted every frame
    pub fn tint(&self, color: Rgb) -> Rgb {
        self.grade.apply(color, Rgb::BLACK, 0.0)
    }

    // * paints a figure in the light of the hour; returns its true colors for the firelight
    pub fn place(
        &self,
        canvas: &mut Canvas,
        figure: &Figure,
        at: (f32, f32),
        scale: f32,
        flip: bool,
        rim: i32,
    ) -> Drawn {
        let drawn = figure::draw(canvas, figure, at.0, at.1, scale, flip, rim);
        // a figure has few flat colors, so the last tint is nearly always reused
        let mut last = (Rgb::BLACK, self.tint(Rgb::BLACK));
        for &(x, y, color) in &drawn.body {
            if color != last.0 {
                last = (color, self.tint(color));
            }
            canvas.set(x, y, last.1);
        }
        drawn
    }

    // * `power` is how strongly the fire shines right now, 0-1
    pub fn firelight(&self, canvas: &mut Canvas, env: &Env, fire: &Hearth, unit: f32, power: f32) {
        let lift = (1.0 / env.light.clamp(0.2, 1.0) - 1.0).min(4.0) + 0.5;
        warm_pool(canvas, &self.pool, power, lift);
        for actor in &self.props.actors {
            long_shadow(canvas, actor, fire, unit, power);
        }
        // a whole picture needs finer steps than small figures, or the band edges show
        let steps = if self.ungraded { 16.0 } else { 5.0 };
        for &(x, y, own) in &self.props.bodies {
            let dx = (x as f32 - fire.x) / (fire.radius_x * 1.05);
            let dy = (y as f32 - (fire.y - 14.0 * unit)) / (fire.radius_x * 0.7);
            let near = (1.0 - (dx * dx + dy * dy).sqrt()).max(0.0);
            let alpha = (bands(near, steps, x, y, 0.06) * power * 1.15).min(1.0);
            let lit = Rgb(own.0, (own.1 as f32 * 0.84) as u8, (own.2 as f32 * 0.62) as u8);
            canvas.map(x, y, |color| color.lerp(lit, alpha));
        }
        for &(x, y) in &self.props.rims {
            let dx = (x as f32 - fire.x) / (fire.radius_x * 0.86);
            let dy = (y as f32 - fire.y) / (fire.radius_x * 0.63);
            let near = (1.0 - (dx * dx + dy * dy).sqrt()).max(0.0);
            canvas.map(x, y, |color| {
                color.lerp(Rgb(255, 190, 104), (near * power * power * 1.5).min(0.85))
            });
        }
    }

    pub fn lamps(&self, canvas: &mut Canvas, env: &Env, unit: f32) {
        for &(x, y) in &self.props.lamps {
            let pulse = 0.94 + 0.12 * noise(env.time * 3.0, 67);
            let alpha = 0.24 + 0.4 * env.night();
            glow(canvas, x, y, 17.0 * unit * pulse, Rgb(255, 210, 130), alpha, 4.0);
        }
    }
}

// * a shadow lying on the ground, pointing away from the fire
fn long_shadow(canvas: &mut Canvas, actor: &Actor, fire: &Hearth, unit: f32, power: f32) {
    let squash = fire.radius_y / fire.radius_x;
    let (away_x, away_y) = (actor.center_x - fire.x, (actor.base - fire.y) / squash);
    let distance = (away_x * away_x + away_y * away_y).sqrt().max(1.0);
    let (away_x, away_y) = (away_x / distance, away_y / distance);
    let length = (14.0 * unit + distance * 0.4).min(46.0 * unit);
    let reach = length + actor.half;
    for y in (actor.base - reach * squash) as i32 - 2..=(actor.base + reach * squash) as i32 + 2 {
        for x in (actor.center_x - reach) as i32..=(actor.center_x + reach) as i32 {
            let (dx, dy) = (x as f32 - actor.center_x, (y as f32 - actor.base) / squash);
            let along = dx * away_x + dy * away_y;
            let across = (dx * away_y - dy * away_x).abs();
            let width = actor.half * (1.0 - 0.4 * along / length);
            if along > actor.half * 0.4 && along < length && across < width {
                let soft = (1.0 - across / width) * (1.0 - along / length);
                canvas.map(x, y, |color| {
                    color.lerp(Rgb::BLACK, quantize(soft, 2.0, x, y) * power * 0.6)
                });
            }
        }
    }
}

// * a pool of warm light on the ground; only a dozen levels exist, so each is worked out once
fn warm_pool(canvas: &mut Canvas, pool: &[u8], power: f32, lift: f32) {
    let glow = Rgb(255, 146, 58);
    let table: Vec<[(f32, f32); 3]> = (0..=255u8)
        .map(|level| {
            let alpha = level as f32 / 255.0 * power;
            let mix = (alpha * 0.2).min(1.0);
            let one = |gain: f32, add: f32, to: u8| {
                (
                    (1.0 + gain * lift * alpha) * (1.0 - mix),
                    add * alpha * (1.0 - mix) + to as f32 * mix,
                )
            };
            [one(1.0, 40.0, glow.0), one(0.72, 16.0, glow.1), one(0.4, 2.0, glow.2)]
        })
        .collect();
    // a level gets its wash the first time a pixel needs it
    let mut washes: Vec<Option<Wash>> = (0..256).map(|_| None).collect();
    for (color, level) in canvas.pixels.iter_mut().zip(pool) {
        if *level > 0 {
            let wash = washes[*level as usize].get_or_insert_with(|| {
                let [red, green, blue] = table[*level as usize];
                let channel = |value: u8, (gain, add): (f32, f32)| (value as f32 * gain + add) as u8;
                Wash::of(|value| Rgb(channel(value, red), channel(value, green), channel(value, blue)))
            });
            *color = wash.on(*color);
        }
    }
}

pub fn glow(canvas: &mut Canvas, center_x: f32, center_y: f32, radius: f32, color: Rgb, alpha: f32, levels: f32) {
    for y in (center_y - radius) as i32..=(center_y + radius) as i32 {
        for x in (center_x - radius) as i32..=(center_x + radius) as i32 {
            let (dx, dy) = (x as f32 + 0.5 - center_x, y as f32 + 0.5 - center_y);
            let distance = (dx * dx + dy * dy).sqrt() / radius;
            if distance < 1.0 {
                canvas.blend(
                    x,
                    y,
                    color,
                    bands((1.0 - distance) * (1.0 - distance), levels, x, y, 0.06) * alpha,
                );
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn fog_band(
    canvas: &mut Canvas,
    center_y: i32,
    half: i32,
    color: Rgb,
    time: f32,
    alpha: f32,
    unit: f32,
    behind: Option<&[bool]>,
) {
    for y in (center_y - half).max(0)..(center_y + half).min(canvas.height) {
        let row = 1.0 - ((y - center_y) as f32 / half.max(1) as f32).abs();
        // ? mist is soft: sampled every eighth pixel and blended between
        let mut noise = NoiseRow::new(y as f32 / (8.0 * unit), 33);
        let mut sample = |i: usize| noise.at(i as f32 * 8.0 / (40.0 * unit) + time * 0.04);
        let line = (y * canvas.width) as usize..((y + 1) * canvas.width) as usize;
        let hidden = behind.map(|mask| &mask[line.clone()]);
        let mut to = sample(0);
        for (i, eight) in canvas.pixels[line].chunks_mut(8).enumerate() {
            let from = to;
            to = sample(i + 1);
            for (j, pixel) in eight.iter_mut().enumerate() {
                let density = from + (to - from) * j as f32 / 8.0;
                if hidden.is_some_and(|mask| mask[i * 8 + j]) {
                    continue;
                }
                let thick = (row * density * alpha * 1.6).min(alpha);
                if thick > 0.0 {
                    *pixel = pixel.lerp(color, thick);
                }
            }
        }
    }
}

// * sunbeams slanting down from the upper right; one value per diagonal keeps them cheap
pub fn rays(canvas: &mut Canvas, env: &Env, ground: i32, unit: f32, strength: f32) {
    let sun = env.day * (1.0 - env.overcast * 0.8);
    if sun < 0.05 {
        return;
    }
    let color = Rgb(196, 238, 246);
    let width = canvas.width as f32;
    let limit = (ground + (34.0 * unit) as i32).min(canvas.height);
    let beam: Vec<f32> = (0..canvas.width + limit)
        .map(|diagonal| smooth(0.5, 0.68, noise(diagonal as f32 / (26.0 * unit) - env.time * 0.02, 91)))
        .collect();
    // a beam has only four strengths, so each is a wash made once
    let washes: Vec<Wash> = (0..=4)
        .map(|level| Wash::new(color, level as f32 / 4.0 * 0.2 * sun * strength))
        .collect();
    let across: Vec<f32> = (0..canvas.width).map(|x| 0.35 + 0.65 * x as f32 / width).collect();
    let columns = canvas.width as usize;
    for y in 0..limit.max(0) as usize {
        let fade = 1.0 - (y as f32 / limit as f32).powi(2);
        let beam = &beam[y * 9 / 10..][..columns];
        for ((pixel, ray), across) in canvas.pixels[y * columns..][..columns]
            .iter_mut()
            .zip(beam)
            .zip(&across)
        {
            if *ray > 0.0 {
                let level = (ray * fade * across * 4.0).ceil();
                if level >= 1.0 {
                    *pixel = washes[(level as usize).min(4)].on(*pixel);
                }
            }
        }
    }
}

pub fn contact(canvas: &mut Canvas, center_x: f32, base: f32, radius_x: f32, unit: f32) {
    let radius_y = (2.6 * unit).max(1.0);
    for y in (base - radius_y) as i32..=(base + radius_y) as i32 {
        for x in (center_x - radius_x) as i32..=(center_x + radius_x) as i32 {
            let (dx, dy) = ((x as f32 - center_x) / radius_x, (y as f32 - base) / radius_y);
            let distance = dx * dx + dy * dy;
            if distance < 1.0 {
                canvas.map(x, y, |color| {
                    color.lerp(Rgb(8, 14, 18), quantize(1.0 - distance, 2.0, x, y) * 0.55)
                });
            }
        }
    }
}

pub fn vignette(canvas: &mut Canvas, strength: f32) {
    let (width, height) = (canvas.width as f32, canvas.height as f32);
    for y in 0..canvas.height {
        for x in 0..canvas.width {
            let (across, down) = (x as f32 / width - 0.5, y as f32 / height - 0.5);
            let distance = across * across * 1.1 + down * down;
            let shade = smooth(0.12, 0.5, distance) * strength;
            if shade > 0.0 {
                canvas.map(x, y, |color| color.lerp(Rgb::BLACK, quantize(shade, 6.0, x, y)));
            }
        }
    }
}

// * firelight: `lift` multiplies the surface's own color back up (high at night), plus a little glow
pub fn warm(color: Rgb, alpha: f32, lift: f32) -> Rgb {
    let channel =
        |value: u8, gain: f32, add: f32| (value as f32 * (1.0 + gain * lift * alpha) + add * alpha).min(255.0) as u8;
    Rgb(
        channel(color.0, 1.0, 40.0),
        channel(color.1, 0.72, 16.0),
        channel(color.2, 0.4, 2.0),
    )
}

// * evens out the checkerboards that soft shading leaves, which show as gray speckle.
// * Only two close colors taking turns are blended, so edges and texture stay sharp.
pub fn undither(canvas: &mut Canvas) {
    let (width, height) = (canvas.width as usize, canvas.height as usize);
    if width < 2 || height < 2 {
        return;
    }
    let apart = |one: Rgb, other: Rgb| {
        one.0.abs_diff(other.0) as u32 + one.1.abs_diff(other.1) as u32 + one.2.abs_diff(other.2) as u32
    };
    // pixels are judged by the picture as it came in, so keep copies of the two rows in hand
    let mut top = canvas.pixels[..width].to_vec();
    let mut low = top.clone();
    for y in 0..height - 1 {
        low.copy_from_slice(&canvas.pixels[(y + 1) * width..(y + 2) * width]);
        let (above, below) = canvas.pixels[y * width..(y + 2) * width].split_at_mut(width);
        for (x, (upper, lower)) in top.windows(2).zip(low.windows(2)).enumerate() {
            let (top_left, top_right, bottom_left, bottom_right) = (upper[0], upper[1], lower[0], lower[1]);
            // ? `&`, not `&&`: one rarely taken branch is quicker than four unpredictable ones
            if (top_left != top_right)
                & (apart(top_left, top_right) <= 170)
                & (apart(top_left, bottom_right) <= 6)
                & (apart(top_right, bottom_left) <= 6)
            {
                // halfway between the two, rounded up: a 0.5 lerp in whole numbers
                let half = |one: u8, other: u8| ((one as u16 + other as u16 + 1) >> 1) as u8;
                let middle = Rgb(
                    half(top_left.0, top_right.0),
                    half(top_left.1, top_right.1),
                    half(top_left.2, top_right.2),
                );
                (above[x], above[x + 1], below[x], below[x + 1]) = (middle, middle, middle, middle);
            }
        }
        std::mem::swap(&mut top, &mut low);
    }
}
