// * plants: leaf clumps, grass, limbs, firs, woodland and swaying foreground plants
use crate::canvas::Canvas;
use crate::env::Env;
use crate::util::{Rgb, at, fbm, hash2, noise, noise2, random, random2, smooth};
use std::f32::consts::PI;

// * shadow, body, light and sunlit tip of a kind of leaf
pub type Leaf = [Rgb; 4];
pub const IVY: Leaf = [Rgb(20, 44, 34), Rgb(42, 80, 42), Rgb(84, 122, 48), Rgb(148, 172, 72)];
pub const MOSS: Leaf = [Rgb(38, 62, 36), Rgb(68, 98, 42), Rgb(104, 134, 50), Rgb(156, 176, 76)];
pub const CANOPY: Leaf = [Rgb(10, 34, 40), Rgb(22, 62, 56), Rgb(52, 100, 62), Rgb(118, 156, 78)];
pub const GRASS: Leaf = [Rgb(32, 58, 34), Rgb(62, 92, 38), Rgb(98, 128, 48), Rgb(158, 172, 76)];
// * the nearest plants, in their own shade
pub const FERN: Leaf = [Rgb(10, 26, 26), Rgb(20, 46, 34), Rgb(44, 78, 42), Rgb(96, 126, 58)];
pub const PINE: Leaf = [Rgb(26, 56, 66), Rgb(34, 70, 74), Rgb(46, 86, 82), Rgb(66, 108, 92)];

// * a clump of leaves: dark underneath, lit toward the upper right
pub fn foliage(canvas: &mut Canvas, center: (f32, f32), radius: (f32, f32), unit: f32, seed: u32, palette: &Leaf) {
    let area = radius.0 * radius.1 / (unit * unit).max(0.2);
    let count = (area * 1.5) as u32 + 5;
    let size = (1.5 * unit).round().max(1.0) as i32;
    for (layer, share) in [(0usize, 1.0f32), (1, 0.95), (2, 0.6), (3, 0.2)] {
        for i in 0..(count as f32 * share) as u32 {
            let leaf_seed = hash2(seed + layer as u32 * 131, i);
            let angle = random(leaf_seed) * 2.0 * PI;
            let distance = random(leaf_seed ^ 77).sqrt() * (1.0 - layer as f32 * 0.09);
            let shift = layer as f32 * 0.09;
            let x = center.0 + (angle.cos() * distance + shift) * radius.0;
            let y = center.1 + (angle.sin() * distance - shift) * radius.1;
            let (x, y) = (x as i32, y as i32);
            let lean = if leaf_seed & 1 == 0 { 1 } else { -1 };
            for j in 0..size {
                canvas.rect(
                    x + j * lean,
                    y + j / 2,
                    x + j * lean + size.min(2),
                    y + j / 2 + 1,
                    palette[layer],
                );
            }
            if size > 1 {
                canvas.set(x, y + 1, palette[layer.saturating_sub(1)]);
            }
        }
    }
}

// * a hanging strand with small leaves; swings more toward the loose end
pub fn vine(canvas: &mut Canvas, x: f32, y: f32, length: f32, unit: f32, bend: f32, palette: &Leaf) {
    let every = (2.4 * unit).max(2.0) as i32;
    for j in 0..length as i32 {
        let along = j as f32 / length;
        let pixel_x =
            (x + bend * along * along * length * 0.45 + (j as f32 * 0.11 / unit + x).sin() * 0.8 * unit) as i32;
        let pixel_y = y as i32 + j;
        canvas.set(pixel_x, pixel_y, palette[0]);
        if j % every == 0 {
            let side = if j / every % 2 == 0 { 1 } else { -1 };
            let reach = (1.5 * unit * (1.0 - 0.5 * along)).max(1.0) as i32;
            for offset in 1..=reach {
                canvas.set(pixel_x + side * offset, pixel_y + offset / 2, palette[2]);
                canvas.set(pixel_x + side * offset, pixel_y + offset / 2 + 1, palette[1]);
            }
        }
    }
}

