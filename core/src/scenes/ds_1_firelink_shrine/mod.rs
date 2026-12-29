// * a ruined shrine round a bonfire. The still parts are painted once into a Stage, the rest every frame
use super::{Look, Scene, SceneOption};
use crate::canvas::Canvas;
use crate::env::Env;
use crate::kit::cast::raven;
use crate::kit::figure::{Drawn, Figure};
use crate::kit::fire::{self, Fire};
use crate::kit::flora::{self, GRASS, IVY, Leaf, MOSS};
use crate::kit::grass::Meadow;
use crate::kit::light::{self, Actor, Hearth, Stage};
use crate::kit::sky;
use crate::kit::stone;
use crate::kit::wind::Wind;
use crate::kit::winter;
use crate::util::{Rgb, noise, random, smooth};

mod bonfire;
mod cast;
mod layout;
mod people;
mod scenery;

const RUINS: u32 = 0;
const CLIFF: u32 = 1;
const TREE: u32 = 2;
const GRASSES: u32 = 3;
const BONFIRE: u32 = 4;
const PEOPLE: u32 = 5;
const CROW: u32 = 6;
const SPIRE: u32 = 7;
const PLANTS: u32 = 8;

// * indexes into OPTIONS
const COMPANY: usize = 0;
const WIND: usize = 1;
const BONFIRE_SIZE: usize = 2;
const AIR: usize = 3;

// * the meadow's unit as a share of the scene's: smaller blades, more of them
const GRASS_SCALE: f32 = 0.55;

static OPTIONS: [SceneOption; 4] = [
    // * who sits at the fire besides the knight; "Trio" is both
    SceneOption {
        id: "company",
        name: "Company",
        choices: &["Solo", "Siegmeyer", "Solaire", "Trio"],
        default: 3,
    },
    SceneOption {
        id: "wind",
        name: "Wind",
        choices: &["Breeze", "Gusty", "Still"],
        default: 0,
    },
    SceneOption {
        id: "bonfire",
        name: "Bonfire",
        choices: &["Blazing", "Low", "Embers"],
        default: 0,
    },
    SceneOption {
        id: "air",
        name: "Air",
        choices: &["Misty", "Clear"],
        default: 0,
    },
];

#[derive(Default)]
pub struct FirelinkShrine {
    state: State,
}

#[derive(Default)]
struct State {
    // * width, height, objects, snow: what the still layers depend on
    key: Option<(i32, i32, u32, bool)>,
    stage: Stage,
    clouds: sky::Clouds,
    meadow: Meadow,
    // * pixels of the big tree; grass must not cover them
    trunk: Vec<usize>,
    // * hanging ivy: x, y, length
    vines: Vec<(f32, f32, f32)>,
    // * leaf clumps on the big tree, painted every frame so the wind moves them
    boughs: Vec<(f32, f32)>,
    // * how many lit pixels (bodies, rims) belong to things that never move
    still: (usize, usize),
}

// * where everything is, worked out from the picture size
struct Place {
    width: f32,
    height: f32,
    unit: f32,
    ground: i32,
    fire: (f32, f32),
    well: (f32, f32),
}

impl Place {
    fn new(columns: i32, rows: i32) -> Place {
        let (width, height) = (columns.max(1) as f32, rows.max(1) as f32);
        let at = |(across, down): (f32, f32)| (width * across, height * down);
        Place {
            width,
            height,
            unit: height / 180.0,
            ground: (height * layout::GROUND) as i32,
            fire: at(layout::BONFIRE),
            well: at(layout::WELL),
        }
    }

    fn at(&self, (across, down): (f32, f32)) -> (f32, f32) {
        (self.width * across, self.height * down)
    }

    // * distance from the fire, as a share of the hollow round it
    fn reach(&self, x: f32, y: f32) -> f32 {
        let (radius_x, radius_y) = (150.0 * self.unit, 54.0 * self.unit);
        (((x - self.fire.0) / radius_x).powi(2) + ((y - self.fire.1) / radius_y).powi(2)).sqrt()
    }

    // * how much grass grows here, 0-1: bare round the fire and at the well
    fn lush(&self, x: f32, y: f32) -> f32 {
        let unit = self.unit;
        let far = |center: (f32, f32), radius: (f32, f32)| {
            (((x - center.0) / radius.0).powi(2) + ((y - center.1) / radius.1).powi(2)).sqrt()
        };
        let ring = smooth(
            0.82,
            1.3,
            far((self.fire.0, self.fire.1 + 2.0 * unit), (54.0 * unit, 15.0 * unit)),
        );
        let stone = smooth(
            0.85,
            1.15,
            far((self.well.0, self.well.1 - 6.0 * unit), (20.0 * unit, 17.0 * unit)),
        );
        ring.min(stone)
    }

