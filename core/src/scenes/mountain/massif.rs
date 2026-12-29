// * everything on the mountain that stands still, painted once in daylight colors; the clouds are in `sea`
use super::{Place, layout};
use crate::canvas::{Canvas, bands};
use crate::kit::flora::{NEEDLES, conifer};
use crate::kit::light::contact;
use crate::kit::stone;
use crate::kit::stone::{SNOW, boulder, pebble, rock, tone};
use crate::util::{FbmRow, NoiseRow, Rgb, at, noise, noise2, random, random2, smooth};

// * snow from deep shade to full sun
const SNOWS: [Rgb; 5] = [
    Rgb(82, 110, 156),
    Rgb(118, 148, 192),
    Rgb(164, 190, 222),
    Rgb(210, 226, 242),
    Rgb(246, 250, 253),
];
// * bare rock, dark to light
const ROCKS: [Rgb; 5] = [
    Rgb(26, 36, 52),
    Rgb(42, 56, 72),
    Rgb(64, 78, 92),
    Rgb(90, 102, 110),
    Rgb(122, 130, 128),
];
// * snow on the ground nearby, from its melting edge to full sun
const DRIFT: [Rgb; 4] = [
    Rgb(150, 172, 204),
    Rgb(186, 204, 228),
    Rgb(222, 232, 246),
    Rgb(246, 250, 253),
];
// * the forest on the lower slopes, seen from far away
const WOODS: [Rgb; 3] = [Rgb(24, 48, 62), Rgb(32, 60, 70), Rgb(44, 76, 80)];
// * the cloth of the tent, dark to light
const CLOTH: [Rgb; 5] = [
    Rgb(84, 34, 22),
    Rgb(138, 58, 26),
    Rgb(194, 88, 32),
    Rgb(230, 124, 44),
    Rgb(250, 168, 80),
];
// * the inside of the tent through its open door, by day
const DOOR: Rgb = Rgb(34, 24, 26);
const TIMBER: [Rgb; 3] = [Rgb(52, 38, 28), Rgb(92, 68, 44), Rgb(134, 104, 68)];

// * the color a tent pixel takes when the lamp inside is lit; None if it is not cloth (the poles stay dark)
pub fn lamplit(color: Rgb) -> Option<Rgb> {
    if color == DOOR {
        return Some(Rgb(255, 224, 150));
    }
    CLOTH.contains(&color).then(|| {
        let through = Rgb(
            255,
            (color.1 as f32 * 0.7 + 96.0) as u8,
            (color.2 as f32 * 0.5 + 44.0) as u8,
        );
        through.scale(0.5 + 0.5 * color.0 as f32 / 250.0)
    })
}

// * the tent, in units: half its width and how high the dome stands
const HALF: f32 = 21.0;
const DOME: f32 = 18.0;

// * one summit: the column and row of its top, the row its height is measured from, and how steep each side is
pub struct Cone {
    pub x: f32,
    pub top: f32,
    pub foot: f32,
    pub left: f32,
    pub right: f32,
    pub seed: u32,
}

impl Cone {
    // * the row of its outline at this column: steep near the top, flatter lower down, and notched
    pub fn edge(&self, x: f32, unit: f32) -> f32 {
        let dx = x - self.x;
        let tall = (self.foot - self.top).max(1.0);
        let distance = dx.abs() * if dx < 0.0 { self.left } else { self.right } / tall;
        let drop = if distance < 1.0 {
            1.4 * distance - 0.4 * distance * distance
        } else {
            1.0 + 0.6 * (distance - 1.0)
        };
        let xf = x / unit;
        let notch = (noise(xf / 21.0, self.seed) - 0.5) * 15.0 * (distance * 3.5).min(1.0)
            + (noise(xf / 6.0, self.seed + 1) - 0.5) * 5.0 * (distance * 7.0).min(1.0);
        self.top + tall * drop + notch * unit
    }
}

impl Place {
    // * the summits, back to front; the last is the great peak
    pub fn summits(&self) -> Vec<Cone> {
        let foot = self.horizon as f32;
        layout::SUMMITS
            .into_iter()
            .enumerate()
            .map(|(i, (across, high, left, right))| Cone {
                x: across * self.width,
                top: foot - high * self.peak_unit,
                foot,
                left,
                right,
                seed: 600 + i as u32 * 12,
            })
            .collect()
    }

