// * deep in an old forest, looking down a glade: three stages (back, mid, front) and what moves between them
use super::{Look, Scene, SceneOption};
use crate::canvas::Canvas;
use crate::env::Env;
use crate::kit::fauna;
use crate::kit::flora::{self, CANOPY, GRASS, Leaf, MOSS};
use crate::kit::grass::Meadow;
use crate::kit::light::{self, Hearth, Stage};
use crate::kit::sky;
use crate::kit::wind::Wind;
use crate::kit::winter;
use crate::util::{Rgb, Wash, fbm, noise, random, random2, smooth};

mod brook;
mod floor;
mod layout;
mod wood;

const WOODS: u32 = 0;
const TREES: u32 = 1;
const LEAVES: u32 = 2;
const STREAM: u32 = 3;
const LOG: u32 = 4;
const ANIMALS: u32 = 5;
const LANTERN: u32 = 6;
const MUSHROOMS: u32 = 7;
const FERNS: u32 = 8;

// * the options, by their place in OPTIONS
const SEASON: usize = 0;
const WIND: usize = 1;
const AIR: usize = 2;
const CANDLE: usize = 3;

// * the grass on the floor is planted at this share of the unit
const GRASS_SCALE: f32 = 0.6;
// * the deer is drawn this much larger than its depth gives, so it can be seen
const DEER_SCALE: f32 = 1.3;

static OPTIONS: [SceneOption; 4] = [
    // * the color of the leaves, overhead and underfoot
    SceneOption {
        id: "leaves",
        name: "Leaves",
        choices: &["Summer", "Autumn"],
        default: 0,
    },
    SceneOption {
        id: "wind",
        name: "Wind",
        choices: &["Breeze", "Gusty", "Still"],
        default: 0,
    },
    SceneOption {
        id: "air",
        name: "Air",
        choices: &["Misty", "Clear"],
        default: 0,
    },
    // * when the candle in the lantern burns: from dusk, always, or never
    SceneOption {
        id: "lantern",
        name: "Lantern",
        choices: &["Auto", "Lit", "Dark"],
        default: 0,
    },
];

const STRAW: Leaf = [Rgb(40, 58, 30), Rgb(78, 94, 38), Rgb(124, 134, 56), Rgb(178, 174, 90)];

#[derive(Default)]
pub struct Forest {
    state: State,
}

#[derive(Default)]
struct State {
    // * size, objects, snow and season: what the still layers depend on
    key: Option<(i32, i32, u32, bool, bool)>,
    // * the end of the glade, and the two farthest ranks of trunks
    back: Stage,
    // * the floor, and the trees that stand on it; its mask marks the nearest of them
    middle: Stage,
    // * what is close by: the great trees, the log, the lantern, the canopy
    front: Stage,
    meadow: Meadow,
    // * canopy leaves that flash when the air moves them, and the color they flash
    glints: Vec<(i32, i32)>,
    shine: Rgb,
    // * sprays that hang from the canopy and swing: x, y, length and phase
    sprays: Vec<(f32, f32, f32, f32)>,
}

// * where everything is, worked out from the size of the picture
pub struct Place {
    width: f32,
    height: f32,
    // * pixels per unit: from the height, or from the width where that is tighter
    unit: f32,
    // * the middle of the glade, across
    middle: f32,
    // * the row where the forest floor ends
    floor: i32,
    // * whether the stream runs
    brook: bool,
}

impl Place {
    fn new(width: i32, height: i32, brook: bool) -> Place {
        let (width, height) = (width.max(1) as f32, height.max(1) as f32);
        Place {
            width,
            height,
            unit: (height / 180.0).min(width / 260.0),
            middle: width * 0.5,
            floor: (height * layout::FLOOR) as i32,
            brook,
        }
    }

    // * a place given as units right of the middle and a row, in pixels
    fn at(&self, (off, row): (f32, f32)) -> (f32, f32) {
        (self.middle + off * self.unit, self.height * row)
    }

    // * how near a row of the floor is: 0 where it ends under the far trees, 1 at the bottom
    fn depth(&self, y: f32) -> f32 {
        ((y - self.floor as f32) / (self.height - self.floor as f32).max(1.0)).clamp(0.0, 1.0)
    }

    // * the size of something standing at this row, in pixels per unit of its own
    fn scale_at(&self, y: f32) -> f32 {
        self.unit * (0.34 + 0.86 * self.depth(y))
    }

