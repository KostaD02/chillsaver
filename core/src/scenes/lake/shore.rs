// * everything at the lake that stands still, painted once in daylight colors; what moves is in `life` and `water`
use super::{Place, layout};
use crate::canvas::{Canvas, bands, quantize};
use crate::kit::flora::{BARK, MOSS, NEEDLES, PINE, bark, conifer};
use crate::kit::stone::{SNOW, boulder, pebble, rock, tone};
use crate::util::{FbmRow, NoiseRow, Rgb, at, fbm, noise, noise2, random, random2, smooth};

// * the firs of the far shore, already blued by distance
const FAR: [Rgb; 5] = [PINE[0], PINE[0], PINE[1], PINE[2], PINE[3]];

const TIMBER: [Rgb; 5] = [
    Rgb(36, 25, 20),
    Rgb(60, 42, 30),
    Rgb(90, 64, 42),
    Rgb(122, 90, 58),
    Rgb(154, 120, 80),
];
// * weathered wood: the pier and the boards of the gable
const GRAYED: [Rgb; 5] = [
    Rgb(32, 30, 30),
    Rgb(56, 50, 44),
    Rgb(86, 76, 62),
    Rgb(120, 106, 84),
    Rgb(158, 142, 112),
];

// * the cabin, in units: half its width, the height of its wall, and how far the gable rises above that
const HALF: f32 = 23.0;
const WALL: f32 = 21.0;
const PEAK: f32 = 17.0;
// * the window: left, right, bottom and top of its glass, in units from the middle of the cabin's foot
const GLASS: (f32, f32, f32, f32) = (5.6, 14.4, 8.6, 15.0);
// * how far apart the posts of the pier stand, in units
const POSTS: f32 = 13.0;
// * the chimney: left, right, and how high it stands
const FLUE: (f32, f32, f32) = (10.5, 16.5, 46.0);

impl Place {
    // * the glass of the cabin window, in pixels: left, top, right, bottom
    pub fn window(&self) -> (i32, i32, i32, i32) {
        let (x, y) = (self.cabin, self.floor);
        let unit = self.unit;
        (
            (x + GLASS.0 * unit) as i32,
            (y - GLASS.3 * unit) as i32,
            (x + GLASS.1 * unit) as i32,
            (y - GLASS.2 * unit) as i32,
        )
    }

    // * where the smoke leaves the chimney
    pub fn chimney(&self) -> (f32, f32) {
        (
            self.cabin + (FLUE.0 + FLUE.1) * 0.5 * self.unit,
            self.floor - FLUE.2 * self.unit,
        )
    }

    // * the pier: where it leaves the land, where it ends, and the row of its deck
    pub fn pier(&self) -> (f32, f32, f32) {
        let (from, to, up) = layout::PIER;
        (
            self.cabin + from * self.unit,
            self.cabin + to * self.unit,
            self.point as f32 - up * self.unit,
        )
    }

    // * the lantern on the tall post of the pier, one back from its end
    pub fn lantern(&self) -> (f32, f32) {
        let (_, end, deck) = self.pier();
        (end - (2.0 + POSTS - 3.0) * self.unit, deck - 6.0 * self.unit)
    }
}

// * the mountains behind the far shore: a big summit right of the middle, snow above the tree line and in the gullies
pub fn peaks(canvas: &mut Canvas, place: &Place, snowy: bool) {
    let unit = place.unit;
    for x in 0..canvas.width {
        let across = x as f32 / place.width;
        let cone = |at: f32, wide: f32, high: f32| high * (1.0 - ((across - at) / wide).abs()).max(0.0).powf(1.25);
        let lift = cone(0.61, 0.36, 0.27)
            .max(cone(0.2, 0.27, 0.17))
            .max(cone(0.95, 0.2, 0.15));
        let xf = x as f32 / unit;
        let rough = 0.05 * noise(xf / 40.0, 301) + 0.03 * noise(xf / 13.0, 302) + 0.012 * noise(xf / 4.0, 303);
        let top = place.shore as f32 - place.height * (0.04 + lift + rough);
        for y in top as i32..place.shore {
            let yf = y as f32 / unit;
            // gullies run down and away from the light
            let gully = noise2(xf / 5.0 + yf / 8.0, yf / 13.0, 304);
            let color = Rgb(56, 84, 104).lerp(Rgb(108, 136, 146), bands(gully, 4.0, x, y, 0.1));
            let high = (place.shore - y) as f32 / place.height;
            let white =
                snowy || high > 0.2 - (gully - 0.5) * 0.16 || y as f32 - top < place.height * 0.02 * (0.4 + gully);
            canvas.set(x, y, if white { color.lerp(SNOW, 0.62) } else { color });
        }
    }
}