    // * the crag that breaks through the clouds on the left
    pub fn crag(&self) -> Cone {
        let top = layout::CRAG.1 * self.height;
        Cone {
            x: layout::CRAG.0 * self.width,
            top,
            foot: top + 34.0 * self.unit,
            left: 1.9,
            right: 0.9,
            seed: 690,
        }
    }

    // * the top of the pole in the cairn, which the flags are strung from
    pub fn mast(&self) -> (f32, f32) {
        (self.cairn.0, self.cairn.1 - 39.0 * self.unit)
    }

    // * the top of the pole on the knoll, where the long string ends
    pub fn stake(&self) -> (f32, f32) {
        (self.pole.0, self.pole.1 - 23.0 * self.unit)
    }

    // * the peg in the turf that holds the short string
    pub fn peg(&self) -> (f32, f32) {
        self.on((self.cairn.0 - layout::PEG * self.unit) / self.width, 9.0)
    }

    // * the lamp inside the tent
    pub fn lamp(&self) -> (f32, f32) {
        (self.tent.0, self.tent.1 - 8.0 * self.unit)
    }

    // * the lantern in the turf in front of the seat
    pub fn lantern(&self) -> (f32, f32) {
        (self.seat.0 - layout::LANTERN * self.unit, self.seat.1 + 1.5 * self.unit)
    }
}

// * the valley under everything: ranks of wooded hills fading into blue, seen where the clouds part
pub fn valley(canvas: &mut Canvas, place: &Place) {
    let unit = place.peak_unit;
    let deep = (canvas.height - place.horizon).max(1) as f32;
    const HILLS: usize = 5;
    for x in 0..canvas.width {
        let xf = x as f32 / unit;
        // the crest of each rank at this column, far to near
        let crest: [f32; HILLS] = std::array::from_fn(|i| {
            let near = i as f32 / (HILLS - 1) as f32;
            let lift = noise(xf / (30.0 + 50.0 * near) + i as f32 * 9.0, 711) + 0.3 * noise(xf / 9.0, 712 + i as u32);
            place.horizon as f32 + deep * (0.02 + 0.6 * near * near.sqrt()) - lift * (5.0 + 16.0 * near) * unit
        });
        for y in place.horizon.max(0)..canvas.height {
            let rank = crest.iter().rposition(|&top| y as f32 >= top);
            let color = match rank {
                None => Rgb(104, 140, 164),
                Some(i) => {
                    let near = i as f32 / (HILLS - 1) as f32;
                    let fold = noise2(
                        xf / 5.0 - y as f32 / (7.0 * unit),
                        y as f32 / (5.0 * unit),
                        713 + i as u32,
                    );
                    let dark = Rgb(84, 122, 142).lerp(Rgb(22, 46, 56), near);
                    dark.lerp(
                        Rgb(96, 136, 140).lerp(Rgb(44, 78, 70), near),
                        bands(fold, 3.0, x, y, 0.2),
                    )
                }
            };
            canvas.set(x, y, color);
        }
    }
}

// * the range along the horizon: a chain of small sharp peaks, white on top
pub fn range(canvas: &mut Canvas, place: &Place, snowy: bool) {
    let unit = place.peak_unit;
    let sharp = |x: f32, seed: u32| 1.0 - (2.0 * noise(x, seed) - 1.0).abs();
    let foot = place.horizon + (3.0 * unit) as i32 + 1;
    for x in 0..canvas.width {
        let xf = x as f32 / unit;
        let lift = 12.0
            + 26.0 * sharp(xf / 44.0, 701).powf(1.3) * (0.5 + noise(xf / 120.0, 705))
            + 8.0 * sharp(xf / 15.0, 702)
            + 2.0 * noise(xf / 4.0, 703);
        let top = place.horizon as f32 - lift * unit;
        for y in top.max(0.0) as i32..foot.min(canvas.height) {
            let yf = y as f32 / unit;
            let gully = noise2(xf / 4.0 + yf / 6.0, yf / 9.0, 704);
            let color = Rgb(66, 96, 128).lerp(Rgb(120, 150, 172), bands(gully, 3.0, x, y, 0.1));
            let white = snowy || y as f32 - top < (3.0 + 12.0 * gully) * unit;
            canvas.set(x, y, if white { color.lerp(SNOW, 0.68) } else { color });
        }
    }
}

