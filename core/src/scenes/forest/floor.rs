// * the forest floor and what lies and grows on it, painted once in daylight colors
use super::wood::{DAMP, old_bark};
use super::{Place, layout};
use crate::canvas::{Canvas, quantize};
use crate::kit::flora;
use crate::kit::flora::{BARK, IVY, MOSS};
use crate::kit::stone::{pebble, rock, tone};
use crate::util::{FbmRow, NoiseRow, Rgb, at, fbm, noise, random, random2, smooth};
use std::f32::consts::{PI, TAU};

const GREEN: [Rgb; 5] = [
    Rgb(22, 42, 30),
    Rgb(36, 62, 34),
    Rgb(56, 86, 40),
    Rgb(84, 114, 48),
    Rgb(124, 150, 62),
];
const LITTER: [Rgb; 5] = [
    Rgb(34, 28, 24),
    Rgb(58, 44, 30),
    Rgb(86, 64, 38),
    Rgb(116, 88, 50),
    Rgb(150, 118, 66),
];
const FALLEN: [Rgb; 5] = [
    Rgb(60, 30, 20),
    Rgb(104, 52, 24),
    Rgb(150, 84, 30),
    Rgb(196, 124, 44),
    Rgb(232, 172, 72),
];
const SNOW: [Rgb; 5] = [
    Rgb(124, 144, 174),
    Rgb(140, 160, 190),
    Rgb(158, 178, 204),
    Rgb(176, 194, 218),
    Rgb(196, 212, 232),
];

// * the conditions the floor is painted for
pub struct Ground<'a> {
    pub snowy: bool,
    pub autumn: bool,
    // * where something shades the ground: its middle (x, y), and its radius each way
    pub shade: &'a [(f32, f32, f32, f32)],
}

// * moss and leaf litter, lightest in the glade; the stream bed has dark wet edges and a lip of moss
pub fn ground(canvas: &mut Canvas, place: &Place, ground: &Ground) {
    let unit = place.unit;
    let litter = if ground.autumn { FALLEN } else { LITTER };
    for y in place.floor.max(0)..canvas.height {
        let depth = place.depth(y as f32);
        // the grain is fine far off and coarse close by, and runs out from the middle
        let scale = 0.4 + 1.5 * depth;
        let down = y as f32 / (unit * scale);
        let (mut big, mut fine) = (FbmRow::new(down / 7.0, 701), NoiseRow::new(down / 1.1, 702));
        let mut fleck = NoiseRow::new(down / 5.0, 703);
        let (x0, x1) = place.span(y);
        for x in 0..canvas.width {
            let across = (x as f32 - place.middle) / (unit * scale) + 4000.0;
            let (big, fine, fleck) = (big.at(across / 26.0), fine.at(across / 2.6), fleck.at(across / 13.0));
            // units from the water's edge; negative in the bed itself
            let off = if x1 > x0 {
                (x0 - x).max(x + 1 - x1) as f32 / unit
            } else {
                f32::MAX
            };
            // the glade is bright; the corners under the great trees and the front are not
            let side = ((x as f32 - place.middle - 14.0 * unit) / (place.width * 0.5))
                .abs()
                .min(1.0);
            let sun = smooth(0.52, 0.66, fleck) * (1.0 - 0.7 * depth) * (1.0 - side);
            let lit = 3.0 - 1.5 * depth - 1.3 * side * side + 1.5 * sun;
            let level = |base: f32| (base + (big - 0.5) * 2.2 + (fine - 0.5) * 1.5).clamp(0.0, 4.0) as usize;
            let mossy = big + (fine - 0.5) * 0.3 + 0.22 * smooth(12.0, 2.0, off) > 0.5;
            let mut color = if ground.snowy {
                SNOW[level(lit + 0.4)]
            } else if mossy {
                GREEN[level(lit)]
            } else {
                litter[level(lit - 0.3)]
            };
            // fallen leaves, or a twig showing through the snow
            let speck = random2(at(x, y), 704);
            if ground.snowy {
                if speck < 0.012 {
                    color = LITTER[1];
                }
            } else if speck < if ground.autumn { 0.16 } else { 0.04 } {
                color = litter[3 + (speck * 997.0) as usize % 2];
            }
            if off < 0.0 {
                color = Rgb(16, 30, 32);
            } else if off < 1.2 {
                color = Rgb(20, 28, 28);
            } else if off < 3.6 + (fine - 0.5) * 3.0 {
                color = if ground.snowy { SNOW[4] } else { GREEN[level(lit + 0.9)] };
            }
            for &(shade_x, shade_y, radius_x, radius_y) in ground.shade {
                let far = ((x as f32 - shade_x) / radius_x).powi(2) + ((y as f32 - shade_y) / radius_y).powi(2);
                if far < 1.0 {
                    color = color.lerp(Rgb(8, 14, 18), quantize(1.0 - far, 3.0, x, y) * 0.6);
                }
            }
            canvas.set(x, y, color);
        }
    }
    if !place.brook {
        return;
    }
    // stones along the banks of the stream
    for i in 0..26u32 {
        let y = place.height * (layout::FLOOR + 0.1 + 0.34 * random(i + 710));
        let (middle, half) = place.brook(y);
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let scale = place.scale_at(y);
        let x = middle + side * (half + (1.5 + 5.0 * random(i + 720)) * scale);
        pebble(canvas, x, y, (1.0 + 1.6 * random(i + 730)) * scale, unit, i + 740);
    }
}