// * the wooded hills at their feet
pub fn foothills(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    for x in 0..canvas.width {
        let xf = x as f32 / unit;
        let rise =
            0.035 + 0.075 * noise(xf / 48.0 + 5.0, 305) + 0.022 * noise(xf / 11.0, 306) + 0.006 * noise(xf / 3.0, 307);
        let top = place.shore as f32 - place.height * rise;
        for y in top as i32..place.shore {
            let fold = noise2(xf / 7.0 - y as f32 / unit / 9.0, y as f32 / unit / 6.0, 308);
            canvas.set(
                x,
                y,
                Rgb(40, 70, 82).lerp(Rgb(74, 106, 104), bands(fold, 3.0, x, y, 0.1)),
            );
        }
    }
}

// * a belt of firs along the far shore between two places across; `tall` is their height range, in units
pub fn belt(canvas: &mut Canvas, place: &Place, across: (f32, f32), tall: (f32, f32), seed: u32) {
    let unit = place.unit;
    let wide = (across.1 - across.0) * place.width;
    let count = (wide / (tall.0 * 0.3 * unit)).max(1.0) as u32;
    for i in 0..count {
        let roll = |j: u32| random2(seed + i * 3, j);
        let x = across.0 * place.width + (i as f32 + roll(0)) / count as f32 * wide;
        // taller in clumps, which gives the belt a ragged top
        let clump = noise(x / (26.0 * unit), seed + 3);
        let high = tall.0 + (tall.1 - tall.0) * (0.3 * roll(1) + 0.7 * clump * clump * 1.6).min(1.0);
        conifer(canvas, (x, place.shore as f32), high * unit, unit, seed + i, &FAR);
    }
}

// * the strand under the far trees: a pale line of shingle with gaps
pub fn strand(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    for x in 0..canvas.width {
        let shingle = noise(x as f32 / (17.0 * unit), 331);
        if shingle < 0.36 {
            continue;
        }
        let deep = if shingle > 0.6 { (1.4 * unit).max(1.0) as i32 } else { 1 };
        for y in place.shore - deep..place.shore {
            let pale = random2(at(x, y), 332) < 0.6;
            canvas.set(x, y, if pale { Rgb(150, 154, 132) } else { Rgb(112, 122, 110) });
        }
    }
}

// * the spit: turf over dark earth, and stones off its tip
pub fn spit(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let green = [Rgb(34, 58, 34), Rgb(52, 80, 38), Rgb(76, 104, 44), Rgb(108, 134, 54)];
    let earth = [Rgb(26, 24, 22), Rgb(48, 42, 32), Rgb(74, 64, 44), Rgb(98, 86, 58)];
    for x in 0..canvas.width {
        let Some(top) = place.spit(x as f32) else {
            continue;
        };
        for y in top as i32..place.point {
            let (down, up) = ((y as f32 - top) / unit, (place.point - y) as f32 / unit);
            let roll = random2(at(x, y), 333);
            let color = if up <= 1.0 {
                // the dark line at the waterline
                earth[0]
            } else if down < 1.0 {
                green[if roll < 0.5 { 3 } else { 2 }]
            } else if down < 2.2 + 1.6 * noise(x as f32 / (5.0 * unit), 334) {
                green[if roll < 0.4 { 2 } else { 1 }]
            } else {
                earth[1 + (roll * 2.6) as usize]
            };
            canvas.set(x, y, color);
        }
    }
    // stones off its tip, and a few along its foot
    let tip = place.cabin + layout::TIP * unit;
    let water = place.point as f32;
    for (offset, radius, seed) in [(-8.0f32, 4.2f32, 341u32), (-1.0, 3.0, 342), (4.5, 2.0, 343)] {
        rock(
            canvas,
            tip + offset * unit,
            water,
            radius * unit,
            radius * 0.5 * unit,
            seed,
        );
    }
    for i in 0..9u32 {
        let x = random(i + 350) * (tip - 12.0 * unit);
        rock(
            canvas,
            x,
            water,
            (1.2 + 1.6 * random(i + 360)) * unit,
            (0.7 + 0.6 * random(i + 370)) * unit,
            i + 380,
        );
    }
}

