// * the pixel canvas and basic drawing on it; anything that looks like something lives in crate::kit
use crate::util::Rgb;

// * what a scene paints, in square pixels; a terminal packs two rows of them into each cell
#[derive(Default)]
pub struct Canvas {
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<Rgb>,
}

// * where a sprite landed: every pixel with its palette letter, and the ones on its lit edge
#[derive(Default)]
pub struct Stamp {
    pub body: Vec<(i32, i32, u8)>,
    pub rim: Vec<(i32, i32)>,
}

impl Canvas {
    pub fn resize(&mut self, width: i32, height: i32) {
        let (width, height) = (width.max(0), height.max(0));
        if width != self.width || height != self.height {
            self.width = width;
            self.height = height;
            self.pixels = vec![Rgb::BLACK; (width * height) as usize];
        }
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < self.width && y < self.height).then(|| (y * self.width + x) as usize)
    }

    pub fn get(&self, x: i32, y: i32) -> Rgb {
        self.index(x, y).map_or(Rgb::BLACK, |i| self.pixels[i])
    }

    pub fn set(&mut self, x: i32, y: i32, color: Rgb) {
        if let Some(i) = self.index(x, y) {
            self.pixels[i] = color;
        }
    }

    pub fn blend(&mut self, x: i32, y: i32, color: Rgb, alpha: f32) {
        if alpha > 0.0
            && let Some(i) = self.index(x, y)
        {
            self.pixels[i] = self.pixels[i].lerp(color, alpha);
        }
    }

    pub fn map(&mut self, x: i32, y: i32, change: impl FnOnce(Rgb) -> Rgb) {
        if let Some(i) = self.index(x, y) {
            self.pixels[i] = change(self.pixels[i]);
        }
    }

    pub fn rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgb) {
        for y in y0.max(0)..y1.min(self.height) {
            for x in x0.max(0)..x1.min(self.width) {
                self.pixels[(y * self.width + x) as usize] = color;
            }
        }
    }

    // * fills the inside of an outline; `ink` gives the color of each pixel
    pub fn fill(&mut self, outline: &[(f32, f32)], ink: impl Fn(i32, i32) -> Rgb) {
        let (low, high) = outline
            .iter()
            .fold(((f32::MAX, f32::MAX), (f32::MIN, f32::MIN)), |(low, high), point| {
                (
                    (low.0.min(point.0), low.1.min(point.1)),
                    (high.0.max(point.0), high.1.max(point.1)),
                )
            });
        for y in low.1 as i32..=high.1 as i32 {
            for x in low.0 as i32..=high.0 as i32 {
                let (xf, yf) = (x as f32 + 0.5, y as f32 + 0.5);
                let mut inside = false;
                let mut j = outline.len() - 1;
                for i in 0..outline.len() {
                    let (from, to) = (outline[i], outline[j]);
                    if (from.1 > yf) != (to.1 > yf) && xf < (to.0 - from.0) * (yf - from.1) / (to.1 - from.1) + from.0 {
                        inside = !inside;
                    }
                    j = i;
                }
                if inside {
                    self.set(x, y, ink(x, y));
                }
            }
        }
    }

    pub fn ellipse(&mut self, center_x: f32, center_y: f32, radius_x: f32, radius_y: f32, color: Rgb, alpha: f32) {
        let (radius_x, radius_y) = (radius_x.max(0.5), radius_y.max(0.5));
        for y in (center_y - radius_y).floor() as i32..=(center_y + radius_y).ceil() as i32 {
            for x in (center_x - radius_x).floor() as i32..=(center_x + radius_x).ceil() as i32 {
                let dx = (x as f32 + 0.5 - center_x) / radius_x;
                let dy = (y as f32 + 0.5 - center_y) / radius_y;
                if dx * dx + dy * dy <= 1.0 {
                    if alpha >= 1.0 {
                        self.set(x, y, color);
                    } else {
                        self.blend(x, y, color, alpha);
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, radius0: f32, radius1: f32, color: Rgb) {
        let steps = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0) as i32;
        for i in 0..=steps {
            let along = i as f32 / steps as f32;
            let (x, y) = (x0 + (x1 - x0) * along, y0 + (y1 - y0) * along);
            let radius = radius0 + (radius1 - radius0) * along;
            if radius < 0.75 {
                self.set(x.floor() as i32, y.floor() as i32, color);
            } else {
                self.ellipse(x, y, radius, radius, color, 1.0);
            }
        }
    }

    // * `rim` is the side (-1 left, 1 right) whose edge pixels are collected for rim lighting
    #[allow(clippy::too_many_arguments)]
    pub fn sprite(
        &mut self,
        x: i32,
        y: i32,
        rows: &[&str],
        scale: i32,
        flip: bool,
        rim: i32,
        palette: impl Fn(u8) -> Option<Rgb>,
    ) -> Stamp {
        let mut out = Stamp::default();
        for (row_y, row) in rows.iter().enumerate() {
            let bytes = row.as_bytes();
            let length = bytes.len() as i32;
            let at = |i: i32| -> Option<Rgb> {
                let source = if flip { length - 1 - i } else { i };
                if source < 0 || source >= length {
                    None
                } else {
                    palette(bytes[source as usize])
                }
            };
            for i in 0..length {
                let Some(color) = at(i) else {
                    continue;
                };
                let edge = rim != 0 && at(i + rim).is_none();
                for dy in 0..scale {
                    for dx in 0..scale {
                        let (pixel_x, pixel_y) = (x + i * scale + dx, y + row_y as i32 * scale + dy);
                        self.set(pixel_x, pixel_y, color);
                        out.body
                            .push((pixel_x, pixel_y, bytes[if flip { length - 1 - i } else { i } as usize]));
                        if edge && ((rim > 0 && dx == scale - 1) || (rim < 0 && dx == 0)) {
                            out.rim.push((pixel_x, pixel_y));
                        }
                    }
                }
            }
        }
        out
    }

    pub fn average(&self, x0: i32, y0: i32, x1: i32, y1: i32) -> Rgb {
        let (mut red, mut green, mut blue, mut count) = (0u32, 0u32, 0u32, 0u32);
        for y in y0..y1.max(y0 + 1) {
            for x in x0..x1.max(x0 + 1) {
                let color = self.get(x, y);
                red += color.0 as u32;
                green += color.1 as u32;
                blue += color.2 as u32;
                count += 1;
            }
        }
        let count = count.max(1);
        Rgb((red / count) as u8, (green / count) as u8, (blue / count) as u8)
    }

    pub fn as_bytes(&self) -> &[u8] {
        // * Rgb is repr(C) of three u8
        unsafe { std::slice::from_raw_parts(self.pixels.as_ptr().cast(), self.pixels.len() * 3) }
    }
}

pub fn bayer(x: i32, y: i32) -> f32 {
    const MATRIX: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    (MATRIX[((y & 3) * 4 + (x & 3)) as usize] as f32 + 0.5) / 16.0
}

// * posterize to `levels` bands with a thin checkerboard seam between them
pub fn quantize(value: f32, levels: f32, x: i32, y: i32) -> f32 {
    bands(value, levels, x, y, 0.2)
}

// * like quantize, with the seam width given as a fraction of one band
pub fn bands(value: f32, levels: f32, x: i32, y: i32, seam: f32) -> f32 {
    let scaled = value.clamp(0.0, 1.0) * levels;
    let band = scaled.floor();
    let fraction = scaled - band;
    let up = if fraction < 0.5 - seam / 2.0 {
        false
    } else if fraction > 0.5 + seam / 2.0 {
        true
    } else {
        (x + y) & 1 == 0
    };
    (band + if up { 1.0 } else { 0.0 }) / levels
}