// * the ledge the stream falls over: a boulder either side, one that splits the fall, a few in the pool below
pub fn ledge(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let (top, foot) = place.fall();
    let drop = (foot - top) as f32;
    let (middle, half) = place.brook(foot as f32);
    let high = (drop * 0.62).max(3.0 * unit);
    for (side, wide, seed) in [(-1.0f32, 8.5f32, 751u32), (1.0, 7.0, 752)] {
        let x = middle + side * (half + wide * 0.5 * unit);
        rock(canvas, x, foot as f32 + 2.0 * unit, wide * unit, high, seed);
        rock(
            canvas,
            x + side * wide * 1.1 * unit,
            foot as f32 + 3.0 * unit,
            wide * 0.6 * unit,
            high * 0.6,
            seed + 5,
        );
    }
    rock(
        canvas,
        middle + half * 0.18,
        foot as f32 - drop * 0.1,
        (half * 0.26).max(1.0),
        high * 0.6,
        753,
    );
    for (row, across, radius, seed) in [
        (0.775f32, -0.55f32, 3.0f32, 761u32),
        (0.80, 0.5, 2.2, 762),
        (0.905, 0.62, 4.6, 763),
        (0.955, -0.5, 6.0, 764),
        (0.93, 0.1, 2.6, 765),
    ] {
        let y = place.height * row;
        let (middle, half) = place.brook(y);
        let scale = place.scale_at(y);
        rock(
            canvas,
            middle + across * half,
            y,
            radius * scale,
            radius * 0.55 * scale,
            seed,
        );
    }
}