// * one summit: folds run down from the top, lit on the side facing left; snow high up, bare rock where it is steep,
// * forest at the foot. `unit` sizes the texture, `bare` means too small for snow, `glow` takes the sunset glow
pub fn peak(canvas: &mut Canvas, place: &Place, cone: &Cone, unit: f32, (snowy, bare): (bool, bool), glow: &mut [u8]) {
    let low = ((place.height * layout::SEA.1) as i32 + 2).min(canvas.height);
    let tall = (cone.foot - cone.top).max(1.0);
    let seed = cone.seed;
    for x in 0..canvas.width {
        let top = cone.edge(x as f32, unit);
        for y in top.max(0.0) as i32..low {
            let dx = (x as f32 + 0.5 - cone.x) / unit;
            let dy = ((y as f32 + 0.5 - cone.top) / unit).max(0.01);
            let radius = (dx * dx + dy * dy).sqrt();
            // the angle of the fall line through this spot: 0 is straight down from the top, negative to its left
            let turn = dx.atan2(dy) + (noise(radius / 34.0, seed + 2) - 0.5) * 0.3;
            // a fold fades out on the way down, and others start below it
            let folds = |angle: f32| {
                noise2(angle * 3.1, radius / 50.0, seed + 3) + 0.3 * noise2(angle * 7.5, radius / 22.0, seed + 4)
            };
            let sunny = folds(turn + 0.03) > folds(turn - 0.03);
            let west = turn < (noise(radius / 24.0, seed + 5) - 0.5) * 0.5 - 0.04;
            let grain = noise2(dx / 3.0, dy / 3.0, seed + 6);
            let mut shade = 2.0 + if west { 1.0 } else { -1.0 } + if sunny { 0.8 } else { -0.8 } + (grain - 0.5) * 0.6;
            // the outline is lit on the sunny side
            if y as f32 - top < 1.3 * unit && dx < 0.0 {
                shade += 1.0;
            }
            let high = (cone.foot - y as f32) / tall;
            let line = 0.16 + (noise(dx / 13.0, seed + 7) - 0.5) * 0.26 - if sunny { 0.0 } else { 0.08 };
            let cliff = !sunny && noise2(turn * 8.0, radius / 17.0, seed + 8) > 0.66 - 0.12 * smooth(0.5, 0.1, high);
            let white = snowy
                || if bare {
                    high > 0.8 && sunny
                } else {
                    high > line && !cliff
                };
            let step = ((shade.clamp(0.0, 4.4) + if (x + y) & 1 == 0 { 0.5 } else { 0.3 }) as usize).min(4);
            let wooded = !bare && high < -0.02 + (noise(dx / 9.0, seed + 9) - 0.5) * 0.1;
            let color = if white {
                SNOWS[step]
            } else if wooded {
                WOODS[step.min(2)]
            } else {
                ROCKS[step]
            };
            canvas.set(x, y, color);
            glow[(y * canvas.width + x) as usize] = if white && step >= 2 {
                (50.0 + 205.0 * high.clamp(0.0, 1.0)) as u8
            } else {
                0
            };
        }
    }
}

// * the ridge that comes down from the right into the clouds: broken rock with old snow on top of its blocks
pub fn ridge(canvas: &mut Canvas, place: &Place, snowy: bool) {
    let unit = place.unit;
    let low = ((place.height * layout::SEA.1) as i32 + 2).min(canvas.height);
    for x in 0..canvas.width {
        let Some(top) = place.ridge(x as f32) else {
            continue;
        };
        let xf = x as f32 / unit;
        for y in top.max(0.0) as i32..low {
            let yf = y as f32 / unit;
            let down = yf - top / unit;
            let (pale, up, crack) = stone::blocks(xf + yf * 0.3, yf, (13.0, 6.4), 781);
            let shade = 2.0 + pale * 0.9 + up * 0.9 + (noise2(xf / 1.8, yf / 1.3, 782) - 0.5) * 0.6
                - if crack { 1.6 } else { 0.0 }
                - smooth(0.0, 34.0, down) * 0.8;
            let lying = (snowy || pale > 0.4) && up > 0.15 && !crack;
            let step = ((shade.clamp(0.0, 4.4) + if (x + y) & 1 == 0 { 0.5 } else { 0.3 }) as usize).min(4);
            let color = if down < 1.0 {
                if snowy { SNOW } else { ROCKS[4] }
            } else if lying {
                SNOWS[if up > 0.6 { 4 } else { 3 }]
            } else {
                ROCKS[step]
            };
            canvas.set(x, y, color);
        }
    }
}

