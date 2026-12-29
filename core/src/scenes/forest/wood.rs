// * the trees of the forest, painted once in daylight colors: far wall of leaves, ranks of trunks, great trees, canopy
use super::{Place, layout};
use crate::canvas::{Canvas, quantize};
use crate::kit::flora;
use crate::kit::flora::{BARK, IVY, Leaf, MOSS, Wood, bark, foliage, vine};
use crate::util::{Rgb, at, fbm, noise, noise2, random2, smooth};
use std::f32::consts::PI;

// * leaves a long way off, with the light behind them
pub const PALE: Leaf = [Rgb(30, 62, 56), Rgb(54, 96, 64), Rgb(92, 136, 72), Rgb(150, 182, 92)];
// * autumn leaves: each tree turns in its own time
pub const RUST: Leaf = [Rgb(48, 22, 22), Rgb(112, 44, 26), Rgb(172, 78, 30), Rgb(226, 138, 52)];
pub const GOLD: Leaf = [Rgb(70, 44, 20), Rgb(150, 98, 28), Rgb(212, 160, 44), Rgb(250, 220, 110)];
pub const OLIVE: Leaf = [Rgb(26, 40, 30), Rgb(62, 80, 36), Rgb(118, 128, 44), Rgb(184, 180, 70)];
// * what is left on the boughs in winter, under the snow
pub const BARE: Leaf = [
    Rgb(34, 58, 70),
    Rgb(84, 108, 122),
    Rgb(178, 196, 210),
    Rgb(242, 248, 252),
];

// * moss on bark in the shade; the kit's own moss is too bright for here
pub const DAMP: Leaf = [Rgb(24, 44, 30), Rgb(38, 64, 34), Rgb(58, 88, 40), Rgb(88, 116, 50)];

// * the kit's old bark, with its moss swapped for the darker DAMP
pub fn old_bark(across: f32, along: f32, unit: f32, x: i32, y: i32) -> Rgb {
    let color = bark(across, along, unit, x, y);
    MOSS.iter()
        .position(|moss| *moss == color)
        .map_or(color, |tone| DAMP[tone])
}

// * the light at the end of the glade: sky color at the top, the glow of the leaves below
pub fn backdrop(canvas: &mut Canvas, top: Rgb, glow: Rgb, to: i32) {
    let width = canvas.width as usize;
    for y in 0..to.min(canvas.height) {
        let down = smooth(0.0, 0.6, y as f32 / to.max(1) as f32);
        // a row has at most two colors: its band's, and the next band's on every other pixel of a seam
        let pair = [0, 1].map(|x| top.lerp(glow, quantize(down, 8.0, x, y)));
        for (x, color) in canvas.pixels[y as usize * width..][..width].iter_mut().enumerate() {
            *color = pair[x & 1];
        }
    }
}

// * the wood beyond the last trunks: a wall of leaves, thin in the middle where the light comes through
pub fn wall(canvas: &mut Canvas, place: &Place, palette: &Leaf) {
    let unit = place.unit;
    let leaf = (1.4 * unit).max(1.0);
    for y in 0..place.floor {
        let down = y as f32 / place.floor.max(1) as f32;
        let heavy = 0.3 * smooth(0.5, 0.1, down) + 0.5 * smooth(0.7, 1.0, down);
        for x in 0..canvas.width {
            let cover = fbm(x as f32 / (38.0 * unit), y as f32 / (24.0 * unit), 601) + heavy;
            if cover < 0.64 {
                continue;
            }
            let speck = random2(at((x as f32 / leaf) as i32, (y as f32 / leaf) as i32), 602);
            let edge = cover < 0.67;
            let color = if edge && speck < 0.5 {
                continue;
            } else if edge || speck > 0.8 {
                palette[2]
            } else if speck > 0.36 {
                palette[1]
            } else {
                palette[0]
            };
            canvas.set(x, y, color);
        }
    }
}

// * one rank of the trees that stand between the glade and the far wall
pub struct Rank {
    // * how far apart its trunks stand, in units
    pub spacing: f32,
    // * half the width of a trunk, in units: the least and the most
    pub girth: (f32, f32),
    // * the row its feet stand on
    pub foot: f32,
    // * how high the undergrowth stands at its feet, in units
    pub brush: f32,
    // * the share of the trees that would close the glade that are kept, 0-1
    pub closed: f32,
    pub seed: u32,
}