// * the pines around the cabin
pub fn pines(canvas: &mut Canvas, place: &Place) {
    for (i, (offset, tall)) in layout::PINES.into_iter().enumerate() {
        let x = place.cabin + offset * place.unit;
        if let Some(top) = place.spit(x) {
            conifer(
                canvas,
                (x, top + 1.5 * place.unit),
                tall * place.unit,
                place.unit,
                400 + i as u32 * 7,
                &NEEDLES,
            );
        }
    }
}

// * a log cabin with its gable to the water: door, window with a flower box, stone chimney, stacked firewood
pub fn cabin(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let (center_x, base) = (place.cabin, place.floor);
    let in_units = |x: i32, y: i32| ((x as f32 + 0.5 - center_x) / unit, (base - y as f32 - 0.5) / unit);
    let slate = [Rgb(26, 32, 38), Rgb(42, 50, 54), Rgb(62, 72, 72), Rgb(92, 104, 94)];
    let eave = HALF + 4.5;
    // the top of the roof at this place across
    let ridge = |ux: f32| WALL + 2.8 + PEAK * (1.0 - ux.abs() / HALF);
    let (x0, x1) = (
        (center_x - (eave + 8.0) * unit) as i32,
        (center_x + (eave + 8.0) * unit) as i32,
    );
    let (y0, y1) = ((base - (FLUE.2 + 2.0) * unit) as i32, (base + 2.5 * unit) as i32);

    // the chimney goes up behind the roof
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (ux, uy) = in_units(x, y);
            if uy < WALL || uy > FLUE.2 {
                continue;
            }
            let cap = uy > FLUE.2 - 2.0;
            let grow = if cap { 1.0 } else { 0.0 };
            if ux < FLUE.0 - grow || ux > FLUE.1 + grow {
                continue;
            }
            let course = (uy / 2.2).floor();
            let joint = (uy / 2.2).fract() < 0.22 || ((ux + course * 1.6) / 3.2).fract() < 0.14;
            let face = 3.3 - (ux - FLUE.0) * 0.32
                + (random2(at((ux / 3.2 + course * 0.5) as i32, course as i32), 411) - 0.5) * 1.6;
            let shade = if cap {
                1.4
            } else if joint {
                face - 1.6
            } else {
                face
            };
            canvas.set(x, y, tone(shade, x, y));
        }
    }

    for y in y0..=y1 {
        for x in x0..=x1 {
            let (ux, uy) = in_units(x, y);
            let top = ridge(ux);
            let color = if ux.abs() <= eave && uy <= top && uy > top - 3.4 {
                // the roof: courses of shingle down each slope, lit on the left
                let lit = if ux < 0.0 { 1.0 } else { 0.0 };
                let course = (ux.abs() / 2.7).fract();
                let mut shade: f32 = 1.0 + lit - if course < 0.24 { 0.9 } else { 0.0 };
                if uy > top - 1.0 {
                    shade += 1.1;
                }
                let mossy = fbm(ux / 7.0 + 9.0, uy / 5.0, 412) > 0.6;
                if mossy && uy <= top - 1.0 {
                    MOSS[(shade as usize).min(2)]
                } else {
                    slate[(shade.max(0.0) as usize).min(3)]
                }
            } else if (-1.8..0.0).contains(&uy) && ux.abs() <= HALF + 1.5 {
                // the stone footing
                tone(
                    2.2 + (random2(at((ux / 3.0) as i32, 0), 413) - 0.5) * 2.0 - if uy < -1.0 { 1.2 } else { 0.0 },
                    x,
                    y,
                )
            } else if ux.abs() <= HALF && (0.0..=WALL).contains(&uy) {
                wall(ux, uy)
            } else if uy > WALL && ux.abs() <= HALF * (1.0 - (uy - WALL) / PEAK) + 1.0 {
                gable(ux, uy)
            } else {
                continue;
            };
            canvas.set(x, y, color);
        }
    }

    // the step before the door
    let step = |ux: f32, uy: f32| (center_x + ux * unit, base - uy * unit);
    let (top_left, bottom_right) = (step(-16.0, 0.6), step(-2.6, -2.0));
    canvas.rect(
        top_left.0 as i32,
        top_left.1 as i32,
        bottom_right.0 as i32,
        bottom_right.1 as i32,
        GRAYED[2],
    );
    canvas.rect(
        top_left.0 as i32,
        top_left.1 as i32,
        bottom_right.0 as i32,
        (top_left.1 + (0.9 * unit).max(1.0)) as i32,
        GRAYED[4],
    );

    // firewood: sawn ends, stacked against the wall
    let radius = 1.35;
    for row in 0..4 {
        for column in 0..5 - row {
            let ux = HALF + 2.4 + column as f32 * radius * 2.0 + row as f32 * radius;
            let uy = radius + row as f32 * radius * 1.75;
            let (end_x, end_y) = step(ux, uy);
            let pick = random2(row as u32 * 9 + column as u32, 414);
            for y in (end_y - radius * unit) as i32..=(end_y + radius * unit) as i32 {
                for x in (end_x - radius * unit) as i32..=(end_x + radius * unit) as i32 {
                    let distance =
                        ((x as f32 + 0.5 - end_x).powi(2) + (y as f32 + 0.5 - end_y).powi(2)).sqrt() / (radius * unit);
                    if distance <= 1.0 {
                        let tone = if distance > 0.74 {
                            0
                        } else if distance < 0.3 {
                            2
                        } else {
                            3 + (pick > 0.5) as usize
                        };
                        canvas.set(x, y, TIMBER[tone]);
                    }
                }
            }
        }
    }
}

