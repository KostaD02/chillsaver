// * ready-made characters and birds that any scene can place with figure::draw
use crate::kit::figure::{Figure, Material::*};
use crate::kit::pose::{Point, beat, breath, mix};

// * a knight: dark steel, bronze trim, a crimson cloak and an antlered helm
pub fn warden(sit: bool) -> Figure {
    let mut figure = Figure::default();
    if sit {
        figure.polygon(
            Crimson,
            &[
                (-5.0, -27.0),
                (3.0, -28.0),
                (2.0, -6.0),
                (-3.0, 0.0),
                (-17.0, 0.0),
                (-13.0, -10.0),
            ],
        );
        figure.seat();
    } else {
        figure.polygon(
            Crimson,
            &[
                (-5.0, -37.0),
                (3.0, -38.0),
                (3.0, -5.0),
                (-5.0, -2.0),
                (-13.0, -1.0),
                (-10.0, -18.0),
            ],
        );
    }
    figure.leg(Steel, Bronze, sit, true, 2.7);
    figure.leg(Steel, Bronze, sit, false, 2.9);
    figure.hip = if sit { -8.0 } else { -18.5 };
    figure.capsule(Steel, (4.0, -15.0), (8.0, -7.5), 2.2, 1.9);
    figure.capsule(Leather, (0.0, -2.0), (0.6, -8.0), 4.8, 5.0);
    figure.capsule(Steel, (0.6, -9.0), (0.8, -14.5), 5.6, 6.3);
    figure.capsule(Bronze, (-4.4, -2.9), (5.0, -2.9), 0.95, 0.95);
    figure.polygon(
        Crimson,
        &[
            (-3.5, -2.2),
            (4.6, -2.2),
            (6.0, 4.5),
            (2.5, 3.2),
            (0.0, 5.5),
            (-4.0, 4.0),
        ],
    );
    // helm: a swept crown, a narrow visor and a bronze brow band
    figure.ellipse(Steel, 2.0, -20.0, 5.0, 2.4);
    figure.capsule(Bone, (0.6, -29.5), (-4.0, -33.5), 1.0, 0.8);
    figure.capsule(Bone, (-4.0, -33.5), (-5.5, -39.5), 0.8, 0.5);
    figure.capsule(Bone, (-4.0, -33.5), (-9.0, -35.8), 0.7, 0.4);
    figure.capsule(Bone, (4.2, -30.0), (7.6, -34.0), 1.0, 0.8);
    figure.capsule(Bone, (7.6, -34.0), (7.0, -40.0), 0.8, 0.5);
    figure.capsule(Bone, (7.6, -34.0), (11.8, -36.8), 0.7, 0.4);
    figure.ellipse(Steel, 2.4, -25.6, 5.0, 5.8);
    figure.polygon(Steel, &[(3.0, -27.0), (8.8, -25.0), (7.6, -21.0), (3.2, -20.0)]);
    figure.capsule(Bronze, (-2.2, -27.8), (7.2, -27.6), 0.75, 0.75);
    figure.capsule(Dark, (4.0, -25.4), (8.0, -25.0), 0.75, 0.6);
    figure.capsule(Dark, (5.6, -22.8), (7.2, -22.6), 0.35, 0.35);
    // near arm rests on the knee, or hangs at the side
    figure.ellipse(Crimson, -2.4, -17.6, 5.4, 3.0);
    figure.ellipse(Steel, -1.4, -15.6, 4.3, 3.9);
    figure.capsule(Bronze, (-5.0, -13.4), (2.0, -12.8), 0.6, 0.6);
    if sit {
        figure.capsule(Steel, (-1.6, -13.0), (1.6, -6.4), 2.3, 2.1);
        figure.capsule(Steel, (1.6, -6.4), (8.0, -5.2), 2.2, 1.8);
        figure.ellipse(Leather, 9.4, -4.8, 2.1, 1.7);
    } else {
        figure.capsule(Steel, (-1.8, -13.0), (-2.4, -6.0), 2.3, 2.1);
        figure.capsule(Steel, (-2.4, -6.0), (0.4, 0.4), 2.2, 1.7);
        figure.ellipse(Leather, 0.8, 1.8, 1.8, 2.0);
    }
    figure
}