// * a fallen beech across the stream: moss on its back, a stub or two, a sawn end on the left, orange fungi
pub fn log(canvas: &mut Canvas, place: &Place, snowy: bool) {
    let unit = place.unit;
    let [(from_x, from_y, from_radius), (to_x, to_y, to_radius)] = place.log();
    let steps = (to_x - from_x).abs().max(1.0) as i32;
    for i in 0..=steps {
        let along = i as f32 / steps as f32;
        let (x, radius) = (
            from_x + (to_x - from_x) * along,
            from_radius + (to_radius - from_radius) * along,
        );
        // it sags a little in the middle
        let middle = from_y + (to_y - from_y) * along - radius + (along * PI).sin() * 0.8 * unit;
        let moss = noise(i as f32 / (7.0 * unit), 771) * 0.9 - 0.75;
        for y in (middle - radius).round() as i32..=(middle + radius).round() as i32 {
            let across = ((y as f32 + 0.5 - middle) / radius).clamp(-1.0, 1.0);
            let mut color = old_bark(across * 0.8, i as f32 * 1.0 + 300.0, unit, x as i32, y);
            if !snowy
                && across < moss + (random2(at(x as i32, y), 772) - 0.5) * 0.3
                && let Some(tone) = BARK.iter().position(|bark| *bark == color)
            {
                color = DAMP[tone.min(3)];
            }
            // light along its back, shadow on the underside
            if across < -0.74 {
                color = if DAMP.contains(&color) { MOSS[2] } else { BARK[4] };
            } else if across > 0.62 {
                color = BARK[0];
            }
            canvas.set(x as i32, y, color);
        }
    }
    // the sawn end, turned a little toward the viewer
    let (end_x, end_y, radius) = (from_x, from_y - from_radius, from_radius);
    for y in (end_y - radius) as i32..=(end_y + radius) as i32 {
        for x in (end_x - radius * 0.55) as i32..=(end_x + radius * 0.55) as i32 {
            let distance = (((x as f32 + 0.5 - end_x) / (radius * 0.55)).powi(2)
                + ((y as f32 + 0.5 - end_y) / radius).powi(2))
            .sqrt();
            if distance <= 1.0 {
                let ring = ((distance * 3.2).fract() < 0.3) as usize;
                let wood = [Rgb(150, 118, 78), Rgb(118, 88, 56)][ring];
                canvas.set(x, y, if distance > 0.8 { BARK[1] } else { wood });
            }
        }
    }
    // the stubs of two boughs
    for (along, lean, long) in [(0.3f32, -0.35f32, 8.0f32), (0.72, 0.3, 5.5)] {
        let (x, radius) = (
            from_x + (to_x - from_x) * along,
            from_radius + (to_radius - from_radius) * along,
        );
        let y = from_y + (to_y - from_y) * along - radius * 1.7;
        canvas.line(
            x,
            y + radius * 0.4,
            x + lean * long * unit,
            y - long * unit * 0.8,
            radius * 0.34,
            radius * 0.2,
            BARK[2],
        );
        canvas.line(
            x + 0.6 * unit,
            y + radius * 0.4,
            x + lean * long * unit + 0.6 * unit,
            y - long * unit * 0.8,
            0.4,
            0.4,
            BARK[0],
        );
    }
    // fungi along its side
    for i in 0..9u32 {
        let along = 0.08 + 0.26 * random(i + 780) + if i > 4 { 0.5 } else { 0.0 };
        let (x, radius) = (
            from_x + (to_x - from_x) * along,
            from_radius + (to_radius - from_radius) * along,
        );
        let y = from_y + (to_y - from_y) * along - radius * (0.5 + 0.5 * random(i + 781));
        let cap = (0.5 * radius * (0.6 + 0.5 * random(i + 782))).max(1.0);
        canvas.rect(
            (x - cap) as i32,
            y as i32,
            (x + cap).ceil() as i32,
            (y + (cap * 0.7).max(1.0)).ceil() as i32,
            Rgb(232, 150, 60),
        );
        canvas.rect(
            (x - cap) as i32,
            y as i32,
            (x + cap).ceil() as i32,
            y as i32 + 1,
            Rgb(250, 214, 130),
        );
    }
}

// * the stone lantern, in units from the middle of its foot: half the width of the window, its bottom and top
const WINDOW: (f32, f32, f32) = (1.7, 15.6, 19.0);
// * the part the candle lights, bottom and top in units: the box and the shelf it stands on
pub const BOX: (f32, f32) = (12.6, 20.4);
// * the inside of the box, until the candle is lit
pub const DARK: Rgb = Rgb(18, 16, 20);

impl Place {
    // * the opening of the lantern, in pixels: left, top, right, bottom
    pub fn window(&self) -> (i32, i32, i32, i32) {
        let (x, y, scale) = self.lantern();
        (
            (x - WINDOW.0 * scale).round() as i32,
            (y - WINDOW.2 * scale).round() as i32,
            ((x + WINDOW.0 * scale).round() as i32).max((x - WINDOW.0 * scale).round() as i32 + 1),
            ((y - WINDOW.1 * scale).round() as i32).max((y - WINDOW.2 * scale).round() as i32 + 1),
        )
    }
}