// * the log wall: round logs in courses, sawn ends at the corners, with the door and the window set in
fn wall(ux: f32, uy: f32) -> Rgb {
    let thick = 2.6;
    let (course, up) = ((uy / thick).floor(), (uy / thick).fract());
    // the door: dark boards in a pale frame
    if (-13.6..=-4.8).contains(&ux) && uy <= 16.4 {
        let inside = ux > -12.6 && ux < -5.8 && uy < 15.4;
        return if !inside {
            TIMBER[4]
        } else if (ux + 6.9).abs() < 0.5 && (uy - 7.6).abs() < 0.6 {
            Rgb(204, 168, 88)
        } else if (ux / 1.7).fract().abs() < 0.2 || (uy - 11.0).abs() < 0.45 || (uy - 3.4).abs() < 0.45 {
            TIMBER[0]
        } else {
            TIMBER[1]
        };
    }
    // the window: a frame, a cross of bars, and glass that is dark until the lamp is lit
    let (left, right, bottom, top) = GLASS;
    if ux >= left - 1.1 && ux <= right + 1.1 && uy >= bottom - 1.1 && uy <= top + 1.1 {
        let glass = ux >= left && ux <= right && uy >= bottom && uy <= top;
        let bar = (ux - (left + right) * 0.5).abs() < 0.45 || (uy - (bottom + top) * 0.5).abs() < 0.45;
        return if !glass || bar {
            Rgb(176, 148, 104)
        } else if ((ux - left) + (uy - bottom)).rem_euclid(5.0) < 0.9 {
            Rgb(64, 88, 104)
        } else {
            Rgb(28, 42, 56)
        };
    }
    // the flower box under it
    if ux >= left - 1.6 && ux <= right + 1.6 && uy >= bottom - 3.6 && uy < bottom - 1.1 {
        return if uy > bottom - 2.0 {
            let bloom = random2(at((ux * 1.3) as i32, 0), 415);
            if bloom < 0.34 {
                Rgb(206, 70, 62)
            } else if bloom < 0.46 {
                Rgb(232, 196, 92)
            } else {
                MOSS[2]
            }
        } else {
            TIMBER[3]
        };
    }
    let mut shade = if up > 0.7 {
        3.4
    } else if up > 0.3 {
        2.5
    } else if up > 0.13 {
        1.5
    } else {
        0.2
    };
    shade += (noise2(ux / 4.0 + course * 7.0, course, 416) - 0.5) * 1.5;
    // the corners: every other log is the sawn end of one from the side wall
    if ux.abs() > HALF - 2.7 {
        shade = if course as i32 % 2 == 0 {
            if (up - 0.5).abs() < 0.2 && (ux.abs() - (HALF - 1.35)).abs() < 0.55 {
                2.2
            } else {
                3.9
            }
        } else {
            shade - 1.0
        };
    }
    // the eaves shade the top of the wall
    if uy > WALL - 2.4 {
        shade -= 1.3;
    }
    TIMBER[(shade.clamp(0.0, 4.4) + 0.3) as usize]
}

