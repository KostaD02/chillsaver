// * old masonry: hand-laid courses, arches with cut stones, moss and snow
use crate::canvas::Canvas;
use crate::kit::flora::MOSS;
use crate::kit::light::contact;
use crate::util::{Rgb, at, fbm, hash2, noise2, random, random2, smooth};

pub const STONE: [Rgb; 6] = [
    Rgb(20, 32, 38),
    Rgb(36, 52, 56),
    Rgb(56, 74, 74),
    Rgb(80, 98, 92),
    Rgb(112, 128, 114),
    Rgb(152, 162, 138),
];
pub const SNOW: Rgb = Rgb(226, 234, 242);

pub fn tone(shade: f32, x: i32, y: i32) -> Rgb {
    STONE[(shade.clamp(0.0, 4.6) + if (x + y) & 1 == 0 { 0.5 } else { 0.38 }) as usize]
}

// * a round-headed opening; a round window is one whose foot is a radius below its spring line
#[derive(Clone, Copy)]
pub struct Arch {
    pub x: f32,
    pub top: f32,
    pub half: f32,
    pub foot: f32,
}

impl Arch {
    pub fn holds(&self, x: f32, y: f32, grow: f32) -> bool {
        let (dx, half) = (x - self.x, self.half + grow);
        let up = self.top + self.half - y;
        if up <= 0.0 {
            dx.abs() <= half && y <= self.foot
        } else {
            dx * dx + up * up <= half * half
        }
    }
}

// * brightness of a course of stones, 0-5
fn course(x: i32, y: i32, block_height: i32) -> f32 {
    let row = y.div_euclid(block_height);
    let roll = |j: u32| random2(row as u32, 600 + j);
    let block_width = (block_height as f32 * (1.5 + 0.9 * roll(0))) as i32;
    let along = x + (roll(1) * block_width as f32) as i32;
    let (column, inner_x, inner_y) = (
        along.div_euclid(block_width),
        along.rem_euclid(block_width),
        y.rem_euclid(block_height),
    );
    let shade = 2.0 + 1.3 * random(hash2(column as u32, row as u32));
    match (inner_x, inner_y) {
        (0, _) => 0.5,
        (_, inner) if inner == block_height - 1 => 0.5,
        (_, 0) => shade + 0.9,
        (inner, _) if inner == block_width - 1 => shade - 0.8,
        _ => shade,
    }
}

pub struct Wall<'a> {
    pub ground: i32,
    pub unit: f32,
    pub snowy: bool,
    pub openings: &'a [Arch],
    // * centers of the buttresses
    pub piers: &'a [f32],
}

impl Wall<'_> {
    pub fn block(unit: f32) -> i32 {
        (4.6 * unit).round().max(2.0) as i32
    }

    // * `top` gives the broken outline, in pixels
    pub fn paint(&self, canvas: &mut Canvas, top: impl Fn(i32) -> i32) {
        let (unit, block_height) = (self.unit, Wall::block(self.unit));
        let foot = self.ground as f32;
        for x in 0..canvas.width {
            let (xf, crest) = (x as f32, top(x));
            let pier = |x: f32| {
                self.piers
                    .iter()
                    .map(|center| (x - center) / (5.0 * unit))
                    .find(|offset| offset.abs() <= 1.0)
            };
            for y in crest..self.ground {
                let yf = y as f32;
                if self.openings.iter().any(|arch| arch.holds(xf, yf, 0.0)) {
                    continue;
                }
                let ring = self
                    .openings
                    .iter()
                    .find(|arch| arch.holds(xf, yf, block_height as f32 * 1.2));
                let mut shade = course(x, y, block_height);
                if let Some(arch) = ring {
                    // cut stones fan out around the arch; the inner edge is in shade
                    let spring = arch.top + arch.half;
                    let along = if yf < spring {
                        (yf - spring).atan2(xf - arch.x) * (arch.half + block_height as f32 * 0.6)
                    } else {
                        yf - spring
                    };
                    let size = block_height as f32 * 1.3;
                    shade = if along.rem_euclid(size) < 0.9 {
                        0.6
                    } else {
                        3.1 + random2((along / size).floor() as i32 as u32, arch.x as u32)
                    };
                    if arch.holds(xf, yf, unit) {
                        shade -= 1.3;
                    }
                }
                match pier(xf) {
                    Some(offset) => shade += 0.7 + 0.6 * offset,
                    None if pier(xf + 3.0 * unit).is_some() => shade -= 1.1,
                    None => {}
                }
                shade += (fbm(xf / (24.0 * unit), yf / (18.0 * unit), 45) - 0.5) * 2.4;
                shade += (noise2(xf / (1.7 * unit), yf / (1.4 * unit), 44) - 0.5) * 0.9;
                shade -= 1.2 * smooth(foot - 16.0 * unit, foot, yf);
                let damp = fbm(xf / (8.0 * unit), yf / (5.0 * unit), 7)
                    + (1.0 - (y - crest) as f32 / (11.0 * unit)).max(0.0) * 0.3
                    + smooth(foot - 12.0 * unit, foot, yf) * 0.14;
                let color = if (y - crest) as f32 <= if self.snowy { 1.6 * unit } else { 0.6 * unit } {
                    if self.snowy { SNOW } else { STONE[5] }
                } else if !self.snowy && damp + (random2(at(x, y), 8) - 0.5) * 0.12 > 0.71 {
                    MOSS[(shade - 1.0).clamp(0.0, 3.0) as usize]
                } else {
                    tone(shade, x, y)
                };
                canvas.set(x, y, color);
            }
        }
    }
}

