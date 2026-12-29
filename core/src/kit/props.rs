// * props painted at a point; `unit` is pixels per unit, a unit being one pixel at 180 rows
use crate::canvas::{Canvas, quantize};
use crate::kit::flora::{GRASS, IVY, MOSS, tuft};
use crate::kit::light::contact;
use crate::kit::pose::Point;
use crate::kit::stone::{SNOW, slab, tone};
use crate::kit::wind::Wind;
use crate::util::{Rgb, fbm, hash2, noise2, random, random2};
use std::f32::consts::PI;

// * deal boards, shadow to light: packing cases, barrels, tubs
pub const DEAL: [Rgb; 5] = [
    Rgb(36, 25, 20),
    Rgb(60, 42, 30),
    Rgb(90, 64, 42),
    Rgb(122, 90, 58),
    Rgb(154, 120, 80),
];
// * the iron of a lamp post
const IRON: Rgb = Rgb(24, 26, 32);

// * a rope or fishing line between two points, sagging `sag` pixels in the middle
pub fn rope(canvas: &mut Canvas, from: (f32, f32), to: (f32, f32), sag: f32, color: Rgb, alpha: f32) {
    let steps = (to.0 - from.0).abs().max((to.1 - from.1).abs()).ceil().max(1.0) as i32;
    for i in 0..=steps {
        let along = i as f32 / steps as f32;
        let y = from.1 + (to.1 - from.1) * along + sag * 4.0 * along * (1.0 - along);
        canvas.blend((from.0 + (to.0 - from.0) * along) as i32, y as i32, color, alpha);
    }
}

// * a round well of rough stone; the point is the middle of its foot
pub fn well(canvas: &mut Canvas, (center_x, base): (f32, f32), unit: f32, snowy: bool) {
    let (radius_x, radius_y, tall) = (17.0 * unit, 5.4 * unit, 14.0 * unit);
    contact(canvas, center_x, base + 3.0 * unit, radius_x * 1.25, unit * 2.4);
    let block_height = (3.8 * unit).max(2.0);
    for x in (center_x - radius_x) as i32..=(center_x + radius_x) as i32 {
        let side = (x as f32 + 0.5 - center_x) / radius_x;
        let bow = (1.0 - side * side).max(0.0).sqrt() * radius_y;
        for y in (base - tall - radius_y) as i32..=(base + bow) as i32 {
            let yf = y as f32 + 0.5;
            let hole = (side / 0.72).powi(2) + ((yf - base + tall) / (radius_y * 0.62)).powi(2);
            if yf < base - tall - bow {
                continue;
            }
            let color = if yf < base - tall + bow {
                if hole < 1.0 {
                    Rgb(8, 12, 16)
                } else if snowy {
                    SNOW
                } else {
                    tone(3.7 + (noise2(x as f32 / unit, yf / unit, 90) - 0.5) * 2.0, x, y)
                }
            } else {
                // stones wrap around the drum
                let row = ((yf - base - bow) / block_height).floor();
                let turn = side.clamp(-0.99, 0.99).asin() * 3.2 + row.rem_euclid(2.0) * 0.5;
                let stone = random((turn.floor() as i32 * 31 + row as i32 + 900) as u32);
                let joint = turn.rem_euclid(1.0) < 0.1 || (yf - base - bow).rem_euclid(block_height) < 1.0;
                tone(if joint { 0.4 } else { 1.7 + 1.3 * stone + 0.8 * side }, x, y)
            };
            canvas.set(x, y, color);
        }
    }
    for i in 0..9 {
        let x = center_x + (random(i + 940) * 2.4 - 1.2) * radius_x;
        if !snowy {
            tuft(
                canvas,
                x,
                base + radius_y + unit,
                (4.0 + 5.0 * random(i + 950)) * unit,
                5,
                i + 960,
                &IVY,
            );
        }
    }
}

