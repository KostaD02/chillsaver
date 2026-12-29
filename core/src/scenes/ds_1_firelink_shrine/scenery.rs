// * everything at the shrine that stands still, painted once in daylight colors; the layer it goes into sets its depth
use super::Place;
use super::layout;
use crate::canvas::{Canvas, quantize};
use crate::kit::flora::{IVY, MOSS, Wood, bark, foliage, tuft};
use crate::kit::light::contact;
use crate::kit::stone::{Arch, STONE, Wall, slab, tone};
use crate::kit::winter;
use crate::util::{FbmRow, NoiseRow, Rgb, at, fbm, noise, noise2, random, random2, smooth};
use std::collections::BTreeSet;
use std::f32::consts::{PI, TAU};

// * the top of the ruins at this column, in pixels, stepped to whole courses of stone
pub fn crest(place: &Place, x: i32) -> i32 {
    let course = Wall::block(place.unit);
    let across = x as f32 / place.width;
    let mut run = layout::CREST[0];
    for knot in layout::CREST {
        if across >= knot.0 {
            run = knot;
        }
    }
    // one jag per stone, so the top breaks along the joints
    let step = x.div_euclid((course * 3 / 2).max(1));
    let mut down = run.1 + run.2 * (noise(step as f32 * 0.5, 51) - 0.3);
    // battlements along the high stretch in the middle
    if (0.372..0.474).contains(&across) {
        let merlon = (across - 0.372) * place.width / (7.4 * place.unit);
        down += if merlon.rem_euclid(2.0) < 1.0 { 0.0 } else { 0.026 };
    }
    ((place.height * down) as i32).div_euclid(course) * course
}

// * one of the openings in the wall
pub fn hole(place: &Place, i: usize) -> Arch {
    let (across, top, half, foot) = layout::HOLES[i];
    Arch {
        x: across * place.width,
        top: top * place.height,
        half: half * place.height,
        foot: foot * place.height,
    }
}

pub fn blind(place: &Place) -> Arch {
    let (across, top, half, foot) = layout::BLIND;
    Arch {
        x: across * place.width,
        top: top * place.height,
        half: half * place.height,
        foot: foot * place.height,
    }
}

// * small bricks in courses, for the far buildings; `side` turns the face toward the light
fn brick(x: i32, y: i32, unit: f32, side: f32, palette: &[Rgb; 5]) -> Rgb {
    let course = (2.2 * unit).max(2.0) as i32;
    let row = y.div_euclid(course);
    let joint = y.rem_euclid(course) == 0 || (x + (row & 1) * course).rem_euclid(course * 3) == 0;
    let shade = 1.6 + 1.5 * random2(at(x.div_euclid(course * 3), row), 76) + side * 1.3;
    let color = palette[(shade.clamp(0.0, 4.0)) as usize];
    if joint { color.scale(0.84) } else { color }
}

const FAR: [Rgb; 5] = [
    Rgb(26, 48, 72),
    Rgb(40, 66, 94),
    Rgb(58, 88, 118),
    Rgb(80, 112, 142),
    Rgb(112, 146, 174),
];

// * the row a broken wall top reaches at this column; it steps by whole courses
fn broken(place: &Place, x: i32, base: f32, deep: f32, seed: u32) -> f32 {
    let course = 3.2 * place.unit;
    let wide = (x as f32 / (8.0 * place.unit)).floor() as u32;
    // long runs at one height, some stretches bitten deeper
    let bite = random2(wide, seed) * 0.7 + random2(wide / 3, seed + 1) * 0.6 + random2(wide / 7, seed + 2) * 0.5;
    base * place.height + (bite * deep * place.height / course).floor() * course
}

// * the far cathedral: a broken bell tower with one pinnacle left, a gable on one side and an aisle on the other
pub fn spire(canvas: &mut Canvas, place: &Place) {
    let (height, unit) = (place.height, place.unit);
    let center_x = layout::SPIRE * place.width;
    let foot = place.ground as f32;
    let half_width = 0.094 * height;
    let ragged = |x: i32, base: f32, deep: f32, seed: u32| broken(place, x, base, deep, seed);

    // the gable of the nave, to the left and lower
    for x in (center_x - half_width * 2.5) as i32..=(center_x - half_width * 0.7) as i32 {
        let along = (x as f32 - center_x + half_width * 2.5) / (half_width * 1.8);
        let pitch = height * 0.286 - (1.0 - (along * 2.0 - 1.0).abs()) * height * 0.086;
        let top = pitch.max(ragged(x, 0.168, 0.03, 60));
        for y in top as i32..foot as i32 {
            canvas.set(x, y, brick(x, y, unit, 0.6 - along * 1.2, &FAR));
        }
    }
    // the aisle on the other side, lower still
    for x in (center_x + half_width * 0.7) as i32..=(center_x + half_width * 2.8) as i32 {
        let along = (x as f32 - center_x - half_width * 0.7) / (half_width * 2.1);
        let top = ragged(x, 0.268 + 0.03 * along, 0.022, 62);
        for y in top as i32..foot as i32 {
            canvas.set(x, y, brick(x, y, unit, 0.4 - along, &FAR));
        }
        for y in top as i32..(top + 1.6 * unit) as i32 {
            canvas.set(x, y, FAR[4]);
        }
    }

    // two stories of open arches
    let lights: Vec<Arch> = [(0.115f32, 0.060f32), (0.240, 0.075)]
        .into_iter()
        .flat_map(|(top, tall)| {
            [-0.42f32, 0.42].map(|offset| Arch {
                x: center_x + offset * half_width,
                top: height * top,
                half: height * 0.022,
                foot: height * (top + tall),
            })
        })
        .collect();

    // the tower, with buttresses at its corners and no roof
    for x in (center_x - half_width) as i32..=(center_x + half_width) as i32 {
        let side = (x as f32 - center_x) / half_width;
        for y in ragged(x, 0.086, 0.030, 64) as i32..foot as i32 {
            // left unpainted, so whatever is behind the tower shows through
            if lights.iter().any(|arch| arch.holds(x as f32, y as f32, 0.0)) {
                continue;
            }
            let rib = if side.abs() > 0.74 { 0.9 } else { 0.0 };
            let mut color = brick(x, y, unit, -side * 1.3 + rib - 0.3, &FAR);
            // the cut stones round each arch are paler than the wall
            if lights.iter().any(|arch| arch.holds(x as f32, y as f32, 1.6 * unit)) {
                color = color.lerp(FAR[3], 0.5);
            }
            canvas.set(x, y, color);
        }
        for y in (height * 0.206) as i32..(height * 0.206 + 1.8 * unit) as i32 {
            canvas.set(x, y, FAR[4]);
        }
    }
    // one pinnacle left on the near corner
    for x in (center_x + half_width * 0.3) as i32..=(center_x + half_width * 0.86) as i32 {
        let side = (x as f32 - center_x - half_width * 0.58) / (half_width * 0.28);
        let spike = height * 0.028 + side.abs() * height * 0.030;
        // it runs down to what is left of the tower, so it never floats
        let meet = ragged(x, 0.086, 0.030, 64) + 2.0 * unit;
        for y in spike.max(ragged(x, 0.04, 0.012, 66)) as i32..meet as i32 {
            canvas.set(x, y, brick(x, y, unit, -side * 0.5 - 0.5, &FAR));
        }
    }
}

