// * the creatures of the shrine; every pose is worked out from the time, nothing is stored between frames
use crate::kit::figure::{Figure, Material::*};
use crate::kit::pose::beat;
use crate::util::{noise, smooth};

// * where the raven is on its round between the dead limb and the nest
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Errand {
    Perched,
    Nesting,
    // * along: 0 at the limb, 1 at the nest
    Flying { along: f32, home: bool },
}

pub fn errand(time: f32) -> Errand {
    const FLIGHT: f32 = 2.8;
    const PERCH: f32 = 32.0;
    const NEST: f32 = 30.0;
    let at = time.rem_euclid(PERCH + NEST + FLIGHT * 2.0);
    // slow at both ends, quickest half way
    let ease = |share: f32| smooth(0.0, 1.0, share);
    if at < PERCH {
        Errand::Perched
    } else if at < PERCH + FLIGHT {
        Errand::Flying {
            along: ease((at - PERCH) / FLIGHT),
            home: false,
        }
    } else if at < PERCH + FLIGHT + NEST {
        Errand::Nesting
    } else {
        Errand::Flying {
            along: 1.0 - ease((at - PERCH - FLIGHT - NEST) / FLIGHT),
            home: true,
        }
    }
}

// * the raven in flight, head to the right; its origin is under the belly, where the feet land
pub fn raven_flying(time: f32) -> Figure {
    let mut figure = Figure::default();
    // 1 with the wings up, -1 with them down
    let beat = (time * 14.0).sin();
    let wing = |figure: &mut Figure, material, dx: f32, reach: f32| {
        let tip = (-6.0 + dx, -11.0 - reach * beat);
        figure.polygon(
            material,
            &[
                (3.0 + dx, -11.5),
                (0.0 + dx, -11.0 - reach * beat * 0.7),
                tip,
                (tip.0 + 1.0, tip.1 + 3.0 * beat.signum()),
                (-5.0 + dx, -9.0),
            ],
        );
    };
    // the far wing, behind the body
    wing(&mut figure, Dark, 2.4, 11.0);
    figure.polygon(Feather, &[(-5.0, -10.5), (-15.0, -10.0), (-14.0, -6.4), (-4.0, -7.0)]);
    figure.capsule(Feather, (-4.5, -8.6), (3.6, -10.0), 3.2, 3.8);
    figure.capsule(Feather, (3.0, -10.4), (6.6, -12.0), 3.0, 2.6);
    figure.ellipse(Feather, 7.0, -12.2, 3.0, 2.7);
    figure.polygon(Steel, &[(9.2, -13.8), (12.4, -13.0), (15.0, -10.8), (9.4, -10.8)]);
    figure.ellipse(Gold, 8.2, -12.8, 0.75, 0.7);
    figure.capsule(Dark, (-1.0, -5.8), (-4.0, -5.0), 0.5, 0.4);
    wing(&mut figure, Feather, 0.0, 14.0);
    figure
}