    // * how thick the blades grow here, 0-1; none on the ledge, the ring stones or the steps
    fn rooted(&self, x: f32, y: f32) -> f32 {
        let (unit, width, height) = (self.unit, self.width, self.height);
        let (left, right, top) = layout::LEDGE;
        if (left * width..right * width).contains(&x)
            && (top * height - 3.0 * unit..top * height + 15.0 * unit).contains(&y)
        {
            return 0.0;
        }
        // no blades on the ring stones or just in front of them
        let on_stone = |y: f32| {
            layout::RINGS.iter().any(|&(radius_x, radius_y)| {
                let (dx, dy) = (
                    (x - self.fire.0) / (radius_x * unit),
                    (y - self.fire.1) / (radius_y * unit),
                );
                let distance = dx.hypot(dy).max(0.01);
                let steep = (dx / (radius_x * unit)).hypot(dy / (radius_y * unit)) / distance;
                (distance - 1.0).abs() < 4.0 * unit * steep
            })
        };
        if on_stone(y) || on_stone(y - 6.0 * unit) {
            return 0.0;
        }
        // the steps under the door
        let door = layout::HOLES[layout::DOOR];
        if (x - door.0 * width).abs() < door.2 * height * 3.0 && (0.542 * height..0.63 * height).contains(&y) {
            return 0.0;
        }
        // short grass over the open middle; long at the sides, at the foot of the wall and at the front
        let foot = 1.0 - smooth(2.0 * unit, 24.0 * unit, y - self.ground as f32);
        let side = smooth(0.17, 0.44, (x / width - 0.5).abs());
        let front = smooth(0.80, 1.0, y / height);
        let rough = (0.10 + 0.3 * foot + 0.34 * side + 0.44 * front).min(1.0);
        self.lush(x, y) * rough
    }

    fn hearth(&self) -> Hearth {
        Hearth {
            x: self.fire.0,
            y: self.fire.1,
            radius_x: 150.0 * self.unit,
            radius_y: 54.0 * self.unit,
        }
    }

    // * figures grow toward the viewer; size follows the picture height, or the width in a narrow window
    fn scale_at(&self, y: f32) -> f32 {
        let near = ((y - self.ground as f32) / (self.height - self.ground as f32).max(1.0)).clamp(0.0, 1.0);
        let fit = self.unit.min(self.width / 300.0);
        (fit * (0.40 + 0.36 * near)).max(0.5)
    }

    // * the size of a person standing at this row
    fn person_at(&self, y: f32) -> f32 {
        self.scale_at(y) * layout::PEOPLE_SIZE
    }

    // * one of the three places at the fire, in canvas pixels
    fn seat(&self, i: usize) -> (f32, f32) {
        let (dx, dy) = layout::SEATS[i];
        let size = self.person_at(self.fire.1);
        (self.fire.0 + dx * size, self.fire.1 + dy * self.unit)
    }
}

// * someone in the picture: figure, position, facing, and half the width of their shadow
struct Standing {
    figure: Figure,
    at: (f32, f32),
    scale: f32,
    flip: bool,
    half: f32,
    // * lit by the fire
    warm: bool,
}

// * everybody in the scene right now, back to front
fn company(place: &Place, env: &Env, wind: &Wind, pick: usize) -> Vec<Standing> {
    let (time, unit) = (env.time, place.unit);
    let mut all = Vec::new();
    let mut add = |figure: Figure, at: (f32, f32), scale: f32, flip: bool, wide: f32, warm: bool| {
        all.push(Standing {
            figure,
            at,
            scale,
            flip,
            half: wide * scale,
            warm,
        });
    };
    let gust = |x: f32| wind.at(x, 0.0).clamp(0.0, 1.4);

    // the ones away from the fire
    let watch = place.at((layout::HOLES[layout::WATCH].0, layout::HOLES[layout::WATCH].3));
    add(cast::serpent(time), watch, place.scale_at(watch.1), false, 13.0, false);
    let ledge = place.at((layout::CRESTFALLEN, layout::LEDGE.2));
    let ledge = (ledge.0, ledge.1 + 1.0 * unit);
    add(
        people::crestfallen(time),
        ledge,
        place.person_at(ledge.1),
        false,
        11.0,
        false,
    );

    // the ones at the fire
    let mut join = |figure: Figure, at: (f32, f32), flip: bool, wide: f32| {
        add(figure, at, place.person_at(at.1), flip, wide, true)
    };
    join(people::knight(time), place.seat(0), true, 13.0);
    if pick == 1 || pick == 3 {
        join(people::siegmeyer(time), place.seat(1), false, 14.0);
    }
    if pick == 2 || pick == 3 {
        let at = place.seat(2);
        join(people::solaire(time, gust(at.0)), at, false, 9.0);
    }
    all.sort_by(|first, second| first.at.1.total_cmp(&second.at.1));
    all
}

