// * ready-made animals: figures for figure::draw or a stage, and small flying ones that paint themselves
use crate::canvas::Canvas;
use crate::env::Env;
use crate::kit::figure::{Figure, Material::*};
use crate::kit::pose::{Point, beat, breath, mix};
use crate::util::{Rgb, random};

// * a young stag grazing, feet at y = 0; now and then it lifts its head to listen and an ear flicks
pub fn deer(time: f32) -> Figure {
    let mut figure = Figure::default();
    let up = beat(time, 19.0, 5.0, 3.0);
    let crop = (1.0 - up) * (time * 2.6).sin() * 0.7;
    let flick = up * beat(time, 2.3, 0.1, 0.4) * (time * 21.0).sin();
    let swish = beat(time, 7.0, 0.4, 1.0) * (time * 14.0).sin();
    // the legs on the far side
    figure.capsule(Leather, (7.8, -17.0), (8.6, -8.8), 1.3, 0.9);
    figure.capsule(Leather, (8.6, -8.8), (8.2, -0.9), 0.85, 0.7);
    figure.capsule(Leather, (-5.8, -17.0), (-7.8, -9.2), 1.6, 1.0);
    figure.capsule(Leather, (-7.8, -9.2), (-6.6, -0.9), 0.85, 0.7);
    // the body, haunch and shoulder, and the pale belly
    figure.ellipse(Wood, 0.0, -21.6, 9.6, 4.3);
    figure.ellipse(Wood, -6.6, -21.0, 4.9, 5.3);
    figure.ellipse(Wood, 6.0, -21.6, 4.8, 5.4);
    figure.ellipse(Cream, 0.4, -17.9, 4.8, 0.8);
    // the near legs
    figure.capsule(Wood, (5.4, -17.6), (5.0, -8.8), 1.5, 1.0);
    figure.capsule(Wood, (5.0, -8.8), (5.4, -0.9), 0.95, 0.75);
    figure.capsule(Wood, (-8.2, -17.6), (-10.4, -9.2), 1.9, 1.1);
    figure.capsule(Wood, (-10.4, -9.2), (-9.2, -0.9), 0.95, 0.75);
    for x in [8.4, -6.4, 5.6, -9.0] {
        figure.ellipse(Dark, x, -0.7, 1.1, 0.75);
    }
    // the white tail
    figure.ellipse(Foam, -10.7 - swish.abs() * 0.5, -22.3 - swish * 0.6, 1.5, 2.1);
    // neck and head: down in the moss, or up and listening
    let head = mix((17.4, -6.8 + crop), (13.4, -37.0), up);
    let nose = mix((1.5, 4.0), (4.9, 1.3), up);
    figure.capsule(Wood, (8.4, -22.6), (head.0 - 0.9, head.1 + 0.6), 3.5, 2.0);
    figure.capsule(Cream, (9.6, -20.4), mix((14.6, -11.0), (11.6, -29.0), up), 1.2, 0.9);
    // the antlers go on before the head, the ears after it
    let crown = (head.0 - 0.6, head.1 - 2.0);
    let beam = mix((-7.6, -4.6), (-2.4, -9.8), up);
    let tine = mix((-3.6, -8.4), (2.6, -8.6), up);
    figure.capsule(Bone, crown, (crown.0 + beam.0, crown.1 + beam.1), 0.6, 0.4);
    figure.capsule(
        Bone,
        (crown.0 + beam.0 * 0.45, crown.1 + beam.1 * 0.45),
        (crown.0 + tine.0, crown.1 + tine.1),
        0.5,
        0.35,
    );
    figure.ellipse(Wood, head.0, head.1, 2.7, 2.4);
    figure.capsule(Wood, head, (head.0 + nose.0, head.1 + nose.1), 2.0, 1.2);
    figure.ellipse(Dark, head.0 + nose.0 * 1.2, head.1 + nose.1 * 1.2, 0.8, 0.7);
    figure.ellipse(Dark, head.0 + 0.7, head.1 - 0.7, 0.5, 0.5);
    let ear = mix((-4.2, -2.0), (-2.8, -4.4), up);
    figure.capsule(
        Leather,
        (head.0 - 1.4, head.1 - 1.4),
        (head.0 + ear.0 - flick * 0.9, head.1 + ear.1 + flick * 0.9),
        1.1,
        0.5,
    );
    figure
}