// * a loose block with a lit top
pub fn slab(canvas: &mut Canvas, x: f32, y: f32, width: f32, height: f32, unit: f32, snowy: bool) {
    let (x0, x1, y0, y1) = (
        (x - width / 2.0) as i32,
        (x + width / 2.0) as i32,
        (y - height) as i32,
        y as i32,
    );
    let lip = (1.4 * unit).max(1.0) as i32;
    canvas.rect(x0, y0, x1 + 1, y1, STONE[3]);
    canvas.rect(x0, y1 - (height * 0.35) as i32, x1 + 1, y1, STONE[1]);
    canvas.rect(x0 + 1, y0 - lip, x1 + lip, y0, if snowy { SNOW } else { STONE[5] });
    canvas.rect(x0, y1, x1 + 1, y1 + 1, STONE[0]);
}

// * a boulder on the ground, with its shadow
pub fn boulder(canvas: &mut Canvas, x: f32, y: f32, radius_x: f32, radius_y: f32, unit: f32, seed: u32) {
    contact(canvas, x, y + 0.6 * unit, radius_x * 1.1, unit);
    rock(canvas, x, y, radius_x, radius_y, seed);
}

// * the boulder alone, lit from the upper left; for one in water or on nothing painted yet
pub fn rock(canvas: &mut Canvas, x: f32, y: f32, radius_x: f32, radius_y: f32, seed: u32) {
    for pixel_y in (y - radius_y * 2.0) as i32..=(y + radius_y * 0.4) as i32 {
        for pixel_x in (x - radius_x) as i32..=(x + radius_x) as i32 {
            let (dx, dy) = (
                (pixel_x as f32 + 0.5 - x) / radius_x,
                (pixel_y as f32 + 0.5 - y) / (radius_y * 2.0),
            );
            let lump = 1.0 + (noise2(dx * 2.4, dy * 2.4, seed) - 0.5) * 0.3;
            if dx * dx + (dy + 1.0) * (dy + 1.0) > lump {
                continue;
            }
            let face = -dx * 0.5 - (dy + 1.0) * 0.9;
            let shade = 2.4 + face * 2.2 + (noise2(dx * 7.0, dy * 7.0, seed + 1) - 0.5) * 1.5;
            let color = if shade > 3.4 && noise2(dx * 4.0, dy * 4.0, seed + 2) > 0.58 {
                MOSS[2]
            } else {
                tone(shade, pixel_x, pixel_y)
            };
            canvas.set(pixel_x, pixel_y, color);
        }
    }
}

// * a loose stone in the grass, with its shadow
pub fn pebble(canvas: &mut Canvas, x: f32, y: f32, radius: f32, unit: f32, seed: u32) {
    canvas.rect(
        (x - radius * 0.5) as i32,
        y as i32,
        (x + radius * 0.6) as i32,
        (y + (0.8 * unit).max(1.0)) as i32,
        STONE[0],
    );
    for pixel_y in (y - radius * 1.3) as i32..y as i32 {
        for pixel_x in (x - radius) as i32..=(x + radius) as i32 {
            let (dx, dy) = (
                (pixel_x as f32 + 0.5 - x) / radius,
                (pixel_y as f32 + 0.5 - y) / (radius * 1.3),
            );
            if dx * dx + (dy + 1.0) * (dy + 1.0) > 1.0 + (noise2(dx * 3.0, dy * 3.0, seed) - 0.5) * 0.4 {
                continue;
            }
            let shade = 3.0 - dx * 0.8 - (dy + 1.0) * 1.4 + (random2(at(pixel_x, pixel_y), seed) - 0.5) * 1.4;
            canvas.set(pixel_x, pixel_y, tone(shade, pixel_x, pixel_y));
        }
    }
}

// * broken rock as fitted blocks: a spot belongs to the block with the nearest middle; place and size in units
// * returns how pale the block is (-1 to 1), how high in it the spot is (-1 foot, 1 top), and if it is in a crack
pub fn blocks(xf: f32, yf: f32, size: (f32, f32), seed: u32) -> (f32, f32, bool) {
    let (grid_x, grid_y) = (xf / size.0, yf / size.1);
    let (cell_x, cell_y) = (grid_x.floor() as i32, grid_y.floor() as i32);
    let (mut near, mut next) = ((f32::MAX, 0u32, 0.0f32), f32::MAX);
    for j in -1..=1 {
        for i in -1..=1 {
            let hash = hash2(at(cell_x + i, cell_y + j), seed);
            let (middle_x, middle_y) = (
                (cell_x + i) as f32 + 0.15 + 0.7 * random(hash),
                (cell_y + j) as f32 + 0.15 + 0.7 * random(hash ^ 0x9E37),
            );
            // measured more square than round, which gives the blocks their corners
            let (dx, dy) = ((grid_x - middle_x).abs(), (grid_y - middle_y).abs());
            let distance = dx.max(dy) * 0.7 + (dx + dy) * 0.3;
            if distance < near.0 {
                next = near.0;
                near = (distance, hash, middle_y - grid_y);
            } else if distance < next {
                next = distance;
            }
        }
    }
    (
        random(near.1 ^ 77) * 2.0 - 1.0,
        (near.2 * 2.0).clamp(-1.0, 1.0),
        next - near.0 < 0.1,
    )
}