// * the primordial serpent in the high window, seen head-on; it sways, rears up now and then and works its jaw
pub fn serpent(time: f32) -> Figure {
    let mut figure = Figure::default();
    let sway = (time * 0.41).sin() * 1.3;
    let rear = beat(time, 26.0, 4.0, 11.0) * 2.5;
    let bob = (time * 0.9).sin() * 0.5 - rear;
    // the jaw chews while it talks and hangs a little open otherwise
    let gape = 0.8 + beat(time, 17.0, 3.0, 5.0) * (1.6 + 1.6 * (time * 6.0).sin());

    // the neck, from the sill up to the back of the skull
    let spine = |along: f32| {
        let x = (along * 3.4).sin() * -4.5 * (1.0 - along) + sway * along;
        (x, -7.0 - along * 24.0 + bob * along)
    };
    for i in 0..6 {
        let (from, to) = (i as f32 / 6.0, (i + 1) as f32 / 6.0);
        figure.capsule(Leather, spine(from), spine(to), 7.6 - from * 1.6, 7.6 - to * 1.6);
    }
    // throat plates and a crest of spines down the neck
    for i in 0..6 {
        let (x, y) = spine(i as f32 / 8.0 + 0.04);
        figure.capsule(Bone, (x - 0.5, y), (x + 3.6, y - 0.8), 0.55, 0.45);
        figure.polygon(Dark, &[(x - 6.4, y + 1.5), (x - 11.0, y - 3.5), (x - 5.6, y - 2.5)]);
    }

    let (head_x, head_y) = (sway, bob);
    let at = |x: f32, y: f32| (x + head_x, y + head_y);
    // the lower jaw first, so the upper one closes over it
    figure.polygon(
        Leather,
        &[
            at(-8.4, -22.0 + gape),
            at(8.4, -22.0 + gape),
            at(5.6, -12.0 + gape),
            at(-5.6, -12.0 + gape),
        ],
    );
    // the inside of the mouth
    figure.polygon(
        Dark,
        &[
            at(-8.2, -25.0),
            at(8.2, -25.0),
            at(7.2, -19.0 + gape),
            at(-7.2, -19.0 + gape),
        ],
    );
    // the skull: broad brow, narrow middle, wide end of the snout
    figure.ellipse(Leather, head_x, head_y - 43.0, 11.0, 9.0);
    figure.polygon(
        Leather,
        &[
            at(-11.0, -43.0),
            at(11.0, -43.0),
            at(7.4, -31.0),
            at(9.6, -24.0),
            at(-9.6, -24.0),
            at(-7.4, -31.0),
        ],
    );
    figure.ellipse(Leather, head_x, head_y - 27.0, 9.6, 4.2);
    // a ridge down the face and a brow over each group of eyes
    figure.capsule(Dark, at(0.0, -51.0), at(0.0, -33.0), 0.6, 1.4);
    for side in [-1.0f32, 1.0] {
        figure.capsule(Dark, at(side * 2.8, -43.5), at(side * 11.0, -41.0), 1.5, 1.0);
        // eye hollows
        figure.ellipse(Dark, head_x + side * 6.6, head_y - 38.0, 3.6, 3.2);
        // nostrils
        figure.ellipse(Dark, head_x + side * 3.4, head_y - 28.0, 1.5, 1.2);
        // the horned frill behind the jaw
        figure.polygon(
            Dark,
            &[
                at(side * 10.4, -45.0),
                at(side * 17.0, -48.0),
                at(side * 13.0, -39.0),
                at(side * 9.6, -36.0),
            ],
        );
    }
    // two rows of square teeth; the lower row moves with the jaw
    for i in 0..5 {
        let x = -6.6 + i as f32 * 3.3;
        figure.capsule(Bone, at(x, -23.8), at(x, -21.0), 1.25, 1.05);
        figure.capsule(Bone, at(x * 0.86, -17.6 + gape), at(x * 0.86, -19.4 + gape), 1.05, 0.85);
    }
    // whiskers from the corners of the snout, lagging behind the head
    for side in [-1.0f32, 1.0] {
        let lag = (time * 0.41 - 0.9).sin() * 2.2;
        let knee = (side * 13.6 + lag * 0.6, -17.0 + bob * 0.5);
        figure.capsule(Skin, at(side * 9.0, -27.0), knee, 1.0, 0.7);
        figure.capsule(Skin, knee, (side * 12.4 + lag, -5.0), 0.7, 0.4);
    }
    // three eyes a side; one side blinks a moment after the other
    for (side, late) in [(-1.0f32, 0.0f32), (1.0, 0.14)] {
        if (time + late).rem_euclid(7.0) < 0.3 {
            continue;
        }
        for (x, y, radius) in [(7.6f32, -39.0f32, 1.5f32), (5.0, -37.6, 1.1), (7.0, -35.8, 0.9)] {
            figure.ellipse(Flame, head_x + side * x, head_y + y, radius, radius * 0.85);
        }
    }
    figure
}

// * the candle flame on the window ledge: its flicker and its lean
pub fn taper(time: f32) -> (f32, f32) {
    let flicker = 0.85 + 0.3 * noise(time * 4.0, 83);
    let lean = (time * 1.7).sin() * 0.2;
    (flicker, lean)
}