// * stunted pines along its crest, only at the lower end where the wind is weaker
pub fn pines(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    for i in 0..8u32 {
        let x = place.width * (0.555 + 0.25 * (i as f32 + random(i + 786)) / 8.0);
        if let Some(top) = place.ridge(x) {
            let tall = (8.0 + 12.0 * random(i + 787)) * unit;
            conifer(canvas, (x, top + 2.0 * unit), tall, unit, 788 + i, &NEEDLES);
        }
    }
}

// * the ledge: a lip of rock, short turf with slabs and old snow in its hollows, and a rocky knoll on the right
pub fn ledge(canvas: &mut Canvas, place: &Place, edge: &[i32], snowy: bool) {
    let unit = place.unit;
    let turf = [
        Rgb(36, 52, 34),
        Rgb(56, 74, 40),
        Rgb(80, 98, 46),
        Rgb(108, 124, 54),
        Rgb(142, 150, 70),
    ];
    let first = edge.iter().copied().min().unwrap_or(canvas.height);
    for y in first.max(0)..canvas.height {
        let depth = (y - first) as f32 / (canvas.height - first).max(1) as f32;
        let scale = 0.55 + 1.2 * depth;
        let down = y as f32 / (unit * scale);
        let (mut big, mut fine) = (FbmRow::new(down / 7.0, 721), NoiseRow::new(down / 1.2, 722));
        let mut patch = FbmRow::new(down / 5.0, 724);
        for x in 0..canvas.width {
            let below = (y - edge[x as usize]) as f32 / unit;
            if below < 0.0 {
                continue;
            }
            let across = x as f32 / (unit * scale);
            let (big, fine) = (big.at(across / 26.0), fine.at(across / 2.6));
            // the rim is rock everywhere, and so is whatever the turf has not covered
            let lip = 1.0 - smooth(1.6, 4.4, below + (fine - 0.5) * 3.0);
            let rocky = place.bare(x as f32, y as f32).max(lip) + (fine - 0.5) * 0.4 > 0.5;
            let color = if below < 1.0 {
                if snowy { SNOW } else { tone(4.4, x, y) }
            } else if rocky {
                // the knoll is built of blocks: pale on top, dark in the joints
                let (pale, up, crack) = stone::blocks(across, down, (10.5, 6.0), 726);
                if snowy && up > 0.1 && !crack {
                    DRIFT[if up > 0.55 { 3 } else { 2 }]
                } else if !snowy && up > 0.62 && pale < -0.3 && !crack {
                    // turf on top of a block here and there
                    turf[2 + (fine > 0.5) as usize]
                } else if !snowy && !crack && random2(at(x, y), 727) < 0.012 {
                    // and a speck of lichen here and there
                    Rgb(190, 150, 66)
                } else {
                    let face = 2.8 + pale * 1.1 + up * 1.4 + (fine - 0.5) * 0.9
                        - if crack { 2.2 } else { 0.0 }
                        - smooth(1.0, 34.0, below) * 0.5;
                    tone(face, x, y)
                }
            } else {
                let lying = patch.at(across / 22.0);
                if snowy {
                    DRIFT[(2.4 - depth + (big - 0.5) * 3.0).clamp(0.0, 3.0) as usize]
                } else if lying > 0.69 {
                    // old snow in a hollow: gray at its melting edge
                    DRIFT[if lying < 0.71 { 1 } else { 2 + (big > 0.5) as usize }]
                } else {
                    turf[(2.6 - 1.6 * depth + (big - 0.5) * 2.8 + (fine - 0.5) * 1.4).clamp(0.0, 4.0) as usize]
                }
            };
            canvas.set(x, y, color);
        }
    }
}