// * a tuft of long grass, blades fanning out from one root
pub fn tuft(canvas: &mut Canvas, x: f32, y: f32, length: f32, blades: u32, seed: u32, palette: &Leaf) {
    for blade in 0..blades {
        let roll = |j: u32| random2(seed + blade * 13, j);
        let lean = (blade as f32 + 0.5) / blades as f32 * 2.0 - 1.0 + (roll(0) - 0.5) * 0.5;
        let blade_length = length * (0.55 + 0.45 * roll(1)) * (1.0 - lean.abs() * 0.25);
        let root = x + lean * length * 0.16;
        for j in 0..=blade_length as i32 {
            let along = j as f32 / blade_length.max(1.0);
            let color = if along > 0.82 {
                palette[3]
            } else if along > 0.4 {
                palette[if blade % 3 == 0 { 2 } else { 1 }]
            } else {
                palette[if blade % 2 == 0 { 0 } else { 1 }]
            };
            canvas.set(
                (root + lean * along * along * length * 0.55) as i32,
                (y - j as f32) as i32,
                color,
            );
        }
    }
}

pub const BARK: [Rgb; 5] = [
    Rgb(16, 26, 28),
    Rgb(32, 44, 40),
    Rgb(54, 66, 50),
    Rgb(84, 92, 62),
    Rgb(126, 130, 82),
];

pub fn bark(across: f32, along: f32, unit: f32, x: i32, y: i32) -> Rgb {
    let twist = along / (9.0 * unit) + across * 1.5;
    let groove = noise2(across * 7.0 + (twist * 0.6).sin(), along / (11.0 * unit), 120);
    let fine = noise2(across * 16.0, along / (4.0 * unit), 123);
    let mut shade = 2.1 - across * 1.5 + (groove - 0.5) * 3.4 + (fine - 0.5) * 1.3;
    if groove < 0.27 {
        shade -= 1.0;
    }
    let tone = (shade.clamp(0.0, 4.0) + if (x + y) & 1 == 0 { 0.5 } else { 0.4 }) as usize;
    let moss = fbm(across * 2.2 + 4.0, along / (15.0 * unit), 121) - across * 0.13;
    if moss > 0.6 {
        MOSS[tone.min(3)]
    } else {
        BARK[tone.min(4)]
    }
}

pub struct Wood<'a> {
    pub canvas: &'a mut Canvas,
    pub unit: f32,
    pub tips: Vec<(f32, f32)>,
}

impl Wood<'_> {
    // * a gnarled limb: wanders, tapers, and forks at the end
    pub fn limb(&mut self, start: (f32, f32), angle: f32, length: f32, thick: f32, depth: u32, seed: u32) {
        let steps = (length / 0.6).max(2.0) as i32;
        let (mut x, mut y, mut heading) = (start.0, start.1, angle);
        for step in 0..steps {
            let along = step as f32 / steps as f32;
            // roots run out to a point, limbs carry on into their forks
            let taper = if depth == 0 { 0.92 * along * along } else { 0.42 * along };
            let radius = (thick * (1.0 - taper)).max(0.5);
            heading = angle + (noise(step as f32 * 0.03 / self.unit, seed) - 0.5) * 1.5 * along.min(0.5) * 2.0;
            (x, y) = (x + heading.cos() * 0.6, y + heading.sin() * 0.6);
            let (normal_x, normal_y) = (-heading.sin(), heading.cos());
            let samples = (radius * 1.8).ceil() as i32;
            for j in -samples..=samples {
                let offset = j as f32 / samples.max(1) as f32;
                let (pixel_x, pixel_y) = (
                    (x + normal_x * offset * radius) as i32,
                    (y + normal_y * offset * radius) as i32,
                );
                let light = if normal_y > 0.0 { offset } else { -offset };
                let color = if radius < 1.3 {
                    BARK[1]
                } else {
                    bark(
                        light,
                        step as f32 * 0.6 + (seed % 97) as f32,
                        self.unit,
                        pixel_x,
                        pixel_y,
                    )
                };
                self.canvas.set(pixel_x, pixel_y, color);
            }
        }
        if depth == 0 || thick < 0.7 * self.unit {
            self.tips.push((x, y));
            return;
        }
        for j in 0..2u32 {
            let fork_seed = seed.wrapping_mul(31).wrapping_add(j + 1);
            let spread = if j == 0 { -1.0 } else { 1.0 } * (0.3 + random(fork_seed) * 0.5);
            self.limb(
                (x, y),
                heading + spread,
                length * (0.58 + random(fork_seed + 9) * 0.22),
                thick * 0.56,
                depth - 1,
                fork_seed,
            );
        }
    }
}