    // * the middle of the stream at this row and half its width, in pixels
    fn brook(&self, y: f32) -> (f32, f32) {
        let down = (y / self.height).clamp(layout::FLOOR, 1.0);
        let at = layout::BROOK
            .windows(2)
            .find(|pair| down <= pair[1].0)
            .unwrap_or(&layout::BROOK[4..]);
        let off = at[0].1 + (at[1].1 - at[0].1) * smooth(at[0].0, at[1].0, down);
        let (far, near) = layout::WIDTH;
        let half = far + (near - far) * self.depth(y).powf(1.3);
        (self.middle + off * self.unit, half * self.unit)
    }

    // * the columns of a row that are water: from, and one past the last
    fn span(&self, y: i32) -> (i32, i32) {
        if !self.brook || y < self.floor {
            return (0, 0);
        }
        let (middle, half) = self.brook(y as f32 + 0.5);
        let from = (middle - half).round() as i32;
        (from, ((middle + half).round() as i32).max(from + 1))
    }

    fn wet(&self, x: i32, y: i32) -> bool {
        let (from, to) = self.span(y);
        x >= from && x < to
    }

    // * the rows between which the stream falls: the first, and one past the last
    fn fall(&self) -> (i32, i32) {
        let top = (self.height * layout::FALL.0) as i32;
        (top, ((self.height * layout::FALL.1) as i32).max(top + 1))
    }

    fn great(&self, which: usize) -> wood::Trunk {
        let (across, row, half, lean) = layout::GREAT[which];
        wood::Trunk {
            x: self.width * across,
            base: self.height * row,
            half: half * self.unit,
            lean: lean * self.unit,
            seed: 3 + which as u32 * 4,
        }
    }

    // * the nearer trees of the glade, the farthest first
    fn stand(&self) -> Vec<wood::Trunk> {
        let mut trees = layout::STAND.to_vec();
        // a wide picture has room for more, out toward the great trees
        let room = (0.5 - layout::GREAT[0].0) * self.width / self.unit - 34.0;
        let (mut off, mut i) = (150.0, 0u32);
        while off < room {
            for side in [-1.0, 1.0] {
                let roll = |j: u32| random(900 + i * 3 + j);
                trees.push((
                    side * (off + 14.0 * roll(0)),
                    0.61 + 0.09 * roll(1),
                    2.8 + 3.0 * roll(2),
                ));
                i += 1;
            }
            off += 44.0;
        }
        trees.sort_by(|first, second| first.1.total_cmp(&second.1));
        trees
            .into_iter()
            .enumerate()
            .map(|(i, (off, row, half))| wood::Trunk {
                x: self.middle + off * self.unit,
                base: self.height * row,
                half: half * self.unit,
                lean: (random(910 + i as u32) - 0.5) * 12.0 * self.unit,
                seed: 20 + i as u32 * 9,
            })
            .collect()
    }

    // * the row the canopy hangs down to over this column, as a share of the picture: lowest near the great trees
    fn hang(&self, x: f32) -> f32 {
        let near = (0..2)
            .map(|i| ((x - self.width * layout::GREAT[i].0) / self.unit).abs())
            .fold(f32::MAX, f32::min);
        0.15 + 0.13 * smooth(95.0, 10.0, near) + 0.07 * (noise(x / (23.0 * self.unit), 660) - 0.5)
    }

    // * the bough the owl sits on
    fn bough(&self) -> wood::Bough {
        let tree = self.great(1);
        let (row, reach, _) = layout::BOUGH;
        let y = self.height * row;
        wood::Bough {
            from: (tree.axis(y), y),
            reach: -reach * self.unit,
            rise: 7.0 * self.unit,
            thick: (4.4 * self.unit, 1.5 * self.unit),
        }
    }

    // * where the owl's feet are
    fn perch(&self) -> (f32, f32) {
        let (x, y, radius) = self.bough().at(layout::BOUGH.2);
        (x, y - radius)
    }

    // * the two ends of the fallen log: across, the row of the ground under it, and its radius
    fn log(&self) -> [(f32, f32, f32); 2] {
        layout::LOG.map(|(off, row, radius)| (self.middle + off * self.unit, self.height * row, radius * self.unit))
    }

    // * the middle of the lantern's foot, and its size in pixels per unit
    fn lantern(&self) -> (f32, f32, f32) {
        let (x, y) = self.at(layout::LANTERN);
        (x, y, self.scale_at(y) * 1.25)
    }

    // * the pool of light the lantern throws on the ground
    fn hearth(&self) -> Hearth {
        let (x, y, scale) = self.lantern();
        Hearth {
            x,
            y: y - 2.0 * scale,
            radius_x: 56.0 * self.unit,
            radius_y: 17.0 * self.unit,
        }
    }
}