// * the stones on it: small ones scattered about, and a few big ones
pub fn stones(canvas: &mut Canvas, place: &Place, edge: &[i32]) {
    let unit = place.unit;
    for i in 0..18u32 {
        let x = random(i + 730) * place.width;
        let y = edge[(x as usize).min(edge.len() - 1)] as f32 + (5.0 + 22.0 * random(i + 731)) * unit;
        pebble(canvas, x, y, (1.0 + 1.6 * random(i + 732)) * unit, unit, i + 733);
    }
    for (across, down, radius, seed) in [
        (0.03f32, 9.0f32, 8.0f32, 741u32),
        (0.325, 4.0, 4.4, 742),
        (0.545, 15.0, 5.0, 743),
        (0.70, 26.0, 9.5, 744),
        (0.975, 30.0, 12.0, 745),
    ] {
        let (x, y) = place.on(across, down);
        boulder(canvas, x, y, radius * unit, radius * 0.5 * unit, unit, seed);
    }
}

// * summer flowers in the turf: patches of white, blue, pink and yellow
pub fn flowers(canvas: &mut Canvas, place: &Place, edge: &[i32]) {
    let unit = place.unit;
    let size = (0.85 * unit).max(1.0) as i32;
    let blooms = [
        Rgb(244, 244, 232),
        Rgb(70, 96, 210),
        Rgb(228, 122, 164),
        Rgb(240, 204, 78),
    ];
    for i in 0..(place.width / (2.2 * unit) * unit.min(1.0)) as u32 {
        let roll = |j: u32| random2(i, 750 + j);
        let x = roll(0) * place.width;
        let y = edge[(x as usize).min(edge.len() - 1)] as f32 + (5.0 + 52.0 * roll(1) * roll(1)) * unit;
        if y >= place.height || place.lush(x, y) < 0.55 {
            continue;
        }
        // one kind keeps to one patch of ground
        let kind = ((noise(x / (34.0 * unit), 755) * 5.0 + roll(2) * 0.8) as usize) % 4;
        let (x, y) = (x as i32, y as i32);
        canvas.rect(x, y, x + 1, y + size + 1, Rgb(52, 84, 40));
        canvas.rect(x, y - size, x + size, y, blooms[kind]);
        if size > 1 && kind != 3 {
            canvas.set(x + size - 1, y - 1, blooms[3]);
        }
    }
}

// * a dome tent: three panels between its poles, the lit one on the left, and a round open door
pub fn tent(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let (center_x, base) = place.tent;
    for y in (base - (DOME + 1.0) * unit) as i32..=base as i32 {
        for x in (center_x - (HALF + 1.0) * unit) as i32..=(center_x + (HALF + 1.0) * unit) as i32 {
            let (ux, uy) = ((x as f32 + 0.5 - center_x) / unit, (base - y as f32 - 0.5) / unit);
            let round = 1.0 - (uy / DOME).powi(2);
            if uy < 0.0 || round <= 0.0 {
                continue;
            }
            // how far across the dome this is at its height: -1 the left edge, 1 the right
            let across = ux / (HALF * round.sqrt());
            if across.abs() > 1.0 {
                continue;
            }
            let pole = [-0.42f32, 0.38]
                .iter()
                .any(|spot| (ux - spot * HALF * round.sqrt()).abs() < 0.5);
            let door = uy < 12.5 && (across + 0.02).abs() < 0.3 * (1.0 - (uy / 12.5).powi(2)).sqrt();
            let rim = uy < 13.4 && (across + 0.02).abs() < 0.3 * (1.0 - (uy / 13.4).powi(2)).sqrt() + 0.045;
            let color = if door {
                DOOR
            } else if pole {
                CLOTH[0]
            } else if rim {
                CLOTH[4]
            } else {
                let panel = if across < -0.42 {
                    3.9
                } else if across < 0.38 {
                    2.9
                } else {
                    1.6
                };
                let shade = panel - across * 0.5 + uy * 0.03 - if uy < 1.4 { 1.2 } else { 0.0 }
                    + (random2(at(x, y), 761) - 0.5) * 0.5;
                CLOTH[(shade.clamp(0.0, 4.0) + 0.3) as usize]
            };
            canvas.set(x, y, color);
        }
    }
    // the ropes and their pegs
    for side in [-1.0f32, 1.0] {
        let from = (center_x + side * HALF * 0.72 * unit, base - DOME * 0.68 * unit);
        let peg = (center_x + side * (HALF + 8.0) * unit, base + unit);
        canvas.line(from.0, from.1, peg.0, peg.1, 0.3, 0.3, Rgb(196, 190, 170));
        canvas.rect(
            peg.0 as i32,
            (peg.1 - 1.6 * unit) as i32,
            peg.0 as i32 + 1,
            peg.1.ceil() as i32 + 1,
            TIMBER[1],
        );
    }
}