pub const RANKS: [Rank; 3] = [
    Rank {
        spacing: 7.0,
        girth: (0.5, 1.2),
        foot: layout::FLOOR + 0.004,
        brush: 6.0,
        closed: 0.5,
        seed: 610,
    },
    Rank {
        spacing: 12.0,
        girth: (0.9, 2.0),
        foot: layout::FLOOR + 0.022,
        brush: 7.0,
        closed: 0.2,
        seed: 620,
    },
    Rank {
        spacing: 23.0,
        girth: (1.6, 3.0),
        foot: layout::FLOOR + 0.05,
        brush: 6.5,
        closed: 0.0,
        seed: 630,
    },
];

const TRUNK: [Rgb; 3] = [Rgb(22, 34, 38), Rgb(38, 52, 48), Rgb(66, 82, 60)];
const BRUSH: [Rgb; 3] = [Rgb(20, 44, 38), Rgb(38, 70, 46), Rgb(72, 106, 56)];

pub fn rank(canvas: &mut Canvas, place: &Place, rank: &Rank, snowy: bool) {
    let unit = place.unit;
    let foot = (place.height * rank.foot) as i32;
    let count = (place.width / (rank.spacing * unit)).max(1.0) as u32;
    for i in 0..count {
        let roll = |j: u32| random2(rank.seed + i * 5, j);
        let trunk = (i as f32 + roll(0)) / count as f32 * place.width;
        // the glade is kept open, and so is the bed of the stream
        let off = ((trunk - place.middle) / unit - layout::GLADE.0).abs();
        if (off < layout::GLADE.1 && roll(1) >= rank.closed) || place.wet(trunk as i32, foot - 1) {
            continue;
        }
        let half = (rank.girth.0 + (rank.girth.1 - rank.girth.0) * roll(2)) * unit;
        let lean = (roll(3) - 0.5) * 0.12;
        let axis = |y: i32| {
            let up = (foot - y) as f32;
            trunk + lean * up + (up / (38.0 * unit) + i as f32).sin() * half * 0.6
        };
        for y in 0..foot {
            let center = axis(y);
            // a trunk is a little thicker at the ground
            let wide = half * (1.0 + 0.5 * smooth(5.0 * half, 0.0, (foot - y) as f32));
            for x in (center - wide).round() as i32..(center + wide).round().max((center - wide).round() + 1.0) as i32 {
                let across = (x as f32 + 0.5 - center) / wide;
                let streak = noise2(x as f32 / (0.9 * unit).max(0.7), y as f32 / (7.0 * unit), rank.seed + 1);
                let shade = 1.0 + across * 1.1 + (streak - 0.5) * 1.3;
                canvas.set(x, y, TRUNK[shade.clamp(0.0, 2.0) as usize]);
            }
        }
        // a bough or two going up and out to the leaves
        for bough in 0..2 {
            let from = foot - ((0.24 + 0.2 * roll(4 + bough)) * place.height) as i32;
            let side = if (i + bough) % 2 == 0 { 1.0 } else { -1.0 };
            let long = (10.0 + 14.0 * roll(6 + bough)) * half;
            canvas.line(
                axis(from),
                from as f32,
                axis(from) + side * long * 0.55,
                from as f32 - long,
                half * 0.5,
                half * 0.2,
                TRUNK[1 - (side < 0.0) as usize],
            );
        }
    }
    // the undergrowth at their feet
    let leaf = (1.2 * unit).max(1.0);
    let brush = if snowy {
        BARE
    } else {
        [BRUSH[0], BRUSH[1], BRUSH[2], BRUSH[2]]
    };
    for x in 0..canvas.width {
        if place.wet(x, foot - 1) {
            continue;
        }
        let xf = x as f32 / unit;
        let tall = rank.brush * (0.15 + 0.9 * noise(xf / 11.0, rank.seed + 2) + 0.35 * noise(xf / 2.7, rank.seed + 3));
        let top = foot - (tall * unit) as i32;
        for y in top..foot + 1 {
            let speck = random2(at((x as f32 / leaf) as i32, (y as f32 / leaf) as i32), rank.seed + 4);
            let color = if y - top < leaf as i32 + 1 && speck > 0.3 {
                brush[2]
            } else {
                brush[(speck > 0.55) as usize]
            };
            canvas.set(x, y, color);
        }
    }
}