// * shafts of light through gaps in the leaves, slanting from the upper right; they fade before the ground
fn shafts(canvas: &mut Canvas, place: &Place, time: f32, color: Rgb, strength: f32) {
    if strength < 0.02 {
        return;
    }
    let unit = place.unit;
    let limit = (place.floor + (26.0 * unit) as i32).clamp(1, canvas.height.max(1));
    // one value per slanting line, which keeps them cheap
    let beam: Vec<f32> = (0..canvas.width + limit)
        .map(|line| smooth(0.5, 0.7, noise(line as f32 / (21.0 * unit) - time * 0.016, 91)))
        .collect();
    // a shaft has only four strengths, so each wash is worked out once
    let washes: Vec<Wash> = (0..=4)
        .map(|level| Wash::new(color, level as f32 / 4.0 * strength))
        .collect();
    let across: Vec<f32> = (0..canvas.width)
        .map(|x| {
            let off = ((x as f32 - place.middle) / unit - layout::GLADE.0) / 120.0;
            (1.0 - off * off).max(0.3)
        })
        .collect();
    let width = canvas.width as usize;
    for y in 0..(limit as usize).min(canvas.height as usize) {
        let down = y as f32 / limit as f32;
        let fade = smooth(0.02, 0.3, down) * (1.0 - down * down);
        let beam = &beam[y * 6 / 10..][..width];
        for ((pixel, ray), across) in canvas.pixels[y * width..][..width].iter_mut().zip(beam).zip(&across) {
            if *ray > 0.0 {
                let level = (ray * fade * across * 4.0).ceil();
                if level >= 1.0 {
                    *pixel = washes[(level as usize).min(4)].on(*pixel);
                }
            }
        }
    }
}