// * the rock used as a seat; `scale` is the size of whoever sits on it, in pixels per figure unit
pub fn seat(canvas: &mut Canvas, place: &Place, scale: f32) {
    let unit = place.unit;
    let (x, y) = place.seat;
    let high = 8.0 * scale + 0.8 * unit;
    boulder(canvas, x + unit, y + 0.8 * unit, 6.4 * unit, high * 0.5, unit, 765);
}

// * the lantern in the turf in front of it, dark until dusk
pub fn lantern(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let (lantern_x, lantern_y) = place.lantern();
    let iron = Rgb(24, 26, 30);
    let half = (1.1 * unit).max(0.5);
    let (x0, x1) = (
        (lantern_x - half).round() as i32,
        (lantern_x + half).round().max(lantern_x.round() + 1.0) as i32,
    );
    canvas.rect(
        x0 - 1,
        (lantern_y - 4.4 * unit) as i32,
        x1 + 1,
        lantern_y.ceil() as i32,
        iron,
    );
    canvas.rect(
        x0,
        (lantern_y - 3.6 * unit) as i32,
        x1,
        (lantern_y - 0.8 * unit).ceil() as i32,
        Rgb(96, 92, 70),
    );
    canvas.line(
        lantern_x,
        lantern_y - 4.4 * unit,
        lantern_x,
        lantern_y - 6.0 * unit,
        0.3,
        0.3,
        iron,
    );
}

// * the cairn: a pile of flat stones with a pole set in the top
pub fn cairn(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let (x, base) = place.cairn;
    contact(canvas, x, base + 0.5 * unit, 10.0 * unit, unit);
    let mut y = base;
    for (i, (wide, high)) in [
        (15.0f32, 3.4f32),
        (12.4, 2.8),
        (10.6, 3.0),
        (8.0, 2.4),
        (6.0, 2.4),
        (3.8, 2.0),
    ]
    .into_iter()
    .enumerate()
    {
        let lean = (random(i as u32 + 770) - 0.5) * 2.2 * unit;
        let (x0, x1) = (
            (x + lean - wide * 0.5 * unit) as i32,
            (x + lean + wide * 0.5 * unit).ceil() as i32,
        );
        let (y0, y1) = ((y - high * unit) as i32, y as i32);
        let pale = random(i as u32 + 780) * 0.8;
        for row in y0..y1 {
            for column in x0..x1 {
                // a stone is lit along its top, dark along its foot, with rounded corners
                let corner = (column == x0 || column == x1 - 1) && (row == y0 || row == y1 - 1) && unit >= 1.5;
                if corner {
                    continue;
                }
                let shade = if row == y0 {
                    4.6
                } else if row == y1 - 1 {
                    1.0
                } else {
                    3.4 + pale - 1.4 * (column - x0) as f32 / (x1 - x0).max(1) as f32
                };
                canvas.set(column, row, tone(shade, column, row));
            }
        }
        y = y0 as f32;
    }
    post(canvas, (x, y + unit), place.mast().1, unit);
    // and the pole on the knoll, wedged between two stones
    let (pole_x, pole_y) = place.pole;
    post(canvas, (pole_x, pole_y), place.stake().1, unit);
    rock(
        canvas,
        pole_x - 2.4 * unit,
        pole_y + 0.6 * unit,
        3.0 * unit,
        1.5 * unit,
        776,
    );
    rock(
        canvas,
        pole_x + 2.6 * unit,
        pole_y + 0.8 * unit,
        2.4 * unit,
        1.2 * unit,
        777,
    );
}

// * a wooden pole from its foot up to the row of its top
fn post(canvas: &mut Canvas, (x, foot): (f32, f32), top: f32, unit: f32) {
    let wide = (0.8 * unit).round().max(1.0) as i32;
    let x0 = x.round() as i32 - wide / 2;
    canvas.rect(x0, top as i32, x0 + wide, foot as i32, TIMBER[1]);
    canvas.rect(x0, top as i32, x0 + (wide / 2).max(1), foot as i32, TIMBER[2]);
    canvas.rect(x0, top as i32, x0 + wide, top as i32 + 1, TIMBER[0]);
}