// * the middle of the nest's rim, where the eggs lie and the raven lands
pub fn nest_rim(place: &Place) -> (f32, f32) {
    let center_x = layout::SPIRE * place.width - 0.094 * place.height * 0.45;
    let half = 7.0 * place.unit;
    // it rests on the highest stone under it
    let rest = ((center_x - half * 0.6) as i32..=(center_x + half * 0.6) as i32)
        .map(|x| broken(place, x, 0.086, 0.030, 64))
        .fold(f32::MAX, f32::min);
    (center_x, rest - 3.6 * place.unit)
}

// * a crow's nest on the broken top of the tower, with two eggs in it
pub fn nest(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let half = 7.0 * unit;
    let (center_x, rim) = nest_rim(place);
    let rest = rim + 3.6 * unit;
    let twigs = [Rgb(46, 32, 24), Rgb(86, 60, 38), Rgb(128, 94, 56), Rgb(166, 130, 80)];

    // the eggs first, so the near side of the bowl hides their feet
    for (dx, lift) in [(-2.1f32, 0.0f32), (1.9, 0.5)] {
        let (x, y) = (center_x + dx * unit, rim - (0.9 + lift) * unit);
        canvas.ellipse(x, y, 2.4 * unit, 2.9 * unit, Rgb(28, 30, 30), 1.0);
        canvas.ellipse(x, y, 1.8 * unit, 2.3 * unit, Rgb(120, 160, 156), 1.0);
        canvas.ellipse(
            x - 0.3 * unit,
            y - 0.4 * unit,
            1.3 * unit,
            1.7 * unit,
            Rgb(188, 220, 208),
            1.0,
        );
        canvas.set((x + 0.5 * unit) as i32, (y - 0.2 * unit) as i32, Rgb(70, 90, 80));
    }
    // the bowl, rounded underneath
    for y in rim as i32..=(rest + unit) as i32 {
        let down = ((y as f32 - rim) / (rest + unit - rim)).clamp(0.0, 1.0);
        let wide = half * (1.0 - 0.45 * down * down);
        for x in (center_x - wide) as i32..=(center_x + wide) as i32 {
            let roll = random2((x as f32 / (2.0 * unit)) as u32 + y as u32 * 3, y as u32);
            canvas.set(x, y, twigs[(roll * 2.4) as usize]);
        }
    }
    // sticks round it, their ends poking out past the rim
    for i in 0..22u32 {
        let x = center_x + (random(i + 7100) - 0.5) * half * 1.9;
        let y = rim + random(i + 7101) * (rest - rim);
        let (long, tilt) = (
            (2.5 + 3.5 * random(i + 7102)) * unit,
            (random(i + 7103) - 0.5) * 3.2 * unit,
        );
        let color = twigs[1 + (i % 3) as usize];
        canvas.line(x - long, y - tilt, x + long, y + tilt, 0.5, 0.5, color);
    }
}

const ROCK: [Rgb; 6] = [
    Rgb(14, 26, 36),
    Rgb(24, 40, 52),
    Rgb(36, 56, 68),
    Rgb(52, 74, 86),
    Rgb(74, 98, 108),
    Rgb(102, 128, 134),
];

// * the cliff on the right of the picture: rounded masses of rock, lit from the upper left
pub fn cliff(canvas: &mut Canvas, place: &Place) {
    let (width, height, unit) = (place.width, place.height, place.unit);
    let x0 = layout::CLIFF * width;
    // the size of one rounded mass of rock
    let (cell_width, cell_height) = (23.0 * unit, 29.0 * unit);
    for x in x0 as i32 - (18.0 * unit) as i32..canvas.width {
        let xf = x as f32;
        // the face leans out as it rises, and its edge wanders
        let lean = (1.0 - (xf - x0) / (width - x0).max(1.0)).clamp(0.0, 1.0);
        for y in 0..(height * 0.60) as i32 {
            let yf = y as f32;
            let edge =
                x0 - height * 0.05 * (1.0 - yf / (height * 0.60)) + (noise(yf / (9.0 * unit), 130) - 0.5) * 12.0 * unit;
            let foot = height * 0.555 + (noise(xf / (13.0 * unit), 131) - 0.5) * height * 0.06;
            if xf < edge || yf > foot {
                continue;
            }
            // find the mass this pixel belongs to, and how near it is to the seam with the next one
            let (grid_x, grid_y) = (xf / cell_width, yf / cell_height);
            let (mut closest, mut second) = (9.0e9f32, 9.0e9f32);
            let (mut near, mut seed) = ((0.0, 0.0), 0u32);
            for offset_y in -1..=1i32 {
                for offset_x in -1..=1i32 {
                    let (cell_x, cell_y) = (grid_x.floor() + offset_x as f32, grid_y.floor() + offset_y as f32);
                    let hash = at(cell_x as i32, cell_y as i32);
                    // each row of masses is shifted sideways from the one under it, so the stack leans
                    let center_x = cell_x + 0.5 + (random2(hash, 140) - 0.5) * 0.74 + cell_y * 0.2;
                    let center_y = cell_y + 0.5 + (random2(hash, 141) - 0.5) * 0.62;
                    let distance = ((grid_x - center_x).powi(2) + (grid_y - center_y).powi(2) * 1.45).sqrt();
                    if distance < closest {
                        second = closest;
                        (closest, near, seed) = (distance, (center_x, center_y), hash);
                    } else if distance < second {
                        second = distance;
                    }
                }
            }
            let grain = noise2(xf / (3.4 * unit), yf / (2.2 * unit), 133);
            // each mass has its own tone, lit on top and dark underneath
            let mut shade = 2.3 + (random2(seed, 142) - 0.5) * 1.6 + (near.1 - grid_y) * 2.6 - (grid_x - near.0) * 0.7
                + (grain - 0.5) * 1.2
                - lean * 0.5;
            // dark seams between them
            let seam = second - closest;
            if seam < 0.07 {
                shade -= 3.4;
            } else if seam < 0.17 {
                shade -= 1.3;
            }
            // a crack or two down the face, across the masses
            if (fbm(xf / (15.0 * unit) + 3.0, yf / (40.0 * unit), 134) - 0.5).abs() < 0.035 {
                shade -= 2.2;
            }
            shade -= smooth(foot - 30.0 * unit, foot, yf) * 1.8;
            canvas.set(
                x,
                y,
                ROCK[(shade.clamp(0.0, 5.0) + if (x + y) & 1 == 0 { 0.4 } else { 0.0 }) as usize],
            );
        }
    }
}