// * a ring of sooty stones around the ashes
pub fn hearthstones(canvas: &mut Canvas, (x, y): (f32, f32), unit: f32, snowy: bool) {
    for i in 0..13 {
        let angle = PI * (0.06 + 0.88 * i as f32 / 12.0);
        let (stone_x, stone_y) = (x + angle.cos() * 22.0 * unit, y + angle.sin() * 6.4 * unit);
        let (width, height) = (
            (4.0 + 1.6 * random(i + 970)) * unit,
            (2.0 + 1.2 * random(i + 980)) * unit,
        );
        slab(
            canvas,
            stone_x,
            stone_y + height * 0.5,
            width,
            height,
            unit * 0.7,
            snowy && i % 3 == 0,
        );
    }
}

// * the round stone floor, as an ellipse on screen
#[derive(Clone, Copy)]
pub struct Dais {
    pub center_x: f32,
    pub center_y: f32,
    pub radius_x: f32,
    pub radius_y: f32,
}

impl Dais {
    // * (radius, 1.0 at the rim; angle as a 0..1 turn)
    fn polar(&self, x: i32, y: i32) -> (f32, f32) {
        let dx = (x as f32 + 0.5 - self.center_x) / self.radius_x;
        let dy = (y as f32 + 0.5 - self.center_y) / self.radius_y;
        ((dx * dx + dy * dy).sqrt(), dy.atan2(dx) / (2.0 * PI) + 0.5)
    }

    // * pixels per full turn here, so joints stay one pixel wide all the way around
    fn arc(&self, rho: f32, turn: f32) -> f32 {
        let angle = (turn - 0.5) * 2.0 * PI;
        2.0 * PI * rho * ((self.radius_x * angle.sin()).powi(2) + (self.radius_y * angle.cos()).powi(2)).sqrt()
    }

    // * the stone at this spot and whether it is a joint; None where a stone is missing
    fn paving(&self, rho: f32, turn: f32, count: u32, ring: u32, missing: f32) -> Option<(u32, bool)> {
        let position = turn * count as f32 + ring as f32 * 0.37;
        let fraction = position - position.floor();
        let id = hash2((position.floor() as u32) % count, ring);
        let pixels = self.arc(rho, turn) / count as f32;
        if fraction * pixels < 0.8 || (1.0 - fraction) * pixels < 0.3 {
            Some((id, true))
        } else {
            (random(id) >= missing).then_some((id, false))
        }
    }
}