// * a tawny owl on a bough; awake, it turns its head from side to side.
// * Returns the figure and its two eyes, which are too bright to be part of it.
pub fn owl(time: f32, awake: bool) -> (Figure, [Point; 2]) {
    let mut figure = Figure::default();
    let turn = if awake {
        (beat(time, 17.0, 3.4, 0.0) - beat(time, 17.0, 3.4, 8.5)) * 1.5
    } else {
        0.0
    };
    let sigh = breath(time, 0.7, 0.0, 0.4);
    // the tail hangs down behind the bough, and the feet grip it
    figure.polygon(Leather, &[(-2.2, -3.0), (2.0, -3.0), (1.0, 2.4), (-1.2, 2.4)]);
    figure.ellipse(Leather, 0.0, -6.6 - sigh * 0.3, 4.5, 6.2);
    figure.ellipse(Cream, 0.7, -5.6, 2.9, 4.4);
    figure.ellipse(Wood, -2.8, -6.2, 1.9, 4.8);
    for x in [-1.4, 1.6] {
        figure.capsule(Gold, (x, -0.7), (x + 0.5, -0.5), 0.5, 0.45);
    }
    // the head, its two tufts and the pale discs of the face
    let head = (turn * 0.45, -13.4 - sigh);
    figure.polygon(
        Leather,
        &[
            (head.0 - 4.2, head.1 - 1.6),
            (head.0 - 2.0, head.1 - 3.0),
            (head.0 - 4.4, head.1 - 5.4),
        ],
    );
    figure.polygon(
        Leather,
        &[
            (head.0 + 4.2, head.1 - 1.6),
            (head.0 + 2.0, head.1 - 3.0),
            (head.0 + 4.4, head.1 - 5.4),
        ],
    );
    figure.ellipse(Leather, head.0, head.1, 4.7, 3.9);
    let face = head.0 + turn;
    figure.ellipse(Bone, face - 1.9, head.1 + 0.3, 2.0, 2.3);
    figure.ellipse(Bone, face + 1.9, head.1 + 0.3, 2.0, 2.3);
    figure.polygon(
        Gold,
        &[
            (face - 0.6, head.1 + 0.6),
            (face + 0.6, head.1 + 0.6),
            (face, head.1 + 2.4),
        ],
    );
    (figure, [(face - 1.9, head.1), (face + 1.9, head.1)])
}

// * a red squirrel sitting up, nibbling; its tail flicks now and then
pub fn squirrel(time: f32) -> Figure {
    let mut figure = Figure::default();
    let nibble = beat(time, 9.0, 3.5, 0.0) * (time * 11.0).sin() * 0.3;
    let flick = beat(time, 6.0, 0.3, 2.0) * (time * 17.0).sin();
    // the tail: up the back and over
    figure.capsule(Ginger, (-3.2, -1.8), (-6.2, -6.6), 1.7, 2.6);
    figure.capsule(Ginger, (-6.2, -6.6), (-4.4 + flick, -12.0 - flick * 0.5), 2.6, 1.9);
    figure.ellipse(Ginger, -0.6, -3.3, 3.4, 3.3);
    figure.ellipse(Ginger, 1.4, -6.2, 2.5, 3.0);
    figure.ellipse(Cream, 2.3, -5.2, 1.3, 2.3);
    figure.capsule(Ginger, (1.9, -11.2 + nibble), (1.4, -13.0 + nibble), 0.7, 0.4);
    figure.ellipse(Ginger, 2.8, -9.6 + nibble, 2.3, 2.0);
    figure.ellipse(Dark, 3.6, -10.0 + nibble, 0.45, 0.45);
    figure.capsule(Ginger, (2.6, -6.4), (4.5, -7.8 + nibble), 0.7, 0.6);
    figure
}