impl Scene for FirelinkShrine {
    fn name(&self) -> &'static str {
        "Firelink Shrine"
    }

    fn objects(&self) -> &'static [&'static str] {
        &[
            "Ruins", "Cliff", "Tree", "Grass", "Bonfire", "People", "Crow", "Spire", "Plants",
        ]
    }

    fn options(&self) -> &'static [SceneOption] {
        &OPTIONS
    }

    fn paint(&mut self, canvas: &mut Canvas, env: &Env, look: &Look) {
        let pick = |option: usize, most: usize| look.choice(option).min(most);
        let place = Place::new(canvas.width, canvas.height);
        let (unit, time) = (place.unit, env.time);
        let wind = Wind::new(env, [0.75, 1.5, 0.12][pick(WIND, 2)], canvas.width, unit);

        let state = &mut self.state;
        let now = (canvas.width, canvas.height, look.objects(), env.snowy());
        if state.key != Some(now) {
            build(state, &place, (canvas.width, canvas.height), env.snowy(), look);
            state.key = Some(now);
        }
        let State {
            stage,
            clouds,
            meadow,
            trunk,
            vines,
            boughs,
            still,
            ..
        } = &mut *state;

        let misty = pick(AIR, 1) == 0;
        backdrop(canvas, env, &place, clouds, stage, misty);

        let tint = |palette: Leaf| palette.map(|color| stage.tint(color));
        let snowy = env.snowy();
        let ivy = tint(if snowy { winter::FROST } else { IVY });
        for &(x, y, length) in vines.iter() {
            flora::vine(canvas, x, y, length, unit, wind.at(x, x), &ivy);
        }
        // the leaves left on the big tree lean with the gusts
        if look.shows(TREE) {
            let leaf = tint(if snowy { winter::FROST } else { MOSS });
            for (i, &(x, y)) in boughs.iter().enumerate() {
                let i = i as u32;
                let radius = (3.6 + 4.4 * random(i + 60)) * unit;
                let push = wind.at(x, i as f32 * 1.9) * 3.4 * unit;
                flora::foliage(
                    canvas,
                    (x + push, y + push * 0.3),
                    (radius * 1.2, radius * 0.8),
                    unit,
                    i + 3300,
                    &leaf,
                );
            }
        }
        // the candle on the window ledge
        if look.shows(RUINS) {
            let (across, _, _, foot) = layout::HOLES[layout::CANDLE];
            let (flick, lean) = cast::taper(time);
            let (center_x, center_y) = (across * place.width + lean * unit, foot * place.height - 2.0 * unit);
            light::glow(
                canvas,
                center_x,
                center_y,
                7.0 * unit * flick,
                Rgb(255, 196, 110),
                0.5,
                4.0,
            );
            canvas.ellipse(
                center_x,
                center_y,
                1.0 * unit,
                2.0 * unit * flick,
                Rgb(255, 228, 160),
                1.0,
            );
        }

        // grass and people from back to front, so everyone stands in the grass
        let blades = if snowy {
            [winter::STUBBLE; 3]
        } else {
            [GRASS, MOSS, STRAW]
        }
        .map(tint);
        let mut lit = Vec::new();
        let mut row = 0.0;
        let folk = if look.shows(PEOPLE) {
            company(&place, env, &wind, pick(COMPANY, 3))
        } else {
            Vec::new()
        };
        // put the trunk back after each pass, so blades rooted behind it do not cover it
        let mut bark = Vec::with_capacity(trunk.len());
        let mut grow = |canvas: &mut Canvas, rows: (f32, f32)| {
            bark.clear();
            bark.extend(trunk.iter().map(|&i| canvas.pixels[i]));
            meadow.paint(canvas, &wind, &blades, rows);
            for (&i, &color) in trunk.iter().zip(&bark) {
                canvas.pixels[i] = color;
            }
        };
        for who in folk {
            grow(canvas, (row, who.at.1));
            row = who.at.1;
            if who.at.1 > place.ground as f32 {
                light::contact(canvas, who.at.0, who.at.1, who.half * 1.3, unit);
            }
            let rim = if who.at.0 < place.fire.0 { 1 } else { -1 };
            let drawn = stage.place(
                canvas,
                &who.figure,
                who.at,
                who.scale,
                who.flip,
                if who.warm { rim } else { 0 },
            );
            if who.warm {
                lit.push((drawn, who));
            }
        }
        grow(canvas, (row, f32::MAX));

        if look.shows(CROW) && look.shows(TREE) {
            let perch = place.at(layout::PERCH);
            let perch = (perch.0, perch.1 + 0.4 * unit);
            let scale = (unit * 0.62).max(0.5);
            // with no tower there is no nest to fly to
            let errand = if look.shows(SPIRE) {
                cast::errand(time)
            } else {
                cast::Errand::Perched
            };
            match errand {
                cast::Errand::Perched => {
                    stage.place(canvas, &raven(), perch, scale, noise(time * 0.1, 90) > 0.4, 0);
                }
                // beside the eggs, dipping its head now and then
                cast::Errand::Nesting => {
                    let (x, y) = scenery::nest_rim(&place);
                    let dip = if (time * 0.7).fract() < 0.18 { unit } else { 0.0 };
                    stage.place(canvas, &raven(), (x + 8.0 * unit, y + dip), scale, true, 0);
                }
                cast::Errand::Flying { along, home } => {
                    let (x, y) = scenery::nest_rim(&place);
                    let to = (x + 8.0 * unit, y);
                    // an arc that climbs above both ends
                    let over = ((perch.0 + to.0) * 0.5, to.1 - 9.0 * unit);
                    let bend = |start: f32, middle: f32, end: f32| {
                        let remaining = 1.0 - along;
                        remaining * remaining * start + 2.0 * remaining * along * middle + along * along * end
                    };
                    let at = (bend(perch.0, over.0, to.0), bend(perch.1, over.1, to.1));
                    stage.place(canvas, &cast::raven_flying(time), at, scale, home, 0);
                }
            }
        }

        if look.shows(BONFIRE) {
            let heat = [1.0, 0.55, 0.0][pick(BONFIRE_SIZE, 2)] * fire::damp(env);
            stage.props.bodies.truncate(still.0);
            stage.props.rims.truncate(still.1);
            stage.props.actors.clear();
            for (drawn, who) in lit {
                // a blade of grass in front of a boot keeps its own color
                let mut last = (Rgb::BLACK, stage.tint(Rgb::BLACK));
                let body: Vec<_> = drawn
                    .body
                    .into_iter()
                    .filter(|&(x, y, color)| {
                        if color != last.0 {
                            last = (color, stage.tint(color));
                        }
                        canvas.get(x, y) == last.1
                    })
                    .collect();
                let actor = Actor {
                    center_x: who.at.0,
                    base: who.at.1,
                    half: who.half,
                };
                stage.props.add(Drawn { body, ..drawn }, actor);
            }
            let flicker = 0.88 + 0.24 * noise(time * 5.0, 61);
            let power = (0.32 + 0.6 * env.night()) * flicker * (0.3 + 0.7 * heat);
            stage.firelight(canvas, env, &place.hearth(), unit, power);
            // the heap and its flames; its unit is one canvas pixel at 360 rows
            bonfire::paint(
                canvas,
                place.fire,
                place.unit.min(place.width / 300.0) * 0.58,
                time,
                heat,
                |color| stage.tint(color),
            );
            let rising = Fire {
                x: place.fire.0,
                y: place.fire.1,
                unit: unit * 0.5,
                heat,
            };
            rising.sparks(canvas, env);
            rising.smoke(canvas, env);
        }

        if misty {
            // mist lying in the hollow
            let color = env.lit(Rgb(146, 186, 200));
            light::fog_band(
                canvas,
                place.ground + (20.0 * unit) as i32,
                (26.0 * unit) as i32,
                color,
                time * 1.6,
                0.22,
                unit,
                None,
            );
        }
        sky::motes(canvas, env, place.width, place.height, unit, time);
        if look.shows(PLANTS) {
            if env.snowy() {
                flora::foreground_in(canvas, env, unit, time, winter::RIMED);
            } else {
                flora::foreground(canvas, env, unit, time);
            }
        }
        stage.vignette(canvas);
        light::undither(canvas);
    }
}

