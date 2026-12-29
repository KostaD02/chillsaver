// * the near quay, painted once in daylight colors: flagstones, crates, bollards, lamp post and a bough
use super::{Place, layout};
use crate::canvas::Canvas;
use crate::kit::flora::{BARK, CANOPY, IVY, foliage, vine};
use crate::kit::light::contact;
use crate::kit::props::{self, DEAL};
use crate::util::{Rgb, at, fbm, random, random2};

const FLAG: [Rgb; 5] = [
    Rgb(40, 46, 52),
    Rgb(62, 68, 70),
    Rgb(86, 90, 86),
    Rgb(112, 114, 104),
    Rgb(142, 142, 126),
];
const SNOWED: [Rgb; 5] = [
    Rgb(124, 144, 174),
    Rgb(150, 170, 198),
    Rgb(176, 194, 218),
    Rgb(200, 214, 232),
    Rgb(226, 234, 244),
];
const IRON: [Rgb; 3] = [Rgb(18, 20, 26), Rgb(34, 38, 46), Rgb(76, 86, 96)];

// * the lamp post, in units from its foot: where the glass of its lantern begins and ends
const GLASS: (f32, f32) = (33.0, 39.0);

impl Place {
    // * the glass of the lantern on the near lamp post: left, top, right, bottom, in pixels
    pub fn lantern(&self) -> (i32, i32, i32, i32) {
        let (x, y) = self.lamp;
        let unit = self.unit;
        (
            (x - 2.0 * unit).round() as i32,
            (y - GLASS.1 * unit) as i32,
            (x + 2.0 * unit).round().max(x.round() + 1.0) as i32,
            (y - GLASS.0 * unit).ceil() as i32,
        )
    }

    // * the foot of the crates: the left end of the lowest one, and the row they stand on
    pub fn stack(&self) -> (f32, f32) {
        (self.width * layout::STACK.0, self.quay + layout::STACK.1 * self.unit)
    }

    // * the top of the highest crate, where a cat can sit
    pub fn perch(&self) -> (f32, f32) {
        let (x, y) = self.stack();
        (x + 8.0 * self.unit, y - 18.0 * self.unit)
    }

    // * the iron bollards along the edge: the middle of each, and the row it stands on
    pub fn bollards(&self) -> Vec<(f32, f32)> {
        let unit = self.unit;
        let mut out = vec![(self.basin_end + 6.0 * unit, self.quay + 2.6 * unit)];
        for share in [0.1, 0.6, 0.92] {
            let x = self.width * share;
            out.push((x, self.edge(x) + 2.6 * unit));
        }
        out
    }
}

// * the stones of the quay: a coping along the water, and flags behind it that grow toward the viewer
pub fn paving(canvas: &mut Canvas, place: &Place, edge: &[i32], snowy: bool) {
    let unit = place.unit;
    let palette = if snowy { SNOWED } else { FLAG };
    let first = edge.iter().copied().min().unwrap_or(canvas.height);
    for y in first..canvas.height {
        for x in 0..canvas.width {
            let below = (y - edge[x as usize]) as f32 / unit;
            if below < 0.0 {
                continue;
            }
            // the coping turns the corner of the basin and runs down its side
            let side = (x as f32 - place.basin_end) / unit;
            let turn = (0.0..2.8).contains(&side) && (y as f32) < place.basin + 2.8 * unit;
            let color = if below < 2.8 || turn {
                let along = if turn && below >= 2.8 {
                    y as f32 / unit
                } else {
                    x as f32 / unit
                };
                if (along / 9.0).fract() < 0.07 {
                    palette[1]
                } else if below < 0.9 || (turn && side < 0.9) {
                    palette[4]
                } else {
                    palette[3]
                }
            } else if below < 3.5 {
                palette[0]
            } else {
                // courses run across, each deeper than the one behind it
                let depth = ((y as f32 - place.quay) / unit - 3.5).max(0.0);
                let value = (1.0 + depth / 9.0).ln() * 4.6;
                let (course, share) = (value.floor(), value.fract());
                let tall = 9.0 / 4.6 * (1.0 + depth / 9.0);
                // the flags of a course are as long as the course is deep
                let long = 9.0 + 5.0 * course;
                let along = (x as f32 - place.width * 0.5) / unit / long + random(course as u32 + 4100) + 64.0;
                let joint = share * tall * unit < 1.0 || along.fract() * long * unit < 1.0;
                let stone = random2(at(along as i32, course as i32), 4101);
                let worn = fbm(x as f32 / (26.0 * unit), y as f32 / (9.0 * unit), 4102);
                let fine = random2(at(x, y), 4103);
                let mut tone = 1.5 + 1.3 * stone + (worn - 0.5) * 2.2 + (fine - 0.5) * 0.5;
                if joint {
                    tone = if snowy { tone - 0.8 } else { 0.2 };
                }
                palette[(tone.clamp(0.0, 4.0) + 0.3) as usize]
            };
            canvas.set(x, y, color);
        }
    }
}