// * a belt of firs; tips reach about `top_at` of the picture height
pub fn firs(canvas: &mut Canvas, ground: i32, top_at: f32, unit: f32) {
    let (width, height) = (canvas.width as f32, canvas.height as f32);
    let count = (width / (7.0 * unit)) as u32;
    for i in 0..count {
        let x = (i as f32 + random(i + 811)) / count as f32 * width;
        let tall = height * (0.09 + 0.13 * random(i + 812));
        let top = height * top_at - tall;
        for y in top as i32..ground {
            let down = (y as f32 - top) / tall;
            let tier = (down * 6.0).fract();
            let half = (0.6 + down * 0.75 * (0.55 + 0.45 * tier) * 9.0).min(9.0) * unit;
            for pixel_x in (x - half) as i32..=(x + half) as i32 {
                let side = (pixel_x as f32 - x) / half;
                if side.abs() > 0.7 && random2(at(pixel_x, y), 5) < 0.45 {
                    continue;
                }
                let shade = 0.45 + side * 0.35 - tier * 0.45 + random2(at(pixel_x, y), 6) * 0.4;
                canvas.set(pixel_x, y, PINE[(shade.clamp(0.0, 0.99) * 4.0) as usize]);
            }
        }
    }
}

// * needles from shadow to sunlit tip, for a conifer seen up close
pub const NEEDLES: [Rgb; 5] = [
    Rgb(12, 32, 34),
    Rgb(20, 48, 40),
    Rgb(34, 68, 46),
    Rgb(56, 92, 52),
    Rgb(92, 124, 62),
];

// * a conifer: bare trunk foot, boughs in tiers, lit on the left
pub fn conifer(canvas: &mut Canvas, (x, base): (f32, f32), tall: f32, unit: f32, seed: u32, palette: &[Rgb; 5]) {
    let top = base - tall;
    let crown = tall * 0.87;
    let reach = tall * 0.2 + 1.0;
    let tiers = (tall / (8.5 * unit)).clamp(3.0, 11.0);
    // the trunk shows under the lowest boughs
    let girth = (tall * 0.022).max(0.5);
    for y in (top + crown * 0.55) as i32..base as i32 {
        for pixel_x in (x - girth).round() as i32..(x + girth).round().max(x.round() + 1.0) as i32 {
            let side = (pixel_x as f32 + 0.5 - x) / girth;
            canvas.set(pixel_x, y, BARK[if side < -0.2 { 2 } else { (side < 0.5) as usize }]);
        }
    }
    for y in top as i32..(top + crown) as i32 {
        for pixel_x in (x - reach) as i32..=(x + reach) as i32 {
            let dx = pixel_x as f32 + 0.5 - x;
            // a bough hangs lower the farther out it reaches
            let down = (y as f32 - top - dx.abs() * 0.55) / crown;
            if down < 0.0 {
                continue;
            }
            let tier = (down * tiers).fract();
            let half = 0.7 * unit + down.powf(0.8) * (0.4 + 0.6 * tier) * reach;
            let side = dx / half;
            // the ends of the boughs are loose needles
            if side.abs() > 1.0 || (side.abs() > 0.7 && random2(at(pixel_x, y), seed) < 0.45) {
                continue;
            }
            // each tier is shaded by the one above, brightest where it stands clear
            let clump = noise2(pixel_x as f32 / (2.6 * unit), y as f32 / (2.0 * unit), seed + 1);
            let shade = 0.18 + 0.42 * tier - side * 0.3 + (clump - 0.5) * 0.5 - down * 0.1;
            canvas.set(pixel_x, y, palette[(shade.clamp(0.0, 0.99) * 5.0) as usize]);
        }
    }
}

