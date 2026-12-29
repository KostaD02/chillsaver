// * snow on a scene: frosts leaves and moss, and lies on top of whatever was painted
use crate::canvas::Canvas;
use crate::env::Env;
use crate::kit::flora::{CANOPY, IVY, Leaf, MOSS};
use crate::util::Rgb;

// * leaves and moss with rime on them, dark to light
pub const FROST: Leaf = [
    Rgb(58, 74, 80),
    Rgb(108, 130, 140),
    Rgb(176, 194, 208),
    Rgb(230, 238, 246),
];
// * dry grass standing out of the snow
pub const STUBBLE: Leaf = [
    Rgb(96, 100, 92),
    Rgb(140, 144, 134),
    Rgb(188, 198, 208),
    Rgb(232, 240, 248),
];

// * the nearest plants: still dark, white along the edges
pub const RIMED: Leaf = [
    Rgb(38, 50, 62),
    Rgb(68, 86, 102),
    Rgb(158, 178, 198),
    Rgb(232, 242, 252),
];

const SNOW: Rgb = Rgb(250, 253, 255);
const SHADE: Rgb = Rgb(150, 172, 200);

// * runs `paint`; when snowy, snow settles on what it painted
pub fn capped(canvas: &mut Canvas, unit: f32, snowy: bool, paint: impl FnOnce(&mut Canvas)) {
    if !snowy {
        paint(canvas);
        return;
    }
    let before = canvas.pixels.clone();
    paint(canvas);
    settle(canvas, &before, unit);
}

fn settle(canvas: &mut Canvas, before: &[Rgb], unit: f32) {
    let (width, height) = (canvas.width as usize, canvas.height as usize);
    let fresh: Vec<bool> = canvas.pixels.iter().zip(before).map(|(now, was)| now != was).collect();
    let deep = ((unit * 1.5).round() as usize).max(1);
    for y in 0..height {
        for x in 0..width {
            let i = y * width + x;
            if !fresh[i] {
                continue;
            }
            for leaf in [IVY, MOSS, CANOPY] {
                if let Some(shade) = leaf.iter().position(|&color| color == canvas.pixels[i]) {
                    canvas.pixels[i] = FROST[shade];
                }
            }
            // how far this pixel is below the shape's open top; twigs stay bare underneath
            let under = (1..=deep + 1).find(|&up| y >= up && !fresh[i - up * width]);
            let thick = y + 1 < height && fresh[i + width];
            match under {
                Some(up) if up <= deep && thick => canvas.pixels[i] = SNOW,
                Some(up) if up == deep + 1 && thick => canvas.pixels[i] = canvas.pixels[i].lerp(SHADE, 0.6),
                _ => {}
            }
        }
    }
}

// * snow blown off a summit; `force` is how hard it blows, about 0-2
pub fn spindrift(canvas: &mut Canvas, env: &Env, (x, y): (f32, f32), unit: f32, force: f32) {
    if force < 0.3 {
        return;
    }
    let color = env.lit(Rgb(240, 246, 252));
    let strength = (force / 1.6).min(1.0);
    for i in 0..16u32 {
        let age = (env.time * 0.1 + i as f32 / 16.0).fract();
        let center_x = x + age * (24.0 + 24.0 * force) * unit;
        let center_y = y + 2.0 * unit - age * 3.0 * unit + (age * 4.0 + i as f32 * 1.3).sin() * 2.2 * unit * age;
        let (radius_x, radius_y) = ((2.0 + age * 9.0) * unit, (0.9 + age * 2.8) * unit);
        let alpha = 0.36 * strength * (1.0 - age).powf(1.4) * (age * 10.0).min(1.0);
        for pixel_y in (center_y - radius_y) as i32..=(center_y + radius_y) as i32 {
            for pixel_x in (center_x - radius_x) as i32..=(center_x + radius_x) as i32 {
                let (dx, dy) = (
                    (pixel_x as f32 + 0.5 - center_x) / radius_x,
                    (pixel_y as f32 + 0.5 - center_y) / radius_y,
                );
                let distance = dx * dx + dy * dy;
                if distance < 1.0 {
                    canvas.blend(
                        pixel_x,
                        pixel_y,
                        color,
                        alpha * if distance < 0.45 { 1.0 } else { 0.55 },
                    );
                }
            }
        }
    }
}