// * a traveling barrel maker: staves for a breastplate, a kettle hat and a mug
pub fn cooper(sit: bool) -> Figure {
    let mut figure = Figure::default();
    if sit {
        figure.seat();
    }
    figure.leg(Teal, Leather, sit, true, 3.3);
    figure.leg(Teal, Leather, sit, false, 3.5);
    figure.hip = if sit { -7.0 } else { -14.0 };
    figure.capsule(Teal, (6.0, -15.0), (13.5, -13.0), 2.8, 2.4);
    figure.ellipse(Stave, 0.0, -9.0, 11.6, 12.0);
    figure.ellipse(Teal, 1.2, -20.2, 7.2, 2.6);
    figure.ellipse(Skin, 2.6, -24.6, 4.9, 4.9);
    figure.ellipse(Ginger, 2.4, -20.8, 5.2, 3.4);
    figure.ellipse(Skin, -1.4, -24.4, 1.1, 1.6);
    figure.capsule(Ginger, (3.0, -22.6), (8.4, -21.6), 1.3, 0.6);
    figure.ellipse(Skin, 7.0, -24.2, 1.6, 1.4);
    figure.capsule(Dark, (4.9, -25.8), (5.3, -25.4), 0.6, 0.6);
    figure.capsule(Ginger, (3.8, -27.4), (6.4, -27.2), 0.6, 0.5);
    figure.ellipse(Copper, 1.8, -31.0, 5.6, 4.4);
    figure.capsule(Copper, (-6.6, -28.6), (10.4, -28.2), 1.1, 1.1);
    figure.capsule(Copper, (1.4, -36.4), (1.8, -34.6), 0.8, 1.0);
    // the mug, held out in a toast
    figure.capsule(Leather, (18.4, -18.2), (18.4, -14.6), 1.0, 1.0);
    figure.polygon(Wood, &[(12.6, -20.0), (17.8, -20.0), (17.4, -12.8), (13.0, -12.8)]);
    figure.capsule(Copper, (13.0, -14.6), (17.4, -14.6), 0.55, 0.55);
    figure.ellipse(Foam, 15.2, -20.4, 3.2, 1.6);
    figure.ellipse(Foam, 13.6, -21.4, 1.4, 1.2);
    figure.ellipse(Skin, 13.4, -15.0, 1.9, 2.0);
    // near arm: hand on the belly
    figure.ellipse(Copper, -6.6, -15.6, 4.3, 4.0);
    figure.capsule(Teal, (-7.6, -12.6), (-6.4, -6.0), 2.9, 2.6);
    figure.capsule(Teal, (-6.4, -6.0), (0.6, -5.4), 2.6, 2.1);
    figure.ellipse(Skin, 2.2, -5.4, 2.0, 1.8);
    figure
}