// * an old ibex with long horns; it stands looking out, and now and then lowers its head to graze
pub fn ibex(time: f32) -> Figure {
    let mut figure = Figure::default();
    let graze = beat(time, 27.0, 6.0, 9.0);
    let flick = beat(time, 6.0, 0.15, 1.0);
    let nod = breath(time, 0.6, 1.0, 0.5);
    // the far legs, then the near ones
    for (hip, foot, coat) in [
        ((-7.8, -13.0), (-8.8, -0.7), Leather),
        ((6.8, -13.0), (7.6, -0.7), Leather),
        ((-5.2, -13.0), (-4.8, -0.7), Wood),
        ((4.4, -13.0), (4.0, -0.7), Wood),
    ] {
        figure.capsule(coat, hip, foot, 1.5, 0.8);
        figure.ellipse(Dark, foot.0 + 0.4, -0.5, 1.2, 0.7);
    }
    figure.capsule(Dark, (-9.4, -18.6), (-11.4, -16.6 - flick * 2.4), 1.0, 0.5);
    figure.ellipse(Wood, -0.6, -16.6, 9.8, 5.4);
    figure.ellipse(Cream, -0.4, -13.2, 7.0, 2.0);
    let head = mix((12.4, -26.4 - nod), (14.0, -8.6), graze);
    figure.capsule(Wood, (7.0, -18.4), head, 3.5, 2.3);
    // the horns sweep up and back in one long curve
    let sweep = [(-0.4, -2.2), (-2.4, -8.6), (-7.0, -12.0), (-12.4, -11.2), (-15.4, -7.4)];
    for (i, pair) in sweep.windows(2).enumerate() {
        let thick = 1.5 - i as f32 * 0.3;
        figure.capsule(
            Bone,
            (head.0 + pair[0].0, head.1 + pair[0].1),
            (head.0 + pair[1].0, head.1 + pair[1].1),
            thick,
            thick - 0.3,
        );
    }
    figure.capsule(
        Leather,
        (head.0 - 1.4, head.1 - 1.4),
        (head.0 - 4.2, head.1 - 2.2 - flick),
        0.9,
        0.5,
    );
    figure.capsule(Wood, head, (head.0 + 4.2, head.1 + 1.7), 2.3, 1.5);
    figure.capsule(
        Leather,
        (head.0 + 2.4, head.1 + 2.8),
        (head.0 + 1.9, head.1 + 5.4),
        0.8,
        0.3,
    );
    figure.ellipse(Dark, head.0 + 5.6, head.1 + 2.0, 0.7, 0.6);
    figure.ellipse(Dark, head.0 + 1.2, head.1 - 0.7, 0.5, 0.5);
    figure
}

// * a sitting ginger cat: the tail tip twitches, and now and then it washes its face
pub fn cat(time: f32) -> Figure {
    let mut figure = Figure::default();
    let wash = beat(time, 19.0, 4.5, 6.0);
    let lick = wash * (0.5 + 0.5 * (time * 7.0).sin());
    let flick = beat(time, 5.3, 0.7, 1.0) * (time * 9.0).sin();
    figure.capsule(Ginger, (-3.0, -1.2), (-9.0, -1.0), 1.1, 0.9);
    figure.capsule(Ginger, (-9.0, -1.0), (-11.6, -3.2 - flick * 2.4), 0.9, 0.6);
    figure.ellipse(Ginger, -1.4, -3.7, 4.3, 3.7);
    figure.capsule(Ginger, (-0.4, -5.2), (2.2, -10.4), 3.3, 2.5);
    figure.ellipse(Cream, 3.4, -8.0, 1.5, 2.4);
    // the far foreleg stands; the near one comes up to be licked
    figure.capsule(Ginger, (3.4, -7.2), (3.8, -1.0), 1.0, 0.9);
    figure.ellipse(Cream, 4.4, -0.7, 1.4, 0.8);
    let paw = mix((2.6, -0.9), (5.6, -10.4 + lick), wash);
    figure.capsule(Ginger, (2.2, -7.6), paw, 1.1, 0.9);
    figure.ellipse(Cream, paw.0 + 0.5, paw.1 + 0.1, 1.3, 0.9);
    let head = (3.2 + wash * 0.8, -13.6 + wash * 1.4);
    figure.polygon(
        Ginger,
        &[
            (head.0 - 2.7, head.1 - 1.2),
            (head.0 - 2.0, head.1 - 5.0),
            (head.0 - 0.1, head.1 - 2.3),
        ],
    );
    figure.polygon(
        Ginger,
        &[
            (head.0 + 0.3, head.1 - 2.3),
            (head.0 + 1.9, head.1 - 5.0),
            (head.0 + 2.8, head.1 - 1.1),
        ],
    );
    figure.ellipse(Ginger, head.0, head.1, 3.1, 2.7);
    figure.ellipse(Cream, head.0 + 2.0, head.1 + 1.0, 1.4, 1.1);
    if wash < 0.4 {
        figure.ellipse(Dark, head.0 + 1.5, head.1 - 0.6, 0.5, 0.55);
    }
    figure
}