// * a giant old tree far off on the horizon, still in leaf
pub fn elder(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    // the leaves go on last, over the wood
    for (i, (x, y)) in elder_wood(canvas, place).into_iter().enumerate() {
        let i = i as u32;
        let radius = (5.0 + 4.0 * random(i + 520)) * unit;
        foliage(canvas, (x, y), (radius * 1.3, radius * 0.8), unit, i + 5200, &MOSS);
    }
}

// * the trunk: furrowed, flaring at the foot, leaning out of the picture as it climbs
fn elder_trunk(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let (middle, half) = layout::TRUNK_AT;
    let foot = 0.66 * place.height;
    for y in 0..=foot as i32 {
        let up = 1.0 - y as f32 / foot;
        let flare = 1.0 + 0.55 * (1.0 - up).powi(4);
        let wide =
            half * place.height * (1.0 - 0.3 * up) * flare + (noise(y as f32 / (13.0 * unit), 530) - 0.5) * 7.0 * unit;
        let center = middle * place.width
            + up * up * 0.025 * place.width
            + (noise(y as f32 / (31.0 * unit), 531) - 0.5) * 9.0 * unit;
        for x in (center - wide) as i32..=(center + wide) as i32 {
            let across = (x as f32 - center) / wide;
            // long furrows up the bark, twisting a little
            let furrow = noise2(across * 7.0 + y as f32 / (55.0 * unit), y as f32 / (17.0 * unit), 532);
            let dent = if furrow < 0.40 { 1.1 } else { 0.0 };
            canvas.set(x, y, bark(across * 0.8 + dent, y as f32 * 0.5, unit, x, y));
        }
    }
}

// * its trunk, boughs and branches; returns the places that carry leaves
pub fn elder_wood(canvas: &mut Canvas, place: &Place) -> Vec<(f32, f32)> {
    let unit = place.unit;
    let mut tips = Vec::new();
    elder_trunk(canvas, place);
    for (i, &(from, bend, to, thick)) in layout::ELDER.iter().enumerate() {
        let (start, middle, end) = (place.at(from), place.at(bend), place.at(to));
        let point = |along: f32| {
            let curve = |start: f32, middle: f32, end: f32| {
                (1.0 - along) * (1.0 - along) * start + 2.0 * (1.0 - along) * along * middle + along * along * end
            };
            (curve(start.0, middle.0, end.0), curve(start.1, middle.1, end.1))
        };
        let radius = |along: f32| (thick * (1.0 - 0.8 * along) * unit).max(0.8);
        let steps =
            ((middle.0 - start.0).hypot(middle.1 - start.1) + (end.0 - middle.0).hypot(end.1 - middle.1)) as i32 * 2;
        for step in 0..=steps {
            let along = step as f32 / steps.max(1) as f32;
            let ((x, y), half) = (point(along), radius(along));
            for pixel_y in (y - half) as i32..=(y + half) as i32 {
                for pixel_x in (x - half) as i32..=(x + half) as i32 {
                    let (dx, dy) = (pixel_x as f32 + 0.5 - x, pixel_y as f32 + 0.5 - y);
                    if dx * dx + dy * dy <= half * half {
                        canvas.set(
                            pixel_x,
                            pixel_y,
                            bark(dy / half, step as f32 * 0.5, unit, pixel_x, pixel_y),
                        );
                    }
                }
            }
        }
        // every bough forks into branches, up and down by turns
        for j in 0..6u32 {
            let along = 0.3 + 0.13 * j as f32;
            let ((x, y), (ahead_x, ahead_y)) = (point(along), point(along + 0.02));
            let side = if (j + i as u32).is_multiple_of(2) { -1.0 } else { 0.8 };
            let angle = (ahead_y - y).atan2(ahead_x - x) + side * (0.7 + 0.4 * random(j + 500));
            let mut wood = Wood {
                canvas,
                unit,
                tips: Vec::new(),
            };
            let length = (30.0 - 2.6 * j as f32) * unit;
            wood.limb((x, y), angle, length, radius(along) * 0.6, 1, 440 + 10 * i as u32 + j);
            tips.extend(wood.tips);
        }
        tips.push(point(1.0));
    }
    // a few young shoots straight out of the trunk
    for i in 0..6u32 {
        let down = 0.05 + 0.065 * i as f32;
        let side = 0.5 + 0.9 * random(i + 540);
        tips.push((
            layout::TRUNK_AT.0 * place.width - side * layout::TRUNK_AT.1 * place.height * 0.7,
            down * place.height,
        ));
    }
    tips
}

// * the bare tree behind the ruins, near-black against the sky
pub fn snag(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let root = (layout::SNAG.0 * place.width, layout::SNAG.1 * place.height);
    let mut gone = Vec::new();
    limb(
        canvas,
        root,
        -PI / 2.0 - 0.05,
        0.40 * place.height,
        4.0 * unit,
        4,
        560,
        &mut gone,
    );
    // the long limb the crow sits on, reaching to the left
    let perch = (layout::PERCH.0 * place.width, layout::PERCH.1 * place.height);
    let bend = (root.0 - (root.0 - perch.0) * 0.45, root.1 - (root.1 - perch.1) * 0.86);
    let steps = ((root.0 - perch.0).abs() / 0.7) as i32 + 1;
    for i in 0..=steps {
        let along = i as f32 / steps as f32;
        let curve = |start: f32, middle: f32, end: f32| {
            start * (1.0 - along) * (1.0 - along) + middle * 2.0 * along * (1.0 - along) + end * along * along
        };
        let (x, y) = (
            curve(root.0, bend.0, perch.0),
            curve(root.1 - 12.0 * unit, bend.1, perch.1),
        );
        let radius = (2.2 * (1.0 - along) + 0.6) * unit;
        canvas.ellipse(x, y, radius, radius * 0.8, BARE[0], 1.0);
        if i % (steps / 4).max(1) == 0 && along > 0.25 {
            limb(
                canvas,
                (x, y),
                -PI / 2.0 - 0.9 + along,
                7.0 * unit,
                0.9 * unit,
                1,
                570 + i as u32,
                &mut gone,
            );
        }
    }
}