// * keeper of the road lamps: a long cream coat, a plum cap with a feather, a lantern on a crook
pub fn lampwright(sit: bool) -> Figure {
    let mut figure = Figure::default();
    if sit {
        figure.seat();
    }
    figure.leg(Plum, Plum, sit, true, 2.0);
    figure.leg(Plum, Plum, sit, false, 2.1);
    figure.hip = if sit { -8.0 } else { -18.5 };
    let ground = -figure.hip;
    figure.polygon(
        Cream,
        &if sit {
            [
                (-4.6, -13.0),
                (4.4, -13.0),
                (5.6, -1.0),
                (9.0, 1.2),
                (-2.0, 7.0),
                (-9.0, 7.4),
            ]
        } else {
            [
                (-4.2, -13.0),
                (4.4, -13.0),
                (4.4, -2.0),
                (6.6, 12.0),
                (0.0, 13.6),
                (-7.6, 12.6),
            ]
        },
    );
    figure.capsule(Plum, (-3.8, -2.4), (4.6, -2.4), 1.0, 1.0);
    figure.ellipse(Gold, 3.0, -2.4, 1.1, 1.2);
    for y in [-10.4, -7.8, -5.2] {
        figure.ellipse(Gold, 3.3, y, 0.6, 0.6);
    }
    // the crook and its lantern
    figure.capsule(Wood, (12.4, ground - 0.5), (11.4, -27.0), 0.85, 0.75);
    figure.capsule(Wood, (11.4, -27.0), (13.6, -31.0), 0.75, 0.7);
    figure.capsule(Wood, (13.6, -31.0), (17.6, -30.4), 0.7, 0.6);
    figure.capsule(Wood, (17.6, -30.4), (18.4, -28.0), 0.6, 0.5);
    figure.capsule(Bronze, (18.4, -28.0), (18.4, -26.0), 0.4, 0.4);
    figure.polygon(Bronze, &[(18.4, -27.2), (21.6, -24.2), (15.2, -24.2)]);
    figure.polygon(Bronze, &[(15.7, -24.2), (21.1, -24.2), (20.7, -17.6), (16.1, -17.6)]);
    figure.polygon(Flame, &[(16.6, -23.6), (18.0, -23.6), (18.0, -18.4), (16.9, -18.4)]);
    figure.polygon(Flame, &[(18.8, -23.6), (20.2, -23.6), (19.9, -18.4), (18.8, -18.4)]);
    figure.lamp = Some((18.4, -21.0 + figure.hip));
    figure.capsule(Cream, (2.4, -12.6), (10.8, -13.6), 2.0, 1.6);
    figure.ellipse(Skin, 11.6, -13.8, 1.5, 1.6);
    // head: smiling, a braid down the back
    figure.capsule(Ginger, (-1.8, -20.0), (-4.6, -9.0), 1.6, 0.9);
    figure.capsule(Gold, (-4.6, -9.4), (-4.7, -8.6), 0.9, 0.9);
    figure.ellipse(Ginger, 0.6, -20.6, 4.5, 4.6);
    figure.ellipse(Skin, 2.2, -19.6, 3.8, 4.1);
    figure.ellipse(Skin, 6.0, -19.2, 0.9, 0.8);
    figure.capsule(Dark, (3.9, -20.6), (3.9, -20.0), 0.5, 0.5);
    figure.capsule(Crimson, (3.3, -17.4), (5.0, -17.8), 0.35, 0.35);
    figure.capsule(Ginger, (0.0, -22.6), (4.6, -23.2), 1.2, 0.9);
    figure.capsule(Cream, (-3.0, -26.4), (-10.0, -30.6), 1.2, 0.5);
    figure.polygon(
        Plum,
        &[(-4.8, -22.4), (-3.6, -27.4), (1.6, -28.6), (5.4, -25.6), (8.4, -23.2)],
    );
    figure.capsule(Gold, (-4.0, -23.2), (6.4, -23.5), 0.55, 0.5);
    // scarf and near arm
    figure.capsule(Teal, (-2.4, -14.6), (3.6, -14.4), 1.7, 1.6);
    figure.polygon(Teal, &[(-2.0, -14.0), (0.4, -13.4), (-4.4, -3.4), (-6.8, -4.4)]);
    figure.capsule(Cream, (-1.8, -12.0), (-1.4, -6.2), 2.0, 1.9);
    figure.capsule(Cream, (-1.4, -6.2), (3.2, -4.2), 1.9, 1.6);
    figure.ellipse(Skin, 4.4, -3.8, 1.4, 1.3);
    figure
}

// * a plain wooden dummy that shows how much room a spot has
pub fn dummy(sits: bool) -> Figure {
    let mut figure = Figure::default();
    figure.leg(Wood, Wood, sits, true, 2.6);
    figure.leg(Wood, Wood, sits, false, 2.8);
    figure.hip = if sits { -8.0 } else { -18.5 };
    figure.capsule(Wood, (0.0, -1.0), (0.6, -13.0), 4.6, 5.6);
    figure.ellipse(Wood, 1.6, -22.6, 4.6, 5.2);
    figure.capsule(Wood, (-1.0, -13.0), (0.6, -6.0), 2.2, 2.0);
    figure.capsule(Wood, (0.6, -6.0), (7.0, -3.6), 2.0, 1.6);
    figure
}