// * a town pigeon that keeps pecking at the ground
pub fn pigeon(time: f32, shift: f32) -> Figure {
    let mut figure = Figure::default();
    let peck = beat(time, 3.1, 0.3, shift) * (0.6 + 0.4 * (time * 11.0 + shift).sin());
    figure.capsule(Crimson, (-0.6, -1.7), (-0.8, 0.0), 0.4, 0.35);
    figure.capsule(Crimson, (1.0, -1.7), (1.2, 0.0), 0.4, 0.35);
    figure.polygon(Steel, &[(-2.6, -4.6), (-7.6, -2.2), (-6.8, -1.1), (-2.0, -2.2)]);
    figure.ellipse(Steel, 0.0, -3.5, 3.8, 2.5);
    figure.ellipse(Blue, -0.9, -4.0, 2.6, 1.4);
    let head = mix((3.4, -7.4), (5.4, -1.9), peck);
    figure.capsule(Plum, (2.4, -4.3), head, 1.7, 1.2);
    figure.ellipse(Steel, head.0, head.1, 1.5, 1.4);
    figure.capsule(
        Gold,
        (head.0 + 1.2, head.1 + 0.2),
        (head.0 + 2.6, head.1 + 0.6 + peck * 0.6),
        0.45,
        0.3,
    );
    figure
}

// * a mute swan, y = 0 at the waterline; now and then it puts its head under
pub fn swan(time: f32, shift: f32) -> Figure {
    let mut figure = Figure::default();
    let dip = beat(time, 27.0, 1.8, shift);
    figure.hip = breath(time, 0.7, shift, 0.4) - 0.2;
    figure.polygon(Foam, &[(-8.0, -4.6), (-13.5, -8.0), (-7.0, -6.8)]);
    figure.ellipse(Foam, -1.0, -3.3, 8.6, 3.7);
    figure.ellipse(Foam, -2.6, -5.8, 6.0, 3.0);
    // the neck is an S that goes down into the water when it feeds
    let bend = mix((9.0, -10.4), (11.4, -5.0), dip);
    let head = mix((7.6, -16.4), (14.0, -1.4), dip);
    figure.capsule(Foam, (5.6, -4.6), bend, 1.7, 1.2);
    figure.capsule(Foam, bend, head, 1.2, 1.0);
    figure.ellipse(Foam, head.0 + 0.7, head.1 - 0.3, 1.9, 1.5);
    let bill = mix((3.0, 0.9), (1.6, 2.6), dip);
    figure.capsule(
        Ginger,
        (head.0 + 2.0, head.1),
        (head.0 + 2.0 + bill.0, head.1 + bill.1),
        0.75,
        0.4,
    );
    figure.ellipse(Dark, head.0 + 1.7, head.1 - 0.7, 0.55, 0.5);
    figure
}