// * an old mossy stone lantern: a foot, a post, a box for the candle with an opening, and a cap with a knob
pub fn lantern(canvas: &mut Canvas, place: &Place, snowy: bool) {
    let (center_x, base, scale) = place.lantern();
    let (x0, x1) = ((center_x - 9.0 * scale) as i32, (center_x + 9.0 * scale) as i32);
    for y in (base - 29.0 * scale) as i32..=(base + scale) as i32 {
        for x in x0..=x1 {
            let (ux, uy) = ((x as f32 + 0.5 - center_x) / scale, (base - y as f32 - 0.5) / scale);
            // each stone: half its width here, and how brightly its face is lit
            let cap = 7.6 - (uy - 20.4) * 1.2 + 1.2 * smooth(21.6, 20.4, uy);
            let (half, mut shade) = if uy < -0.6 {
                continue;
            } else if uy < 2.2 {
                (5.4, 2.4)
            } else if uy < 3.8 {
                (3.8, 2.9)
            } else if uy < 12.6 {
                (2.0 + 0.5 * ((uy - 3.8) / 8.8 * PI).sin(), 3.0)
            } else if uy < 14.2 {
                (4.8, 3.3)
            } else if uy < 20.4 {
                (3.6, 2.8)
            } else if uy < 25.0 {
                (cap, 2.6)
            } else {
                let knob = 1.0 - ((uy - 26.3) / 1.5).powi(2);
                if knob <= 0.0 {
                    continue;
                }
                (1.5 * knob.sqrt(), 3.2)
            };
            if ux.abs() > half {
                continue;
            }
            // lit from the right, dark under every ledge, bright along every top edge
            shade += ux / half * 1.1 + (random2(at((ux * 1.3) as i32, (uy * 1.3) as i32), 791) - 0.5) * 1.1;
            for (ledge, deep) in [(12.6, 1.0), (20.4, 1.3), (2.2, 0.6)] {
                if uy < ledge && uy > ledge - deep {
                    shade -= 1.6;
                }
            }
            for top in [2.2, 3.8, 14.2, 25.0] {
                if uy < top && uy > top - 0.7 {
                    shade += 1.1;
                }
            }
            let window = ux.abs() < WINDOW.0 && uy > WINDOW.1 && uy < WINDOW.2;
            let green = fbm(ux / 3.4 + 9.0, uy / 3.0, 792) - ux * 0.03 + if uy > 20.4 { 0.12 } else { 0.0 };
            let color = if window {
                DARK
            } else if !snowy && green > 0.6 {
                MOSS[(shade - 1.0).clamp(0.0, 3.0) as usize]
            } else {
                tone(shade, x, y)
            };
            canvas.set(x, y, color);
        }
    }
}

// * a ring of red toadstools between the roots and the stream, and brown ones in twos and threes elsewhere
pub fn mushrooms(canvas: &mut Canvas, place: &Place) {
    let red = [Rgb(120, 24, 26), Rgb(190, 40, 34), Rgb(234, 78, 54)];
    let brown = [Rgb(74, 46, 30), Rgb(124, 82, 46), Rgb(172, 126, 72)];
    let ((off, row), (radius_x, radius_y)) = layout::RING;
    let (center_x, center_y) = place.at((off, row));
    let scale = place.scale_at(center_y);
    let mut ring: Vec<(f32, f32, f32)> = (0..11u32)
        .map(|i| {
            let angle = (i as f32 + 0.5 * random(i + 800)) / 11.0 * TAU;
            (
                center_x + angle.cos() * radius_x * scale,
                center_y + angle.sin() * radius_y * scale,
                (1.7 + 1.5 * random(i + 810)) * scale,
            )
        })
        .collect();
    ring.sort_by(|first, second| first.1.total_cmp(&second.1));
    for (x, y, radius) in ring {
        flora::toadstool(canvas, x, y, radius, &red, true);
    }
    for (i, (off, row)) in [
        (-132.0f32, 0.83f32),
        (60.0, 0.92),
        (118.0, 0.85),
        (-36.0, 0.80),
        (22.0, 0.70),
    ]
    .into_iter()
    .enumerate()
    {
        let (x, y) = place.at((off, row));
        if place.wet(x as i32, y as i32) {
            continue;
        }
        let scale = place.scale_at(y);
        for j in 0..3u32 {
            let i = i as u32 * 3 + j;
            flora::toadstool(
                canvas,
                x + (j as f32 * 4.0 - 4.0 + random(i + 820) * 2.0) * scale,
                y + random(i + 830) * 2.0 * scale,
                (1.5 + 1.6 * random(i + 840)) * scale,
                &brown,
                false,
            );
        }
    }
}