// * flagstones in two rings around a fire pit, with a raised, broken curb
pub fn dais(canvas: &mut Canvas, floor: &Dais, unit: f32, snowy: bool) {
    let ramp = [
        Rgb(38, 50, 48),
        Rgb(68, 82, 78),
        Rgb(94, 108, 98),
        Rgb(122, 134, 116),
        Rgb(164, 172, 146),
    ];
    let earth = Rgb(82, 72, 46);
    let ash = Rgb(48, 44, 44);
    let curb_height = (3.6 * unit).round().max(1.0) as i32;
    let (x0, x1) = (
        (floor.center_x - floor.radius_x * 1.12) as i32,
        (floor.center_x + floor.radius_x * 1.12) as i32,
    );
    let (y0, y1) = (
        (floor.center_y - floor.radius_y * 1.12) as i32 - curb_height,
        (floor.center_y + floor.radius_y * 1.12) as i32 + 1,
    );
    let tone =
        |shade: f32, x: i32, y: i32| ramp[(shade.clamp(0.0, 4.0) + if (x + y) & 1 == 0 { 0.5 } else { 0.4 }) as usize];

    let flag = |x: i32, y: i32| -> Option<(u32, u32, bool)> {
        let (rho, turn) = floor.polar(x, y);
        let (count, ring) = if rho < 0.585 { (11, 1) } else { (17, 2) };
        if !(0.29..0.865).contains(&rho) || (0.585..0.61).contains(&rho) {
            return Some((0, 0, true));
        }
        floor
            .paving(rho, turn, count, ring, 0.14)
            .map(|(id, joint)| (id, ring, joint))
    };
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (rho, _) = floor.polar(x, y);
            if rho > 1.1 {
                continue;
            }
            let (xf, yf) = (x as f32, y as f32);
            let grain = noise2(xf / (2.2 * unit), yf / (1.4 * unit), 160);
            if rho < 0.29 {
                let color = earth
                    .lerp(ash, quantize(1.2 - rho / 0.29, 3.0, x, y))
                    .scale(0.82 + 0.36 * grain);
                canvas.set(x, y, color);
            } else if rho < 0.885 {
                match flag(x, y) {
                    None => canvas.blend(x, y, earth, 0.4),
                    Some((_, _, true)) if grain > 0.42 && !snowy => canvas.set(x, y, MOSS[(grain * 2.2) as usize]),
                    Some((_, _, true)) => canvas.set(x, y, ramp[0]),
                    Some((id, ring, _)) => {
                        let mut shade = 1.7 + random(id + 3) * 1.3 + (grain - 0.5) * 1.1;
                        let joint = |dx: i32, dy: i32| flag(x + dx, y + dy).is_none_or(|stone| stone.2);
                        if joint(0, -1) {
                            shade += 1.1;
                        } else if joint(0, 1) {
                            shade -= 0.8;
                        }
                        let wet = fbm(xf / (7.0 * unit), yf / (3.4 * unit), 161);
                        if !snowy && wet > 0.63 - ring as f32 * 0.02 {
                            canvas.set(x, y, MOSS[(shade * 0.75).clamp(0.0, 3.0) as usize]);
                        } else {
                            canvas.set(x, y, tone(shade, x, y));
                        }
                    }
                }
            } else if rho > 1.0 {
                canvas.blend(x, y, Rgb(30, 44, 28), quantize((1.1 - rho) / 0.1, 2.0, x, y) * 0.6);
            }
        }
    }

    let top = |x: i32, y: i32| -> Option<u32> {
        let (rho, turn) = floor.polar(x, y);
        if !(0.885..=1.0).contains(&rho) {
            return None;
        }
        floor
            .paving(rho, turn, 24, 3, 0.2)
            .and_then(|(id, joint)| (!joint).then_some(id))
    };
    for y in y0..=y1 {
        for x in x0..=x1 {
            let grain = noise2(x as f32 / (1.8 * unit), y as f32 / (1.3 * unit), 162);
            if let Some(id) = top(x, y + curb_height) {
                let mut shade = 2.6 + random(id + 5) * 0.9 + (grain - 0.5) * 1.3;
                if top(x, y + curb_height - 1).is_none() {
                    shade = 4.0;
                }
                let mossy = !snowy && fbm(x as f32 / (6.0 * unit), y as f32 / (4.0 * unit), 163) > 0.62;
                canvas.set(
                    x,
                    y,
                    if mossy {
                        MOSS[(shade * 0.8).clamp(0.0, 3.0) as usize]
                    } else {
                        tone(shade, x, y)
                    },
                );
            } else if let Some(drop) = (1..=curb_height).find(|&down| top(x, y + curb_height - down).is_some()) {
                let shade = 1.4 - 1.1 * drop as f32 / curb_height as f32 + (grain - 0.5) * 0.9;
                canvas.set(x, y, tone(shade, x, y));
            }
        }
    }
    // grass creeping over the rim
    if !snowy {
        for i in 0..64u32 {
            let angle = (i as f32 + random(i + 170)) / 64.0 * 2.0 * PI;
            if random(i + 171) < 0.35 {
                continue;
            }
            let (x, y) = (
                floor.center_x + angle.cos() * floor.radius_x * 1.02,
                floor.center_y + angle.sin() * floor.radius_y * 1.04 + 1.5 * unit,
            );
            tuft(canvas, x, y, (3.0 + random(i + 172) * 5.0) * unit, 5, i + 1700, &GRASS);
        }
    }
}