// * the edge of a wood up close: trunks, undergrowth and light between them
pub fn woods(canvas: &mut Canvas, top: f32, ground: i32, unit: f32) {
    let width = canvas.width as f32;
    let tall = ground as f32 - top;
    for y in top as i32..ground {
        let down = (y as f32 - top) / tall;
        for x in 0..canvas.width {
            let gap = fbm(x as f32 / (11.0 * unit), y as f32 / (16.0 * unit), 210);
            if gap > 0.44 + (1.0 - down) * 0.1 {
                canvas.set(x, y, PINE[if gap > 0.62 { 1 } else { 0 }]);
            } else if down > 0.45 {
                // a bright glade farther in
                canvas.set(x, y, Rgb(92, 142, 116).lerp(Rgb(128, 162, 96), down));
            }
        }
    }
    let count = (width / (9.0 * unit)) as u32;
    for i in 0..count {
        let x = (i as f32 + random(i + 220)) / count as f32 * width;
        let radius = (0.9 + 1.7 * random(i + 221)) * unit;
        for y in top as i32..ground {
            let bend = (y as f32 / (23.0 * unit) + i as f32).sin() * 1.2 * unit;
            for pixel_x in (x + bend - radius) as i32..=(x + bend + radius) as i32 {
                let side = (pixel_x as f32 - x - bend) / radius;
                let color = bark(-side, y as f32 + i as f32 * 31.0, unit, pixel_x, y);
                canvas.set(pixel_x, y, color.lerp(Rgb(24, 52, 54), 0.35));
            }
        }
    }
    for i in 0..count * 2 {
        let x = random(i + 230) * width;
        let radius = (3.0 + 4.0 * random(i + 231)) * unit;
        foliage(
            canvas,
            (x, top + random(i + 232) * tall * 0.3),
            (radius * 1.5, radius * 0.8),
            unit,
            i + 2300,
            &CANOPY,
        );
        foliage(
            canvas,
            (x + 4.0 * unit, ground as f32 - radius * 0.4),
            (radius, radius * 0.6),
            unit,
            i + 2400,
            &IVY,
        );
    }
}

// * the nearest plants, dark against the scene: swaying long blades and leafy stems
pub fn foreground(canvas: &mut Canvas, env: &Env, unit: f32, time: f32) {
    foreground_in(canvas, env, unit, time, FERN);
}

// * the same plants in the scene's own colors, dark to light
pub fn foreground_in(canvas: &mut Canvas, env: &Env, unit: f32, time: f32, colors: Leaf) {
    foreground_where(canvas, env, unit, time, colors, |_| true);
}

// * only the plants whose foot `keep` accepts; it gets a share of the width, 0 at the left edge
pub fn foreground_where(
    canvas: &mut Canvas,
    env: &Env,
    unit: f32,
    time: f32,
    colors: Leaf,
    keep: impl Fn(f32) -> bool,
) {
    let (width, height) = (canvas.width as f32, canvas.height as f32);
    let palette = colors.map(|color| env.lit(color));
    let gust = if env.calm() { 1.0 } else { 2.6 };

    // * dense in the corners, open in the middle
    for i in 0..64u32 {
        let roll = random(i + 200);
        let across = if i % 2 == 0 {
            roll * roll * 0.36
        } else {
            1.0 - roll * roll * 0.36
        };
        if !keep(across) {
            continue;
        }
        let edge = 1.0 - (across.min(1.0 - across) / 0.36);
        let length = height * (0.09 + 0.2 * edge * (0.5 + 0.5 * random(i + 201)));
        let lean = (random(i + 202) - 0.5) * 1.1 + if across < 0.5 { 0.18 } else { -0.18 };
        let sway = (time * 0.8 + across * 9.0).sin() * 0.05 * gust;
        let wide = (1.1 + 1.5 * random(i + 203)) * unit;
        let rows = length as i32;
        for j in 0..rows {
            let along = j as f32 / rows as f32;
            let x = across * width + (lean * along * along * 0.8 + sway * along * along) * length;
            let y = height + 2.0 - j as f32 * (1.0 - 0.16 * along * lean.abs());
            let half = wide * (1.0 - along * along);
            let (x0, x1) = ((x - half) as i32, (x + half) as i32);
            for pixel_x in x0..=x1 {
                let color = if pixel_x == x1 && x1 > x0 {
                    palette[2]
                } else if pixel_x == x0 {
                    palette[0]
                } else {
                    palette[1]
                };
                canvas.set(pixel_x, y as i32, if along > 0.93 { palette[2] } else { color });
            }
        }
    }

    // * leafy stems: pairs of small pointed leaves up a curved stalk
    let stems = [
        (0.045, 0.3, 0.5f32),
        (0.115, 0.2, 0.7),
        (0.2, 0.13, 0.9),
        (0.75, 0.13, -0.6),
        (0.83, 0.21, -0.5),
        (0.885, 0.28, 0.25),
        (0.965, 0.35, -0.45),
    ];
    for (i, (across, tall, lean)) in stems.into_iter().enumerate() {
        if !keep(across) {
            continue;
        }
        let sway = (time * 0.7 + i as f32 * 1.7).sin() * 0.05 * gust;
        let length = tall * height;
        let every = 5.0 * unit;
        let point = |along: f32| {
            (
                across * width + (lean * 0.35 + sway) * along * along * length,
                height + 2.0 - along * length,
            )
        };
        for j in 0..length as i32 {
            let place = point(j as f32 / length);
            canvas.set(place.0 as i32, place.1 as i32, palette[1]);
            canvas.set(place.0 as i32 + 1, place.1 as i32, palette[0]);
        }
        for j in 1..(length / every) as i32 {
            let along = j as f32 * every / length;
            let place = point(along);
            let leaf_length = 9.5 * unit * (1.0 - along * 0.62);
            for side in [-1.0f32, 1.0] {
                let steps = (leaf_length * 1.3) as i32;
                for step in 0..steps {
                    let out = step as f32 / steps as f32;
                    let x = place.0 + side * out * leaf_length;
                    let y = place.1 - leaf_length * (0.75 * out - 0.4 * out * out);
                    let half = (out * PI).sin().sqrt() * leaf_length * 0.2;
                    for pixel_y in (y - half) as i32..=(y + half) as i32 {
                        let color = if (pixel_y as f32) < y - half * 0.35 {
                            palette[if side > 0.0 { 3 } else { 2 }]
                        } else if pixel_y as f32 > y + half * 0.4 {
                            palette[0]
                        } else {
                            palette[1]
                        };
                        canvas.set(x as i32, pixel_y, color);
                    }
                }
            }
        }
    }
}

