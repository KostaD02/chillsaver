// * far scenery across the whole picture, for the layers behind a scene
use crate::canvas::{Canvas, bands};
use crate::kit::stone::{Arch, SNOW};
use crate::util::{Rgb, fbm, noise, noise2, random2, smooth};

// * steep mountains with snow on their peaks
pub fn mountains(canvas: &mut Canvas, ground: i32, unit: f32, snowy: bool) {
    let height = canvas.height as f32;
    for x in 0..canvas.width {
        let ux = x as f32 / unit;
        let top = height
            * (0.2 + 0.13 * noise(ux / 52.0 + 3.0, 71) + 0.04 * noise(ux / 12.0, 72) + 0.012 * noise(ux / 3.0, 73));
        for y in top as i32..ground {
            let yf = y as f32 / unit;
            let gully = noise2(ux / 5.0 + yf / 8.0, yf / 13.0, 74);
            let color = Rgb(56, 84, 104).lerp(Rgb(108, 136, 146), bands(gully, 4.0, x, y, 0.1));
            let white = snowy || y as f32 - top < height * 0.03 * (0.4 + gully);
            canvas.set(x, y, if white { color.lerp(SNOW, 0.6) } else { color });
        }
    }
}

// * a far old town: an aqueduct leading to a keep with broken towers
// * `side` is the half it stands in: 1 right, -1 left
pub fn town(canvas: &mut Canvas, ground: i32, unit: f32, side: f32) {
    // laid out for the right half; the left is its mirror
    let flip = side < 0.0;
    let (width, height) = (canvas.width as f32, canvas.height as f32);
    let (light, dark) = (Rgb(128, 156, 160), Rgb(52, 78, 94));
    let block = |x: i32, y: i32, side: f32| {
        let block_height = (2.4 * unit).max(2.0) as i32;
        let joint = y % block_height == 0 || (x + ((y / block_height) & 1) * block_height) % (block_height * 2) == 0;
        let color = dark.lerp(light, bands(0.5 + side * 0.5, 4.0, x, y, 0.1));
        if joint { color.scale(0.86) } else { color }
    };
    let (deck, bay) = (height * 0.3, 17.0 * unit);
    let half = (width * 0.5) as i32;
    for x in if flip { 0..half } else { half..canvas.width } {
        let from = (x as f32).rem_euclid(bay) - bay / 2.0;
        let rise = deck + 4.0 * unit + (1.0 - (1.0 - (from / (bay * 0.38)).powi(2)).max(0.0).sqrt()) * 9.0 * unit;
        for y in deck as i32..ground {
            if from.abs() > bay * 0.38 || (y as f32) < rise {
                let lip = (y as f32) < deck + unit;
                canvas.set(x, y, if lip { light } else { block(x, y, from / bay) });
            }
        }
    }
    // center, half width, top, roof height
    for (i, (across, half, top, roof)) in [
        (0.70f32, 0.05f32, 0.2f32, 0.0f32),
        (0.655, 0.02, 0.12, 0.09),
        (0.74, 0.026, 0.09, 0.0),
        (0.79, 0.016, 0.17, 0.07),
    ]
    .into_iter()
    .enumerate()
    {
        let (center_x, half_width) = (if flip { 1.0 - across } else { across } * width, half * width);
        for x in (center_x - half_width * 1.2) as i32..=(center_x + half_width * 1.2) as i32 {
            let side = (x as f32 - center_x) / half_width.max(1.0);
            let jag = if roof == 0.0 {
                noise(x as f32 / (4.0 * unit), 75 + i as u32) * 0.06
            } else {
                0.0
            };
            if side.abs() <= 1.0 {
                for y in (height * (top + jag)) as i32..ground {
                    canvas.set(x, y, block(x, y, side));
                }
                let slot = ((side * 2.0).fract().abs() - 0.5).abs() < 0.12 && side.abs() < 0.8;
                if slot {
                    let y = (height * (top + 0.08)) as i32;
                    canvas.rect(x, y, x + 1, y + (height * 0.035) as i32, Rgb(28, 48, 66));
                }
            }
            for y in (height * (top - roof)) as i32..(height * top) as i32 {
                let down = 1.0 - (height * top - y as f32) / (height * roof).max(1.0);
                if side.abs() <= 1.2 * down {
                    canvas.set(x, y, Rgb(44, 70, 92).lerp(Rgb(98, 128, 146), smooth(-0.6, 1.0, side)));
                }
            }
        }
    }
}

// * a softer line of hills, without snow
pub fn ridges(canvas: &mut Canvas, ground: i32, unit: f32) {
    let height = canvas.height as f32;
    for x in 0..canvas.width {
        let xf = x as f32 / unit;
        let top =
            height * (0.24 + 0.1 * noise(xf / 46.0, 61) + 0.04 * noise(xf / 13.0, 62) + 0.012 * noise(xf / 3.0, 64));
        for y in top as i32..ground {
            let gully = noise2(xf / 5.0 + y as f32 / unit / 9.0, y as f32 / unit / 14.0, 65);
            let color = Rgb(58, 86, 104).lerp(Rgb(104, 132, 142), bands(gully, 4.0, x, y, 0.1));
            canvas.set(x, y, color);
        }
    }
}

struct Tower {
    across: f32,
    half: f32,
    top: f32,
    roof: f32,
}