// * a patch of bare earth under a fire
pub fn dirt(canvas: &mut Canvas, fire: (f32, f32), unit: f32) {
    let (radius_x, radius_y) = (42.0 * unit, 12.0 * unit);
    for y in (fire.1 - radius_y) as i32..=(fire.1 + radius_y) as i32 {
        for x in (fire.0 - radius_x) as i32..=(fire.0 + radius_x) as i32 {
            let (dx, dy) = ((x as f32 - fire.0) / radius_x, (y as f32 - fire.1) / radius_y);
            let distance =
                (dx * dx + dy * dy).sqrt() + (noise2(x as f32 / (4.0 * unit), y as f32 / (2.0 * unit), 9) - 0.5) * 0.4;
            if distance < 1.0 {
                canvas.blend(x, y, Rgb(82, 70, 46), quantize(1.0 - distance, 4.0, x, y));
            }
        }
    }
}

// * a sword stuck point down in the earth; returns its pixels so a fire can light them
pub fn sword(canvas: &mut Canvas, x: f32, y: f32, unit: f32) -> Vec<(i32, i32, Rgb)> {
    contact(canvas, x, y, 7.0 * unit, unit);
    let before = canvas.pixels.clone();
    let scale = unit.max(0.5);
    let lean = 0.1;
    let point = |side: f32, up: f32| (x + (side + up * lean) * scale, y - (up - side * lean) * scale);
    let mut bar = |from: (f32, f32), to: (f32, f32), radius: f32, color: Rgb| {
        canvas.line(from.0, from.1, to.0, to.1, radius * scale, radius * scale, color)
    };
    // blade: dark edge, bright flat, a groove down the middle
    bar(point(0.0, 0.0), point(0.0, 23.0), 1.7, Rgb(50, 62, 74));
    bar(point(-0.5, 0.0), point(-0.5, 23.0), 0.9, Rgb(138, 154, 162));
    bar(point(-0.9, 1.0), point(-0.9, 22.0), 0.4, Rgb(226, 236, 236));
    bar(point(0.3, 9.0), point(0.3, 22.0), 0.35, Rgb(84, 98, 108));
    // guard with turned-down ends, wrapped grip, disc pommel
    bar(point(-6.0, 23.2), point(6.0, 23.2), 1.3, Rgb(92, 68, 36));
    bar(point(-6.0, 23.8), point(5.6, 23.8), 0.6, Rgb(224, 184, 98));
    bar(point(-6.2, 22.2), point(-6.2, 23.4), 1.1, Rgb(178, 136, 66));
    bar(point(6.2, 22.2), point(6.2, 23.4), 1.1, Rgb(120, 90, 46));
    bar(point(0.0, 25.0), point(0.0, 31.0), 1.2, Rgb(66, 44, 32));
    for i in 0..3 {
        let up = 25.8 + i as f32 * 2.0;
        bar(point(-1.0, up), point(1.0, up + 0.8), 0.4, Rgb(138, 100, 66));
    }
    let top = point(0.0, 32.8);
    canvas.ellipse(top.0, top.1, 1.9 * scale, 1.9 * scale, Rgb(120, 90, 46), 1.0);
    canvas.ellipse(
        top.0 - 0.5 * scale,
        top.1 - 0.5 * scale,
        0.9 * scale,
        0.9 * scale,
        Rgb(240, 206, 124),
        1.0,
    );
    // stones heaped around the point
    for (i, (dx, radius)) in [(-4.0f32, 2.6f32), (3.6, 2.9), (-0.6, 2.3), (6.6, 1.8)]
        .into_iter()
        .enumerate()
    {
        let (stone_x, stone_y) = (x + dx * unit, y + (0.6 + (i % 2) as f32) * unit);
        canvas.ellipse(
            stone_x,
            stone_y + 0.5 * unit,
            radius * unit,
            radius * 0.62 * unit,
            Rgb(40, 50, 52),
            1.0,
        );
        canvas.ellipse(
            stone_x,
            stone_y,
            radius * unit * 0.95,
            radius * 0.5 * unit,
            Rgb(92, 104, 98),
            1.0,
        );
        canvas.ellipse(
            stone_x - radius * 0.2 * unit,
            stone_y - radius * 0.2 * unit,
            radius * unit * 0.5,
            radius * 0.2 * unit,
            Rgb(148, 156, 138),
            1.0,
        );
    }
    let width = canvas.width;
    (0..canvas.pixels.len() as i32)
        .filter(|&i| canvas.pixels[i as usize] != before[i as usize])
        .map(|i| (i % width, i / width, canvas.pixels[i as usize]))
        .collect()
}

