// * the bonfire: a sword in a heap of ash and bone, between two flames. Sizes are in canvas pixels at 360 rows
use crate::canvas::Canvas;
use crate::kit::light::glow;
use crate::util::{Rgb, noise, noise2};

pub fn paint(canvas: &mut Canvas, (x, y): (f32, f32), unit: f32, time: f32, heat: f32, tint: impl Fn(Rgb) -> Rgb) {
    let foot = y - 6.0 * unit;
    if heat > 0.05 {
        glow(
            canvas,
            x,
            foot - 6.0 * unit,
            20.0 * unit * heat,
            Rgb(255, 140, 50),
            0.3 * heat,
            6.0,
        );
        flame(canvas, (x, foot), unit, time, (22.0 * heat, 6.0), 0.9);
    }
    sword(canvas, (x, y - 5.0 * unit), unit, heat, &tint);
    heap(canvas, (x, y), unit, &tint);
    embers(canvas, (x, y), unit, time, heat);
    if heat > 0.05 {
        // a thinner flame in front, so the blade shows through
        flame(
            canvas,
            (x - 0.5 * unit, foot + 2.0 * unit),
            unit,
            time + 7.3,
            (10.0 * heat, 3.6),
            0.55,
        );
    }
}

// * a broad straight sword, leaning right
fn sword(canvas: &mut Canvas, (x, y): (f32, f32), unit: f32, heat: f32, tint: &impl Fn(Rgb) -> Rgb) {
    let [edge, face, ridge] = [Rgb(36, 24, 30), Rgb(98, 66, 70), Rgb(160, 122, 114)].map(tint);
    let at = |along: f32, across: f32| (x + (along * 0.3 + across) * unit, y - (along - across * 0.3) * unit);
    let mut bar = |from: (f32, f32), to: (f32, f32), wide: f32, color: Rgb| {
        canvas.line(from.0, from.1, to.0, to.1, wide * unit, wide * unit, color);
    };
    // the blade, red where it enters the fire
    bar(at(0.0, 0.0), at(18.0, 0.0), 1.6, edge);
    bar(at(0.0, 0.0), at(18.0, 0.0), 0.7, face);
    bar(at(7.0, 0.0), at(18.0, 0.0), 0.3, ridge);
    bar(at(0.0, 0.0), at(5.0, 0.0), 0.5, edge.lerp(Rgb(236, 112, 34), heat));
    // guard, grip and ring
    for side in [-1.0, 1.0] {
        bar(at(18.0, 0.0), at(18.0, side * 4.0), 1.0, edge);
        bar(at(18.0, side * 4.0), at(16.0, side * 4.8), 0.7, face);
    }
    bar(at(18.0, 0.0), at(25.5, 0.0), 1.0, face);
    bar(at(19.0, 0.0), at(24.5, 0.0), 0.3, ridge);
    bar(at(26.0, -1.3), at(26.0, 1.3), 0.8, edge);
}