// * the upright boards of the gable, with a small square vent under the ridge
fn gable(ux: f32, uy: f32) -> Rgb {
    let up = uy - WALL;
    if ux.abs() < 2.2 && (up - 6.4).abs() < 2.2 {
        return if ux.abs() > 1.4 || (up - 6.4).abs() > 1.4 {
            GRAYED[4]
        } else {
            Rgb(22, 24, 30)
        };
    }
    let board = (ux / 2.9).floor();
    let seam = (ux / 2.9).fract().abs() < 0.16;
    let mut shade = 2.6 + (random2(at(board as i32, 0), 417) - 0.5) * 1.4 - ux * 0.02;
    if seam {
        shade -= 1.5;
    }
    // under the overhang of the roof
    if uy > WALL + PEAK * (1.0 - ux.abs() / HALF) - 1.6 {
        shade -= 1.4;
    }
    GRAYED[(shade.clamp(0.0, 4.4) + 0.3) as usize]
}

// * the pier: a deck of gray boards on braced posts, two mooring posts at its end, a lantern on the taller one
pub fn pier(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let (from, to, deck) = place.pier();
    let water = place.point as f32;
    let thick = (1.6 * unit).max(1.0);
    let post = (0.9 * unit).max(0.5);
    let every = POSTS * unit;
    let count = ((to - from) / every) as i32;
    let stands = |i: i32| to - 2.0 * unit - i as f32 * every;
    // the braces first, so the posts are in front of them
    for i in 0..count {
        let (here, next) = (stands(i), stands(i + 1));
        if place.spit(next - 3.0 * unit).is_some() {
            break;
        }
        canvas.line(here, deck + thick, next, water - 1.5 * unit, 0.4, 0.4, GRAYED[1]);
        canvas.line(next, deck + thick, here, water - 1.5 * unit, 0.4, 0.4, GRAYED[0]);
    }
    for i in 0..=count {
        let x = stands(i);
        if place.spit(x - 3.0 * unit).is_some() {
            break;
        }
        // the two at the end stand up through the deck: a mooring post, and a taller one for the lantern
        let top = deck - [3.6, 7.4].get(i as usize).copied().unwrap_or(0.0) * unit;
        for y in top as i32..place.point {
            let wet = water - y as f32 <= 2.2 * unit;
            for column in (x - post).round() as i32..(x + post).round().max(x.round() + 1.0) as i32 {
                let lit = (column as f32 + 0.5) < x;
                let color = if wet {
                    if water - y as f32 > 1.4 * unit {
                        MOSS[0]
                    } else {
                        GRAYED[0]
                    }
                } else if (y as f32) < top + unit {
                    GRAYED[4]
                } else {
                    GRAYED[if lit { 3 } else { 1 }]
                };
                canvas.set(column, y, color);
            }
        }
    }
    // the deck: each board a little different, a pale top and a dark edge under it
    for x in from as i32..=to as i32 {
        let board = ((x as f32 - from) / (2.4 * unit)) as u32;
        let gap = ((x as f32 - from) / (2.4 * unit)).fract() < 0.2 && unit >= 1.5;
        for y in deck as i32..(deck + thick).ceil() as i32 {
            let top = (y as f32) < deck + (0.8 * unit).max(1.0);
            let color = if !top {
                GRAYED[1]
            } else if gap {
                GRAYED[2]
            } else {
                GRAYED[3 + (random(board + 420) > 0.45) as usize]
            };
            canvas.set(x, y, color);
        }
    }
    // a crate left on it
    let (crate_x, crate_y) = (from + 17.0 * unit, deck);
    canvas.rect(
        crate_x as i32,
        (crate_y - 4.0 * unit) as i32,
        (crate_x + 5.2 * unit) as i32,
        crate_y as i32,
        TIMBER[2],
    );
    canvas.rect(
        crate_x as i32,
        (crate_y - 4.0 * unit) as i32,
        (crate_x + 5.2 * unit) as i32,
        (crate_y - 3.0 * unit) as i32,
        TIMBER[4],
    );
    canvas.rect(
        (crate_x + 2.2 * unit) as i32,
        (crate_y - 3.0 * unit) as i32,
        (crate_x + 3.0 * unit).ceil() as i32,
        crate_y as i32,
        TIMBER[0],
    );
    // the lantern on its iron arm
    let (lantern_x, lantern_y) = place.lantern();
    let iron = Rgb(24, 26, 30);
    canvas.line(
        stands(1),
        lantern_y - 1.8 * unit,
        lantern_x,
        lantern_y - 1.8 * unit,
        0.4,
        0.4,
        iron,
    );
    let half = (0.9 * unit).max(0.5);
    canvas.rect(
        (lantern_x - half).round() as i32 - 1,
        (lantern_y - 1.6 * unit) as i32,
        (lantern_x + half).round() as i32 + 1,
        (lantern_y + 1.6 * unit).ceil() as i32,
        iron,
    );
    canvas.rect(
        (lantern_x - half).round() as i32,
        (lantern_y - 0.9 * unit) as i32,
        (lantern_x + half).round().max(lantern_x.round() + 1.0) as i32,
        (lantern_y + 1.0 * unit).ceil() as i32,
        Rgb(96, 92, 70),
    );
}