const TRUNK: [Rgb; 5] = [
    Rgb(10, 16, 16),
    Rgb(20, 28, 25),
    Rgb(32, 42, 34),
    Rgb(46, 58, 42),
    Rgb(64, 76, 52),
];

const BARE: [Rgb; 2] = [Rgb(16, 24, 38), Rgb(26, 36, 52)];

// * a bare limb that wanders, tapers and forks; every end is added to `tips`
#[allow(clippy::too_many_arguments)]
fn limb(
    canvas: &mut Canvas,
    start: (f32, f32),
    angle: f32,
    length: f32,
    thick: f32,
    depth: u32,
    seed: u32,
    tips: &mut Vec<(f32, f32)>,
) {
    let steps = (length / 0.7).max(2.0) as i32;
    let (mut x, mut y, mut heading) = (start.0, start.1, angle);
    for step in 0..steps {
        let along = step as f32 / steps as f32;
        let radius = (thick * (1.0 - 0.6 * along)).max(0.5);
        heading = angle + (noise(step as f32 * 0.05, seed) - 0.5) * 1.3 * along;
        (x, y) = (x + heading.cos() * 0.7, y + heading.sin() * 0.7);
        if radius < 0.8 {
            canvas.set(x as i32, y as i32, BARE[0]);
        } else {
            canvas.ellipse(x, y, radius, radius, BARE[(step as usize / 3) & 1], 1.0);
        }
    }
    if depth == 0 {
        tips.push((x, y));
        return;
    }
    for j in 0..2u32 {
        let fork_seed = seed.wrapping_mul(37).wrapping_add(j + 1);
        let spread = if j == 0 { -1.0 } else { 1.0 } * (0.32 + random(fork_seed) * 0.44);
        limb(
            canvas,
            (x, y),
            heading + spread,
            length * (0.5 + random(fork_seed + 9) * 0.2),
            thick * 0.52,
            depth - 1,
            fork_seed,
            tips,
        );
    }
}

// * a stair inside the doorway, fading into the dark
fn inner_stair(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let door = hole(place, layout::DOOR);
    let rise = 3.2 * unit;
    for i in 0..5 {
        let y = door.foot - rise * (i + 1) as f32;
        let half = door.half * (0.84 - 0.11 * i as f32);
        // each tread is dimmer than the one below
        let color = Rgb(70, 92, 98).lerp(Rgb(9, 18, 30), i as f32 / 4.5);
        canvas.rect(
            (door.x - half) as i32,
            y as i32,
            (door.x + half) as i32,
            (y + 1.2 * unit) as i32,
            color,
        );
    }
}

// * what shows through the openings, painted before the wall
fn behind(canvas: &mut Canvas, place: &Place) {
    let (height, unit) = (place.height, place.unit);
    // these three are dark recesses; the other openings are see-through
    for i in [layout::CANDLE, layout::WATCH, layout::DOOR] {
        let opening = hole(place, i);
        for y in (opening.top - opening.half) as i32..=opening.foot as i32 {
            for x in (opening.x - opening.half) as i32..=(opening.x + opening.half) as i32 {
                if opening.holds(x as f32, y as f32, 0.0) {
                    let down = (y as f32 - opening.top + opening.half) / (opening.foot - opening.top + opening.half);
                    let across = (x as f32 - opening.x) / opening.half;
                    // darker toward the top and the far jamb
                    let color = brick(x, y, unit, -1.2, &FAR).scale(0.42);
                    let deep = (quantize(1.0 - down, 3.0, x, y) * 0.78 + (0.5 - across * 0.5) * 0.3).clamp(0.0, 1.0);
                    canvas.set(x, y, color.lerp(Rgb(9, 18, 30), deep));
                    // the near jamb and the sill catch the daylight
                    if !opening.holds(x as f32 - 1.4 * unit, y as f32, 0.0) {
                        canvas.set(x, y, FAR[3].lerp(FAR[4], 0.4));
                    }
                    if !opening.holds(x as f32, y as f32 + 1.2 * unit, 0.0) && down > 0.5 {
                        canvas.set(x, y, FAR[4]);
                    }
                }
            }
        }
        let _ = height;
    }
    inner_stair(canvas, place);
}

// * the shrine wall: courses, buttresses, openings, a blind arch and ivy over it
pub fn ruins(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    behind(canvas, place);
    let openings: Vec<Arch> = (0..layout::HOLES.len()).map(|i| hole(place, i)).collect();
    let piers: Vec<f32> = layout::PIERS.iter().map(|across| across * place.width).collect();
    Wall {
        ground: place.ground,
        unit,
        snowy: false,
        openings: &openings,
        piers: &piers,
    }
    .paint(canvas, |x| crest(place, x));

    // the blind arch: a shaded recess with its own ring of cut stones
    let recess = blind(place);
    for y in (recess.top - recess.half) as i32..=recess.foot as i32 {
        for x in (recess.x - recess.half - 3.0 * unit) as i32..=(recess.x + recess.half + 3.0 * unit) as i32 {
            let (xf, yf) = (x as f32, y as f32);
            if recess.holds(xf, yf, 0.0) {
                let shade = 1.0 - 0.5 * smooth(recess.half, 0.0, (xf - recess.x).abs());
                canvas.map(x, y, |color| color.scale(0.38 + 0.24 * shade));
            } else if recess.holds(xf, yf, 2.4 * unit) {
                let spring = recess.top + recess.half;
                let along = if yf < spring {
                    (yf - spring).atan2(xf - recess.x) * (recess.half + 2.0 * unit)
                } else {
                    yf - spring
                };
                let size = 4.4 * unit;
                let shade = if along.rem_euclid(size) < 0.9 {
                    0.8
                } else {
                    3.3 + random((along / size) as i32 as u32)
                };
                canvas.set(x, y, tone(shade, x, y));
            }
        }
    }
    for i in 0..16u32 {
        let share = random(i + 640);
        let angle = PI * (0.1 + 0.8 * share);
        let radius = recess.half * (0.2 + 0.78 * random(i + 641));
        let (x, y) = (
            recess.x + angle.cos() * radius * 1.1,
            recess.top + recess.half - angle.sin() * radius,
        );
        if y < recess.foot {
            foliage(canvas, (x, y), (2.6 * unit, 2.0 * unit), unit, i + 650, &IVY);
        }
    }
    ivy(canvas, place);
}