// * a mound of ash with bones laid against it and a few loose chips
fn heap(canvas: &mut Canvas, (x, y): (f32, f32), unit: f32, tint: &impl Fn(Rgb) -> Rgb) {
    let [line, shade, ash, bone] = [
        Rgb(78, 68, 50),
        Rgb(156, 138, 96),
        Rgb(196, 178, 128),
        Rgb(234, 220, 170),
    ]
    .map(tint);
    let at = |dx: f32, up: f32| (x + dx * unit, y - up * unit);
    // lumps: across, up, half width, half height
    for (dx, up, radius_x, radius_y) in [
        (-8.0, 2.5, 7.0, 3.5),
        (8.0, 2.5, 7.5, 3.5),
        (0.0, 4.0, 9.0, 5.0),
        (-2.0, 1.5, 9.0, 3.0),
    ] {
        let (center_x, center_y) = at(dx, up);
        canvas.ellipse(
            center_x,
            center_y,
            (radius_x + 0.8) * unit,
            (radius_y + 0.8) * unit,
            line,
            1.0,
        );
        canvas.ellipse(center_x, center_y, radius_x * unit, radius_y * unit, shade, 1.0);
        canvas.ellipse(
            center_x - 0.8 * unit,
            center_y - 0.8 * unit,
            radius_x * 0.7 * unit,
            radius_y * 0.65 * unit,
            ash,
            1.0,
        );
    }
    for (from, to) in [
        ((-12.0, 0.5), (-3.0, 7.0)),
        ((-5.0, 0.0), (-1.0, 8.0)),
        ((2.0, 1.0), (11.0, 5.0)),
        ((5.0, 6.0), (9.0, 0.0)),
    ] {
        let (start, stop) = (at(from.0, from.1), at(to.0, to.1));
        canvas.line(
            start.0,
            start.1 + unit,
            stop.0,
            stop.1 + unit,
            0.7 * unit,
            0.7 * unit,
            line,
        );
        canvas.line(start.0, start.1, stop.0, stop.1, 0.7 * unit, 0.7 * unit, bone);
        for end in [start, stop] {
            canvas.ellipse(end.0, end.1, 1.1 * unit, 1.0 * unit, bone, 1.0);
        }
    }
    for (dx, up) in [(-18.0, 0.0), (-15.0, -1.5), (17.0, 0.5), (21.0, -0.5)] {
        let (center_x, center_y) = at(dx, up);
        canvas.ellipse(center_x, center_y, 1.4 * unit, 1.0 * unit, ash, 1.0);
    }
}

// * one leaning tongue of fire with a ragged edge
fn flame(canvas: &mut Canvas, (x, foot): (f32, f32), unit: f32, time: f32, (tall, wide): (f32, f32), alpha: f32) {
    let height = tall * unit * (0.85 + 0.3 * noise(time * 3.0, 410));
    for pixel_y in (foot - height) as i32..=foot as i32 {
        let up = ((foot - pixel_y as f32) / height).clamp(0.0, 1.0);
        let center = x + (up * 6.0 - time * 5.0).sin() * 2.0 * unit * up;
        let half = wide * unit * (1.0 - up).powf(0.8) * (0.7 + 1.2 * up.min(0.35));
        for pixel_x in (center - half - 2.0 * unit) as i32..=(center + half + 2.0 * unit) as i32 {
            let ragged = (noise2(
                pixel_x as f32 * 0.45 / unit,
                pixel_y as f32 * 0.22 / unit + time * 7.0,
                411,
            ) - 0.5)
                * 1.1;
            let heat = 1.0 - (pixel_x as f32 + 0.5 - center).abs() / half.max(0.5) + ragged - up * 0.25;
            let color = if heat > 0.85 && up < 0.45 {
                Rgb(255, 232, 150)
            } else if heat > 0.5 {
                Rgb(255, 170, 52)
            } else if heat > 0.2 {
                Rgb(232, 98, 28)
            } else if heat > 0.0 {
                Rgb(172, 48, 22)
            } else {
                continue;
            };
            canvas.blend(pixel_x, pixel_y, color, alpha);
        }
    }
}

// * coals glowing in the heap
fn embers(canvas: &mut Canvas, (x, y): (f32, f32), unit: f32, time: f32, heat: f32) {
    for (i, &(dx, dy)) in [
        (-5.0, 4.0),
        (-2.0, 6.0),
        (1.0, 3.0),
        (3.0, 5.0),
        (6.0, 3.0),
        (-8.0, 2.0),
    ]
    .iter()
    .enumerate()
    {
        let alpha = (0.35 + 0.65 * noise(time * 2.0 + i as f32 * 9.0, 412)) * (0.4 + 0.6 * heat);
        canvas.blend((x + dx * unit) as i32, (y - dy * unit) as i32, Rgb(255, 136, 40), alpha);
    }
}