// * a great old tree for the right of a picture; its crown fills the top corner
pub fn great_tree(canvas: &mut Canvas, base: (f32, f32), unit: f32, snowy: bool) {
    let (width, height) = (canvas.width as f32, canvas.height as f32);
    let rows = (base.1 + 4.0) as i32;
    let axis = |up: f32| base.0 + (up * 2.6).sin() * 9.0 * unit - up * 4.0 * unit;
    let half = |up: f32| (15.0 - 6.5 * up.powf(0.7) + 9.0 * (1.0 - up).powi(9)) * unit;

    let mut wood = Wood {
        canvas,
        unit,
        tips: Vec::new(),
    };
    for (dx, angle, length, thick) in [
        (-9.0, PI * 0.93, 54.0, 5.0),
        (-6.0, PI * 0.8, 30.0, 4.6),
        (6.0, 0.35, 34.0, 4.6),
        (0.0, PI * 0.6, 17.0, 4.0),
    ] {
        wood.limb(
            (base.0 + dx * unit, base.1 - 3.0 * unit),
            angle,
            length * unit,
            thick * unit,
            0,
            (length * 7.0) as u32,
        );
    }
    for i in 0..rows {
        let up = i as f32 / rows as f32;
        let y = base.1 as i32 - i;
        let (center, radius) = (axis(up), half(up));
        for x in (center - radius) as i32..=(center + radius) as i32 {
            // the sun is behind and to the right, so that edge is lit
            let side = (x as f32 - center) / radius;
            wood.canvas.set(x, y, bark(-side, i as f32, unit, x, y));
        }
    }
    wood.tips.clear();
    for (up, angle, length, thick, seed) in [
        (0.62f32, -2.62f32, 52.0, 6.6, 3u32),
        (0.8, -2.8, 46.0, 5.2, 8),
        (0.66, -0.5, 34.0, 5.0, 13),
        (0.9, -2.0, 40.0, 4.4, 21),
    ] {
        wood.limb(
            (axis(up), base.1 - up * rows as f32),
            angle,
            length * unit,
            thick * unit,
            if unit < 0.7 { 2 } else { 4 },
            seed,
        );
    }
    let tips = std::mem::take(&mut wood.tips);
    let canvas = wood.canvas;

    // crown: heavy clumps along the top right, thinning out over the sky
    let palette = if snowy {
        [
            Rgb(34, 58, 70),
            Rgb(84, 108, 122),
            Rgb(178, 196, 210),
            Rgb(242, 248, 252),
        ]
    } else {
        CANOPY
    };
    let mut clumps: Vec<(f32, f32, f32)> = tips
        .iter()
        .enumerate()
        .filter(|(i, tip)| random(*i as u32 + 140) < 0.5 && tip.1 < height * 0.27)
        .map(|(i, tip)| (tip.0, tip.1, 4.5 + random(i as u32 + 141) * 6.0))
        .collect();
    for i in 0..26u32 {
        let across = 0.7 + 0.32 * random(i + 150).sqrt();
        let depth = smooth(0.68, 1.0, across) * 0.2;
        clumps.push((
            across * width,
            random(i + 151) * depth * height - 2.0 * unit,
            8.0 + random(i + 152) * 9.0,
        ));
    }
    clumps.sort_by(|first, second| second.1.total_cmp(&first.1));
    for (i, (x, y, radius)) in clumps.into_iter().enumerate() {
        foliage(
            canvas,
            (x, y),
            (radius * unit * 1.2, radius * unit * 0.68),
            unit,
            i as u32 * 53 + 7,
            &palette,
        );
    }
    // hanging vines
    for i in 0..11u32 {
        let x0 = (0.74 + 0.26 * random(i + 180)) * width;
        let length = (12.0 + random(i + 181) * 34.0) * unit;
        for j in 0..length as i32 {
            let x = x0 + (j as f32 / (9.0 * unit) + i as f32).sin() * 1.5 * unit;
            let y = height * 0.03 + j as f32;
            canvas.set(x as i32, y as i32, palette[0]);
            if j % ((3.0 * unit) as i32).max(2) == 0 {
                let reach = (1.3 * unit).max(1.0) as i32;
                canvas.rect(
                    x as i32 - reach,
                    y as i32,
                    x as i32 + 1,
                    y as i32 + 1,
                    palette[1 + (j as usize / 5) % 2],
                );
            }
        }
    }
}