// * ivy on the wall: strands hanging from the top, clumps on the face, grass at the foot
fn ivy(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let ground = place.ground as f32;
    for i in 0..(place.width / (6.0 * unit)) as u32 {
        // they grow in patches: a few strands together, then bare wall
        let patch = noise(random(i + 700) * 9.0, 705);
        let x = random(i + 700) * place.width + (random(i + 703) - 0.5) * 9.0 * unit;
        let top = crest(place, x as i32) as f32;
        if top >= ground - 4.0 * unit || patch < 0.34 {
            continue;
        }
        let length = (0.010 + 0.21 * random(i + 702).powi(2) * patch) * place.height;
        let clumps = (length / (2.6 * unit)) as u32 + 1;
        for j in (0..clumps).rev() {
            let along = j as f32 / clumps as f32;
            let radius = (3.2 - 2.2 * along) * unit * (0.6 + 0.6 * random2(i, j + 50));
            let (center_x, center_y) = (x + (j as f32 * 0.7 + i as f32).sin() * 2.2 * unit, top + along * length);
            if center_y < ground - 1.5 * unit {
                foliage(
                    canvas,
                    (center_x, center_y),
                    (radius, radius * 0.72),
                    unit,
                    i * 101 + j,
                    &IVY,
                );
            }
        }
    }
    // clumps flat on the stonework, in damp patches
    for i in 0..(place.width / (2.6 * unit)) as u32 {
        let x = random(i + 780) * place.width;
        let top = crest(place, x as i32) as f32;
        if top >= ground - 5.0 * unit {
            continue;
        }
        let y = top + (ground - top) * random(i + 781).powf(0.7);
        if fbm(x / (16.0 * unit), y / (26.0 * unit), 783) < 0.47 {
            continue;
        }
        foliage(canvas, (x, y), (3.4 * unit, 2.4 * unit), unit, i + 790, &IVY);
    }
    // tufts of grass along the foot of the wall
    for i in 0..(place.width / (9.0 * unit)) as u32 {
        let x = random(i + 760) * place.width;
        if crest(place, x as i32) as f32 >= ground - 4.0 * unit {
            continue;
        }
        tuft(
            canvas,
            x,
            ground + 1.0 * unit,
            (4.0 + 6.0 * random(i + 761)) * unit,
            5,
            i + 770,
            &MOSS,
        );
    }
}

// * the steps from the door down to the meadow: flagstones with a low block at either end
pub fn steps(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let door = hole(place, layout::DOOR);
    let (tread, riser) = (2.2 * unit, 2.8 * unit);
    let rise = tread + riser;
    let foot = door.foot + rise * 5.0;
    contact(canvas, door.x, foot, door.half * 2.6, unit);
    // each step down is wider than the last and covers its foot
    for i in 0..5 {
        let half = door.half * (1.15 + 0.2 * i as f32);
        let y = door.foot + rise * i as f32;
        let edge = y + tread;
        for x in (door.x - half) as i32..=(door.x + half) as i32 {
            // the joints are staggered from one step to the next
            let along = x as f32 - door.x + i as f32 * 4.5 * unit;
            let stone = (along / (9.0 * unit)).floor() as i32;
            let joint = along.rem_euclid(9.0 * unit) < 1.0;
            let worn = random2(stone as u32, 860 + i as u32);
            for pixel_y in y as i32..(y + rise) as i32 {
                let shade = if (pixel_y as f32) < edge {
                    3.3 + worn
                } else if (pixel_y as f32) < edge + 1.0 {
                    4.4
                } else {
                    1.5 + worn * 0.8
                };
                let damp = noise2(x as f32 / (6.0 * unit), pixel_y as f32 / (3.0 * unit), 861);
                let color = if joint {
                    STONE[0]
                } else if damp > 0.7 {
                    MOSS[if (pixel_y as f32) < edge { 2 } else { 1 }]
                } else {
                    STONE[shade.clamp(0.0, 5.0) as usize]
                };
                canvas.set(x, pixel_y, color);
            }
        }
        // the end blocks step down with the stair and give it sides
        for side in [-1.0f32, 1.0] {
            let center_x = door.x + side * (half + 2.2 * unit);
            let (x0, x1) = ((center_x - 2.6 * unit) as i32, (center_x + 2.6 * unit) as i32);
            let (top, base) = ((y - 1.6 * unit) as i32, (y + rise) as i32);
            canvas.rect(x0, top, x1, base, STONE[2]);
            canvas.rect(x0, top, x1, top + (1.6 * unit) as i32, STONE[4]);
            canvas.rect(x0, base - 1, x1, base, STONE[0]);
            let dark = if side < 0.0 { x1 - 1 } else { x0 };
            canvas.rect(dark, top, dark + 1, base, STONE[1]);
        }
    }
    for i in 0..14u32 {
        let side = if i & 1 == 0 { -1.0 } else { 1.0 };
        let x = door.x + side * door.half * (1.3 + 1.0 * random(i + 870));
        let down = ((x - door.x).abs() / door.half - 1.1).clamp(0.0, 1.1) / 1.1;
        let y = door.foot + rise * (1.0 + 4.0 * down);
        tuft(
            canvas,
            x,
            y + 1.5 * unit,
            (3.0 + 3.0 * random(i + 871)) * unit,
            4,
            i + 880,
            &MOSS,
        );
    }
}