// * bluebells in drifts, and wood anemones dotted among them
pub fn bluebells(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    for (patch, (off, row, wide)) in layout::BLUEBELLS.into_iter().enumerate() {
        let (center_x, center_y) = place.at((off, row));
        let scale = place.scale_at(center_y);
        // a flower is at least one pixel, so a small picture gets fewer of them
        let room = (scale / 0.7).powi(2).min(1.0);
        for i in 0..(wide * 1.5 * room) as u32 {
            let roll = |j: u32| random2(patch as u32 * 512 + i, 850 + j);
            let angle = roll(0) * TAU;
            let distance = roll(1).sqrt();
            let (x, y) = (
                center_x + angle.cos() * distance * wide * scale,
                center_y + angle.sin() * distance * wide * 0.24 * scale,
            );
            if place.wet(x as i32, y as i32)
                || place.wet((x + 2.0 * unit) as i32, y as i32)
                || y < place.floor as f32 + 2.0
            {
                continue;
            }
            let tall = ((2.4 + 2.0 * roll(2)) * scale).max(2.0) as i32;
            let dot = (0.9 * scale).round().max(1.0) as i32;
            let (x, y) = (x as i32, y as i32);
            if roll(3) < 0.2 {
                // an anemone: a white star close to the ground
                canvas.rect(x, y - dot, x + dot, y, Rgb(240, 240, 232));
                if dot > 1 {
                    canvas.rect(x - dot, y - dot, x + dot * 2, y - dot + 1, Rgb(240, 240, 232));
                    canvas.set(x, y - dot, Rgb(236, 204, 96));
                }
                continue;
            }
            canvas.rect(x, y - tall, x + 1, y, MOSS[1]);
            // the bells hang to one side of the stem
            let lean = if roll(4) < 0.5 { 1 } else { -1 };
            canvas.rect(x, y - tall - dot, x + dot, y - tall, Rgb(150, 160, 240));
            canvas.rect(
                x + lean * dot,
                y - tall,
                x + lean * dot + dot,
                y - tall + dot,
                Rgb(96, 108, 214),
            );
        }
    }
}

// * ferns: along both banks of the stream, at the feet of the great trees, and by the lantern
pub fn ferns(canvas: &mut Canvas, place: &Place, far: bool) {
    let mut spots: Vec<(f32, f32, f32)> = Vec::new();
    for i in 0..18u32 {
        let roll = |j: u32| random2(i, 860 + j);
        let y = place.height * (layout::FLOOR + 0.07 + 0.37 * (i as f32 + roll(0)) / 18.0);
        let (middle, half) = place.brook(y);
        let scale = place.scale_at(y);
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        spots.push((
            middle + side * (half + (5.0 + 16.0 * roll(1) * roll(1)) * scale),
            y,
            9.0 + 6.0 * roll(2),
        ));
    }
    for (which, offsets) in [[-1.5f32, 1.9, 2.8], [1.4, -2.0, -3.0]].into_iter().enumerate() {
        let tree = place.great(which);
        for (j, off) in offsets.into_iter().enumerate() {
            let y = tree.base - (2.0 + 5.0 * j as f32) * place.unit * if j == 0 { -0.6 } else { 1.0 };
            spots.push((tree.x + off * tree.half, y, 12.0 + 3.0 * j as f32));
        }
    }
    let (lantern_x, lantern_y, lantern_scale) = place.lantern();
    spots.push((lantern_x + 11.0 * lantern_scale, lantern_y + 2.0 * lantern_scale, 11.0));
    spots.push((lantern_x - 9.0 * lantern_scale, lantern_y - 1.0 * lantern_scale, 8.0));
    spots.sort_by(|first, second| first.1.total_cmp(&second.1));
    let split = place.height * 0.8;
    for (i, (x, y, size)) in spots.into_iter().enumerate() {
        if (y < split) != far || place.wet(x as i32, y as i32) {
            continue;
        }
        flora::fern(canvas, (x, y), size * place.scale_at(y), 870 + i as u32 * 3, &IVY);
    }
}