// * bushes and long grass along the foot of a wall, leaving a gap (middle, half width) for a door
pub fn hedge(canvas: &mut Canvas, ground: i32, unit: f32, snowy: bool, gap: (f32, f32)) {
    let width = canvas.width as f32;
    let palette = if snowy {
        [
            Rgb(44, 66, 66),
            Rgb(86, 108, 112),
            Rgb(176, 192, 204),
            Rgb(240, 246, 252),
        ]
    } else {
        IVY
    };
    for i in 0..(width / (9.0 * unit)) as u32 {
        let x = random(i + 400) * width;
        if (x - gap.0).abs() < gap.1 {
            continue;
        }
        let y = ground as f32 + random(i + 402) * 4.0 * unit;
        if random(i + 401) < 0.42 {
            let radius = (3.5 + random(i + 403) * 5.5) * unit;
            foliage(
                canvas,
                (x, y - radius * 0.45),
                (radius, radius * 0.62),
                unit,
                i + 900,
                &palette,
            );
        } else {
            tuft(
                canvas,
                x,
                y + unit,
                (6.0 + random(i + 404) * 7.0) * unit,
                7,
                i + 90,
                &palette,
            );
        }
    }
}

// * a toadstool, lit from the right; `radius` is half the width of the cap
pub fn toadstool(canvas: &mut Canvas, x: f32, y: f32, radius: f32, cap: &[Rgb; 3], spotted: bool) {
    let stem = (radius * 0.32).max(0.5);
    let tall = (radius * 1.1).max(1.0);
    for pixel_y in (y - tall) as i32..y.ceil() as i32 {
        for pixel_x in (x - stem).round() as i32..(x + stem).round().max((x - stem).round() + 1.0) as i32 {
            let lit = pixel_x as f32 + 0.5 > x;
            canvas.set(
                pixel_x,
                pixel_y,
                if lit { Rgb(232, 222, 198) } else { Rgb(172, 158, 134) },
            );
        }
    }
    let (center_y, radius_y) = (y - tall, (radius * 0.8).max(1.0));
    let dot = (radius / 3.2).max(1.0);
    for pixel_y in (center_y - radius_y) as i32..=center_y as i32 {
        for pixel_x in (x - radius) as i32..=(x + radius) as i32 {
            let (dx, dy) = (
                (pixel_x as f32 + 0.5 - x) / radius,
                (pixel_y as f32 + 0.5 - center_y) / radius_y,
            );
            if dx * dx + dy * dy > 1.0 || dy > 0.0 {
                continue;
            }
            let face = dx * 0.6 - dy * 0.9;
            let mut color = cap[if face > 0.75 { 2 } else { (face > 0.2) as usize }];
            if spotted
                && random2(
                    at((pixel_x as f32 / dot) as i32, (pixel_y as f32 / dot) as i32),
                    x as u32,
                ) < 0.2
            {
                color = Rgb(246, 240, 226);
            }
            // the gills show as a pale line under the rim
            if pixel_y == center_y as i32 && radius >= 2.0 {
                color = Rgb(206, 190, 160);
            }
            canvas.set(pixel_x, pixel_y, color);
        }
    }
}