// * the meadow, worn bare at the fire and at the well, with the stone rings in it
pub fn turf(canvas: &mut Canvas, place: &Place, snowy: bool) {
    let unit = place.unit;
    let green = [
        Rgb(28, 50, 30),
        Rgb(44, 70, 34),
        Rgb(62, 92, 38),
        Rgb(86, 116, 44),
        Rgb(116, 146, 56),
    ];
    let earth = [Rgb(48, 44, 32), Rgb(72, 64, 42), Rgb(98, 86, 54), Rgb(124, 110, 70)];
    let snow = [
        Rgb(124, 144, 174),
        Rgb(140, 160, 190),
        Rgb(158, 178, 204),
        Rgb(176, 194, 218),
        Rgb(196, 212, 232),
    ];
    // by the fire the snow has melted to wet ground
    let slush = [Rgb(52, 48, 44), Rgb(76, 70, 62), Rgb(108, 104, 100), Rgb(150, 156, 164)];
    for y in place.ground..canvas.height {
        let near = (y - place.ground) as f32 / (canvas.height - place.ground).max(1) as f32;
        let scale = 0.45 + 1.5 * near;
        let down = y as f32 / (unit * scale);
        let (mut big, mut fine) = (FbmRow::new(down / 8.0, 81), NoiseRow::new(down / 1.2, 82));
        for x in 0..canvas.width {
            let across = x as f32 / (unit * scale);
            let big = big.at(across / 30.0);
            let fine = fine.at(across / 3.0);
            // the hollow round the fire is in the sun; the near grass is in the shade of the tree
            let sun = smooth(1.5, 0.4, place.reach(x as f32, y as f32)) * (1.0 - near * 0.7);
            let tone = |base: f32, most: f32| (base + (big - 0.5) * 2.8 + (fine - 0.5) * 1.4).clamp(0.0, most) as usize;
            let grass = if snowy {
                snow[tone(3.0 - 1.0 * near + 1.0 * sun, 4.0)]
            } else {
                green[tone(1.6 - 1.1 * near + 1.9 * sun, 4.0)]
            };
            let bare = if snowy { slush } else { earth }[tone(1.8, 3.0)];
            let worn = 1.0 - place.lush(x as f32, y as f32) + (fine - 0.5) * 0.5;
            canvas.set(x, y, grass.lerp(bare, quantize(worn, 3.0, x, y)));
        }
    }
    winter::capped(canvas, unit, snowy, |canvas| terraces(canvas, place));
}

// * rings of loose cut stones round the hollow, with gaps; each block lies along its ring
fn terraces(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let (fire_x, fire_y) = place.fire;
    let (left, right, top) = layout::LEDGE;
    // blocks: row of the middle, ring radii, start angle, angular length, seed
    let mut blocks = Vec::new();
    for (i, &(radius_x, radius_y)) in layout::RINGS.iter().enumerate() {
        let (radius_x, radius_y) = (radius_x * unit, radius_y * unit);
        let mut start = random(i as u32 + 960) * 0.3;
        let mut count = 0u32;
        while start < TAU {
            let seed = i as u32 * 100 + count;
            // pixels the ring travels per radian here
            let speed = (radius_x * start.sin()).hypot(radius_y * start.cos()).max(1.0);
            let long = (6.0 + 7.0 * random(seed + 961)) * unit / speed;
            let middle = start + long * 0.5;
            let (x, y) = (fire_x + middle.cos() * radius_x, fire_y + middle.sin() * radius_y);
            let behind_ledge = (left * place.width - 10.0 * unit..right * place.width + 10.0 * unit).contains(&x)
                && y < top * place.height + 19.0 * unit;
            // the widest ring only shows in front of the fire
            let buried = i == 2 && middle.sin() < 0.1;
            if random(seed + 962) > 0.17 && !behind_ledge && !buried && y > place.ground as f32 + 8.0 * unit {
                blocks.push((y, radius_x, radius_y, start, long, seed));
            }
            start += long + (0.6 + 1.6 * random(seed + 963)) * unit / speed;
            count += 1;
        }
    }
    // far ones first, so the near ones stand in front
    blocks.sort_by(|first, second| first.0.total_cmp(&second.0));
    for (row, radius_x, radius_y, start, long, seed) in blocks {
        let near = ((row - fire_y) / (43.0 * unit)).clamp(-1.0, 1.0);
        let thick = (2.6 + 1.8 * random(seed + 964) + near) * unit;
        let tall = ((2.4 + 2.0 * random(seed + 965) + 1.2 * near) * unit) as i32;
        let lift = (random(seed + 966) - 0.5) * 2.0 * unit;
        // the top face, with its corners cut off
        let mut face = BTreeSet::new();
        let along = (long * (radius_x + thick) * 2.0) as i32 + 2;
        let across = (thick * 3.0) as i32 + 2;
        for share in 0..=along {
            let share = share as f32 / along as f32;
            for offset in 0..=across {
                let offset = offset as f32 / across as f32 - 0.5;
                if !(0.08..=0.92).contains(&share) && offset.abs() > 0.28 {
                    continue;
                }
                let angle = start + long * share;
                let x = fire_x + angle.cos() * (radius_x + offset * thick * 2.0);
                let y = fire_y + angle.sin() * (radius_y + offset * thick) + lift;
                face.insert((x.round() as i32, y.round() as i32));
            }
        }
        for &(x, y) in &face {
            for j in 1..=tall + 1 {
                if face.contains(&(x, y + j)) {
                    break;
                }
                let grain = noise2(x as f32 / (2.6 * unit), (y + j) as f32 / (2.0 * unit), 141);
                let color = if j > tall {
                    STONE[0]
                } else if grain > 0.58 {
                    STONE[2]
                } else {
                    STONE[1]
                };
                canvas.set(x, y + j, color);
            }
        }
        for &(x, y) in &face {
            let grain = noise2(x as f32 / (2.4 * unit), y as f32 / (2.0 * unit), 142);
            let moss = fbm(x as f32 / (5.0 * unit), y as f32 / (3.0 * unit), 143);
            let color = if moss > 0.66 {
                MOSS[if grain > 0.5 { 2 } else { 1 }]
            } else if !face.contains(&(x, y - 1)) {
                STONE[4]
            } else if grain > 0.66 {
                STONE[2]
            } else {
                STONE[3]
            };
            canvas.set(x, y, color);
        }
        if random(seed + 967) < 0.4 {
            let x = fire_x + start.cos() * radius_x;
            tuft(
                canvas,
                x,
                fire_y + start.sin() * radius_y + tall as f32 + lift,
                3.5 * unit,
                3,
                seed + 968,
                &MOSS,
            );
        }
    }
}