// * mossy boulders in the near corners
pub fn rocks(canvas: &mut Canvas, unit: f32, snowy: bool) {
    let (width, canvas_height) = (canvas.width as f32, canvas.height as f32);
    let ramp = [
        Rgb(16, 26, 32),
        Rgb(32, 46, 52),
        Rgb(52, 68, 72),
        Rgb(82, 98, 98),
        Rgb(136, 148, 138),
    ];
    for (across, down, radius_across, radius_down, seed) in [
        (0.17, 1.05, 0.12, 0.13, 3u32),
        (0.03, 1.0, 0.13, 0.2, 1),
        (0.8, 1.06, 0.09, 0.12, 4),
        (0.96, 1.02, 0.13, 0.19, 2),
    ] {
        let (center_x, center_y, radius_x, radius_y) = (
            across * width,
            down * canvas_height,
            radius_across * width,
            radius_down * canvas_height,
        );
        let height = |x: i32, y: i32| {
            let (dx, dy) = ((x as f32 - center_x) / radius_x, (y as f32 - center_y) / radius_y);
            // facets: a few flat planes instead of a smooth dome
            let facet = noise2(x as f32 / (17.0 * unit), y as f32 / (13.0 * unit), 140 + seed);
            1.0 - dx * dx * dx.abs() - dy * dy - (facet - 0.4) * 0.35
        };
        let step = (1.5 * unit).max(1.0) as i32;
        for y in (center_y - radius_y * 1.2) as i32..canvas.height {
            for x in (center_x - radius_x * 1.2) as i32..=(center_x + radius_x * 1.2) as i32 {
                let level = height(x, y);
                if level < 0.0 {
                    continue;
                }
                let slope = (level - height(x + step, y - step)) * 7.0 / step as f32 * unit;
                let rough = noise2(x as f32 / (2.2 * unit), y as f32 / (1.8 * unit), 144);
                let crack = (noise2(x as f32 / (12.0 * unit), y as f32 / (9.0 * unit), 145) - 0.5).abs() < 0.014;
                let mut tone = 1.25 + slope * 1.5 + (rough - 0.5) * 1.5;
                if height(x, y - step) < 0.0 {
                    tone = 3.9;
                } else if crack {
                    tone = 0.0;
                }
                let tone = (tone.clamp(0.0, 4.0) + if (x + y) & 1 == 0 { 0.5 } else { 0.4 }) as usize;
                let mossy = fbm(x as f32 / (10.0 * unit), y as f32 / (6.0 * unit), 142) + level.min(0.4) * -0.3 > 0.5;
                canvas.set(
                    x,
                    y,
                    if snowy && tone > 3 {
                        Rgb(236, 242, 248)
                    } else if mossy && !snowy {
                        MOSS[tone.min(3)]
                    } else {
                        ramp[tone]
                    },
                );
            }
        }
    }
}

// * the five flag colors, in the order they hang
const FLAGS: [Rgb; 5] = [
    Rgb(52, 96, 196),
    Rgb(238, 238, 228),
    Rgb(206, 56, 48),
    Rgb(58, 148, 84),
    Rgb(236, 196, 62),
];