const STRAW: Leaf = [Rgb(40, 58, 30), Rgb(78, 94, 38), Rgb(124, 134, 56), Rgb(178, 174, 90)];

#[allow(clippy::too_many_arguments)]
fn backdrop(canvas: &mut Canvas, env: &Env, place: &Place, clouds: &mut sky::Clouds, stage: &mut Stage, misty: bool) {
    let (height, unit, time) = (place.height, place.unit, env.time);
    let day = env.day * (1.0 - env.overcast * 0.6);
    // blue haze that far things fade into
    let haze = env.sky_low.lerp(Rgb(96, 150, 180).scale(env.light.min(1.0)), 0.5);
    let haze = if misty {
        haze.lerp(Rgb(70, 140, 180).scale(env.light.min(1.0)), 0.4)
    } else {
        haze
    };
    let top = env.sky_top.lerp(Rgb(16, 86, 146), 0.72 * day);
    let low = env.sky_low.lerp(Rgb(150, 216, 236), 0.6 * day);
    sky::sky_with(canvas, top, low, place.ground);
    sky::stars(canvas, env, place.ground);
    let arc = (height * 0.4) as i32;
    sky::celestial(canvas, env, arc);
    clouds.scroll(canvas.width, canvas.height, (height * 0.42) as i32, time);
    clouds.paint(canvas, env);
    sky::shine_through(canvas, env, arc);
    stage.show(canvas, env, haze, misty as usize);
    let near = Some(stage.mask());
    light::fog_band(
        canvas,
        (height * 0.40) as i32,
        (height * 0.11) as i32,
        haze,
        time,
        if misty { 0.44 } else { 0.18 },
        unit,
        near,
    );
    // shafts of light through the big tree
    light::rays(canvas, env, place.ground, unit, if misty { 1.3 } else { 1.0 });
}