// * a fern: fronds arch over from one crown, with leaflets down both sides
pub fn fern(canvas: &mut Canvas, (x, y): (f32, f32), radius: f32, seed: u32, palette: &Leaf) {
    let fronds = 9;
    for i in 0..fronds {
        // back fronds first, middle ones last
        let order = [0, 8, 1, 7, 2, 6, 3, 5, 4][i];
        let angle = (order as f32 - 4.0) / 4.0 * 1.25 + (random2(seed, i as u32) - 0.5) * 0.24;
        let long = radius * (0.7 + 0.5 * random2(seed + 1, i as u32)) * (1.0 - 0.22 * angle.abs());
        let back = i < 4;
        let steps = (long * 1.3).max(2.0) as i32;
        for j in 0..=steps {
            let along = j as f32 / steps as f32;
            // out and up, then over under its own weight
            let stem_x = x + angle.sin() * long * along;
            let stem_y = y - angle.cos() * long * along + (0.25 + 0.5 * angle.abs()) * long * along * along;
            // leaflets are longest a third of the way up
            let leaf = (long * 0.26 * (along * 3.0).min(1.0) * (1.0 - along).powf(0.7)).max(0.0);
            let tip = along > 0.84;
            for offset in -(leaf as i32)..=leaf as i32 {
                if offset == 0 {
                    continue;
                }
                let up = offset < 0;
                let color = if tip {
                    palette[3]
                } else if back {
                    palette[if up { 1 } else { 0 }]
                } else if j % 2 == 0 {
                    palette[if up { 3 } else { 2 }]
                } else {
                    palette[if up { 2 } else { 1 }]
                };
                // leaflets stand off the stem at roughly right angles
                if angle.abs() > 0.5 {
                    canvas.set(stem_x as i32, stem_y as i32 + offset, color);
                } else {
                    canvas.set(stem_x as i32 + offset, stem_y as i32, color);
                }
            }
            canvas.set(stem_x as i32, stem_y as i32, palette[if back { 0 } else { 1 }]);
        }
    }
}

// * a shelf of bracket fungus: pale top, white lip, dark gills underneath
pub fn bracket(canvas: &mut Canvas, x: f32, y: f32, radius: f32, unit: f32) {
    let thick = (radius * 0.42).max(1.0);
    for pixel_y in (y - thick) as i32..=(y + thick * 0.6) as i32 {
        for pixel_x in (x - radius) as i32..=(x + radius) as i32 {
            let (dx, dy) = ((pixel_x as f32 + 0.5 - x) / radius, (pixel_y as f32 + 0.5 - y) / thick);
            if dx * dx + dy * dy > 1.0 || dy > 0.6 {
                continue;
            }
            let color = if dy > 0.2 {
                Rgb(92, 66, 46)
            } else if dx * dx + dy * dy > 0.66 && dy < 0.0 {
                Rgb(236, 226, 196)
            } else if ((dx * dx + dy * dy).sqrt() * 3.0).fract() < 0.34 && unit >= 1.5 {
                Rgb(176, 132, 82)
            } else {
                Rgb(206, 164, 104)
            };
            canvas.set(pixel_x, pixel_y, color);
        }
    }
}
