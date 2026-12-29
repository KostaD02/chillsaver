// * what grows in the water of the lake: reeds that bend in the wind, and lilies; painted every frame
use super::{Place, layout};
use crate::canvas::Canvas;
use crate::kit::flora::Leaf;
use crate::kit::wind::Wind;
use crate::util::{Rgb, random, random2};
use std::f32::consts::TAU;

use crate::kit::water::Wet;

struct Reed {
    x: f32,
    y: f32,
    length: f32,
    lean: f32,
    phase: f32,
    // * a bulrush has a brown head; the others are plain blades
    head: bool,
}

// * the reeds along the bank: planted once, bent by the wind every frame
#[derive(Default)]
pub struct Reeds {
    // * back to front
    stems: Vec<Reed>,
}

impl Reeds {
    // * `edge` is the row where the bank begins, for every column
    pub fn plant(place: &Place, edge: &[i32]) -> Reeds {
        let unit = place.unit;
        let mut stems = Vec::new();
        for (stand, (from, to, thick)) in layout::REEDS.into_iter().enumerate() {
            let wide = (to - from) * place.width;
            for i in 0..(wide / (1.3 * unit) * thick) as u32 {
                let roll = |j: u32| random2(stand as u32 * 4096 + i, 520 + j);
                // a stand is tallest and thickest in the middle
                let along = roll(0);
                let middle = 1.0 - (along * 2.0 - 1.0).powi(2);
                if roll(1) > 0.3 + 0.7 * middle {
                    continue;
                }
                let x = from * place.width + along * wide;
                let column = (x.max(0.0) as usize).min(edge.len() - 1);
                // some are in the water, some on the shingle behind it
                stems.push(Reed {
                    x,
                    y: edge[column] as f32 + (roll(2) * 6.0 - 2.6) * unit,
                    length: (9.0 + 17.0 * roll(3) * (0.45 + 0.55 * middle)) * unit,
                    lean: (roll(4) - 0.5) * 0.6,
                    phase: roll(5) * 6.3,
                    head: roll(6) < 0.2,
                });
            }
        }
        stems.sort_by(|first, second| first.y.total_cmp(&second.y));
        Reeds { stems }
    }

    // * `leaf` runs from the foot of a blade to its tip, and `brown` is the head of a bulrush
    pub fn paint(&self, canvas: &mut Canvas, wind: &Wind, leaf: &Leaf, brown: [Rgb; 2], unit: f32) {
        let stout = unit >= 1.5;
        for reed in &self.stems {
            let over = (reed.lean + wind.at(reed.x, reed.phase) * 0.75).clamp(-1.0, 1.2);
            let length = reed.length.max(2.0);
            let point = |up: f32| {
                let along = up / length;
                (
                    (reed.x + over * along * along * length * 0.5) as i32,
                    (reed.y - up * (1.0 - 0.2 * over * over * along)) as i32,
                )
            };
            for j in 0..=length as i32 {
                let along = j as f32 / length;
                let (x, y) = point(j as f32);
                let color = if reed.head {
                    leaf[1]
                } else {
                    leaf[if along < 0.3 { 0 } else { 1 + (along > 0.72) as usize }]
                };
                canvas.set(x, y, color);
                if stout && along < 0.5 {
                    canvas.set(x + 1, y, leaf[0]);
                }
            }
            if reed.head {
                // the head sits a little under the tip, which sticks out above it as a thin spike
                let (from, to) = ((length * 0.68) as i32, (length * 0.9) as i32);
                for j in from..=to {
                    let (x, y) = point(j as f32);
                    canvas.set(x, y, brown[1]);
                    canvas.set(x + 1, y, brown[0]);
                    if stout {
                        canvas.set(x - 1, y, brown[1]);
                    }
                }
            }
        }
    }
}

// * water lilies near the bank: round leaves with a cut in them, and a flower here and there
pub fn lilies(canvas: &mut Canvas, place: &Place, wet: &Wet, time: f32, tint: impl Fn(Rgb) -> Rgb) {
    let unit = place.unit;
    let pad = [Rgb(26, 62, 44), Rgb(48, 98, 56), Rgb(86, 138, 68)].map(&tint);
    let bloom = [Rgb(248, 242, 234), Rgb(238, 172, 192), Rgb(246, 208, 96)].map(&tint);
    let (from, to) = layout::LILIES;
    for i in 0..34u32 {
        let roll = |j: u32| random(i * 7 + j + 600);
        // they drift a little
        let x = (from + (to - from) * roll(0)) * place.width + (time * 0.3 + i as f32).sin() * 0.6 * unit;
        let column = (x.max(0.0) as usize).min(wet.edge.len() - 1);
        let y = wet.edge[column] as f32 - (3.5 + 20.0 * roll(1) * roll(1)) * unit;
        let radius_x = (1.8 + 2.4 * roll(2)) * unit;
        let radius_y = (radius_x * 0.38).max(0.8);
        let cut = roll(3) * TAU;
        for pixel_y in (y - radius_y) as i32..=(y + radius_y) as i32 {
            for pixel_x in (x - radius_x) as i32..=(x + radius_x) as i32 {
                let (dx, dy) = (
                    (pixel_x as f32 + 0.5 - x) / radius_x,
                    (pixel_y as f32 + 0.5 - y) / radius_y,
                );
                let distance_squared = dx * dx + dy * dy;
                let turn = (dy.atan2(dx) - cut).rem_euclid(TAU);
                if distance_squared > 1.0
                    || (distance_squared > 0.08 && !(0.3..TAU - 0.3).contains(&turn) && radius_x > 2.0)
                    || !wet.at(pixel_x, pixel_y)
                {
                    continue;
                }
                let color = if dy > 0.5 {
                    pad[0]
                } else if dx + dy < -0.5 {
                    pad[2]
                } else {
                    pad[1]
                };
                canvas.set(pixel_x, pixel_y, color);
            }
        }
        if roll(4) < 0.24 {
            let petal = bloom[(roll(5) < 0.4) as usize];
            let size = (0.9 * unit).max(1.0) as i32;
            let (flower_x, flower_y) = ((x + radius_x * 0.2) as i32, (y - radius_y) as i32);
            // a small picture has no room for petals around a heart, so the flower is one color
            let flower = [(-1, 0, petal), (1, 0, petal), (0, -1, petal), (0, 0, bloom[2])];
            for (dx, dy, color) in if unit < 1.0 { [(0, 0, petal); 4] } else { flower } {
                for pixel_y in 0..size {
                    for pixel_x in 0..size {
                        let at = (flower_x + dx * size + pixel_x, flower_y + dy * size + pixel_y);
                        if wet.at(at.0, at.1) {
                            canvas.set(at.0, at.1, color);
                        }
                    }
                }
            }
        }
    }
}