// * someone slumped over the rim of a well
pub fn slumped() -> Figure {
    let mut figure = Figure::default();
    figure.capsule(Crimson, (-9.0, -19.0), (0.0, -21.4), 3.4, 4.4);
    figure.capsule(Crimson, (0.0, -21.4), (6.6, -17.0), 4.4, 3.4);
    figure.capsule(Leather, (-6.0, -20.0), (-7.6, -12.6), 1.6, 1.3);
    figure.capsule(Bone, (-7.6, -12.6), (-7.0, -7.6), 1.0, 0.8);
    figure.capsule(Leather, (6.0, -17.0), (9.0, -11.0), 1.7, 1.3);
    figure.capsule(Bone, (9.0, -11.0), (8.4, -5.4), 1.0, 0.8);
    figure.ellipse(Bone, 4.2, -13.2, 2.8, 3.2);
    figure.polygon(
        Crimson,
        &[(0.4, -19.0), (8.4, -18.0), (7.4, -12.6), (4.6, -14.6), (1.2, -13.0)],
    );
    figure
}

// * a great raven, perched and still
pub fn raven() -> Figure {
    let mut figure = Figure::default();
    figure.capsule(Dark, (-0.6, -6.0), (-0.2, -0.6), 0.5, 0.45);
    figure.capsule(Dark, (2.2, -6.0), (2.6, -0.6), 0.5, 0.45);
    for x in [-0.2, 2.6] {
        figure.capsule(Dark, (x - 1.0, -0.4), (x + 1.9, -0.4), 0.4, 0.35);
    }
    figure.polygon(Feather, &[(-5.0, -9.5), (-2.0, -6.0), (-11.5, 1.8), (-14.5, 0.6)]);
    figure.capsule(Feather, (-3.6, -8.6), (3.4, -14.6), 4.0, 4.7);
    figure.capsule(Feather, (3.2, -15.0), (5.4, -19.4), 3.7, 3.1);
    // folded wing: three rows of long feathers
    figure.polygon(
        Feather,
        &[
            (3.6, -16.6),
            (4.2, -11.0),
            (-3.0, -5.6),
            (-12.0, -1.4),
            (-8.0, -7.6),
            (-2.6, -14.0),
        ],
    );
    figure.polygon(
        Feather,
        &[
            (2.6, -16.0),
            (2.8, -11.6),
            (-3.4, -7.8),
            (-9.0, -5.2),
            (-5.6, -10.0),
            (-1.4, -14.2),
        ],
    );
    figure.polygon(Feather, &[(2.0, -15.8), (1.6, -12.4), (-4.6, -9.4), (-1.6, -13.8)]);
    figure.ellipse(Feather, 6.0, -20.2, 3.5, 3.1);
    figure.polygon(Steel, &[(8.4, -22.2), (11.6, -21.4), (14.2, -18.6), (8.6, -18.8)]);
    figure.capsule(Dark, (8.8, -19.9), (13.4, -19.2), 0.28, 0.25);
    // shaggy throat and a pale eye
    figure.polygon(Feather, &[(6.4, -18.0), (8.8, -18.4), (7.2, -14.2), (5.0, -13.2)]);
    figure.ellipse(Gold, 7.3, -20.9, 0.75, 0.7);
    figure
}

