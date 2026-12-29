// * boats, as figures: a stage places them, and `water::Afloat` sets them on the water with their reflection
use crate::kit::figure::{Figure, Material::*};

// * a skiff from the side, bow to the right, y = 0 at the waterline; `tilt` raises the bow and lowers the stern
pub fn skiff(tilt: f32) -> Figure {
    let mut figure = Figure::default();
    let tilted = |x: f32, y: f32| (x, y - x * tilt);
    figure.polygon(
        Wood,
        &[
            tilted(-23.4, -6.4),
            tilted(-21.6, 0.9),
            tilted(13.0, 0.9),
            tilted(23.4, -8.7),
            tilted(14.5, -6.2),
        ],
    );
    // the strakes, the pale gunwale, and an oar shipped along it
    figure.capsule(Leather, tilted(-22.4, -3.5), tilted(17.2, -4.0), 0.4, 0.4);
    figure.capsule(Leather, tilted(-21.8, -1.3), tilted(14.4, -1.5), 0.35, 0.35);
    figure.capsule(Cream, tilted(-23.5, -6.6), tilted(14.5, -6.3), 0.75, 0.75);
    figure.capsule(Cream, tilted(14.5, -6.3), tilted(23.4, -8.9), 0.75, 0.6);
    figure.capsule(Bone, tilted(-4.0, -7.5), tilted(-17.5, -10.0), 0.5, 0.5);
    figure.ellipse(Bone, -19.2, -10.3 + 19.2 * tilt, 2.4, 1.0);
    figure.ellipse(Dark, -4.0, -7.2 + 4.0 * tilt, 0.8, 0.9);
    figure
}

// * a river boat from the side, bow to the right, y = 0 at the waterline: cuddy aft, short mast, bow lantern.
// * `tilt` rocks it; `lit` lights the lantern and the cuddy window.
pub fn barge(tilt: f32, lit: bool) -> Figure {
    let mut figure = Figure::default();
    let tilted = |x: f32, y: f32| (x, y - x * tilt);
    figure.capsule(Wood, tilted(3.0, -5.0), tilted(3.0, -34.0), 0.65, 0.5);
    figure.capsule(Cream, tilted(-3.0, -29.5), tilted(11.0, -26.0), 1.7, 1.3);
    for x in [-0.5f32, 3.6, 7.6] {
        figure.capsule(
            Leather,
            tilted(x, -30.4 + (x + 3.0) * 0.25),
            tilted(x, -27.0 + (x + 3.0) * 0.25),
            0.45,
            0.45,
        );
    }
    figure.polygon(
        Wood,
        &[
            tilted(-23.2, -5.6),
            tilted(-21.4, 1.0),
            tilted(14.4, 1.0),
            tilted(23.6, -7.8),
            tilted(15.0, -5.4),
        ],
    );
    figure.capsule(Leather, tilted(-22.2, -2.9), tilted(17.6, -3.5), 0.4, 0.4);
    figure.capsule(Leather, tilted(-21.6, -0.8), tilted(14.8, -1.1), 0.35, 0.35);
    figure.capsule(Cream, tilted(-23.4, -5.8), tilted(15.0, -5.6), 0.75, 0.75);
    figure.capsule(Cream, tilted(15.0, -5.6), tilted(23.6, -8.0), 0.75, 0.6);
    // the cuddy
    figure.polygon(
        Teal,
        &[
            tilted(-17.0, -5.8),
            tilted(-17.0, -12.4),
            tilted(-4.0, -12.4),
            tilted(-4.0, -5.8),
        ],
    );
    figure.capsule(Leather, tilted(-18.2, -12.9), tilted(-2.8, -12.9), 0.9, 0.9);
    figure.polygon(
        if lit { Flame } else { Dark },
        &[
            tilted(-13.6, -7.4),
            tilted(-13.6, -10.6),
            tilted(-9.4, -10.6),
            tilted(-9.4, -7.4),
        ],
    );
    // a case and a cask on deck
    figure.polygon(
        Wood,
        &[
            tilted(6.0, -5.8),
            tilted(6.0, -9.4),
            tilted(10.4, -9.4),
            tilted(10.4, -5.8),
        ],
    );
    figure.ellipse(Stave, 13.0, -7.6 - 13.0 * tilt, 1.9, 2.2);
    // the lantern in the bow
    figure.capsule(Dark, tilted(19.4, -7.0), tilted(19.4, -16.6), 0.4, 0.4);
    figure.capsule(Dark, tilted(19.4, -16.6), tilted(16.6, -16.6), 0.4, 0.4);
    let (lamp_x, lamp_y) = tilted(16.6, -13.6);
    figure.polygon(
        Bronze,
        &[
            (lamp_x - 1.5, lamp_y - 2.2),
            (lamp_x + 1.5, lamp_y - 2.2),
            (lamp_x + 1.2, lamp_y + 1.8),
            (lamp_x - 1.2, lamp_y + 1.8),
        ],
    );
    if lit {
        figure.polygon(
            Flame,
            &[
                (lamp_x - 0.8, lamp_y - 1.4),
                (lamp_x + 0.8, lamp_y - 1.4),
                (lamp_x + 0.7, lamp_y + 1.2),
                (lamp_x - 0.7, lamp_y + 1.2),
            ],
        );
        figure.lamp = Some((lamp_x, lamp_y));
    }
    figure
}