// * a mallard, drake or hen, y = 0 at the waterline; `bob` lifts it on a ripple
pub fn duck(drake: bool, bob: f32) -> Figure {
    let mut figure = Figure::default();
    figure.hip = bob;
    let (flank, breast, head, bill) = if drake {
        (Bone, Wood, Moss, Gold)
    } else {
        (Leather, Leather, Wood, Ginger)
    };
    figure.capsule(Dark, (-6.4, -3.6), (-9.2, -5.8), 1.6, 0.6);
    figure.ellipse(flank, -0.5, -2.6, 6.6, 3.3);
    figure.ellipse(breast, 4.0, -3.0, 3.0, 2.8);
    figure.ellipse(if drake { Steel } else { Wood }, -1.6, -3.7, 4.3, 1.9);
    if drake {
        figure.capsule(Foam, (4.6, -5.6), (5.0, -6.6), 1.5, 1.4);
    }
    figure.capsule(head, (5.0, -6.8), (5.6, -9.2), 1.6, 1.9);
    figure.ellipse(head, 5.9, -9.8, 2.3, 2.1);
    figure.capsule(bill, (7.8, -9.6), (10.6, -9.2), 0.9, 0.6);
    figure.ellipse(Dark, 6.6, -10.3, 0.45, 0.45);
    figure
}

pub fn duckling(bob: f32) -> Figure {
    let mut figure = Figure::default();
    figure.hip = bob;
    figure.ellipse(Gold, 0.0, -1.5, 3.3, 2.1);
    figure.ellipse(Leather, -1.2, -2.4, 2.0, 1.0);
    figure.ellipse(Gold, 2.7, -4.1, 1.8, 1.7);
    figure.capsule(Ginger, (4.2, -4.0), (5.6, -3.8), 0.55, 0.4);
    figure.ellipse(Dark, 3.3, -4.5, 0.4, 0.4);
    figure
}

// * a gray heron standing in the shallows; it waits, and now and then it strikes
pub fn heron(time: f32) -> Figure {
    let strike = beat(time, 31.0, 0.5, 7.0);
    let sway = breath(time, 0.5, 0.0, 0.7);
    let mut figure = Figure::default();
    // long thin legs, the far one a step ahead
    figure.capsule(Bone, (2.6, -14.0), (3.8, 0.0), 0.6, 0.5);
    figure.capsule(Bone, (-0.6, -14.0), (-1.2, 0.0), 0.6, 0.5);
    figure.capsule(Steel, (-5.0, -17.0), (-11.0, -13.2), 2.2, 0.7);
    figure.ellipse(Steel, 0.0, -17.6, 7.2, 4.3);
    figure.ellipse(Blue, -2.0, -17.0, 5.4, 2.7);
    // the neck is an S that straightens when it strikes
    let bend = mix((8.8, -25.0 - sway), (11.6, -18.6), strike);
    let head = mix((7.6, -31.0 - sway), (16.4, -12.6), strike);
    figure.capsule(Foam, (5.6, -19.6), bend, 1.9, 1.3);
    figure.capsule(Foam, bend, head, 1.3, 1.1);
    figure.ellipse(Foam, head.0 + 0.6, head.1 - 0.4, 2.2, 1.7);
    figure.capsule(
        Dark,
        (head.0 + 0.8, head.1 - 1.4),
        (head.0 - 3.6, head.1 + 0.2),
        0.6,
        0.35,
    );
    let aim = mix((6.4, 0.9), (4.4, 4.8), strike);
    let root = (head.0 + 2.3, head.1 - 0.2);
    figure.capsule(Gold, root, (root.0 + aim.0, root.1 + aim.1), 0.85, 0.25);
    figure.ellipse(Dark, head.0 + 1.3, head.1 - 0.8, 0.42, 0.42);
    figure
}

