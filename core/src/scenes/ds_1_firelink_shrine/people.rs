// * the people at the shrine. A figure faces right, stands on y = 0, grows into negative y, about 45 units tall
use crate::kit::figure::{Figure, Material::*};
use crate::kit::pose::{beat, breath, mix};

// * the knight sitting at the fire with their back to a stone
pub fn knight(time: f32) -> Figure {
    let mut figure = Figure::default();
    let air = breath(time, 1.1, 0.0, 1.0);
    // now and then they lift their head and look at the fire
    let look = beat(time, 17.0, 3.4, 2.0);
    figure.hip = 0.0;
    // the pack
    figure.ellipse(Leather, -10.0, -3.4, 4.0, 3.4);
    figure.capsule(Leather, (-12.0, -6.0), (-8.0, -5.0), 1.0, 0.8);

    // the far leg, drawn up, boot toward the fire
    figure.capsule(Steel, (0.0, -5.0), (10.0, -12.5), 3.8, 3.2);
    figure.capsule(Steel, (10.0, -12.5), (15.5, -2.0), 3.0, 2.4);
    figure.ellipse(Leather, 16.5, -1.4, 3.4, 1.8);
    figure.hip = -7.0;

    // the body, leaning back on the stone
    figure.capsule(Steel, (-1.0, 3.0), (-3.4, -12.0 - air * 0.5), 6.0, 5.2);
    figure.capsule(Bone, (-4.6, -8.2), (2.0, -9.0), 0.9, 0.9);
    figure.capsule(Bone, (-4.4, -5.0), (2.4, -5.8), 0.8, 0.8);
    figure.ellipse(Steel, -5.6, -11.4, 4.0, 3.4);

    // the near leg and the arm that rests across it
    figure.hip = 0.0;
    figure.capsule(Steel, (1.6, -4.0), (12.0, -10.5), 4.0, 3.4);
    figure.capsule(Steel, (12.0, -10.5), (17.6, -1.4), 3.2, 2.6);
    figure.ellipse(Leather, 18.6, -0.8, 3.6, 1.9);
    figure.hip = -7.0;
    let elbow = (-0.4, -9.0 - air * 0.4);
    let hand = mix((7.0, -5.6), (8.4, -7.4), look);
    figure.capsule(Steel, (-1.6, -11.6 - air * 0.5), elbow, 2.8, 2.4);
    figure.capsule(Steel, elbow, hand, 2.4, 1.9);
    figure.ellipse(Steel, hand.0 + 0.8, hand.1, 2.1, 2.0);
    figure.ellipse(Steel, -1.6, -12.0 - air * 0.5, 4.4, 3.8);

    // the helm: bowed over the fire, raised a little when they look up
    let head = (-3.0 + look * 1.6, -19.4 - air * 0.6 - look * 1.2);
    figure.capsule(Steel, (-3.2, -12.6), head, 2.2, 2.0);
    figure.ellipse(Steel, head.0, head.1, 4.2, 4.4);
    figure.ellipse(Steel, head.0 - 0.4, head.1 - 3.2, 4.4, 1.6);
    figure.capsule(
        Dark,
        (head.0 - 1.0, head.1 - 0.2),
        (head.0 + 4.0, head.1 - 0.6),
        1.0,
        0.9,
    );
    figure.capsule(
        Steel,
        (head.0 - 1.4, head.1 + 2.6),
        (head.0 + 3.6, head.1 + 2.2),
        1.6,
        1.4,
    );
    figure
}

