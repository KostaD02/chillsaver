// * the sea of clouds in the valley: ranks of drifting round heads; nearer ranks are bigger and faster
use super::{Place, layout};
use crate::canvas::Canvas;
use crate::util::{Rgb, noise, random2};
use std::ops::Range;

// * how many ranks there are, far to near
pub const RANKS: usize = 9;

// * the colors of the clouds at this hour, and the color they fade to with distance
pub struct Tones {
    pub lit: Rgb,
    pub body: Rgb,
    pub middle: Rgb,
    pub shade: Rgb,
    pub far: Rgb,
}

pub struct Sea<'a> {
    pub place: &'a Place,
    pub time: f32,
    // * how far the whole sea has risen, as a share of the picture's height: fog brings it up
    pub lift: f32,
    // * how fast it drifts, in units a second
    pub speed: f32,
    pub tones: &'a Tones,
    // * the row where the ledge begins, for every column: nothing is painted behind it
    pub edge: &'a [i32],
}

// * one head of cloud: its height at this place along the line, 0-1, and where across the head that is, -1 to 1
fn head(along: f32, seed: u32) -> (f32, f32) {
    let cell = along.floor();
    let across = (along - cell) * 2.0 - 1.0;
    let size = 0.42 + 0.58 * random2(cell as i32 as u32, seed);
    ((1.0 - across * across).sqrt() * size, across)
}

impl Sea<'_> {
    // * how near a rank is, 0-1
    fn near(i: usize) -> f32 {
        i as f32 / (RANKS - 1) as f32
    }

    // * the row a rank rolls along
    fn row(&self, i: usize) -> f32 {
        let (first, last) = layout::SEA;
        let nearness = Sea::near(i);
        self.place.height * (first + (last - first) * nearness.powf(1.5) - self.lift * (1.0 - 0.5 * nearness))
    }

    // * how high its heads stand, in pixels
    fn swell(&self, i: usize) -> f32 {
        (1.6 + 8.4 * Sea::near(i)) * self.place.peak_unit
    }

    // * paints some of the ranks, far to near; `top` is scratch space, kept between frames
    pub fn paint(&self, canvas: &mut Canvas, ranks: Range<usize>, top: &mut Vec<(f32, f32)>) {
        let (width, unit) = (canvas.width as usize, self.place.peak_unit);
        let tones = self.tones;
        top.resize(width.max(1), (0.0, 0.0));
        for i in ranks {
            let nearness = Sea::near(i);
            let (row, swell) = (self.row(i), self.swell(i));
            let wide = (8.0 + 30.0 * nearness) * unit;
            let drift = self.time * self.speed * (0.6 + 2.2 * nearness) * unit;
            let seed = 800 + i as u32 * 4;
            for (x, edge) in top.iter_mut().enumerate() {
                let along = (x as f32 - drift) / wide;
                let along = along + 0.5 * noise(along * 0.6, seed + 3);
                // big heads with smaller ones between them, and a slow heave under them all
                let (big, small) = (head(along, seed), head(along * 2.3 + 0.37, seed + 1));
                let (high, across) = if big.0 >= small.0 * 0.62 + 0.08 {
                    big
                } else {
                    (small.0 * 0.62 + 0.08, small.1)
                };
                let heave = noise(along * 0.3 + self.time * 0.012, seed + 2);
                *edge = (row - swell * (high * 1.3 - 0.4 + (heave - 0.5) * 1.7), across);
            }
            // a rank ends where the next one is sure to cover it, and its shading runs that deep
            let next = if i + 1 < RANKS {
                self.row(i + 1)
            } else {
                canvas.height as f32
            };
            let end = if i + 1 < RANKS {
                (next + self.swell(i + 1) * 1.2) as i32 + 2
            } else {
                canvas.height
            };
            let deep = (next - row).max(1.0) + swell * 0.6;
            // the far ones fade with distance
            let away = (1.0 - nearness) * 0.62;
            let [lit, body, middle, shade] =
                [tones.lit, tones.body, tones.middle, tones.shade].map(|color| color.lerp(tones.far, away));
            let rim = (1.1 * unit).max(1.0);
            for x in 0..width {
                let (from, across) = top[x];
                let stop = end.min(self.edge[x]).min(canvas.height);
                for y in (from as i32).max(0)..stop {
                    let down = y as f32 - from;
                    let seam = if (x as i32 + y) & 1 == 0 { 0.03 } else { -0.03 };
                    // the light comes from the left: a head is bright on that side and gray down its right
                    let shadow = down / deep + if across > 0.3 { 0.16 } else { 0.0 } + seam;
                    let color = if down < rim {
                        if across < 0.3 { lit } else { body }
                    } else if across < -0.15 && down < swell * 0.5 {
                        lit
                    } else if shadow < 0.52 {
                        body
                    } else if shadow < 0.84 {
                        middle
                    } else {
                        shade
                    };
                    canvas.pixels[y as usize * width + x] = color;
                }
            }
        }
    }
}