// * an eagle gliding in wide slow circles, never beating its wings
pub fn eagle(canvas: &mut Canvas, env: &Env, (center_x, center_y): (f32, f32), unit: f32) {
    let turn = env.time * 0.21;
    let (x, y) = (center_x + turn.cos() * 48.0 * unit, center_y + turn.sin() * 9.0 * unit);
    // wings look longest when it flies toward or away from us; it leans into the turn
    let span = (5.0 + 5.5 * turn.cos().abs()) * unit;
    let bank = turn.cos() * 0.3;
    let lift = 0.2 + 0.05 * (env.time * 0.8).sin();
    let dark = env.lit(Rgb(44, 32, 26));
    for side in [-1.0f32, 1.0] {
        let tip = (x + side * span, y - span * (lift + side * bank));
        canvas.line(x, y, tip.0, tip.1, (0.9 * unit).max(0.5), (0.4 * unit).max(0.4), dark);
        // long feathers spread at the wing tip
        canvas.line(
            tip.0,
            tip.1,
            tip.0 + side * 1.6 * unit,
            tip.1 - 1.2 * unit,
            0.4,
            0.4,
            dark,
        );
    }
    canvas.ellipse(
        x,
        y + 0.3 * unit,
        (1.5 * unit).max(1.0),
        (1.0 * unit).max(0.7),
        dark,
        1.0,
    );
    let heading = if turn.sin() > 0.0 { -1.0 } else { 1.0 };
    canvas.set((x - heading * 2.0 * unit) as i32, (y + 0.4 * unit) as i32, dark);
    canvas.set((x + heading * 1.6 * unit) as i32, y as i32, env.lit(Rgb(226, 220, 200)));
}

// * bats after dark; none flies straight: each goes round one circle that rides on another
pub fn bats(canvas: &mut Canvas, env: &Env, (center_x, center_y): (f32, f32), unit: f32) {
    let time = env.time;
    let ink = env.lit(Rgb(16, 16, 24));
    let scale = (unit * 0.5).round().max(1.0) as i32;
    for i in 0..5u32 {
        let roll = |j: u32| random(i * 5 + j + 7700);
        let (turn, wobble) = (
            time * (0.5 + 0.3 * roll(0)) + roll(1) * 6.3,
            time * (1.9 + roll(2)) + roll(3) * 6.3,
        );
        let x = center_x + (turn.cos() * 58.0 + wobble.cos() * 14.0) * unit;
        let y = center_y + (turn.sin() * 15.0 + wobble.sin() * 8.0) * unit;
        let wings: [&str; 2] = if ((time * 9.0 + roll(4) * 3.0) as i32) % 2 == 0 {
            ["k...k", ".kkk."]
        } else {
            [".kkk.", "k...k"]
        };
        canvas.sprite(x as i32, y as i32, &wings, scale, false, 0, |letter| {
            (letter == b'k').then_some(ink)
        });
    }
}

// * butterflies that keep to the flowers: each wanders its own patch, wings opening and shutting
pub fn butterflies(canvas: &mut Canvas, env: &Env, unit: f32, homes: &[(f32, f32)], tint: impl Fn(Rgb) -> Rgb) {
    if homes.is_empty() || !env.calm() || env.snowy() || env.night() > 0.45 {
        return;
    }
    let time = env.time;
    let wings = [
        Rgb(250, 246, 232),
        Rgb(250, 214, 92),
        Rgb(128, 170, 250),
        Rgb(246, 150, 70),
    ]
    .map(&tint);
    let dark = tint(Rgb(30, 28, 30));
    let size = (0.8 * unit).round().max(1.0) as i32;
    for i in 0..6u32 {
        let home = homes[i as usize % homes.len()];
        let phase = i as f32 * 2.1;
        let x = home.0 + ((time * 0.31 + phase).sin() * 20.0 + (time * 0.83 + phase * 1.3).sin() * 7.0) * unit;
        let y = home.1 - (9.0 + (time * 0.47 + phase).sin() * 7.0 + (time * 1.9 + phase).sin() * 2.5) * unit;
        let (x, y) = (x as i32, y as i32);
        let open = (time * 12.0 + phase).sin() > -0.2;
        let color = wings[i as usize % 4];
        if open {
            canvas.rect(x - size, y - size, x, y + size, color);
            canvas.rect(x + size, y - size, x + 2 * size, y + size, color);
            canvas.rect(x, y, x + size, y + size, dark);
        } else {
            canvas.rect(x, y - size, x + size, y + size, color);
        }
    }
}