// * Siegmeyer of Catarina in his onion armor: asleep sitting up, awake for a few seconds every half minute
pub fn siegmeyer(time: f32) -> Figure {
    let mut figure = Figure::default();
    let awake = beat(time, 34.0, 4.5, 3.0);
    let asleep = 1.0 - awake;
    // deeper and slower breath while he sleeps
    let air = breath(time, 0.8 - 0.42 * asleep, 0.4, 1.0 + 1.4 * asleep);
    // his head sinks as he sleeps, and now and then he jerks it back up
    let jerk = beat(time, 11.0, 0.5, 7.0) * asleep;
    let sink = asleep * (0.62 + 0.38 * (time * 0.31).sin()) - jerk * 0.8;
    // a sigh every so often, shoulders and all
    let sigh = beat(time, 13.0, 2.4, 1.0) * (0.35 + 0.65 * awake) + asleep * air * 0.5;
    let turn = beat(time, 29.0, 4.0, 9.0) * awake;

    figure.hip = 0.0;
    // the greatsword, point down in the earth
    figure.capsule(Steel, (-17.0, -30.0), (-15.6, 1.0), 1.5, 0.8);
    figure.capsule(Bronze, (-19.6, -29.0), (-13.2, -29.6), 1.1, 1.1);
    figure.ellipse(Bronze, -17.2, -32.4, 1.4, 2.4);

    // the legs
    figure.capsule(Bronze, (0.0, -6.0), (10.0, -9.0), 4.6, 4.2);
    figure.capsule(Bronze, (10.0, -9.0), (14.5, -2.6), 4.0, 3.4);
    figure.ellipse(Leather, 15.6, -1.6, 4.0, 2.0);
    figure.capsule(Bronze, (1.4, -5.0), (11.6, -7.6), 4.8, 4.4);
    figure.capsule(Bronze, (11.6, -7.6), (16.4, -2.2), 4.2, 3.6);
    figure.ellipse(Leather, 17.6, -1.2, 4.2, 2.1);

    // the round body
    figure.hip = -8.0;
    figure.ellipse(Bronze, -0.5, -9.4 - air * 0.5, 9.6, 10.4);
    figure.capsule(Copper, (-9.2, -4.6), (8.4, -4.6), 1.0, 1.0);
    figure.capsule(Copper, (-8.4, -14.6), (7.6, -14.6), 0.9, 0.9);
    figure.ellipse(Bronze, -7.4, -15.0 - sigh * 1.2, 4.8, 4.4);
    figure.ellipse(Bronze, 4.6, -15.4 - sigh * 1.2, 5.0, 4.6);
    // a hand resting on each knee
    figure.capsule(Bronze, (5.4, -14.0 - sigh), (10.6, -6.2), 3.4, 2.8);
    figure.ellipse(Bronze, 11.2, -5.4, 2.6, 2.4);

    // the helm: a dome with a slit and a stub on top
    let head = (
        -0.8 + turn * 2.2 + sink * 2.4,
        -22.8 - air * 0.4 - sigh * 1.4 + sink * 3.2,
    );
    figure.ellipse(Bronze, head.0, head.1, 6.2, 5.8);
    figure.capsule(
        Copper,
        (head.0 - 4.6, head.1 - 2.2),
        (head.0 + 4.2, head.1 - 2.5),
        0.9,
        0.9,
    );
    figure.capsule(
        Dark,
        (head.0 - 4.2, head.1 + 0.8),
        (head.0 + 3.8, head.1 + 0.5),
        1.7,
        1.5,
    );
    figure.capsule(Bronze, (head.0, head.1 - 5.2), (head.0 + 0.4, head.1 - 8.2), 1.5, 0.9);
    figure.hip = 0.0;
    // the round shield
    figure.ellipse(Steel, 15.0, -6.0, 5.6, 6.6);
    figure.ellipse(Bronze, 15.6, -6.2, 1.9, 2.1);
    figure
}