fn build(state: &mut State, place: &Place, (width, height): (i32, i32), snowy: bool, look: &Look) {
    let unit = place.unit;
    let mut stage = Stage::new(width, height, 0.62);
    let props = light::Props::default();
    state.vines.clear();
    state.boughs.clear();
    // * what the big tree returns: leaf clumps and hanging strands
    let mut boughs: scenery::Leafy = Vec::new();
    let mut hung: scenery::Hanging = Vec::new();

    // * one layer per depth; the farther away, the more haze in front of it
    // the elder tree is the farthest
    if look.shows(TREE) {
        stage.layer(
            false,
            |_| 0.20,
            |canvas| winter::capped(canvas, unit, snowy, |canvas| scenery::elder(canvas, place)),
        );
    }
    // the cliff stands in front of it
    if look.shows(CLIFF) {
        stage.layer(
            false,
            |_| 0.12,
            |canvas| winter::capped(canvas, unit, snowy, |canvas| scenery::cliff(canvas, place)),
        );
    }
    if look.shows(SPIRE) {
        stage.layer(
            false,
            |_| 0.34,
            |canvas| winter::capped(canvas, unit, snowy, |canvas| scenery::spire(canvas, place)),
        );
        // the nest gets its own layer, so the haze on the tower does not wash it out
        stage.layer(false, |_| 0.03, |canvas| scenery::nest(canvas, place));
    }
    if look.shows(TREE) {
        stage.layer(
            false,
            |_| 0.20,
            |canvas| winter::capped(canvas, unit, snowy, |canvas| scenery::snag(canvas, place)),
        );
    }
    if look.shows(RUINS) {
        stage.layer(
            false,
            |_| 0.07,
            |canvas| winter::capped(canvas, unit, snowy, |canvas| scenery::ruins(canvas, place)),
        );
        for i in 0..(place.width / (24.0 * unit)) as u32 {
            let x = random(i + 800) * place.width;
            let top = scenery::crest(place, x as i32) as f32;
            let window = scenery::hole(place, layout::WATCH);
            if top < place.ground as f32 - 6.0 * unit && (x - window.x).abs() > window.half + 2.0 * unit {
                state
                    .vines
                    .push((x, top, (4.0 + 15.0 * random(i + 801).powi(2)) * unit));
            }
        }
    }
    stage.layer(
        true,
        |_| 0.0,
        |canvas| {
            scenery::turf(canvas, place, snowy);
            if look.shows(RUINS) {
                winter::capped(canvas, unit, snowy, |canvas| scenery::steps(canvas, place));
                winter::capped(canvas, unit, snowy, |canvas| scenery::ledge(canvas, place));
            }
            winter::capped(canvas, unit, snowy, |canvas| scenery::well(canvas, place));
            // boulders: across, down, radius in units
            for (across, down, radius) in [
                (0.60f32, 0.70f32, 9.0f32),
                (0.165, 0.665, 7.0),
                (0.525, 0.625, 5.5),
                (0.95, 0.73, 11.0),
            ] {
                let (x, y) = place.at((across, down));
                winter::capped(canvas, unit, snowy, |canvas| {
                    stone::boulder(
                        canvas,
                        x,
                        y,
                        radius * unit,
                        radius * 0.52 * unit,
                        unit,
                        (across * 1000.0) as u32,
                    )
                });
            }
            // loose stones in the grass, away from the fire
            for i in 0..11u32 {
                let (x, y) = place.at((0.1 + 0.85 * random(i + 460), 0.60 + 0.34 * random(i + 470)));
                if place.reach(x, y) > 0.42 {
                    winter::capped(canvas, unit, snowy, |canvas| {
                        stone::pebble(canvas, x, y, (2.4 + 3.4 * random(i + 480)) * unit, unit, i + 490)
                    });
                }
            }
            if look.shows(TREE) {
                winter::capped(canvas, unit, snowy, |canvas| {
                    let (leaves, strands) = scenery::oak(canvas, place);
                    boughs = leaves;
                    hung = strands;
                });
            }
            if look.shows(BONFIRE) {
                let (x, y) = place.fire;
                light::contact(canvas, x, y + 2.0 * unit, 21.0 * unit, unit * 2.0);
            }
            if look.shows(PEOPLE) {
                // the stone the knight leans on
                let (seat_x, seat_y) = place.seat(0);
                let size = place.person_at(seat_y);
                scenery::backstone(
                    canvas,
                    seat_x + 10.0 * size,
                    seat_y + 0.5 * unit,
                    9.0 * size,
                    7.0 * size,
                    unit,
                );
            }
        },
    );
    state.boughs = boughs;
    state.trunk = if look.shows(TREE) {
        let mut alone = light::blank(width, height);
        scenery::oak(&mut alone, place);
        (0..alone.pixels.len())
            .filter(|&i| alone.pixels[i] != light::HOLE)
            .collect()
    } else {
        Vec::new()
    };
    state.vines.extend(hung);
    state.still = (props.bodies.len(), props.rims.len());
    stage.props = props;
    stage.set_hearth(&place.hearth(), place.ground);
    state.stage = stage;
    state.meadow = if look.shows(GRASSES) {
        let cover = if snowy { 0.4 } else { 1.0 };
        Meadow::plant(width, height, place.ground, unit * GRASS_SCALE, |x, y| {
            place.rooted(x, y) * cover
        })
    } else {
        Meadow::default()
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::Weather;
    use crate::scenes::testing::{self, differ};

    fn shot(time: f32, visible: u32, options: [usize; 4]) -> Vec<Rgb> {
        testing::shot::<FirelinkShrine>(time, visible, &options)
    }

    #[test]
    fn no_part_of_the_elder_floats_loose() {
        for (width, height) in [(320, 180), (640, 360), (1280, 720)] {
            let place = Place::new(width, height);
            let mut canvas = light::blank(width, height);
            scenery::elder_wood(&mut canvas, &place);
            let mut left: std::collections::HashSet<i32> = (0..width * height)
                .filter(|&i| canvas.pixels[i as usize] != light::HOLE)
                .collect();
            // the size of every connected piece, diagonals included
            let mut pieces = Vec::new();
            while let Some(&start) = left.iter().next() {
                left.remove(&start);
                let (mut open, mut size) = (vec![start], 0);
                // a piece that runs off the picture may be joined out of sight
                let mut off = false;
                while let Some(i) = open.pop() {
                    size += 1;
                    off |= i < width || i % width == 0 || i % width == width - 1;
                    for (dx, dy) in (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (dx, dy))) {
                        let (x, y) = (i % width + dx, i / width + dy);
                        if (0..width).contains(&x) && (0..height).contains(&y) && left.remove(&(y * width + x)) {
                            open.push(y * width + x);
                        }
                    }
                }
                if !off || size > 1000 {
                    pieces.push(size);
                }
            }
            pieces.sort_unstable_by(|first, second| second.cmp(first));
            // one piece of wood: no branch may hang in the air
            assert!(
                pieces[1..].iter().all(|&piece| piece <= 8),
                "{width}x{height}: pieces of {pieces:?}"
            );
        }
    }

    #[test]
    fn the_grass_moves() {
        let only = 1 << GRASSES;
        let (earlier, later) = (shot(1.0, only, [0; 4]), shot(2.0, only, [0; 4]));
        // the open meadow, away from the sky and from the plants in front
        let field = 320 * 105..320 * 125;
        let moved = differ(&earlier[field.clone()], &later[field]);
        assert!(moved > 300, "only {moved} pixels changed");
    }

    #[test]
    fn the_company_is_who_the_option_says() {
        let only = 1 << PEOPLE;
        let shots: Vec<_> = (0..4).map(|choice| shot(1.0, only, [choice, 0, 0, 1])).collect();
        // every choice of company looks different
        for (i, one) in shots.iter().enumerate() {
            for other in &shots[i + 1..] {
                assert!(differ(one, other) > 80, "two choices of company look the same");
            }
        }
        // the trio covers more of the picture than either pair
        let drawn = |pixels: &Vec<Rgb>| differ(pixels, &shot(1.0, 0, [0, 0, 0, 1]));
        assert!(drawn(&shots[3]) > drawn(&shots[1]).max(drawn(&shots[2])));
    }

    // * the still layers are cached; they once kept the haze of the previous air setting
    #[test]
    fn a_change_of_air_shows_at_once() {
        let env = Env::new(13.0, 1.0, Weather::Clear);
        let (mut scene, mut canvas) = (FirelinkShrine::default(), Canvas::default());
        canvas.resize(320, 180);
        for air in [0, 1] {
            scene.paint(&mut canvas, &env, &Look::new(u32::MAX, &[3, 0, 0, air]));
        }
        assert!(canvas.pixels == shot(1.0, u32::MAX, [3, 0, 0, 1]));
    }

    #[test]
    fn the_raven_goes_to_the_nest_and_comes_back() {
        use cast::Errand;
        let round: Vec<Errand> = (0..800).map(|i| cast::errand(i as f32 * 0.1)).collect();
        assert!(round.contains(&Errand::Perched) && round.contains(&Errand::Nesting));
        // it never jumps: each flight starts where it sat and ends where it sits next
        let along = |errand: &Errand| match *errand {
            Errand::Perched => 0.0,
            Errand::Nesting => 1.0,
            Errand::Flying { along, .. } => along,
        };
        for pair in round.windows(2) {
            assert!((along(&pair[0]) - along(&pair[1])).abs() < 0.1, "{pair:?}");
        }
    }

    #[test]
    fn everybody_keeps_inside_the_picture() {
        for (width, height) in [(320, 180), (640, 360), (1280, 400), (400, 900)] {
            let place = Place::new(width, height);
            let mut spots = vec![
                place.at((layout::CRESTFALLEN, layout::LEDGE.2)),
                place.at(layout::PERCH),
            ];
            spots.extend((0..layout::SEATS.len()).map(|i| place.seat(i)));
            for (x, y) in spots {
                let margin = 26.0 * place.person_at(y);
                assert!(
                    x > margin && x < place.width - margin,
                    "someone is off the side at {width}x{height}"
                );
                assert!(
                    y > 0.0 && y < place.height,
                    "someone is off the top or bottom at {width}x{height}"
                );
            }
        }
    }

    #[test]
    fn the_fire_lights_the_people_round_it() {
        let all = u32::MAX;
        let night = |bonfire: usize| {
            let mut canvas = Canvas::default();
            canvas.resize(320, 180);
            let env = Env::new(23.0, 4.0, Weather::Clear);
            FirelinkShrine::default().paint(&mut canvas, &env, &Look::new(all, &[3, 2, bonfire, 1]));
            canvas.pixels
        };
        // embers leave the scene darker than a blaze
        let bright = |pixels: &[Rgb]| pixels.iter().map(|color| color.luma() as u32).sum::<u32>();
        assert!(bright(&night(0)) > bright(&night(2)) * 11 / 10);
    }
}