// * a great trunk from its foot to the top of the picture: it flares at the ground, leans and wavers
pub struct Trunk {
    pub x: f32,
    pub base: f32,
    // * half its width a little way up, in pixels
    pub half: f32,
    // * how far the top has leaned over, in pixels
    pub lean: f32,
    pub seed: u32,
}

impl Trunk {
    // * how far up the tree a row is: 0 at the foot, 1 at the top of the picture
    fn up(&self, y: f32) -> f32 {
        ((self.base - y) / self.base.max(1.0)).clamp(0.0, 1.0)
    }

    pub fn axis(&self, y: f32) -> f32 {
        let (up, turn) = (self.up(y), self.seed as f32);
        self.x + self.lean * up + ((up * 2.6 + turn).sin() - turn.sin()) * self.half * 0.3
    }

    pub fn girth(&self, y: f32) -> f32 {
        let up = self.up(y);
        self.half * (1.0 - 0.42 * up.powf(0.7) + 0.55 * (1.0 - up).powi(9))
    }

    // * bark for a trunk too slender for the kit's deep grooves: lit from the right, streaked lengthwise
    fn slender(&self, canvas: &mut Canvas, unit: f32) {
        let cool = Rgb(26, 50, 52);
        for y in 0..=self.base as i32 {
            let (center, radius) = (self.axis(y as f32), self.girth(y as f32));
            let low = (self.base - y as f32) / unit;
            for x in
                (center - radius).round() as i32..(center + radius).round().max((center - radius).round() + 1.0) as i32
            {
                let across = (x as f32 + 0.5 - center) / radius;
                let streak = noise2(x as f32 / (1.1 * unit).max(0.7), y as f32 / (8.0 * unit), self.seed + 5);
                let shade = 2.0 + across * 1.7 + (streak - 0.5) * 2.0;
                let tone = (shade.clamp(0.0, 4.0) + if (x + y) & 1 == 0 { 0.5 } else { 0.4 }) as usize;
                // moss climbs the shaded side, highest at the foot
                let moss = fbm(x as f32 / (5.0 * unit), y as f32 / (9.0 * unit), self.seed + 6) - across * 0.16
                    + 0.3 * smooth(16.0, 0.0, low);
                let color = if moss > 0.7 {
                    DAMP[tone.saturating_sub(1).min(3)]
                } else {
                    BARK[tone.min(4)].lerp(cool, 0.3)
                };
                canvas.set(x, y, color);
            }
        }
    }
}

// * the nearer trees of the glade, each with a few boughs going up and out
pub fn stand(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let wood = BARK[1].lerp(Rgb(26, 50, 52), 0.3);
    for tree in place.stand() {
        for (i, (up, side)) in [(0.44f32, 1.0f32), (0.56, -1.0), (0.68, 1.0)].into_iter().enumerate() {
            let y = tree.base * (1.0 - up) - (tree.seed % 7) as f32 * unit;
            let long = tree.half * (6.0 + 5.0 * random2(tree.seed, i as u32));
            let from = tree.axis(y);
            // out first, then up toward the light
            let at = |along: f32| {
                (
                    from + side * long * (1.0 * along - 0.35 * along * along),
                    y - long * (0.45 * along + 0.55 * along * along),
                )
            };
            for j in 0..6 {
                let (near, far) = (j as f32 / 6.0, (j + 1) as f32 / 6.0);
                let (start, end) = (at(near), at(far));
                let thick = |along: f32| tree.half * (0.42 - 0.3 * along);
                canvas.line(start.0, start.1, end.0, end.1, thick(near), thick(far), wood);
            }
        }
        tree.slender(canvas, unit);
    }
}

// * a bough that leaves a trunk sideways, rises a little and thins as it goes
pub struct Bough {
    pub from: (f32, f32),
    // * how far it reaches, in pixels: to the left if negative
    pub reach: f32,
    pub rise: f32,
    // * half its thickness at the trunk and at its end
    pub thick: (f32, f32),
}

impl Bough {
    // * its middle and half its thickness, this share of the way along it
    pub fn at(&self, along: f32) -> (f32, f32, f32) {
        (
            self.from.0 + self.reach * along,
            self.from.1 - self.rise * along * (2.0 - along) + (along * 5.0).sin() * self.rise * 0.12,
            self.thick.0 + (self.thick.1 - self.thick.0) * along,
        )
    }