// * the near bank: wet shingle at the water's edge, then turf, worn to bare earth around the fire
pub fn bank(canvas: &mut Canvas, place: &Place, edge: &[i32], snowy: bool) {
    let unit = place.unit;
    let green = [
        Rgb(28, 50, 30),
        Rgb(44, 70, 34),
        Rgb(62, 92, 38),
        Rgb(86, 116, 44),
        Rgb(116, 146, 56),
    ];
    let earth = [Rgb(40, 38, 32), Rgb(66, 60, 44), Rgb(96, 88, 62), Rgb(128, 118, 84)];
    let snow = [
        Rgb(124, 144, 174),
        Rgb(140, 160, 190),
        Rgb(158, 178, 204),
        Rgb(176, 194, 218),
        Rgb(196, 212, 232),
    ];
    let slush = [Rgb(52, 48, 44), Rgb(76, 70, 62), Rgb(108, 104, 100), Rgb(150, 156, 164)];
    let first = edge.iter().copied().min().unwrap_or(canvas.height);
    for y in first..canvas.height {
        let depth = (y - first) as f32 / (canvas.height - first).max(1) as f32;
        let scale = 0.5 + 1.4 * depth;
        let down = y as f32 / (unit * scale);
        let (mut big, mut fine) = (FbmRow::new(down / 8.0, 431), NoiseRow::new(down / 1.2, 432));
        for x in 0..canvas.width {
            let below = (y - edge[x as usize]) as f32 / unit;
            if below < 0.0 {
                continue;
            }
            let across = x as f32 / (unit * scale);
            let (big, fine) = (big.at(across / 30.0), fine.at(across / 3.0));
            let tone = |base: f32, most: f32| (base + (big - 0.5) * 2.8 + (fine - 0.5) * 1.4).clamp(0.0, most) as usize;
            let grass = if snowy {
                snow[tone(3.2 - 1.4 * depth, 4.0)]
            } else {
                green[tone(2.9 - 2.2 * depth, 4.0)]
            };
            let bare = if snowy { slush } else { earth }[tone(1.8, 3.0)];
            // bare ground: a strip of shingle by the water, a ring of earth around the fire
            let strip = 1.0 - smooth(2.0, 5.5, below + (fine - 0.5) * 3.0);
            let worn = strip.max(1.0 - place.lush(x as f32, y as f32) + (fine - 0.5) * 0.5);
            let color = grass.lerp(bare, quantize(worn, 3.0, x, y));
            canvas.set(x, y, if below < 1.0 { Rgb(22, 30, 30) } else { color });
        }
    }
    // pebbles along the water, and boulders in the corners
    for i in 0..22u32 {
        let x = random(i + 440) * place.width;
        let y = edge[(x as usize).min(edge.len() - 1)] as f32 + (2.4 + 4.0 * random(i + 450)) * unit;
        pebble(canvas, x, y, (1.1 + 1.7 * random(i + 460)) * unit, unit, i + 470);
    }
    for (across, down, radius, seed) in [
        (0.075f32, 10.0f32, 11.0f32, 481u32),
        (0.135, 5.5, 5.5, 482),
        (0.455, 6.0, 4.6, 483),
        (0.985, 9.0, 9.0, 484),
    ] {
        let x = across * place.width;
        let y = edge[(x as usize).min(edge.len() - 1)] as f32 + down * unit;
        boulder(canvas, x, y, radius * unit, radius * 0.52 * unit, unit, seed);
    }
}