// * a string of flags between `from` and `to`, sagging `sag` pixels; each streams and snaps in the wind
pub fn flags(
    canvas: &mut Canvas,
    (from, to, sag): (Point, Point, f32),
    unit: f32,
    wind: &Wind,
    time: f32,
    tint: impl Fn(Rgb) -> Rgb,
) {
    rope(canvas, from, to, sag, tint(Rgb(70, 60, 50)), 0.9);
    let long = ((to.0 - from.0).powi(2) + (to.1 - from.1).powi(2)).sqrt();
    let count = (long / (4.4 * unit).max(2.0)) as i32;
    let (wide, tall) = ((2.8 * unit).max(2.0), (3.8 * unit).max(2.0));
    for i in 0..count {
        let along = (i as f32 + 0.6) / count as f32;
        let x = from.0 + (to.0 - from.0) * along;
        let y = from.1 + (to.1 - from.1) * along + sag * 4.0 * along * (1.0 - along);
        let blow = wind.at(x, i as f32 * 1.9);
        let (lit, dim) = (tint(FLAGS[i as usize % 5]), tint(FLAGS[i as usize % 5].scale(0.72)));
        for j in 0..tall as i32 {
            let down = (j as f32 + 1.0) / tall;
            let snap = (time * 7.0 + i as f32 * 2.1 - down * 2.6).sin();
            let over = (blow * 2.6 * down * down + snap * 0.45 * down * blow.min(1.0)) * unit;
            for column in 0..wide as i32 {
                // the fold running down a snapping flag shows as a darker stripe
                let fold = column == wide as i32 - 1 || (snap > 0.5 && column == 0);
                canvas.set(
                    (x + over) as i32 + column,
                    y as i32 + 1 + j,
                    if fold { dim } else { lit },
                );
            }
        }
    }
}

// * a packing case of deal boards: battens around the front, one across it, a lit lid
pub fn case(canvas: &mut Canvas, (left, base): (f32, f32), (wide, tall): (f32, f32), unit: f32, seed: u32) {
    for y in (base - tall * unit) as i32..base as i32 {
        for x in left as i32..(left + wide * unit) as i32 {
            let (ux, uy) = ((x as f32 + 0.5 - left) / unit, (base - y as f32 - 0.5) / unit);
            let front = tall - 1.7;
            let color = if uy > front {
                DEAL[if (ux / 2.3).fract() < 0.14 { 3 } else { 4 }]
            } else if ux < 1.2
                || ux > wide - 1.2
                || uy < 1.2
                || uy > front - 1.2
                || (ux / wide - uy / front).abs() * wide.min(front) < 0.75
            {
                DEAL[3]
            } else if (uy / 2.2).fract() < 0.16 {
                DEAL[0]
            } else {
                DEAL[1 + (random2((uy / 2.2) as u32, seed) > 0.5) as usize]
            };
            canvas.set(x, y, if ux > wide - 0.8 { color.scale(0.72) } else { color });
        }
    }
}

// * a lamp on a post; the lantern's middle is at `at`, `stem` is how far down the post goes
pub fn lamp(canvas: &mut Canvas, at: (f32, f32), stem: f32, unit: f32) {
    let half = (0.9 * unit).max(0.5);
    let (x0, x1) = (
        (at.0 - half).round() as i32,
        (at.0 + half).round().max(at.0.round() + 1.0) as i32,
    );
    let post = (at.0 - 0.3 * unit).round() as i32;
    canvas.rect(
        post,
        at.1 as i32,
        post + (0.6 * unit).ceil() as i32,
        (at.1 + stem).ceil() as i32,
        IRON,
    );
    canvas.rect(
        x0 - 1,
        (at.1 - 2.2 * unit) as i32,
        x1 + 1,
        (at.1 - 1.3 * unit).ceil() as i32,
        IRON,
    );
    canvas.rect(
        x0,
        (at.1 - 1.3 * unit) as i32,
        x1,
        (at.1 + 1.2 * unit).ceil() as i32,
        Rgb(96, 92, 70),
    );
    canvas.rect(
        x0 - 1,
        (at.1 + 1.2 * unit).ceil() as i32,
        x1 + 1,
        (at.1 + 1.2 * unit).ceil() as i32 + 1,
        IRON,
    );
}

// * the lantern of such a lamp when it is lit
pub fn lamp_lit(canvas: &mut Canvas, at: (f32, f32), unit: f32, alpha: f32) {
    let half = (0.9 * unit).max(0.5);
    let (x0, x1) = (
        (at.0 - half).round() as i32,
        (at.0 + half).round().max(at.0.round() + 1.0) as i32,
    );
    for y in (at.1 - 1.3 * unit) as i32..(at.1 + 1.2 * unit).ceil() as i32 {
        for x in x0..x1 {
            canvas.blend(x, y, Rgb(255, 232, 160), alpha);
        }
    }
}