    fn paint(&self, canvas: &mut Canvas, unit: f32) {
        let steps = self.reach.abs().ceil().max(1.0) as i32;
        for i in 0..=steps {
            let (x, middle, half) = self.at(i as f32 / steps as f32);
            let half = half.max(0.5);
            for y in (middle - half).round() as i32..(middle + half).round().max((middle - half).round() + 1.0) as i32 {
                let across = ((y as f32 + 0.5 - middle) / half).clamp(-1.0, 1.0);
                canvas.set(x as i32, y, old_bark(across * 0.9, i as f32 + 17.0, unit, x as i32, y));
            }
        }
    }
}

// * one of the two great trees: roots, a furrowed mossy trunk, and limbs up into the canopy
// * the left one carries ivy, the right one bracket fungus and the owl's bough
pub fn great(canvas: &mut Canvas, place: &Place, which: usize, snowy: bool) {
    let unit = place.unit;
    let tree = place.great(which);
    // the side that faces the glade
    let inward = if which == 0 { 1.0 } else { -1.0 };
    let flip = |angle: f32| if which == 0 { angle } else { PI - angle };
    let twigs = if unit < 0.7 { 2 } else { 4 };
    let mut wood = Wood {
        canvas: &mut *canvas,
        unit,
        tips: Vec::new(),
    };
    // roots: the long ones run toward the glade
    for (dx, angle, long, thick) in [
        (0.6f32, 0.07f32, 3.4f32, 0.34f32),
        (0.4, 0.34, 2.0, 0.3),
        (-0.6, PI * 0.95, 2.4, 0.33),
        (-0.3, PI * 0.78, 1.5, 0.3),
        (0.1, PI * 0.42, 1.2, 0.27),
    ] {
        wood.limb(
            (tree.x + inward * dx * tree.half, tree.base - 3.0 * unit),
            flip(angle),
            long * tree.half,
            thick * tree.half,
            0,
            (long * 70.0) as u32 + tree.seed,
        );
    }
    // limbs that carry the canopy
    for (up, angle, long, thick, seed) in [
        (0.70f32, -0.72f32, 46.0f32, 6.0f32, 3u32),
        (0.84, -1.05, 40.0, 5.0, 8),
        (0.78, -2.5, 34.0, 4.6, 13),
    ] {
        let y = tree.base * (1.0 - up);
        wood.limb(
            (tree.axis(y), y),
            flip(angle),
            long * unit,
            thick * unit,
            twigs,
            seed + tree.seed,
        );
    }
    if which == 1 {
        // the owl's bough, with a spray of twigs at its end
        let bough = place.bough();
        bough.paint(wood.canvas, unit);
        let (x, y, half) = bough.at(1.0);
        wood.limb((x, y), PI + 0.95, 15.0 * unit, half * 0.9, 1, 31);
    }

    let foot = tree.base as i32 + (2.0 * unit) as i32;
    for y in (0..=foot.min(canvas.height - 1)).rev() {
        let (center, radius) = (tree.axis(y as f32), tree.girth(y as f32));
        for x in (center - radius) as i32..=(center + radius) as i32 {
            // the light comes down the glade from the right
            let across = (x as f32 + 0.5 - center) / radius;
            let mut color = old_bark(-across, tree.base - y as f32 + tree.seed as f32 * 31.0, unit, x, y);
            // moss is thick at the foot, and climbs highest on the side away from the light
            let low = (tree.base - y as f32) / unit;
            let sleeve = fbm(x as f32 / (7.0 * unit), y as f32 / (11.0 * unit), tree.seed + 40)
                + 0.34 * smooth(34.0 - across * 14.0, 4.0, low);
            if !snowy
                && sleeve > 0.66
                && let Some(tone) = BARK.iter().position(|bark| *bark == color)
            {
                color = DAMP[tone.saturating_sub(1).min(3)];
            }
            canvas.set(x, y, color);
        }
    }

    if which == 0 {
        // ivy climbs the side that faces the glade
        let top = (place.height * 0.36) as i32;
        let mut y = tree.base - 6.0 * unit;
        let mut i = 0u32;
        while y > top as f32 {
            let reach = 1.0 - (tree.base - y) / (tree.base - top as f32);
            let edge = tree.axis(y) + tree.girth(y) * (0.5 + 0.4 * random2(i, 650));
            let radius = (2.4 + 3.2 * reach + 1.6 * random2(i, 651)) * unit;
            foliage(canvas, (edge, y), (radius, radius * 0.8), unit, 660 + i, &IVY);
            if i % 3 == 1 {
                vine(
                    canvas,
                    edge + radius * 0.5,
                    y,
                    (8.0 + 9.0 * random2(i, 652)) * unit,
                    unit,
                    0.2,
                    &IVY,
                );
            }
            y -= (5.0 + 3.0 * random2(i, 653)) * unit;
            i += 1;
        }
    } else {
        // a hollow where a limb came off
        let hollow_y = place.height * 0.66;
        let (hollow_x, hollow_radius) = (tree.axis(hollow_y) + tree.girth(hollow_y) * 0.2, 3.4 * unit);
        for y in (hollow_y - hollow_radius * 1.5) as i32..=(hollow_y + hollow_radius * 1.5) as i32 {
            for x in (hollow_x - hollow_radius) as i32..=(hollow_x + hollow_radius) as i32 {
                let (dx, dy) = (
                    (x as f32 + 0.5 - hollow_x) / hollow_radius,
                    (y as f32 + 0.5 - hollow_y) / (hollow_radius * 1.5),
                );
                let distance = dx * dx + dy * dy;
                if distance < 0.62 {
                    canvas.set(x, y, Rgb(10, 14, 16));
                } else if distance < 1.0 {
                    canvas.set(x, y, BARK[if dx + dy < 0.0 { 3 } else { 1 }]);
                }
            }
        }
        // bracket fungus steps up the side that faces the glade
        for (i, (row, wide)) in [(0.775f32, 5.0f32), (0.735, 3.6), (0.705, 4.4), (0.57, 3.2)]
            .into_iter()
            .enumerate()
        {
            let y = place.height * row;
            let x = tree.axis(y) - tree.girth(y) * (0.9 - 0.12 * i as f32);
            flora::bracket(canvas, x, y, wide * unit, unit);
        }
    }
}