// * the low broken wall in the grass: stepped down at its ends, on a wider footing, with a few fallen blocks
pub fn ledge(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let (left, right, level) = layout::LEDGE;
    let (x0, x1) = (left * place.width, right * place.width);
    let top = level * place.height;
    let base = top + 14.0 * unit;
    let course = (3.6 * unit).max(2.0);
    contact(canvas, (x0 + x1) * 0.5, base, (x1 - x0) * 0.58, unit);
    for x in x0 as i32..=x1 as i32 {
        let end = (x as f32 - x0).min(x1 - x as f32);
        // whole blocks are missing from the ends
        let lost = (2.0 - (end / (7.0 * unit)).floor()).max(0.0);
        let y0 = top + lost * course + (noise(x as f32 / (11.0 * unit), 150) - 0.5) * 1.6 * unit;
        for y in y0 as i32..base as i32 {
            // coursed from the ground up, so the bottom course is always whole
            let up = base - y as f32;
            let row = (up / course).floor();
            let along = x as f32 + row * 5.0 * unit;
            let joint = up.rem_euclid(course) < 1.0 || along.rem_euclid(10.0 * unit) < 1.0;
            let shade = 2.8
                + 1.0 * random2((along / (10.0 * unit)) as u32, row as u32 + 153)
                + (noise2(x as f32 / (2.2 * unit), y as f32 / (3.4 * unit), 151) - 0.5) * 0.8
                - if up < course { 1.0 } else { 0.0 };
            let damp =
                fbm(x as f32 / (6.0 * unit), y as f32 / (4.0 * unit), 154) + smooth(course * 1.6, 0.0, up) * 0.22;
            let color = if (y as f32 - y0) < 1.4 * unit {
                STONE[5]
            } else if damp > 0.68 {
                MOSS[(shade - 1.0).clamp(0.0, 3.0) as usize]
            } else if joint {
                STONE[1]
            } else {
                STONE[shade.clamp(0.0, 4.0) as usize]
            };
            canvas.set(x, y, color);
        }
    }
    // the footing, a little wider than the wall
    for (i, dx) in (0..).zip([-2.0f32, 20.0, 47.0, 76.0, 96.0]) {
        let x = x0 + dx * unit * (x1 - x0) / (108.0 * unit);
        slab(
            canvas,
            x + 5.0 * unit,
            base + 1.6 * unit,
            (11.0 + 4.0 * random(i + 890)) * unit,
            3.0 * unit,
            unit,
            false,
        );
    }
    // blocks that have fallen off it
    slab(
        canvas,
        x0 - 7.0 * unit,
        base + 1.0 * unit,
        8.0 * unit,
        4.6 * unit,
        unit,
        false,
    );
    slab(
        canvas,
        x1 + 8.0 * unit,
        base + 2.0 * unit,
        9.0 * unit,
        4.0 * unit,
        unit,
        false,
    );
    for i in 0..30u32 {
        let x = x0 - 8.0 * unit + random(i + 900) * (x1 - x0 + 16.0 * unit);
        let y = base + (1.0 + 2.5 * random(i + 901)) * unit;
        tuft(canvas, x, y, (3.0 + 4.0 * random(i + 902)) * unit, 4, i + 910, &MOSS);
    }
}

// * the dark stone the knight leans on
pub fn backstone(canvas: &mut Canvas, x: f32, y: f32, radius_x: f32, radius_y: f32, unit: f32) {
    contact(canvas, x, y + 0.6 * unit, radius_x * 1.15, unit * 1.2);
    let ramp = [
        Rgb(22, 22, 24),
        Rgb(38, 36, 36),
        Rgb(56, 54, 50),
        Rgb(78, 76, 68),
        Rgb(104, 102, 90),
    ];
    for pixel_y in (y - radius_y * 2.3) as i32..=(y + radius_y * 0.3) as i32 {
        for pixel_x in (x - radius_x) as i32..=(x + radius_x) as i32 {
            let (dx, dy) = (
                (pixel_x as f32 + 0.5 - x) / radius_x,
                (pixel_y as f32 + 0.5 - y) / (radius_y * 2.3),
            );
            let lump = 1.0 + (noise2(dx * 2.0, dy * 2.0, 430) - 0.5) * 0.36;
            if dx * dx + (dy + 1.0) * (dy + 1.0) > lump {
                continue;
            }
            let face = -dx * 0.8 - (dy + 1.0) * 0.8;
            let shade = 2.0 + face * 2.0 + (noise2(dx * 8.0, dy * 8.0, 431) - 0.5) * 1.6;
            canvas.set(pixel_x, pixel_y, ramp[shade.clamp(0.0, 4.0) as usize]);
        }
    }
}

// * an old round well, with somebody in red fallen head first into it
pub fn well(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let (x, y) = place.well;
    let (radius_x, radius_y, tall) = (15.0 * unit, 5.0 * unit, 14.0 * unit);
    let top = y - tall;
    contact(canvas, x, y + radius_y * 0.5, radius_x * 1.25, unit * 2.0);

    // the round wall, in courses that curve with it
    for pixel_x in (x - radius_x) as i32..=(x + radius_x) as i32 {
        let side = ((pixel_x as f32 + 0.5 - x) / radius_x).clamp(-1.0, 1.0);
        let curve = (1.0 - side * side).sqrt() * radius_y;
        for pixel_y in (top + curve) as i32..=(y + curve * 0.6) as i32 {
            let down = (pixel_y as f32 - top - curve) / (3.6 * unit);
            let course = down.floor();
            // joints crowd together toward the edges; that makes it look round
            let along = side.asin() * 3.4 + course * 0.5;
            let joint = down - course < 0.22 || (along - along.floor()) < 0.1;
            let shade = 2.7 - side * 1.3 + (random2(along.floor() as i32 as u32, course as u32) - 0.5) * 1.4;
            canvas.set(
                pixel_x,
                pixel_y,
                tone(if joint { shade - 1.8 } else { shade }, pixel_x, pixel_y),
            );
        }
    }
    // the rim of capstones, and the dark inside it
    canvas.ellipse(x, top, radius_x + 1.4 * unit, radius_y + 1.2 * unit, STONE[1], 1.0);
    canvas.ellipse(
        x,
        top - 1.0 * unit,
        radius_x + 1.0 * unit,
        radius_y + 0.4 * unit,
        tone(3.8, 0, 0),
        1.0,
    );
    canvas.ellipse(
        x,
        top - 0.8 * unit,
        radius_x - 3.4 * unit,
        radius_y - 1.8 * unit,
        STONE[0],
        1.0,
    );
    canvas.ellipse(
        x,
        top,
        radius_x - 4.0 * unit,
        radius_y - 2.6 * unit,
        Rgb(8, 10, 16),
        1.0,
    );
    for i in 0..9 {
        let angle = i as f32 / 9.0 * PI * 2.0 + 0.2;
        let (cos, sin) = (angle.cos(), angle.sin());
        canvas.line(
            x + cos * (radius_x - 3.4 * unit),
            top - 0.8 * unit + sin * (radius_y - 1.8 * unit),
            x + cos * (radius_x + 1.0 * unit),
            top - 1.0 * unit + sin * (radius_y + 0.4 * unit),
            0.5,
            0.5,
            STONE[0],
        );
    }

    // a little bigger than the people standing about, so it can be made out
    fallen(canvas, (x + 5.0 * unit, top + 2.0 * unit), place.scale_at(y) * 1.35);
}

