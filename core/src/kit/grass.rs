// * a meadow of single blades: planted once, then bent by the wind every frame
use crate::canvas::Canvas;
use crate::kit::flora::Leaf;
use crate::kit::wind::Wind;
use crate::util::{Rgb, fbm, random2, smooth};

struct Blade {
    x: f32,
    y: f32,
    length: f32,
    lean: f32,
    phase: f32,
    kind: u8,
    // * seed heads nod on the tallest stems
    head: bool,
}

#[derive(Default)]
pub struct Meadow {
    // * back to front
    blades: Vec<Blade>,
}

impl Meadow {
    // * `thick` says how lush each spot is, 0-1; blades grow taller toward the viewer
    pub fn plant(width: i32, height: i32, ground: i32, unit: f32, thick: impl Fn(f32, f32) -> f32) -> Meadow {
        let mut blades = Vec::new();
        let deep = (height - ground).max(1) as f32;
        let (mut y, mut row) = (ground as f32 + 1.0, 0u32);
        while y < height as f32 + 6.0 * unit {
            let near = (y - ground as f32) / deep;
            let size = (0.42 + 0.8 * near) * unit;
            let step = (1.9 * size).max(1.0);
            for i in 0..(width as f32 / step) as u32 + 1 {
                let roll = |j: u32| random2(row * 4096 + i, 500 + j);
                let x = (i as f32 + roll(0)) * step;
                let foot = y + (roll(1) - 0.5) * step;
                let lush = thick(x, foot);
                if roll(2) > lush {
                    continue;
                }
                let clump = fbm(x / (17.0 * unit), foot / (7.0 * unit), 510);
                let head = roll(5) < 0.012 && clump > 0.55;
                // here and there the meadow stands knee-high
                let tall = smooth(0.56, 0.7, fbm(x / (30.0 * unit), foot / (10.0 * unit), 520)) * lush;
                let length =
                    (2.5 + 9.0 * clump * roll(3) + 11.0 * tall * (0.4 + 0.6 * roll(3)) + if head { 5.0 } else { 0.0 })
                        * size
                        * (0.5 + 0.5 * lush);
                blades.push(Blade {
                    x,
                    y: foot,
                    length,
                    lean: (roll(4) - 0.5) * 0.7,
                    phase: roll(6) * 6.3,
                    kind: (clump * 2.6 + roll(7) * 0.7).min(2.0) as u8,
                    head,
                });
            }
            y += (1.6 * size).max(1.0);
            row += 1;
        }
        blades.sort_by(|one, other| one.y.total_cmp(&other.y));
        Meadow { blades }
    }

    // * draws the blades rooted between two rows, so figures can stand among them
    pub fn paint(&self, canvas: &mut Canvas, wind: &Wind, palettes: &[Leaf; 3], rows: (f32, f32)) {
        let from = self.blades.partition_point(|blade| blade.y < rows.0);
        let to = self.blades.partition_point(|blade| blade.y < rows.1);
        for blade in &self.blades[from..to] {
            let bend = wind.at(blade.x, blade.phase);
            let palette = &palettes[blade.kind as usize];
            // a gust shows the pale side, which makes waves run over the field
            let tip = if bend > 0.62 { palette[3] } else { palette[2] };
            let length = blade.length.max(1.0);
            let point = |step: f32| {
                let share = step / length;
                let over = (blade.lean + bend * 0.95).clamp(-1.0, 1.3);
                (
                    blade.x + over * share * share * length * 0.8,
                    blade.y - step * (1.0 - 0.28 * over * over * share),
                )
            };
            for j in 0..=length as i32 {
                let (x, y) = point(j as f32);
                let share = j as f32 / length;
                let color = if share < 0.36 {
                    palette[0]
                } else if share < 0.78 {
                    palette[1]
                } else {
                    tip
                };
                canvas.set(x as i32, y as i32, color);
            }
            if blade.head {
                let (x, y) = point(length);
                for (dx, dy) in [(0, 0), (1, 0), (0, -1), (1, -1), (1, -2)] {
                    canvas.set(
                        x as i32 + dx,
                        y as i32 + dy,
                        palette[3].lerp(Rgb(palette[3].0, palette[2].1, palette[1].2), 0.4),
                    );
                }
            }
        }
    }
}