// * a ridge tent of pale canvas: the front with its open door faces the fire, the side is in shade
pub fn tent(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let (center_x, base) = (
        place.fire.0 + layout::TENT.0 * unit,
        place.fire.1 - layout::TENT.1 * unit,
    );
    let spot = |ux: f32, uy: f32| (center_x + ux * unit, base - uy * unit);
    let cloth = [
        Rgb(70, 62, 52),
        Rgb(108, 96, 76),
        Rgb(148, 134, 102),
        Rgb(190, 174, 134),
        Rgb(224, 210, 170),
    ];
    let (peak, back) = (spot(0.0, 23.0), spot(24.0, 24.0));
    // the side: seams run down it from the ridge
    canvas.fill(&[peak, back, spot(35.0, 3.0), spot(12.0, 0.0)], |x, y| {
        let ux = (x as f32 - center_x) / unit;
        let uy = (base - y as f32) / unit;
        let seam = ((ux - uy * 0.5) / 7.0).fract().abs() < 0.1;
        let shade = 1.5 + uy * 0.03 - if seam { 0.9 } else { 0.0 } + (random2(at(x, y), 491) - 0.5) * 0.5;
        cloth[(shade.clamp(0.0, 4.0) + 0.3) as usize]
    });
    // the front, in the light
    canvas.fill(&[spot(-12.0, 0.0), spot(12.0, 0.0), peak], |x, y| {
        let ux = (x as f32 - center_x) / unit;
        let uy = (base - y as f32) / unit;
        // the door, and the flap rolled back beside it
        let open = ux.abs() < 4.2 * (1.0 - uy / 15.0);
        if open {
            return Rgb(24, 20, 24);
        }
        if uy < 15.5 && ux < 0.0 && ux > -4.2 * (1.0 - uy / 15.0) - 1.6 {
            return cloth[4];
        }
        let shade = 3.3 - ux * 0.06 - uy * 0.012 + (random2(at(x, y), 492) - 0.5) * 0.5;
        cloth[(shade.clamp(0.0, 4.0) + 0.3) as usize]
    });
    // its edges, the pole, the ropes and their pegs
    let dark = cloth[0];
    for (from, to) in [
        (spot(-12.0, 0.0), peak),
        (spot(12.0, 0.0), peak),
        (peak, back),
        (back, spot(35.0, 3.0)),
    ] {
        canvas.line(from.0, from.1, to.0, to.1, 0.4, 0.4, dark);
    }
    let tip = spot(0.0, 25.5);
    canvas.line(peak.0, peak.1, tip.0, tip.1, 0.4, 0.4, TIMBER[1]);
    for (from, peg) in [(peak, spot(-20.0, -2.0)), (back, spot(41.0, 1.0))] {
        canvas.line(from.0, from.1, peg.0, peg.1, 0.3, 0.3, Rgb(118, 110, 90));
        canvas.rect(
            peg.0 as i32,
            (peg.1 - 1.6 * unit) as i32,
            peg.0 as i32 + 1,
            peg.1.ceil() as i32 + 1,
            TIMBER[1],
        );
    }
}