// * shadows under what stands on the quay; painted before the things themselves
pub fn shadows(canvas: &mut Canvas, place: &Place, lamps: bool) {
    let unit = place.unit;
    let (stack_x, stack_y) = place.stack();
    contact(canvas, stack_x + 15.0 * unit, stack_y + 0.5 * unit, 19.0 * unit, unit);
    for (x, y) in place.bollards() {
        contact(canvas, x, y + 0.3 * unit, 3.4 * unit, unit);
    }
    if lamps {
        contact(canvas, place.lamp.0, place.lamp.1 + 0.4 * unit, 5.0 * unit, unit);
    }
}

// * the cargo on the quay: three cases, a barrel and a coil of rope
pub fn cargo(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let (stack_x, stack_y) = place.stack();
    props::case(canvas, (stack_x, stack_y), (15.0, 10.0), unit, 4201);
    props::case(
        canvas,
        (stack_x + 2.5 * unit, stack_y - 8.3 * unit),
        (11.0, 9.7),
        unit,
        4202,
    );
    props::case(
        canvas,
        (stack_x + 14.0 * unit, stack_y + 1.5 * unit),
        (10.5, 8.6),
        unit,
        4203,
    );
    // the barrel: bulging staves and four iron hoops
    let (barrel_x, barrel_y) = (stack_x + 29.5 * unit, stack_y + 0.6 * unit);
    for y in (barrel_y - 12.6 * unit) as i32..barrel_y as i32 {
        for x in (barrel_x - 5.0 * unit) as i32..=(barrel_x + 5.0 * unit) as i32 {
            let (ux, uy) = ((x as f32 + 0.5 - barrel_x) / unit, (barrel_y - y as f32 - 0.5) / unit);
            let half = 4.5 * (0.84 + 0.16 * (1.0 - (uy / 6.3 - 1.0).powi(2)));
            let side = ux / half;
            if side.abs() > 1.0 {
                continue;
            }
            let hoop = [1.5f32, 4.2, 8.4, 11.1].iter().any(|hoop_y| (uy - hoop_y).abs() < 0.55);
            let color = if uy > 11.9 {
                DEAL[4]
            } else if hoop {
                IRON[if side < -0.2 { 2 } else { 1 }]
            } else if (side.asin() * 2.4 + 8.0).fract() < 0.14 {
                DEAL[0]
            } else {
                DEAL[(2.9 - side * 1.6).clamp(1.0, 4.0) as usize]
            };
            canvas.set(x, y, color);
        }
    }
    // the coil of rope
    let (rope_x, rope_y) = (stack_x - 6.5 * unit, stack_y + 2.5 * unit);
    canvas.ellipse(rope_x, rope_y, 4.6 * unit, 1.9 * unit, Rgb(120, 104, 74), 1.0);
    canvas.ellipse(
        rope_x,
        rope_y - 0.7 * unit,
        4.2 * unit,
        1.5 * unit,
        Rgb(176, 156, 112),
        1.0,
    );
    canvas.ellipse(
        rope_x,
        rope_y - 0.7 * unit,
        2.4 * unit,
        0.8 * unit,
        Rgb(104, 90, 64),
        1.0,
    );
    canvas.ellipse(
        rope_x,
        rope_y - 0.9 * unit,
        1.2 * unit,
        0.4 * unit,
        Rgb(44, 40, 36),
        1.0,
    );
}

// * iron bollards to tie up to: a stem and a broad cap
pub fn bollards(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    for (post, base) in place.bollards() {
        for y in (base - 5.4 * unit) as i32..base as i32 {
            let up = (base - y as f32 - 0.5) / unit;
            let half = if up > 3.8 {
                2.1
            } else if up < 0.9 {
                1.9
            } else {
                1.3
            } * unit;
            for x in (post - half).round() as i32..(post + half).round().max(post.round() + 1.0) as i32 {
                let side = (x as f32 + 0.5 - post) / half.max(0.5);
                canvas.set(
                    x,
                    y,
                    IRON[if side < -0.3 || up > 4.8 {
                        2
                    } else {
                        (side < 0.4) as usize
                    }],
                );
            }
        }
    }
}