// * the one in the well, head first, legs outside. `size` is one figure unit in pixels, (x, y) the hips
fn fallen(canvas: &mut Canvas, (x, y): (f32, f32), size: f32) {
    let [deep, red, light] = [Rgb(96, 22, 30), Rgb(164, 40, 40), Rgb(204, 72, 56)];
    let [far, near] = [Rgb(28, 28, 40), Rgb(62, 60, 78)];
    let (boot, sole, skin) = (Rgb(92, 58, 34), Rgb(30, 20, 16), Rgb(214, 170, 138));
    let limb = |canvas: &mut Canvas, from: (f32, f32), to: (f32, f32), radius_from: f32, radius_to: f32, color: Rgb| {
        canvas.line(
            x + from.0 * size,
            y - from.1 * size,
            x + to.0 * size,
            y - to.1 * size,
            radius_from * size,
            radius_to * size,
            color,
        );
    };
    // the back, going down into the well and getting darker
    limb(canvas, (0.0, 0.5), (-5.0, 3.0), 4.0, 3.6, red);
    limb(canvas, (-4.0, 2.6), (-7.5, 3.0), 3.4, 2.4, deep);
    limb(canvas, (-7.5, 2.8), (-9.5, 2.2), 2.4, 1.4, Rgb(26, 8, 14));
    limb(canvas, (-1.0, 3.2), (-4.5, 4.8), 1.0, 0.8, light);
    // two legs: one kicked up in the air, the other hanging down the wall
    for (knee, ankle, toe, color) in [
        ((6.0, 6.0), (10.0, 12.5), (13.0, 11.5), far),
        ((8.0, -1.5), (8.5, -10.0), (11.5, -11.0), near),
    ] {
        limb(canvas, (0.5, 0.5), knee, 2.4, 1.7, color);
        limb(canvas, knee, ankle, 1.6, 1.2, color);
        limb(canvas, ankle, toe, 1.6, 1.3, boot);
        limb(canvas, (toe.0, toe.1 - 1.2), (ankle.0, ankle.1 - 1.2), 0.5, 0.5, sole);
    }
    // the hem of the tunic and the belt
    limb(canvas, (-0.5, 1.5), (1.0, 0.8), 3.0, 2.6, red);
    limb(canvas, (0.0, 4.0), (2.2, -1.8), 0.8, 0.8, sole);
    // one hand has caught the rim
    limb(canvas, (-5.0, 1.5), (-6.5, -2.0), 1.3, 1.0, red);
    limb(canvas, (-6.5, -2.0), (-9.0, -2.4), 1.0, 0.9, deep);
    limb(canvas, (-9.2, -2.4), (-10.2, -3.4), 1.2, 0.9, skin);
}

// * leaf clumps on the tree (x, y), and strands hanging off it (x, y, length)
pub type Leafy = Vec<(f32, f32)>;
pub type Hanging = Vec<(f32, f32, f32)>;

// * the big tree in the near corner: a mossy trunk and dead limbs across the sky.
// * Returns its leaf clumps and hanging strands; those are painted every frame so the wind can move them
pub fn oak(canvas: &mut Canvas, place: &Place) -> (Leafy, Hanging) {
    let unit = place.unit;
    let (base_x, base_y) = (layout::OAK.0 * place.width, layout::OAK.1 * place.height);
    let (mut leaves, mut strands): (Leafy, Hanging) = (Vec::new(), Vec::new());
    // the trunk, leaning out of the corner as it rises
    for y in 0..base_y as i32 {
        let up = (base_y - y as f32) / place.height;
        let lean = up * up * 0.055 * place.width;
        let half = (0.098 - 0.036 * up) * place.height
            + (noise(y as f32 / (17.0 * unit), 170) - 0.5) * 9.0 * unit
            + (noise(y as f32 / (2.6 * unit), 174) - 0.5) * 2.2 * unit;
        let center_x = base_x + lean + 0.030 * place.width;
        for x in (center_x - half) as i32..=(center_x + half) as i32 {
            let across = (x as f32 - center_x) / half;
            // deep vertical grooves, darkest where the trunk turns away
            let groove = noise2(across * 6.0, y as f32 / (14.0 * unit), 171);
            let fine = noise2(across * 15.0, y as f32 / (3.0 * unit), 172);
            let mut shade =
                2.1 - across.abs() * 1.2 - across.max(0.0) * 1.7 + (groove - 0.5) * 5.0 + (fine - 0.5) * 1.4;
            if groove < 0.33 {
                shade -= 2.0;
            }
            let tone = (shade.clamp(0.0, 4.0) + if (x + y) & 1 == 0 { 0.4 } else { 0.3 }) as usize;
            let damp = fbm(across * 3.4, y as f32 / (8.0 * unit), 173) - across * 0.16;
            let color = if damp > 0.53 {
                MOSS[tone.clamp(0, 2)]
            } else {
                TRUNK[tone.min(4)]
            };
            canvas.set(x, y, color);
        }
        // now and then a strand of ivy hangs off the lit edge of the trunk
        if y % (23.0 * unit) as i32 == 0 && random2(y as u32, 176) < 0.6 {
            strands.push((
                center_x + half * 0.9,
                y as f32,
                (7.0 + 17.0 * random2(y as u32, 177)) * unit,
            ));
        }
    }
    // the dead limbs across the top of the picture
    let mut ends = Vec::new();
    for (i, (y, angle, length)) in [(0.055f32, -0.06f32, 0.20f32), (0.175, 0.1, 0.15), (0.285, 0.26, 0.10)]
        .into_iter()
        .enumerate()
    {
        limb(
            canvas,
            (base_x + 0.075 * place.width, y * place.height),
            angle,
            length * place.width,
            1.3 * unit,
            2,
            190 + i as u32,
            &mut ends,
        );
    }
    // only some of the limb ends still have anything growing on them
    for (i, &(x, y)) in ends.iter().enumerate() {
        if random(i as u32 + 195) < 0.72 {
            leaves.push((x, y));
        }
        if random(i as u32 + 196) < 0.45 {
            strands.push((x, y + 1.0 * unit, (6.0 + 13.0 * random(i as u32 + 197)) * unit));
        }
    }
    // moss where the limbs leave the trunk
    for i in 0..7u32 {
        let x = base_x + (0.055 + 0.055 * random(i + 200)) * place.width;
        let y = (0.05 + 0.26 * random(i + 201)) * place.height;
        foliage(canvas, (x, y), (3.6 * unit, 2.6 * unit), unit, i + 210, &MOSS);
        leaves.push((x + 2.0 * unit, y - 1.0 * unit));
    }
    (leaves, strands)
}