// * a big crow: turns its head, pecks, caws, and beats its wings now and then
pub fn crow(time: f32) -> Figure {
    let mut figure = Figure::default();
    let hop = beat(time, 23.0, 1.6, 2.0);
    let peck = beat(time, 11.0, 0.5, 0.0) * (0.6 + 0.4 * (time * 9.0).sin());
    let caw = beat(time, 14.0, 1.2, 8.0) * (time * 8.0).sin().max(0.0);
    figure.capsule(Dark, (-0.6, -5.0), (-0.8, 0.0), 0.5, 0.45);
    figure.capsule(Dark, (1.2, -5.0), (1.4, 0.0), 0.5, 0.45);
    figure.hip = -hop * 2.0;
    figure.polygon(Feather, &[(-3.0, -7.6), (-12.6, -1.0), (-10.4, 0.6), (-1.0, -3.6)]);
    figure.capsule(Feather, (-3.0, -5.8), (3.0, -9.2), 3.0, 3.5);
    let head = (5.0 + peck * 3.4, -13.4 + peck * 8.0);
    figure.capsule(Feather, (3.0, -9.6), head, 2.8, 2.4);
    figure.polygon(
        Dark,
        &[
            (head.0 + 1.4, head.1 - 1.3),
            (head.0 + 7.4, head.1 + 0.5 - caw * 1.6 + peck * 2.0),
            (head.0 + 1.4, head.1 + 0.5),
        ],
    );
    figure.polygon(
        Dark,
        &[
            (head.0 + 1.2, head.1 + 0.2),
            (head.0 + 6.0, head.1 + 1.2 + caw * 2.0 + peck * 2.0),
            (head.0 + 1.0, head.1 + 1.5),
        ],
    );
    figure.ellipse(Feather, head.0, head.1, 2.7, 2.4);
    if (time * 0.31).fract() > 0.03 {
        figure.ellipse(Gold, head.0 + 1.0, head.1 - 0.5, 0.6, 0.6);
    }
    let flap = hop * (time * 15.0).sin();
    let tip = mix((-10.0, -3.0), (-9.0, -12.0 - flap * 9.0), hop);
    figure.polygon(Feather, &[(2.4, -10.6), (-3.0, -9.8), tip, (-4.6, -4.0), (1.4, -5.4)]);
    figure
}

// * an angler: straw hat, green coat and a rod. Sits with feet at y = 0 and the seat eight units up.
// * `strike` is 0-1 as the rod whips up. Returns the figure and the hand that holds the rod.
pub fn angler(time: f32, strike: f32) -> (Figure, Point) {
    let mut figure = Figure::default();
    let sigh = breath(time, 0.9, 0.0, 0.5);
    // the far leg, then the near one, knees over the edge
    figure.capsule(Blue, (0.5, -9.0), (6.6, -9.4), 2.0, 1.8);
    figure.capsule(Blue, (6.6, -9.4), (7.7, -2.4), 1.6, 1.3);
    figure.ellipse(Leather, 8.9, -1.3, 2.8, 1.4);
    figure.capsule(Blue, (-1.0, -8.6), (5.0, -8.8), 2.3, 2.0);
    figure.capsule(Blue, (5.0, -8.8), (5.8, -2.4), 1.8, 1.5);
    figure.ellipse(Leather, 7.0, -1.4, 3.0, 1.5);
    // the coat, a red scarf at the neck
    figure.ellipse(Moss, -1.2, -15.4 - sigh, 5.2, 7.4);
    figure.capsule(Crimson, (-1.0, -21.8 - sigh), (2.6, -21.3 - sigh), 1.3, 1.2);
    // the head: a gray beard and a nose under the brim
    let head = (1.4, -25.8 - sigh - strike * 0.8);
    figure.ellipse(Skin, head.0, head.1, 3.5, 3.7);
    figure.ellipse(Bone, head.0 + 1.3, head.1 + 2.5, 2.7, 1.9);
    figure.ellipse(Skin, head.0 + 3.5, head.1 + 0.5, 0.9, 0.8);
    figure.ellipse(Dark, head.0 + 1.9, head.1 - 0.5, 0.5, 0.5);
    figure.capsule(
        Cream,
        (head.0 - 6.0, head.1 - 2.5),
        (head.0 + 6.6, head.1 - 2.2),
        0.9,
        0.9,
    );
    figure.ellipse(Cream, head.0 - 0.2, head.1 - 4.5, 3.7, 2.7);
    figure.capsule(
        Crimson,
        (head.0 - 3.6, head.1 - 3.2),
        (head.0 + 3.2, head.1 - 3.1),
        0.6,
        0.6,
    );
    // the arm that holds the rod
    let hand = mix((10.6, -16.4), (8.6, -21.0), strike);
    let elbow = mix((5.0, -14.8), (5.6, -16.4), strike);
    figure.capsule(Moss, (0.2, -19.2 - sigh), elbow, 2.1, 1.8);
    figure.capsule(Moss, elbow, hand, 1.6, 1.3);
    figure.ellipse(Skin, hand.0 + 0.4, hand.1 - 0.2, 1.4, 1.3);
    (figure, hand)
}