// * the leaves overhead: a dark mass with gaps for the sky, and lit clumps all over its underside
// * `drop` lowers its fringe by that share of the picture, and `fill` thins it out
pub fn canopy(canvas: &mut Canvas, place: &Place, palettes: &[Leaf], drop: f32, fill: f32, seed: u32) {
    let unit = place.unit;
    let fringe = |x: f32| (place.hang(x) + drop) * place.height;
    let leaf = (1.5 * unit).max(1.0);
    // gaps where the sky shows through; none right at the top, where the leaves are thickest
    let gap = |x: f32, y: f32| {
        if y > 0.04 * place.height {
            fbm(x / (30.0 * unit), y / (20.0 * unit), seed + 2)
        } else {
            1.0
        }
    };
    for y in 0..((0.5 + drop) * place.height) as i32 {
        for x in 0..canvas.width {
            let speck = random2(at((x as f32 / leaf) as i32, (y as f32 / leaf) as i32), seed + 1);
            let down = y as f32 / fringe(x as f32);
            // a ragged edge, and nothing in the gaps left for the sky
            if down >= 0.72 + 0.14 * speck || gap(x as f32, y as f32) < 0.45 {
                continue;
            }
            let cover = fbm(x as f32 / (27.0 * unit), y as f32 / (17.0 * unit), seed) + 0.46 * (1.0 - down);
            if cover > 0.72 + (1.0 - fill) * 0.5 {
                canvas.set(x, y, palettes[0][(speck < 0.3) as usize]);
            }
        }
    }
    let count = (place.width * place.height * 0.27 / (unit * unit * 52.0) * fill) as u32;
    let mut clumps = Vec::new();
    for i in 0..count {
        let roll = |j: u32| random2(seed + i * 7, 640 + j);
        let x = (roll(0) * 1.1 - 0.05) * place.width;
        let size = (6.0 + 7.0 * roll(2)) * unit;
        let y = -3.0 * unit + roll(1).powf(0.85) * (fringe(x) - size * 0.5 + 3.0 * unit);
        if gap(x, y) < 0.41 {
            continue;
        }
        clumps.push((x, y, size, i));
    }
    clumps.sort_by(|first, second| second.1.total_cmp(&first.1));
    for (x, y, size, i) in clumps {
        // a whole tree turns color together, so neighbors share a palette
        let tree = noise(x / (30.0 * unit), seed + 3) * palettes.len() as f32 + random2(i, seed + 4) * 0.8;
        let palette = &palettes[(tree as usize) % palettes.len()];
        foliage(canvas, (x, y), (size * 1.25, size * 0.7), unit, seed + i * 53, palette);
    }
}