// * the lamp post: a stone foot, an iron stem with a ladder bar, and the lantern
pub fn lamp_post(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let (center_x, base) = place.lamp;
    let lantern = place.lantern();
    let roof = GLASS.1 + 1.3;
    for y in (base - (roof + 6.0) * unit) as i32..base.ceil() as i32 {
        for x in (center_x - 6.0 * unit) as i32..=(center_x + 6.0 * unit) as i32 {
            let (ux, uy) = ((x as f32 + 0.5 - center_x) / unit, (base - y as f32 - 0.5) / unit);
            let away = ux.abs();
            let lit = ux < -0.15;
            let color = if uy < 2.6 {
                if away > 3.8 {
                    continue;
                }
                FLAG[if uy > 1.9 { 4 } else { 2 + lit as usize }]
            } else if uy < 5.4 {
                if away > 2.7 - (uy - 2.6) * 0.55 {
                    continue;
                }
                IRON[1 + lit as usize]
            } else if (GLASS.0..=GLASS.1).contains(&uy) {
                // the glass has an iron bar down each edge
                if x < lantern.0 - 1 || x > lantern.2 {
                    continue;
                }
                if x < lantern.0 || x >= lantern.2 {
                    IRON[0]
                } else {
                    Rgb(96, 92, 70)
                }
            } else if (GLASS.1..roof).contains(&uy) {
                if away > 3.5 {
                    continue;
                }
                IRON[1 + lit as usize]
            } else if uy >= roof {
                // a pointed cap with a spike on it
                let spike = if uy < roof + 5.0 { 0.45 } else { 0.0 };
                if away > (2.9 * (1.0 - (uy - roof) / 2.8)).max(spike) {
                    continue;
                }
                IRON[1]
            } else if (GLASS.0 - 1.1..GLASS.0).contains(&uy) {
                if away > 2.5 {
                    continue;
                }
                IRON[1]
            } else if (28.6..29.5).contains(&uy) && away < 4.6 {
                IRON[1]
            } else if [11.0f32, 27.0].iter().any(|bar_y| (uy - bar_y).abs() < 0.55) && away < 1.6 {
                IRON[2]
            } else if away <= 0.95 {
                IRON[if ux < -0.25 { 2 } else { 1 }]
            } else {
                continue;
            };
            canvas.set(x, y, color);
        }
    }
}

// * half a barrel with flowers in it, beside the lamp
pub fn tub(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let (middle, base) = (place.lamp.0 + 15.0 * unit, place.lamp.1 + 3.0 * unit);
    foliage(
        canvas,
        (middle, base - 6.8 * unit),
        (5.2 * unit, 3.0 * unit),
        unit,
        4301,
        &IVY,
    );
    for i in 0..9u32 {
        let (flower_x, flower_y) = (
            middle + (random(i + 4310) - 0.5) * 9.0 * unit,
            base - (6.0 + 3.6 * random(i + 4320)) * unit,
        );
        let color = [Rgb(206, 70, 62), Rgb(232, 196, 92), Rgb(226, 140, 170)][i as usize % 3];
        let size = (0.9 * unit).max(1.0) as i32;
        canvas.rect(
            flower_x as i32,
            flower_y as i32,
            flower_x as i32 + size,
            flower_y as i32 + size,
            color,
        );
    }
    for y in (base - 5.2 * unit) as i32..base as i32 {
        let up = (base - y as f32 - 0.5) / unit;
        let half = (3.6 + up * 0.16) * unit;
        for x in (middle - half) as i32..=(middle + half) as i32 {
            let side = (x as f32 + 0.5 - middle) / half;
            let hoop = (up - 1.2).abs() < 0.5 || (up - 4.2).abs() < 0.5;
            canvas.set(
                x,
                y,
                if hoop {
                    IRON[if side < -0.2 { 2 } else { 1 }]
                } else {
                    DEAL[(2.9 - side * 1.5).clamp(1.0, 4.0) as usize]
                },
            );
        }
    }
}

// * a bough of a tree that stands out of the picture to the left, with leaves and a few trailing strands
pub fn bough(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    // two branches, in units: the row it comes in at, its reach, its sag and how stout it is
    let branches = [(11.0f32, 58.0f32, 7.0f32, 2.6f32), (24.0, 30.0, -5.0, 1.7)];
    for (row, reach, sag, stout) in branches {
        for step in 0..(reach * unit) as i32 {
            let along = step as f32 / (reach * unit);
            let middle = (row + sag * along * along) * unit + (along * 9.0).sin() * 0.8 * unit;
            let half = (stout * (1.0 - 0.85 * along) * unit).max(0.5);
            for y in (middle - half) as i32..=(middle + half) as i32 {
                let across = (y as f32 + 0.5 - middle) / half;
                canvas.set(
                    step,
                    y,
                    BARK[if across < -0.3 { 3 } else { (across < 0.4) as usize + 1 }],
                );
            }
        }
    }
    // leaves: across and down in units, and how big the clump is
    let mut clumps: Vec<(f32, f32, f32)> = Vec::new();
    for i in 0..22u32 {
        let roll = |j: u32| random(i * 5 + j + 4400);
        // most hang close to the corner
        let along = roll(0) * roll(0);
        clumps.push((
            along * 62.0,
            (3.0 + roll(1) * (26.0 - 20.0 * along) + along * 12.0),
            5.0 + 5.5 * roll(2) * (1.0 - 0.5 * along),
        ));
    }
    clumps.sort_by(|first, second| second.1.total_cmp(&first.1));
    for (i, &(x, y, radius)) in clumps.iter().enumerate() {
        if i % 4 == 0 {
            vine(
                canvas,
                (x + radius * 0.3) * unit,
                (y + radius * 0.3) * unit,
                (5.0 + 9.0 * random(i as u32 + 4480)) * unit,
                unit,
                0.12,
                &CANOPY,
            );
        }
    }
    for (i, &(x, y, radius)) in clumps.iter().enumerate() {
        foliage(
            canvas,
            (x * unit, y * unit),
            (radius * 1.3 * unit, radius * 0.72 * unit),
            unit,
            4450 + i as u32 * 7,
            &CANOPY,
        );
    }
}