// * around the fire: a log to sit on with an axe stuck in it, and a kettle
pub fn camp(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let (log_x, log_y) = (place.fire.0 + layout::LOG.0 * unit, place.fire.1 + layout::LOG.1 * unit);
    let (long, radius) = (12.0 * unit, 3.4 * unit);
    crate::kit::light::contact(canvas, log_x, log_y + 0.5 * unit, long + 2.0 * unit, unit);
    for y in (log_y - radius * 2.0) as i32..=log_y as i32 {
        for x in (log_x - long) as i32..=(log_x + long) as i32 {
            let across = ((y as f32 + 0.5) - (log_y - radius)) / radius;
            if across.abs() <= 1.0 {
                canvas.set(x, y, bark(across * 0.5 + 0.5, x as f32, unit, x, y));
            }
        }
    }
    // its sawn end, turned a little toward the viewer
    let (end_x, end_y) = (log_x - long, log_y - radius);
    for y in (end_y - radius) as i32..=(end_y + radius) as i32 {
        for x in (end_x - radius * 0.55) as i32..=(end_x + radius * 0.55) as i32 {
            let distance = (((x as f32 + 0.5 - end_x) / (radius * 0.55)).powi(2)
                + ((y as f32 + 0.5 - end_y) / radius).powi(2))
            .sqrt();
            if distance <= 1.0 {
                let ring = ((distance * 3.2).fract() < 0.3) as usize;
                canvas.set(x, y, if distance > 0.8 { BARK[1] } else { TIMBER[4 - ring] });
            }
        }
    }
    // the axe
    let (axe_x, axe_y) = (log_x + 4.0 * unit, log_y - radius * 2.0);
    canvas.line(
        axe_x,
        axe_y + unit,
        axe_x + 7.5 * unit,
        axe_y - 8.0 * unit,
        0.5,
        0.5,
        TIMBER[3],
    );
    canvas.rect(
        (axe_x - 1.6 * unit) as i32,
        (axe_y - 1.2 * unit) as i32,
        (axe_x + 1.6 * unit).ceil() as i32,
        (axe_y + 1.4 * unit).ceil() as i32,
        Rgb(104, 116, 124),
    );
    canvas.rect(
        (axe_x - 1.6 * unit) as i32,
        (axe_y - 1.2 * unit) as i32,
        (axe_x + 1.6 * unit).ceil() as i32,
        (axe_y - 0.4 * unit).ceil() as i32,
        Rgb(174, 186, 190),
    );
    // the kettle
    let (kettle_x, kettle_y) = (place.fire.0 + 13.5 * unit, place.fire.1 + 1.5 * unit);
    canvas.ellipse(
        kettle_x,
        kettle_y - 2.4 * unit,
        2.8 * unit,
        2.4 * unit,
        Rgb(26, 28, 34),
        1.0,
    );
    canvas.ellipse(
        kettle_x - 0.8 * unit,
        kettle_y - 3.2 * unit,
        1.0 * unit,
        0.7 * unit,
        Rgb(70, 78, 90),
        1.0,
    );
    canvas.line(
        kettle_x + 2.4 * unit,
        kettle_y - 3.0 * unit,
        kettle_x + 4.6 * unit,
        kettle_y - 4.6 * unit,
        0.5,
        0.4,
        Rgb(26, 28, 34),
    );
    canvas.line(
        kettle_x - 1.8 * unit,
        kettle_y - 4.6 * unit,
        kettle_x,
        kettle_y - 6.6 * unit,
        0.4,
        0.4,
        Rgb(40, 42, 50),
    );
    canvas.line(
        kettle_x,
        kettle_y - 6.6 * unit,
        kettle_x + 1.8 * unit,
        kettle_y - 4.6 * unit,
        0.4,
        0.4,
        Rgb(40, 42, 50),
    );
}