// * Solaire of Astora; now and then he praises the sun
pub fn solaire(time: f32, gust: f32) -> Figure {
    let mut figure = Figure::default();
    let air = breath(time, 1.0, 1.7, 1.0);
    let praise = beat(time, 23.0, 2.8, 5.0);
    let rock = (time * 0.37).sin() * 0.5;

    figure.hip = 0.0;
    // his sword, planted in the earth on the far side
    figure.capsule(Steel, (-11.0, -26.0), (-10.2, 1.0), 1.2, 0.7);
    figure.capsule(Leather, (-11.2, -32.0), (-11.0, -26.0), 1.3, 1.3);
    figure.ellipse(Gold, -11.2, -33.6, 1.8, 1.7);
    figure.capsule(Gold, (-13.6, -25.0), (-7.6, -25.4), 1.0, 1.0);
    figure.leg(Steel, Steel, false, true, 2.5);
    figure.leg(Steel, Steel, false, false, 2.7);

    figure.hip = -18.5;
    // the plate first, then the surcoat with the painted sun over it
    figure.capsule(Steel, (rock * 0.4, 1.0), (0.6 + rock, -12.6 - air * 0.5), 5.0, 5.6);
    let hem = 11.5 - gust * 1.5;
    figure.polygon(
        Cream,
        &[
            (-6.0, -13.6),
            (6.2, -13.6),
            (7.2 + gust * 1.6, hem),
            (-6.4 + gust * 1.2, hem + 1.0),
        ],
    );
    figure.capsule(Leather, (-5.4, -1.6), (5.8, -1.8), 1.0, 1.0);
    figure.ellipse(Gold, 0.8, -7.8, 3.0, 3.2);
    for (dx, dy) in [
        (0.0f32, -5.4f32),
        (0.0, -10.2),
        (-4.2, -7.8),
        (5.0, -7.8),
        (-3.0, -5.6),
        (3.8, -5.6),
        (-3.0, -10.0),
        (3.8, -10.0),
    ] {
        figure.ellipse(Gold, 0.8 + dx, dy, 0.8, 0.8);
    }
    // green shoulders
    figure.ellipse(Moss, -5.0, -13.0, 3.8, 3.2);
    figure.ellipse(Moss, 4.8, -13.4, 4.0, 3.4);

    // the arms hang at rest; in praise they go up and out, and the helm tips back
    let far = (
        mix((-5.6, -6.0), (-8.6, -16.0), praise),
        mix((-6.6, 2.2), (-13.0, -26.0), praise),
    );
    let near = (
        mix((5.4, -6.0), (8.4, -16.4), praise),
        mix((6.6, 2.4), (13.4, -26.6), praise),
    );
    figure.capsule(Steel, (-4.4, -11.4), far.0, 2.4, 2.1);
    figure.capsule(Steel, far.0, far.1, 2.1, 1.7);
    figure.ellipse(Steel, far.1.0, far.1.1, 1.8, 1.8);

    let head = (0.8 + rock * 0.6 - praise * 1.4, -19.2 - air * 0.5);
    figure.capsule(Steel, (0.4, -12.0), head, 2.4, 2.2);
    // the helm: a flat-topped bucket with a slit
    figure.ellipse(Steel, head.0, head.1 - 0.2, 4.6, 5.0);
    figure.ellipse(Steel, head.0 + 0.2, head.1 - 4.2, 4.6, 1.7);
    figure.capsule(
        Dark,
        (head.0 - 3.0, head.1 - 0.8),
        (head.0 + 3.6, head.1 - 1.2),
        0.9,
        0.8,
    );
    figure.capsule(
        Crimson,
        (head.0 + 0.4, head.1 - 5.4),
        (head.0 + 2.8, head.1 - 8.4),
        1.1,
        0.5,
    );

    figure.capsule(Steel, (4.2, -11.6 - air * 0.4), near.0, 2.5, 2.2);
    figure.capsule(Steel, near.0, near.1, 2.2, 1.8);
    figure.ellipse(Steel, near.1.0, near.1.1, 1.9, 1.9);
    figure.hip = 0.0;
    // the shield against his leg, with the same sun on it
    figure.ellipse(Steel, 9.8, -6.6, 5.0, 6.2);
    figure.ellipse(Cream, 9.8, -6.6, 3.8, 4.8);
    figure.ellipse(Gold, 10.2, -6.8, 2.2, 2.4);
    figure
}

// * the crestfallen warrior sitting on the ledge
pub fn crestfallen(time: f32) -> Figure {
    let mut figure = Figure::default();
    let air = breath(time, 0.62, 2.1, 1.3);
    // every so often a slow shake of the head
    let shake = beat(time, 19.0, 2.2, 4.0) * (time * 4.4).sin();
    figure.hip = 0.0;
    figure.leg(Steel, Steel, true, true, 2.4);
    figure.leg(Steel, Steel, true, false, 2.6);
    figure.hip = -8.0;
    // hunched forward, forearms on the knees
    figure.capsule(Steel, (-0.6, 1.0), (4.0, -10.4 - air * 0.4), 5.0, 4.4);
    figure.ellipse(Steel, 0.4, -9.6 - air * 0.4, 3.8, 3.2);
    figure.capsule(Steel, (1.4, -9.6), (6.4, -5.4), 2.3, 2.0);
    figure.capsule(Steel, (6.4, -5.4), (10.4, -8.0), 2.0, 1.7);
    figure.ellipse(Steel, 10.8, -8.4, 1.8, 1.8);
    figure.capsule(Steel, (3.6, -10.0 - air * 0.4), (8.0, -4.8), 2.4, 2.1);
    figure.capsule(Steel, (8.0, -4.8), (12.0, -7.6), 2.1, 1.8);
    figure.ellipse(Steel, 12.4, -8.0, 1.9, 1.9);
    // the head hangs
    let head = (5.6 + shake * 1.1, -14.6 - air * 0.3);
    figure.capsule(Steel, (3.6, -10.6), head, 2.0, 1.8);
    figure.ellipse(Skin, head.0, head.1, 3.4, 3.8);
    figure.ellipse(Dark, head.0 - 0.8, head.1 - 2.6, 3.4, 2.2);
    figure.ellipse(Dark, head.0 + 1.8, head.1 - 0.4, 0.55, 0.7);
    figure
}