impl Scene for Forest {
    fn name(&self) -> &'static str {
        "Forest"
    }

    fn objects(&self) -> &'static [&'static str] {
        &[
            "Woods",
            "Trees",
            "Canopy",
            "Stream",
            "Log",
            "Animals",
            "Lantern",
            "Mushrooms",
            "Ferns",
        ]
    }

    fn options(&self) -> &'static [SceneOption] {
        &OPTIONS
    }

    fn paint(&mut self, canvas: &mut Canvas, env: &Env, look: &Look) {
        let pick = |option: usize, most: usize| look.choice(option).min(most);
        let place = Place::new(canvas.width, canvas.height, look.shows(STREAM));
        let (unit, time) = (place.unit, env.time);
        let wind = Wind::new(env, [0.6, 1.4, 0.1][pick(WIND, 2)], canvas.width, unit);
        let snowy = env.snowy();
        let autumn = pick(SEASON, 1) == 1;

        let state = &mut self.state;
        let now = (canvas.width, canvas.height, look.objects(), snowy, autumn);
        if state.key != Some(now) {
            build(state, &place, (canvas.width, canvas.height), (snowy, autumn), look);
            state.key = Some(now);
        }
        let State {
            back,
            middle: mid,
            front,
            meadow,
            glints,
            shine,
            sprays,
            ..
        } = &mut *state;

        // the light at the end of the glade, and the wood against it
        let misty = pick(AIR, 1) == 0;
        let day = env.day * (1.0 - env.overcast * 0.6);
        let shade = env.light.min(1.0);
        let leaf_light = if autumn { Rgb(244, 220, 156) } else { Rgb(206, 234, 172) };
        let clear = (1.0 - env.overcast * 0.9).max(0.0);
        // by night the mist holds the moonlight, and the trunks stand dark against it
        let glow = env
            .sky_low
            .lerp(leaf_light.scale(shade), 0.62)
            .lerp(Rgb(66, 92, 128), 0.42 * env.night() * clear);
        let haze = if misty {
            glow.lerp(Rgb(196, 218, 206).scale(shade), 0.3)
        } else {
            glow.lerp(Rgb(96, 148, 118).scale(shade), 0.3)
        };
        let top = env.sky_top.lerp(Rgb(22, 92, 156), 0.5 * day);
        wood::backdrop(canvas, top, glow, place.floor);
        // stars show only where the sky shows through the leaves
        sky::stars(canvas, env, (place.height * 0.3) as i32);
        sky::celestial(canvas, env, place.floor);
        back.show(canvas, env, haze, misty as usize);
        // mist among the far trunks
        light::fog_band(
            canvas,
            place.floor - (9.0 * unit) as i32,
            (place.height * 0.15) as i32,
            haze,
            time,
            if misty { 0.5 } else { 0.2 },
            unit,
            None,
        );
        mid.show(canvas, env, haze, misty as usize);

        if look.shows(STREAM) {
            let clear = (1.0 - env.overcast * 1.2).max(0.0);
            let water = brook::Water {
                deep: mid.tint(if snowy { Rgb(10, 22, 30) } else { Rgb(16, 44, 44) }),
                body: mid
                    .tint(if snowy { Rgb(34, 56, 70) } else { Rgb(50, 92, 88) })
                    .lerp(glow, 0.3),
                gleam: glow.lerp(Rgb::WHITE, 0.12 + 0.26 * shade),
                foam: mid.tint(Rgb(236, 244, 244)),
                sparkle: clear * (0.7 * env.day + 0.4 * env.night()),
            };
            brook::paint(canvas, &place, env, &water);
        }
        // thinner mist over the floor of the glade, behind the nearer trees
        light::fog_band(
            canvas,
            place.floor + (3.0 * unit) as i32,
            (place.height * 0.06) as i32,
            haze,
            time * 1.4,
            if misty { 0.36 } else { 0.1 },
            unit,
            Some(mid.mask()),
        );
        if look.shows(ANIMALS) {
            let at = place.at(layout::DEER);
            let scale = place.scale_at(at.1) * DEER_SCALE;
            light::contact(canvas, at.0, at.1, 11.0 * scale, unit);
            mid.place(canvas, &fauna::deer(time), at, scale, true, 0);
        }
        let beam = Rgb(255, 250, 220)
            .lerp(Rgb(255, 226, 160), env.warm)
            .lerp(Rgb(150, 176, 236), env.night());
        let power = (0.4 * env.day + 0.11 * env.night()) * clear;
        shafts(canvas, &place, time, beam, power * if misty { 1.3 } else { 0.75 });

        // whatever is close by
        front.show(canvas, env, haze, 0);
        let tint = |palette: Leaf| palette.map(|color| front.tint(color));
        if look.shows(FERNS) {
            let blades = if snowy {
                [winter::STUBBLE; 3]
            } else if autumn {
                [STRAW, MOSS, STRAW]
            } else {
                [GRASS, MOSS, STRAW]
            }
            .map(tint);
            meadow.paint(canvas, &wind, &blades, (0.0, f32::MAX));
        }
        if look.shows(LEAVES) {
            // here and there a leaf turns its pale side to the light
            let flash = front.tint(*shine);
            for (i, &(x, y)) in glints.iter().enumerate() {
                let i = i as u32;
                let turn = (time * 2.2 + random(i) * 9.0) as u32;
                if random2(i, turn) < 0.1 + 0.4 * wind.at(x as f32, i as f32) {
                    canvas.set(x, y, flash);
                }
            }
            let leaf = tint(if snowy {
                wood::BARE
            } else if autumn {
                wood::GOLD
            } else {
                CANOPY
            });
            for &(x, y, long, phase) in sprays.iter() {
                flora::vine(canvas, x, y, long, unit, wind.at(x, phase) * 0.9 - 0.1, &leaf);
            }
        }
        if look.shows(ANIMALS) && look.shows(LOG) && env.calm() && env.night() < 0.5 {
            let [(from_x, from_y, from_radius), (to_x, to_y, to_radius)] = place.log();
            let along = 0.17;
            let (x, radius) = (
                from_x + (to_x - from_x) * along,
                from_radius + (to_radius - from_radius) * along,
            );
            let y = from_y + (to_y - from_y) * along - radius * 2.0 + 1.0;
            front.place(
                canvas,
                &fauna::squirrel(time),
                (x, y),
                place.scale_at(y) * 0.95,
                false,
                0,
            );
        }
        if look.shows(ANIMALS) && look.shows(TREES) {
            let (x, y) = place.perch();
            let scale = 0.82 * unit;
            let awake = env.night() > 0.5;
            let (owl, eyes) = fauna::owl(time, awake);
            front.place(canvas, &owl, (x, y + 1.0), scale, true, 0);
            let shut = !awake || (time + 1.0).rem_euclid(5.3) < 0.16;
            let dot = (0.9 * scale).round().max(1.0) as i32;
            for (eye_x, eye_y) in eyes {
                let (dot_x, dot_y) = ((x - eye_x * scale) as i32, (y + 1.0 + eye_y * scale) as i32);
                if shut {
                    canvas.rect(
                        dot_x - dot / 2,
                        dot_y,
                        dot_x + dot / 2 + 1,
                        dot_y + 1,
                        front.tint(Rgb(40, 30, 24)),
                    );
                } else {
                    canvas.rect(
                        dot_x - dot / 2,
                        dot_y - dot / 2,
                        dot_x + dot / 2 + 1,
                        dot_y + dot / 2 + 1,
                        Rgb(255, 208, 84),
                    );
                    if dot > 1 {
                        canvas.set(dot_x, dot_y, Rgb(20, 14, 10));
                    }
                }
            }
        }

        // the candle in the lantern, and the light it throws
        let lit = match pick(CANDLE, 2) {
            0 => smooth(0.35, 0.7, env.night()),
            1 => 1.0,
            _ => 0.0,
        };
        if lit > 0.0 && look.shows(LANTERN) {
            let lamp = Rgb(255, 200, 108);
            let flicker = 0.86 + 0.28 * noise(time * 6.0, 62);
            let (x0, y0, x1, y1) = place.window();
            let (middle_x, middle_y) = ((x0 + x1) as f32 * 0.5, (y0 + y1) as f32 * 0.5);
            let night = 0.35 + 0.65 * env.night();
            light::glow(
                canvas,
                middle_x,
                middle_y,
                13.0 * unit,
                lamp,
                0.3 * lit * flicker * night,
                7.0,
            );
            front.firelight(
                canvas,
                env,
                &place.hearth(),
                unit,
                lit * flicker * (0.14 + 0.62 * env.night()),
            );
            for y in y0..y1 {
                let down = (y - y0) as f32 / (y1 - y0).max(1) as f32;
                for x in x0..x1 {
                    let warm = Rgb(255, 232, 160).lerp(Rgb(236, 138, 62), down);
                    canvas.blend(x, y, warm, lit * flicker.min(1.0));
                }
            }
            if look.shows(STREAM) {
                brook::lamplight(
                    canvas,
                    &place,
                    time,
                    (middle_x, middle_y + 14.0 * unit),
                    lamp,
                    0.6 * lit * night,
                );
            }
        }

        if look.shows(MUSHROOMS) && !autumn {
            let homes: Vec<_> = layout::BLUEBELLS
                .iter()
                .map(|&(off, row, _)| place.at((off, row)))
                .collect();
            fauna::butterflies(canvas, env, unit, &homes, |color| front.tint(color));
        }
        sky::motes(canvas, env, place.width, place.height, unit, time);
        if !snowy && look.shows(LEAVES) {
            let tones = if autumn {
                [Rgb(226, 138, 52), Rgb(250, 220, 110), Rgb(172, 78, 30)]
            } else {
                [Rgb(150, 150, 60), Rgb(176, 122, 52), Rgb(98, 124, 52)]
            };
            let count = if autumn { 46 } else { 12 };
            sky::litter(
                canvas,
                env,
                &wind,
                unit,
                count,
                tones.map(|color| env.lit(color)),
                &sky::SHED,
            );
        }
        if look.shows(FERNS) {
            // ferns close by, in the corners where the great trees stand
            let leaf = if snowy { winter::RIMED } else { flora::FERN };
            flora::foreground_where(canvas, env, unit, time, leaf, |across| !(0.2..=0.8).contains(&across));
        }
        front.vignette(canvas);
        light::undither(canvas);
    }
}