// * the old citadel on its hill, with a long bridge coming in from the left
pub fn citadel(canvas: &mut Canvas, ground: i32, unit: f32) {
    let (width, height) = (canvas.width as f32, canvas.height as f32);
    let stone = Rgb(76, 104, 118);
    let light = Rgb(126, 156, 160);
    let dark = Rgb(44, 68, 86);
    let block_height = (2.4 * unit).max(2.0) as i32;
    let brick = |x: i32, y: i32, side: f32| -> Rgb {
        let row = y.div_euclid(block_height);
        let inner_x = (x + (row & 1) * block_height).rem_euclid(block_height * 2);
        let base = light
            .lerp(stone, smooth(-1.0, -0.1, -side))
            .lerp(dark, smooth(0.1, 1.0, -side));
        let base = base.scale(
            0.92 + 0.16
                * random2(
                    (x + (row & 1) * block_height).div_euclid(block_height * 2) as u32,
                    row as u32,
                ),
        );
        if y.rem_euclid(block_height) == 0 || inner_x == 0 {
            base.scale(0.86)
        } else {
            base
        }
    };

    // bridge
    let (bridge_left, bridge_right) = (0.24 * width, 0.68 * width);
    let span = 21.0 * unit;
    for x in bridge_left as i32..bridge_right as i32 {
        let deck =
            height * 0.205 + ((x as f32 - bridge_left) / (bridge_right - bridge_left) - 1.0).powi(2) * 9.0 * unit;
        let from_pier = (x as f32 - bridge_left).rem_euclid(span) / span * 2.0 - 1.0;
        let gone = noise(x as f32 / (17.0 * unit), 71) > 0.8 && x < (0.36 * width) as i32;
        for y in (deck - 2.0 * unit) as i32..ground {
            let yf = y as f32;
            let arch = 0.78f32;
            let rise = deck + 3.0 * unit + (1.0 - (1.0 - (from_pier / arch).powi(2)).max(0.0).sqrt()) * 9.0 * unit;
            if (from_pier.abs() < arch && yf > rise) || gone {
                continue;
            }
            let color = if yf < deck - unit {
                light
            } else if yf < deck {
                dark
            } else {
                brick(x, y, from_pier * -0.7)
            };
            canvas.set(x, y, color);
        }
    }

    // the hill it stands on
    for x in (width * 0.58) as i32..canvas.width {
        let across = x as f32 / width;
        let top = height * (0.42 - 0.12 * smooth(0.58, 0.7, across) + 0.02 * noise(x as f32 / (4.0 * unit), 72));
        for y in top as i32..ground {
            let grain = noise2(x as f32 / (3.0 * unit), y as f32 / (9.0 * unit), 73);
            canvas.set(x, y, dark.lerp(stone, bands(grain, 3.0, x, y, 0.1)));
        }
    }
    let towers = [
        Tower {
            across: 0.745,
            half: 0.05,
            top: 0.17,
            roof: 0.0,
        },
        Tower {
            across: 0.845,
            half: 0.03,
            top: 0.13,
            roof: 0.0,
        },
        Tower {
            across: 0.655,
            half: 0.014,
            top: 0.15,
            roof: 0.08,
        },
        Tower {
            across: 0.7,
            half: 0.02,
            top: 0.07,
            roof: 0.1,
        },
        Tower {
            across: 0.79,
            half: 0.024,
            top: 0.1,
            roof: 0.13,
        },
        Tower {
            across: 0.752,
            half: 0.011,
            top: 0.045,
            roof: 0.07,
        },
    ];
    for (i, tower) in towers.iter().enumerate() {
        let (center_x, half_width) = (tower.across * width, tower.half * width);
        for x in (center_x - half_width) as i32..=(center_x + half_width) as i32 {
            let side = (x as f32 - center_x) / half_width;
            let bite = if tower.roof == 0.0 {
                noise(x as f32 / (4.0 * unit), 74 + i as u32) * 0.05
            } else {
                0.0
            };
            for y in (height * (tower.top + bite)) as i32..(height * 0.34) as i32 {
                let below = y as f32 / height - tower.top;
                let color = if tower.roof > 0.0 && (0.0..0.012).contains(&below) {
                    light
                } else {
                    brick(x, y, side)
                };
                canvas.set(x, y, color);
            }
        }
        // steep slate roof, broken open on one side
        for y in (height * (tower.top - tower.roof)) as i32..(height * tower.top) as i32 {
            let down = 1.0 - (height * tower.top - y as f32) / (height * tower.roof).max(1.0);
            let half = half_width * 1.18 * down;
            for x in (center_x - half) as i32..=(center_x + half) as i32 {
                let side = (x as f32 - center_x) / half.max(1.0);
                if i == 4 && side < -0.1 && fbm(x as f32 / (4.0 * unit), y as f32 / (4.0 * unit), 75) > 0.5 {
                    continue;
                }
                let slate = Rgb(46, 74, 98).lerp(Rgb(96, 128, 146), smooth(-0.2, 1.0, side));
                canvas.set(
                    x,
                    y,
                    if y % block_height == 0 {
                        slate.scale(0.82)
                    } else {
                        slate
                    },
                );
            }
        }
        // windows show the sky behind
        let slots = if half_width > 12.0 * unit { 3 } else { 1 };
        for column in 0..slots {
            let window_x = center_x + (column as f32 - (slots - 1) as f32 / 2.0) * half_width * 0.6;
            for row in 0..2 {
                let window_y = height * (tower.top + 0.045 + row as f32 * 0.075);
                let slot = Arch {
                    x: window_x,
                    top: window_y,
                    half: 1.3 * unit,
                    foot: window_y + height * 0.034,
                };
                for y in window_y as i32..(window_y + height * 0.034) as i32 {
                    for x in (window_x - 1.2 * unit) as i32..=(window_x + 1.2 * unit) as i32 {
                        if slot.holds(x as f32, y as f32, 0.0) {
                            canvas.set(x, y, Rgb(26, 46, 66));
                        }
                    }
                }
            }
        }
    }
}
