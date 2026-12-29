// * color, random numbers and noise, used everywhere
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub const BLACK: Rgb = Rgb(0, 0, 0);
    pub const WHITE: Rgb = Rgb(255, 255, 255);

    pub fn lerp(self, other: Rgb, amount: f32) -> Rgb {
        let amount = amount.clamp(0.0, 1.0);
        // ? + 0.5 rounds; f32::round is slow in wasm
        let mix = |from: u8, to: u8| (from as f32 + (to as f32 - from as f32) * amount + 0.5) as u8;
        Rgb(mix(self.0, other.0), mix(self.1, other.1), mix(self.2, other.2))
    }

    pub fn scale(self, factor: f32) -> Rgb {
        let scaled = |channel: u8| (channel as f32 * factor + 0.5) as u8;
        Rgb(scaled(self.0), scaled(self.1), scaled(self.2))
    }

    pub fn luma(self) -> f32 {
        0.299 * self.0 as f32 + 0.587 * self.1 as f32 + 0.114 * self.2 as f32
    }
}

pub fn hash(value: u32) -> u32 {
    let mut x = value.wrapping_mul(0x9E37_79B9) ^ 0x6A09_E667;
    x ^= x >> 16;
    x = x.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 13;
    x = x.wrapping_mul(0xC2B2_AE35);
    x ^ (x >> 16)
}

pub fn hash2(first: u32, second: u32) -> u32 {
    hash(first.wrapping_mul(0x27D4_EB2D) ^ hash(second))
}

pub fn random(seed: u32) -> f32 {
    (hash(seed) >> 8) as f32 / (1u32 << 24) as f32
}

// * a hash seed for a pixel or cell; safe for negative coordinates
pub fn at(x: i32, y: i32) -> u32 {
    (x as u32).wrapping_mul(73_856_093) ^ (y as u32).wrapping_mul(19_349_663)
}

pub fn random2(first: u32, second: u32) -> f32 {
    (hash2(first, second) >> 8) as f32 / (1u32 << 24) as f32
}

pub fn smooth(edge0: f32, edge1: f32, x: f32) -> f32 {
    let amount = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    amount * amount * (3.0 - 2.0 * amount)
}

pub fn noise(x: f32, seed: u32) -> f32 {
    let cell = x.floor();
    let fraction = x - cell;
    let left = random2(cell as i32 as u32, seed);
    let right = random2((cell as i32 + 1) as u32, seed);
    left + (right - left) * fraction * fraction * (3.0 - 2.0 * fraction)
}

pub fn noise2(x: f32, y: f32, seed: u32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let ease = |amount: f32| amount * amount * (3.0 - 2.0 * amount);
    let (across, down) = (ease(x - xi), ease(y - yi));
    let (xi, yi) = (xi as i32, yi as i32);
    let corner = |x: i32, y: i32| random2(at(x, y), seed);
    let (a, b, c, d) = (
        corner(xi, yi),
        corner(xi + 1, yi),
        corner(xi, yi + 1),
        corner(xi + 1, yi + 1),
    );
    a + (b - a) * across + (c - a) * down + (a - b - c + d) * across * down
}

// * noise2 along one row, same values; a square's four corners are looked up once, not once per sample
pub struct NoiseRow {
    yi: i32,
    down: f32,
    seed: u32,
    square: Option<(i32, [f32; 4])>,
}

impl NoiseRow {
    pub fn new(y: f32, seed: u32) -> NoiseRow {
        let yi = y.floor();
        let fraction = y - yi;
        NoiseRow {
            yi: yi as i32,
            down: fraction * fraction * (3.0 - 2.0 * fraction),
            seed,
            square: None,
        }
    }

    pub fn at(&mut self, x: f32) -> f32 {
        let xf = x.floor();
        let fraction = x - xf;
        let (across, down) = (fraction * fraction * (3.0 - 2.0 * fraction), self.down);
        let xi = xf as i32;
        let [a, b, c, d] = match self.square {
            Some((here, corners)) if here == xi => corners,
            _ => {
                let (yi, seed) = (self.yi, self.seed);
                let corner = |x: i32, y: i32| random2(at(x, y), seed);
                let corners = [
                    corner(xi, yi),
                    corner(xi + 1, yi),
                    corner(xi, yi + 1),
                    corner(xi + 1, yi + 1),
                ];
                self.square = Some((xi, corners));
                corners
            }
        };
        a + (b - a) * across + (c - a) * down + (a - b - c + d) * across * down
    }
}

// * fbm along one row, the same way
pub struct FbmRow([NoiseRow; 3]);

impl FbmRow {
    pub fn new(y: f32, seed: u32) -> FbmRow {
        FbmRow([
            NoiseRow::new(y, seed),
            NoiseRow::new(y * 2.03, seed + 1),
            NoiseRow::new(y * 4.1, seed + 2),
        ])
    }

    pub fn at(&mut self, x: f32) -> f32 {
        let [coarse, middle, fine] = &mut self.0;
        coarse.at(x) * 0.5 + middle.at(x * 2.03) * 0.3 + fine.at(x * 4.1) * 0.2
    }
}

// * a precomputed blend toward one color; a lookup is cheaper than the math when many pixels share it
pub struct Wash(Vec<Rgb>);

impl Wash {
    pub fn new(color: Rgb, alpha: f32) -> Wash {
        Wash::of(|value| Rgb(value, value, value).lerp(color, alpha))
    }

    // * any per-channel change: `to` gives red, green and blue for one value
    pub fn of(to: impl Fn(u8) -> Rgb) -> Wash {
        Wash((0..=255u8).map(to).collect())
    }

    pub fn on(&self, color: Rgb) -> Rgb {
        let table = &self.0;
        Rgb(
            table[color.0 as usize].0,
            table[color.1 as usize].1,
            table[color.2 as usize].2,
        )
    }
}

pub fn fbm(x: f32, y: f32, seed: u32) -> f32 {
    noise2(x, y, seed) * 0.5 + noise2(x * 2.03, y * 2.03, seed + 1) * 0.3 + noise2(x * 4.1, y * 4.1, seed + 2) * 0.2
}

#[cfg(test)]
mod tests {
    use super::*;

    // the row versions must give exactly the numbers the plain ones do, or the picture changes
    #[test]
    fn rows_of_noise_match_the_plain_noise() {
        for (y, seed) in [(0.0f32, 3u32), (-7.3, 33), (12.625, 81), (1e4, 5)] {
            let (mut row, mut mass) = (NoiseRow::new(y, seed), FbmRow::new(y, seed));
            // small steps forward, then jumps, so squares are both kept and dropped
            let samples = (0..400)
                .map(|i| i as f32 * 0.04 - 3.0)
                .chain([90.5, -90.5, 0.0, 7.99, 8.0]);
            for x in samples {
                assert_eq!(row.at(x).to_bits(), noise2(x, y, seed).to_bits(), "noise at {x}, {y}");
                assert_eq!(mass.at(x).to_bits(), fbm(x, y, seed).to_bits(), "fbm at {x}, {y}");
            }
        }
    }

    #[test]
    fn a_wash_is_the_blend_it_stands_for() {
        for (to, alpha) in [
            (Rgb(196, 238, 246), 0.05),
            (Rgb(200, 206, 232), 0.3),
            (Rgb(0, 0, 0), 1.0),
            (Rgb(9, 99, 255), 0.0),
        ] {
            let wash = Wash::new(to, alpha);
            for value in 0..=255u8 {
                let color = Rgb(value, value.wrapping_mul(7), 255 - value);
                assert_eq!(wash.on(color), color.lerp(to, alpha));
            }
        }
    }
}