fn build(state: &mut State, place: &Place, (width, height): (i32, i32), (snowy, autumn): (bool, bool), look: &Look) {
    let unit = place.unit;
    let far_leaf: &[Leaf] = if snowy {
        &[wood::BARE]
    } else if autumn {
        &[wood::GOLD, wood::RUST, wood::OLIVE]
    } else {
        &[wood::PALE]
    };
    let near_leaf: &[Leaf] = if snowy {
        &[wood::BARE]
    } else if autumn {
        &[wood::RUST, wood::GOLD, wood::OLIVE, wood::RUST]
    } else {
        &[CANOPY]
    };
    // in winter the boughs are half bare
    let fill = if snowy { 0.6 } else { 1.0 };

    // * each depth is its own layer; the farther away, the more haze in front of it
    let mut back = Stage::new(width, height, 0.0);
    if look.shows(WOODS) {
        back.layer(false, |_| 0.8, |canvas| wood::wall(canvas, place, &far_leaf[0]));
        back.layer(
            false,
            |_| 0.72,
            |canvas| {
                winter::capped(canvas, unit, snowy, |canvas| {
                    wood::rank(canvas, place, &wood::RANKS[0], snowy)
                })
            },
        );
        back.layer(
            false,
            |_| 0.56,
            |canvas| {
                winter::capped(canvas, unit, snowy, |canvas| {
                    wood::rank(canvas, place, &wood::RANKS[1], snowy)
                })
            },
        );
    }
    state.back = back;

    // what stands or lies on the floor and shades it
    let mut shade: Vec<(f32, f32, f32, f32)> = Vec::new();
    if look.shows(TREES) {
        for which in 0..2 {
            let tree = place.great(which);
            shade.push((tree.x, tree.base, tree.half * 2.3, 5.0 * unit));
        }
    }
    if look.shows(WOODS) {
        for tree in place.stand() {
            shade.push((tree.x, tree.base, tree.half * 2.4, (tree.half * 0.4).max(1.0)));
        }
    }
    if look.shows(LOG) {
        let [(from_x, from_y, from_radius), (to_x, to_y, to_radius)] = place.log();
        for i in 0..=8 {
            let along = i as f32 / 8.0;
            let radius = from_radius + (to_radius - from_radius) * along;
            shade.push((
                from_x + (to_x - from_x) * along,
                from_y + (to_y - from_y) * along + radius * 0.2,
                radius * 2.6,
                radius * 0.5,
            ));
        }
    }
    if look.shows(LANTERN) {
        let (x, y, scale) = place.lantern();
        shade.push((x, y, 9.0 * scale, 2.2 * scale));
    }

    let mut middle = Stage::new(width, height, 0.0);
    let ground = floor::Ground {
        snowy,
        autumn,
        shade: &shade,
    };
    middle.layer(
        false,
        |y| 0.42 * (1.0 - place.depth(y)).powi(3),
        |canvas| floor::ground(canvas, place, &ground),
    );
    if look.shows(WOODS) {
        middle.layer(
            false,
            |_| 0.38,
            |canvas| {
                winter::capped(canvas, unit, snowy, |canvas| {
                    wood::rank(canvas, place, &wood::RANKS[2], snowy)
                })
            },
        );
        // the nearest are marked as near, so the floor mist passes behind them
        middle.layer(
            true,
            |_| 0.2,
            |canvas| winter::capped(canvas, unit, snowy, |canvas| wood::stand(canvas, place)),
        );
        if look.shows(LEAVES) {
            middle.layer(
                true,
                |_| 0.3,
                |canvas| wood::canopy(canvas, place, far_leaf, 0.07, fill, 670),
            );
        }
    }
    state.middle = middle;

    let mut front = Stage::new(width, height, 0.6);
    let mut props = light::Props::default();
    front.layer(
        true,
        |_| 0.0,
        |canvas| {
            if look.shows(STREAM) {
                winter::capped(canvas, unit, snowy, |canvas| floor::ledge(canvas, place));
            }
            if look.shows(FERNS) {
                winter::capped(canvas, unit, snowy, |canvas| floor::ferns(canvas, place, true));
            }
            if look.shows(LOG) {
                winter::capped(canvas, unit, snowy, |canvas| floor::log(canvas, place, snowy));
            }
            if look.shows(LANTERN) {
                winter::capped(canvas, unit, snowy, |canvas| floor::lantern(canvas, place, snowy));
            }
            if look.shows(MUSHROOMS) {
                if !snowy && !autumn {
                    floor::bluebells(canvas, place);
                }
                winter::capped(canvas, unit, snowy, |canvas| floor::mushrooms(canvas, place));
            }
            if look.shows(FERNS) {
                winter::capped(canvas, unit, snowy, |canvas| floor::ferns(canvas, place, false));
            }
            if look.shows(TREES) {
                for which in 0..2 {
                    winter::capped(canvas, unit, snowy, |canvas| wood::great(canvas, place, which, snowy));
                }
            }
        },
    );
    if look.shows(LANTERN) {
        // the candle gives the lantern its true colors back at night: all of them on the box, some on the rest
        let mut alone = light::blank(width, height);
        floor::lantern(&mut alone, place, snowy);
        let (_, base, scale) = place.lantern();
        let (top, foot) = (
            (base - floor::BOX.1 * scale) as i32,
            (base - floor::BOX.0 * scale) as i32,
        );
        for y in 0..height {
            let share = if y >= top && y < foot { 1.0 } else { 0.4 };
            for x in 0..width {
                let color = alone.pixels[(y * width + x) as usize];
                if color != light::HOLE && color != floor::DARK {
                    props.bodies.push((x, y, color.scale(share)));
                }
            }
        }
    }
    state.glints.clear();
    state.sprays.clear();
    if look.shows(LEAVES) {
        // the canopy is painted on its own first, to find the leaves that stir and where sprays can hang
        let mut alone = light::blank(width, height);
        winter::capped(&mut alone, unit, snowy, |canvas| {
            wood::canopy(canvas, place, near_leaf, 0.0, fill, 680)
        });
        let leaf = |x: i32, y: i32| alone.pixels[(y * width + x) as usize];
        if !snowy {
            for y in 0..height / 2 {
                for x in 0..width {
                    if near_leaf.iter().any(|palette| palette[2] == leaf(x, y))
                        && random2((y * width + x) as u32, 690) < 0.035
                    {
                        state.glints.push((x, y));
                    }
                }
            }
        }
        for i in 0..(place.width / (15.0 * unit)) as u32 {
            let x = ((i as f32 + random(i + 691)) * 15.0 * unit) as i32;
            if x >= width {
                continue;
            }
            // each hangs from the lowest leaves over its column
            let Some(low) = (0..height / 2).rev().find(|&y| leaf(x, y) != light::HOLE) else {
                continue;
            };
            let long = (6.0 + 13.0 * random(i + 692)) * unit;
            state
                .sprays
                .push((x as f32, low as f32 - 2.0 * unit, long, random(i + 693) * 6.3));
        }
        front.layer(true, |_| 0.0, |canvas| light::stamp(canvas, &alone));
    }
    state.shine = near_leaf[0][3];
    front.props = props;
    let (_, lantern_y, lantern_scale) = place.lantern();
    front.set_hearth(&place.hearth(), (lantern_y - 12.0 * lantern_scale) as i32);

    state.meadow = if look.shows(FERNS) {
        let taken = front.mask();
        let cover = if snowy { 0.45 } else { 1.0 };
        let deer = place.at(layout::DEER);
        let size = place.scale_at(deer.1) * DEER_SCALE;
        let thick = |x: f32, y: f32| {
            let (column, row) = (x as i32, y as i32);
            // nothing grows in the stream, on its wet edge, or where something already stands
            if column < 0 || column >= width || row < 0 || row >= height || taken[(row * width + column) as usize] {
                return 0.0;
            }
            // nor behind the deer, which the blades would cover
            if look.shows(ANIMALS) && (x - deer.0).abs() < 24.0 * size && y < deer.1 && y > deer.1 - 40.0 * size {
                return 0.0;
            }
            let (from, to) = place.span(row);
            let off = if to > from {
                (from - column).max(column + 1 - to) as f32 / unit
            } else {
                f32::MAX
            };
            // it grows in tufts where the moss thins, and longest at the front
            let tuft = smooth(0.5, 0.72, fbm(x / (26.0 * unit), y / (8.0 * unit), 880));
            let front = smooth(0.86, 1.0, y / place.height);
            smooth(2.0, 6.0, off) * (0.5 * tuft + 0.4 * front) * cover
        };
        Meadow::plant(
            width,
            height,
            place.floor + (6.0 * unit) as i32,
            unit * GRASS_SCALE,
            thick,
        )
    } else {
        Meadow::default()
    };
    state.front = front;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::Weather;
    use crate::scenes::testing::{self, differ};

    fn shot_in(env: &Env, visible: u32, options: [usize; 4], size: (i32, i32)) -> Vec<Rgb> {
        testing::shot_in::<Forest>(env, visible, &options, size)
    }

    fn shot(time: f32, visible: u32, options: [usize; 4]) -> Vec<Rgb> {
        testing::shot::<Forest>(time, visible, &options)
    }

    #[test]
    fn every_pixel_is_painted() {
        for size in [(320, 180), (640, 360), (160, 90), (400, 900), (1280, 400), (40, 24)] {
            for visible in [u32::MAX, 0] {
                // autumn only changes colors, so one size is enough for it
                for season in 0..1 + (size == (320, 180)) as usize {
                    // one forest sees every weather in turn, as it does on the screen
                    let mut forest = Forest::default();
                    let mut canvas = Canvas::default();
                    canvas.resize(size.0, size.1);
                    for weather in Weather::ALL {
                        canvas.pixels.fill(light::HOLE);
                        let env = Env::new(21.0, 3.0, weather);
                        forest.paint(&mut canvas, &env, &Look::new(visible, &[season, 0, 0, 0]));
                        let open = canvas.pixels.iter().filter(|&&color| color == light::HOLE).count();
                        assert_eq!(open, 0, "{size:?} in {weather:?}, objects {visible:#x}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_stream_moves_and_the_floor_does_not() {
        // still air, and nothing alive or swaying: only the water is left to move
        let visible = 1 << STREAM | 1 << LOG | 1 << LANTERN;
        let (before, after) = (shot(1.0, visible, [0, 2, 1, 2]), shot(1.6, visible, [0, 2, 1, 2]));
        let place = Place::new(320, 180, true);
        let (mut water, mut land) = (0, 0);
        for y in place.floor..180 {
            for x in 0..320 {
                let i = (y * 320 + x) as usize;
                if before[i] != after[i] {
                    if place.wet(x, y) {
                        water += 1
                    } else if y >= 172 {
                        // higher up, motes drift in the air over the floor
                        land += 1
                    }
                }
            }
        }
        assert!(water > 400, "the stream stands still: {water}");
        assert_eq!(land, 0, "the floor moves");
    }

    #[test]
    fn every_object_can_be_seen() {
        let all = shot(1.0, u32::MAX, [0, 2, 1, 2]);
        for object in 0..9 {
            let hidden = shot(1.0, !(1 << object), [0, 2, 1, 2]);
            assert!(differ(&all, &hidden) > 20, "hiding object {object} changes nothing");
        }
    }

    #[test]
    fn the_lantern_is_lit_at_night_and_not_at_noon() {
        let place = Place::new(320, 180, true);
        let (x0, y0, x1, y1) = place.window();
        let glass = |hour: f32, candle: usize| {
            let pixels = shot_in(
                &Env::new(hour, 1.0, Weather::Clear),
                1 << LANTERN,
                [0, 2, 1, candle],
                (320, 180),
            );
            pixels[((y0 + y1) / 2) as usize * 320 + ((x0 + x1) / 2) as usize].luma()
        };
        assert!(glass(23.0, 0) > glass(13.0, 0) + 60.0);
        // the option can light it by day, or keep it dark by night
        assert!(glass(13.0, 1) > glass(13.0, 0) + 60.0);
        assert!(glass(23.0, 0) > glass(23.0, 2) + 60.0);
    }

    #[test]
    fn the_options_change_the_picture() {
        let base = shot(1.0, u32::MAX, [0, 0, 0, 0]);
        for option in 0..4 {
            let mut options = [0; 4];
            options[option] = 1;
            assert!(
                differ(&base, &shot(1.0, u32::MAX, options)) > 40,
                "option {option} changes nothing"
            );
        }
    }

    #[test]
    fn autumn_turns_the_leaves() {
        let warmth = |pixels: &[Rgb]| {
            pixels[..320 * 40]
                .iter()
                .map(|color| color.0 as i32 - color.2 as i32)
                .sum::<i32>()
        };
        let (summer, autumn) = (shot(1.0, u32::MAX, [0, 2, 1, 2]), shot(1.0, u32::MAX, [1, 2, 1, 2]));
        assert!(warmth(&autumn) > warmth(&summer) + 100_000);
    }

    #[test]
    fn everything_stands_inside_the_picture() {
        for (width, height) in [(320, 180), (640, 360), (1280, 400), (400, 900), (160, 90)] {
            let place = Place::new(width, height, true);
            let (left, right) = (place.great(0), place.great(1));
            let [(from_x, from_y, from_radius), (to_x, to_y, _)] = place.log();
            let (lantern_x, lantern_y, lantern_scale) = place.lantern();
            let deer = place.at(layout::DEER);
            let (owl_x, owl_y) = place.perch();
            // the glade and what is in it lie between the two great trees
            assert!(
                left.x + left.half < from_x - from_radius && to_x < lantern_x - 9.0 * lantern_scale,
                "{width}x{height}"
            );
            assert!(
                lantern_x + 9.0 * lantern_scale < right.x - right.half,
                "{width}x{height}"
            );
            assert!(
                deer.0 < right.x - right.half && deer.1 > place.floor as f32,
                "{width}x{height}"
            );
            assert!(from_y < place.height && to_y < place.height && lantern_y < place.height);
            assert!(
                owl_x > 0.0 && owl_x < place.width && owl_y > 14.0 * place.unit,
                "{width}x{height}"
            );
            // the log lies across the stream, and the lantern and the deer stand clear of it
            let (middle, half) = place.brook((from_y + to_y) * 0.5);
            assert!(from_x < middle - half && to_x > middle + half, "{width}x{height}");
            assert!(!place.wet(lantern_x as i32, lantern_y as i32) && !place.wet(deer.0 as i32, deer.1 as i32));
            let (top, foot) = place.fall();
            assert!(place.floor < top && top < foot && foot < height);
        }
    }
}