// * a hiker at rest: red jacket, woolly hat, pack behind them, a hot mug. Feet at y = 0, seat eight units up.
// * Returns the figure and the mug, which steams.
pub fn hiker(time: f32) -> (Figure, Point) {
    let mut figure = Figure::default();
    let sigh = breath(time, 0.8, 0.0, 0.45);
    // now and then the mug goes up for a sip
    let sip = beat(time, 19.0, 1.4, 3.0);
    // the pack behind them, a bedroll strapped across the top
    figure.capsule(Moss, (-10.4, -4.4), (-10.8, -13.6), 4.3, 3.9);
    figure.capsule(Leather, (-14.4, -8.6), (-6.8, -8.6), 0.5, 0.5);
    figure.capsule(Cream, (-14.2, -19.0), (-7.4, -19.0), 2.1, 2.1);
    // the far leg, then the near one
    figure.capsule(Blue, (0.5, -9.0), (6.6, -9.4), 2.0, 1.8);
    figure.capsule(Blue, (6.6, -9.4), (7.7, -2.4), 1.6, 1.3);
    figure.ellipse(Leather, 8.9, -1.3, 2.8, 1.4);
    figure.capsule(Blue, (-1.0, -8.6), (5.0, -8.8), 2.3, 2.0);
    figure.capsule(Blue, (5.0, -8.8), (5.8, -2.4), 1.8, 1.5);
    figure.ellipse(Leather, 7.0, -1.4, 3.0, 1.5);
    // the jacket, its collar turned up
    figure.ellipse(Crimson, -1.0, -15.2 - sigh, 5.4, 7.2);
    figure.capsule(Cream, (-1.4, -21.6 - sigh), (2.4, -21.2 - sigh), 1.3, 1.2);
    let head = (1.2, -25.6 - sigh);
    figure.ellipse(Skin, head.0, head.1, 3.4, 3.6);
    figure.ellipse(Skin, head.0 + 3.3, head.1 + 0.6, 0.9, 0.8);
    figure.ellipse(Dark, head.0 + 1.8, head.1 - 0.3, 0.5, 0.5);
    // the hat, and the bobble on it
    figure.capsule(
        Gold,
        (head.0 - 3.1, head.1 - 2.2),
        (head.0 + 2.9, head.1 - 2.6),
        1.9,
        1.9,
    );
    figure.ellipse(Gold, head.0 - 0.3, head.1 - 4.5, 3.3, 2.4);
    figure.ellipse(Foam, head.0 - 0.8, head.1 - 7.6, 1.6, 1.6);
    // the arm that holds the mug
    let hand = mix((8.4, -13.6), (5.6, -20.6), sip);
    let elbow = mix((4.6, -12.6), (6.0, -15.2), sip);
    figure.capsule(Crimson, (0.2, -19.0 - sigh), elbow, 2.1, 1.8);
    figure.capsule(Crimson, elbow, hand, 1.6, 1.4);
    figure.ellipse(Skin, hand.0 + 0.4, hand.1, 1.3, 1.2);
    let mug = (hand.0 + 1.7, hand.1 - 1.2);
    figure.ellipse(Steel, mug.0, mug.1, 1.5, 1.7);
    (figure, (mug.0, mug.1 - 2.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::{figure, light};

    #[test]
    fn everyone_can_sit_and_stand() {
        for (who, person) in [warden, cooper, lampwright].into_iter().enumerate() {
            for sit in [true, false] {
                let mut canvas = light::blank(140, 140);
                let drawn = figure::draw(&mut canvas, &person(sit), 70.0, 130.0, 2.0, false, 1);
                assert!(drawn.body.len() > 800 && !drawn.rim.is_empty());
                let low = drawn.body.iter().map(|pixel| pixel.1).max().unwrap();
                assert!((126..=132).contains(&low), "{who} floats or sinks: {low}");
                let inside = |pixel: &(i32, i32, _)| (0..140).contains(&pixel.0) && (0..140).contains(&pixel.1);
                assert!(drawn.body.iter().all(inside));
            }
        }
    }
}
