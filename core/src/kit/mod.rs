// * reusable parts for building scenes; none knows about a particular scene, and not every part is in use
pub mod backdrop;
pub mod boats;
pub mod cast;
pub mod fauna;
pub mod figure;
pub mod fire;
pub mod flora;
pub mod glass;
pub mod grass;
pub mod house;
pub mod light;
pub mod pose;
pub mod props;
pub mod sky;
pub mod stone;
pub mod water;
pub mod weather;
pub mod wind;
pub mod winter;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::Canvas;

    // * parts that no scene uses right now must still paint
    #[test]
    fn spare_parts_still_paint() {
        type Paint = fn(&mut Canvas, (f32, f32), f32);
        let parts: [(&str, Paint); 12] = [
            ("mountains", |canvas, at, unit| {
                backdrop::mountains(canvas, at.1 as i32, unit, true)
            }),
            ("ridges", |canvas, at, unit| backdrop::ridges(canvas, at.1 as i32, unit)),
            ("town", |canvas, at, unit| {
                backdrop::town(canvas, at.1 as i32, unit, -1.0)
            }),
            ("citadel", |canvas, at, unit| {
                backdrop::citadel(canvas, at.1 as i32, unit)
            }),
            ("hedge", |canvas, at, unit| {
                flora::hedge(canvas, at.1 as i32, unit, false, (at.0, 20.0 * unit))
            }),
            ("great tree", |canvas, at, unit| {
                flora::great_tree(canvas, at, unit, false)
            }),
            ("well", |canvas, at, unit| props::well(canvas, at, unit, false)),
            ("hearthstones", |canvas, at, unit| {
                props::hearthstones(canvas, at, unit, true)
            }),
            ("dirt", |canvas, at, unit| props::dirt(canvas, at, unit)),
            ("sword", |canvas, at, unit| _ = props::sword(canvas, at.0, at.1, unit)),
            ("rocks", |canvas, _, unit| props::rocks(canvas, unit, false)),
            ("dais", |canvas, (center_x, center_y), unit| {
                let (radius_x, radius_y) = (70.0 * unit, 28.0 * unit);
                props::dais(
                    canvas,
                    &props::Dais {
                        center_x,
                        center_y,
                        radius_x,
                        radius_y,
                    },
                    unit,
                    false,
                )
            }),
        ];
        for (width, height) in [(320, 180), (40, 24)] {
            for (name, paint) in parts {
                let mut canvas = light::blank(width, height);
                paint(
                    &mut canvas,
                    (width as f32 * 0.5, height as f32 * 0.6),
                    height as f32 / 180.0,
                );
                assert!(
                    canvas.pixels.iter().any(|&color| color != light::HOLE),
                    "{name} paints nothing at {width}x{height}"
                );
            }
        }
    }
}
