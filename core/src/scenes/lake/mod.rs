// * the lake scene: still layers are painted once, the water mirrors what is above it every frame
use super::{Look, Scene, SceneOption};
use crate::canvas::Canvas;
use crate::env::Env;
use crate::kit::boats;
use crate::kit::cast;
use crate::kit::fauna;
use crate::kit::figure::Drawn;
use crate::kit::fire::{self, Fire};
use crate::kit::flora::{self, GRASS, Leaf, MOSS};
use crate::kit::grass::Meadow;
use crate::kit::light::{self, Actor, Hearth, Stage};
use crate::kit::pose::{beat, mix};
use crate::kit::props;
use crate::kit::sky;
use crate::kit::water::{self, Afloat, Surface, Wet};
use crate::kit::wind::Wind;
use crate::kit::winter;
use crate::util::{Rgb, noise, random, smooth};
use std::f32::consts::PI;

mod layout;
mod life;
mod shore;

const MOUNTAINS: u32 = 0;
const FOREST: u32 = 1;
const CABIN: u32 = 2;
const PIER: u32 = 3;
const BOAT: u32 = 4;
const PEOPLE: u32 = 5;
const CAMPFIRE: u32 = 6;
const BIRDS: u32 = 7;
const PLANTS: u32 = 8;

// * the options, by their place in OPTIONS
const ANGLER: usize = 0;
const WIND: usize = 1;
const CAMPFIRE_SIZE: usize = 2;
const AIR: usize = 3;

// * grass size, as a share of the scene's unit
const GRASS_SCALE: f32 = 0.6;
// * campfire size, as a share of the scene's unit
const FIRE_SCALE: f32 = 0.36;
// * boats are drawn this much larger than the people, birds this much smaller
const BOAT_SCALE: f32 = 1.45;
const BIRD_SCALE: f32 = 0.7;

static OPTIONS: [SceneOption; 4] = [
    SceneOption {
        id: "angler",
        name: "Angler",
        choices: &["Pier", "Boat", "Away"],
        default: 0,
    },
    SceneOption {
        id: "wind",
        name: "Wind",
        choices: &["Breeze", "Gusty", "Still"],
        default: 0,
    },
    SceneOption {
        id: "campfire",
        name: "Campfire",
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

const REED: Leaf = [Rgb(30, 52, 34), Rgb(62, 92, 44), Rgb(104, 132, 58), Rgb(160, 172, 84)];
const STRAW: Leaf = [Rgb(40, 58, 30), Rgb(78, 94, 38), Rgb(124, 134, 56), Rgb(178, 174, 90)];
const BULRUSH: [Rgb; 2] = [Rgb(54, 34, 24), Rgb(98, 62, 38)];

#[derive(Default)]
pub struct Lake {
    state: State,
}

#[derive(Default)]
struct State {
    // * size, objects and snow: what the still layers depend on
    key: Option<(i32, i32, u32, bool)>,
    // * the far shore and the spit; its mask marks the spit and what stands on it
    far: Stage,
    bank: Stage,
    clouds: sky::Clouds,
    meadow: Meadow,
    reeds: life::Reeds,
    // * the row where the near bank begins, for every column
    edge: Vec<i32>,
    // * the picture above the water, kept while the water is painted from it
    above: Vec<Rgb>,
    // * how many lit pixels (bodies, rims) belong to things that never move
    still: (usize, usize),
}

// * where everything is, worked out from the size of the picture
pub struct Place {
    width: f32,
    height: f32,
    // * pixels per unit: from the height, or from the width where that is tighter
    unit: f32,
    // * the far waterline, and the waterline of the spit
    shore: i32,
    point: i32,
    // * the row the cabin stands on
    floor: f32,
    // * the middle of the cabin
    cabin: f32,
    fire: (f32, f32),
}

impl Place {
    fn new(width: i32, height: i32) -> Place {
        let (width, height) = (width.max(1) as f32, height.max(1) as f32);
        let unit = (height / 180.0).min(width / 260.0);
        let point = (height * layout::POINT) as i32;
        Place {
            width,
            height,
            unit,
            shore: (height * layout::SHORE) as i32,
            point,
            floor: point as f32 - layout::RISE * unit,
            cabin: width * layout::CABIN,
            fire: (width * layout::CAMPFIRE.0, height * layout::CAMPFIRE.1),
        }
    }

    // * the top of the spit at this column; None past its tip
    fn spit(&self, x: f32) -> Option<f32> {
        let along = (x - self.cabin) / self.unit;
        if along >= layout::TIP {
            return None;
        }
        let rise =
            layout::RISE * smooth(layout::TIP, layout::TIP - 26.0, along) * (0.86 + 0.28 * noise(along / 9.0, 310));
        Some(self.point as f32 - rise * self.unit)
    }

    // * the row where the near bank begins at this column, with a ragged edge
    fn bank(&self, x: f32) -> f32 {
        let across = (x / self.width).clamp(0.0, 1.0);
        let at = layout::BANK
            .windows(2)
            .find(|pair| across <= pair[1].0)
            .unwrap_or(&layout::BANK[4..]);
        let row = at[0].1 + (at[1].1 - at[0].1) * smooth(at[0].0, at[1].0, across);
        let nibble = (noise(x / (11.0 * self.unit), 311) - 0.5) * 3.0 + (noise(x / (3.0 * self.unit), 312) - 0.5);
        self.height * row + nibble * self.unit
    }

    // * how near a row of the water is: 0 at the far shore, 1 at the bottom of the picture
    fn depth(&self, y: f32) -> f32 {
        ((y - self.shore as f32) / (self.height - self.shore as f32).max(1.0)).clamp(0.0, 1.0)
    }

    // * the size of a figure standing at this row, in pixels per figure unit
    fn scale_at(&self, y: f32) -> f32 {
        self.unit * (0.36 + 0.5 * self.depth(y))
    }

    // * how much grass grows here, 0-1: none around the fire, under the tent or under the log
    fn lush(&self, x: f32, y: f32) -> f32 {
        let unit = self.unit;
        let far = |center: (f32, f32), radius: (f32, f32)| {
            (((x - center.0) / radius.0).powi(2) + ((y - center.1) / radius.1).powi(2)).sqrt()
        };
        let fire = smooth(
            0.8,
            1.25,
            far((self.fire.0, self.fire.1 + unit), (30.0 * unit, 8.5 * unit)),
        );
        let log = smooth(
            0.9,
            1.1,
            far(
                (
                    self.fire.0 + layout::LOG.0 * unit,
                    self.fire.1 + (layout::LOG.1 - 3.0) * unit,
                ),
                (15.0 * unit, 5.0 * unit),
            ),
        );
        let (tent_x, tent_y) = (self.fire.0 + layout::TENT.0 * unit, self.fire.1 - layout::TENT.1 * unit);
        let tent = (tent_x - 14.0 * unit..tent_x + 37.0 * unit).contains(&x) && y < tent_y + unit;
        if tent { 0.0 } else { fire.min(log) }
    }

    fn hearth(&self) -> Hearth {
        Hearth {
            x: self.fire.0,
            y: self.fire.1,
            radius_x: 66.0 * self.unit,
            radius_y: 22.0 * self.unit,
        }
    }
}

// * the angler with rod, line and float; `seat` is where they sit, `line` the water row under them
fn angler(canvas: &mut Canvas, afloat: &Afloat, seat: (f32, f32), line: i32, scale: f32) {
    let (time, unit) = (afloat.time, afloat.unit);
    // a bite about every half minute: the float goes under and the rod comes up
    let strike = beat(time, 29.0, 0.7, 4.0);
    let (figure, hand) = cast::angler(time, strike);
    // the feet hang 8 units below the seat
    let base = (seat.0, seat.1 + 8.0 * scale);
    afloat.set_on(canvas, &figure, base, line, scale, false);
    let hand = (base.0 + hand.0 * scale, base.1 + hand.1 * scale);
    let reach = mix((27.0, -15.0), (14.0, -28.0), strike);
    let tip = (hand.0 + reach.0 * scale, hand.1 + reach.1 * scale);
    canvas.line(
        hand.0,
        hand.1,
        tip.0,
        tip.1,
        0.4,
        0.4,
        afloat.stage.tint(Rgb(74, 52, 34)),
    );
    let float = (
        seat.0 + 44.0 * scale,
        line as f32 + 7.0 * unit + (time * 1.3).sin() * 0.4 * unit,
    );
    props::rope(
        canvas,
        tip,
        float,
        3.0 * unit * (1.0 - strike),
        afloat.stage.tint(Rgb(214, 222, 228)),
        0.55,
    );
    let dip = beat(time, 29.0, 0.3, 4.6);
    if afloat.wet.at(float.0 as i32, float.1 as i32) {
        let size = (0.9 * unit).max(1.0) as i32;
        let (x, y) = (float.0 as i32, float.1 as i32);
        if dip < 0.5 {
            canvas.rect(x, y - size, x + size, y, afloat.stage.tint(Rgb(214, 60, 48)));
        }
        canvas.rect(x, y, x + size, y + size.min(2), afloat.stage.tint(Rgb(236, 236, 226)));
    }
    if strike > 0.02 {
        water::ring(
            canvas,
            afloat.wet,
            float,
            (2.0 + 6.0 * strike) * unit,
            0.6 * strike,
            afloat.look,
        );
    }
}

impl Scene for Lake {
    fn name(&self) -> &'static str {
        "Lake"
    }

    fn objects(&self) -> &'static [&'static str] {
        &[
            "Mountains",
            "Forest",
            "Cabin",
            "Pier",
            "Boat",
            "People",
            "Campfire",
            "Birds",
            "Plants",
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
        let snowy = env.snowy();

        let state = &mut self.state;
        let now = (canvas.width, canvas.height, look.objects(), snowy);
        if state.key != Some(now) {
            build(state, &place, (canvas.width, canvas.height), snowy, look);
            state.key = Some(now);
        }
        let State {
            far,
            bank,
            clouds,
            meadow,
            reeds,
            edge,
            above,
            still,
            ..
        } = &mut *state;

        // the sky, and the far shore under it
        let misty = pick(AIR, 1) == 0;
        let day = env.day * (1.0 - env.overcast * 0.6);
        let shade = env.light.min(1.0);
        let haze = env.sky_low.lerp(Rgb(110, 160, 186).scale(shade), 0.5);
        let haze = if misty {
            haze.lerp(Rgb(150, 190, 204).scale(shade), 0.35)
        } else {
            haze
        };
        let top = env.sky_top.lerp(Rgb(22, 92, 156), 0.66 * day);
        let low = env.sky_low.lerp(Rgb(166, 220, 232), 0.56 * day);
        sky::sky_with(canvas, top, low, place.shore);
        sky::stars(canvas, env, place.shore);
        sky::celestial(canvas, env, place.shore);
        clouds.scroll(canvas.width, canvas.height, (place.height * 0.36) as i32, time);
        clouds.paint(canvas, env);
        sky::shine_through(canvas, env, place.shore);
        far.show(canvas, env, haze, misty as usize);

        // the lamps come on at dusk; lit before the water is painted, so it mirrors them
        let dusk = smooth(0.35, 0.7, env.night());
        let lamp = Rgb(255, 200, 108);
        let flicker = 0.9 + 0.2 * noise(time * 4.0, 62);
        if dusk > 0.0 && look.shows(CABIN) {
            let (x0, y0, x1, y1) = place.window();
            let (middle_x, middle_y) = ((x0 + x1) / 2, (y0 + y1) / 2);
            let bar = (0.45 * unit) as i32;
            for y in y0..=y1 {
                for x in x0..=x1 {
                    if (x - middle_x).abs() > bar && (y - middle_y).abs() > bar {
                        let warm = lamp.lerp(Rgb(236, 138, 62), (y - y0) as f32 / (y1 - y0).max(1) as f32);
                        canvas.blend(x, y, warm, dusk * flicker.min(1.0));
                    }
                }
            }
            light::glow(
                canvas,
                middle_x as f32,
                middle_y as f32,
                15.0 * unit,
                lamp,
                0.3 * dusk * flicker,
                4.0,
            );
        }
        if dusk > 0.0 && look.shows(PIER) {
            let (x, y) = place.lantern();
            let half = (0.9 * unit).max(0.5);
            canvas.rect(
                (x - half).round() as i32,
                (y - 0.9 * unit) as i32,
                (x + half).round().max(x.round() + 1.0) as i32,
                (y + unit).ceil() as i32,
                Rgb(255, 232, 160).lerp(lamp, 1.0 - dusk),
            );
            light::glow(canvas, x, y, 11.0 * unit, lamp, 0.36 * dusk * flicker, 4.0);
        }
        // mist along the far shore, behind the spit
        let thick = if misty { 0.42 } else { 0.16 };
        light::fog_band(
            canvas,
            place.shore - (2.0 * unit) as i32,
            (place.height * 0.07) as i32,
            haze,
            time,
            thick,
            unit,
            Some(far.mask()),
        );

        // the water, and the light on it
        let wet = Wet {
            width: canvas.width,
            unit,
            shore: place.shore,
            point: place.point,
            land: far.mask(),
            edge,
        };
        let surface = Surface {
            rough: (0.12 + 0.8 * wind.force).min(2.2),
            deep: far.tint(Rgb(20, 60, 78)),
            gleam: low.lerp(Rgb::WHITE, 0.3),
            shallow: far.tint(Rgb(96, 126, 98)),
        };
        water::paint(canvas, above, &wet, time, &surface);
        water::glitter(canvas, env, &wet, time);
        water::rain(canvas, env, &wet, &surface);
        if dusk > 0.0 && look.shows(PIER) {
            let (x, _) = place.lantern();
            water::streak(
                canvas,
                &wet,
                (x, place.point),
                34.0 * unit,
                unit,
                (lamp, 0.7 * dusk),
                time,
            );
        }

        // what lives on the water, far to near
        let afloat = Afloat {
            stage: far,
            wet: &wet,
            look: &surface,
            wash: None,
            unit,
            time,
        };
        if look.shows(PLANTS) && !snowy {
            life::lilies(canvas, &place, &wet, time, |color| far.tint(color));
        }
        // a fish jumps now and then and leaves rings
        let (jump, since) = ((time / 13.0) as u32, time.rem_euclid(13.0));
        if since < 3.2 {
            let at = (
                place.width * (0.3 + 0.6 * random(jump + 700)),
                place.height * (0.63 + 0.1 * random(jump + 701)),
            );
            if since < 0.5 {
                let arc = since / 0.5;
                let (x, y) = (at.0 + (arc - 0.5) * 9.0 * unit, at.1 - (arc * PI).sin() * 5.0 * unit);
                let long = (2.0 * unit).max(2.0) as i32;
                canvas.rect(
                    x as i32,
                    y as i32,
                    x as i32 + long,
                    y as i32 + 1 + (unit >= 2.0) as i32,
                    far.tint(Rgb(196, 208, 212)),
                );
            }
            for late in [0.0, 0.7] {
                let age = since - 0.3 - late;
                if age > 0.0 {
                    water::ring(
                        canvas,
                        &wet,
                        at,
                        (1.0 + age * 5.0) * unit,
                        (1.0 - age / 2.9).max(0.0) * 0.6,
                        &surface,
                    );
                }
            }
        }
        // the angler sits on the end of the pier or in the boat; with no pier, only the boat is left
        let fishing = look.shows(PEOPLE) && pick(ANGLER, 2) != 2;
        let rowed = fishing && look.shows(BOAT) && (pick(ANGLER, 2) == 1 || !look.shows(PIER));
        let (_, end, deck) = place.pier();
        if fishing && !rowed && look.shows(PIER) {
            angler(
                canvas,
                &afloat,
                (end - 3.0 * unit, deck),
                place.point,
                place.scale_at(place.point as f32) * 0.85,
            );
        }
        if look.shows(BIRDS) {
            ducks(canvas, &afloat, &place);
        }
        if look.shows(BOAT) {
            let rock = (time * 0.8).sin() * 0.03 * surface.rough.min(1.5);
            if rowed {
                let at = (
                    place.width * layout::ADRIFT.0 + (time * 0.05).sin() * 5.0 * unit,
                    place.height * layout::ADRIFT.1,
                );
                let scale = place.scale_at(at.1);
                let at = (at.0, at.1 + (time * 0.9).sin() * 0.4 * unit);
                angler(
                    canvas,
                    &afloat,
                    (at.0 - 3.0 * scale, at.1 - 9.5 * scale),
                    at.1 as i32,
                    scale,
                );
                afloat.set(canvas, &boats::skiff(rock), at, scale * BOAT_SCALE, false);
            } else {
                let at = (
                    place.cabin + layout::MOORING * unit,
                    place.point as f32 + 2.5 * unit + (time * 0.9).sin() * 0.4 * unit,
                );
                let scale = place.scale_at(at.1) * BOAT_SCALE;
                if look.shows(PIER) {
                    let post = (end - 2.0 * unit, deck - 2.6 * unit);
                    let cleat = (at.0 - 23.0 * scale, at.1 - 6.0 * scale);
                    props::rope(canvas, post, cleat, 2.5 * unit, far.tint(Rgb(168, 150, 110)), 0.9);
                }
                afloat.set(canvas, &boats::skiff(rock), at, scale, false);
            }
        }
        if look.shows(BIRDS) {
            let x = place.width * layout::HERON;
            let y = edge[(x as usize).min(edge.len() - 1)] as f32 - 2.4 * unit;
            afloat.set(canvas, &fauna::heron(time), (x, y), place.scale_at(y) * 0.9, false);
        }
        if look.shows(CABIN) {
            fire::chimney(canvas, env, place.chimney(), unit, wind.force);
        }
        if misty {
            // a thinner mist over the open water
            light::fog_band(
                canvas,
                (place.height * 0.66) as i32,
                (place.height * 0.05) as i32,
                haze,
                time * 1.4,
                0.17,
                unit,
                None,
            );
        }

        // the near bank, and everything on it
        bank.show(canvas, env, haze, 0);
        let tint = |palette: Leaf| palette.map(|color| bank.tint(color));
        if look.shows(PLANTS) {
            let leaf = tint(if snowy { winter::STUBBLE } else { REED });
            reeds.paint(canvas, &wind, &leaf, BULRUSH.map(|color| bank.tint(color)), unit);
        }
        let blades = if snowy {
            [winter::STUBBLE; 3]
        } else {
            [GRASS, MOSS, STRAW]
        }
        .map(tint);
        // the camper sits in the grass: blades behind them are painted first, the rest after
        let seat = (place.fire.0 - 20.0 * unit, place.fire.1 + 2.0 * unit);
        let scale = place.scale_at(seat.1);
        let mut camper: Option<Drawn> = None;
        if look.shows(PEOPLE) {
            meadow.paint(canvas, &wind, &blades, (0.0, seat.1));
            light::contact(canvas, seat.0, seat.1, 17.0 * scale, unit);
            camper = Some(bank.place(canvas, &cast::cooper(true), seat, scale, false, 1));
        }
        meadow.paint(
            canvas,
            &wind,
            &blades,
            (if camper.is_some() { seat.1 } else { 0.0 }, f32::MAX),
        );

        if look.shows(CAMPFIRE) {
            let heat = [1.0, 0.55, 0.0][pick(CAMPFIRE_SIZE, 2)] * fire::damp(env);
            bank.props.bodies.truncate(still.0);
            bank.props.rims.truncate(still.1);
            bank.props.actors.clear();
            if let Some(drawn) = camper {
                // skip the pixels that grass has covered, so they keep their own color
                let mut last = (Rgb::BLACK, bank.tint(Rgb::BLACK));
                let body: Vec<_> = drawn
                    .body
                    .into_iter()
                    .filter(|&(x, y, color)| {
                        if color != last.0 {
                            last = (color, bank.tint(color));
                        }
                        canvas.get(x, y) == last.1
                    })
                    .collect();
                let actor = Actor {
                    center_x: seat.0,
                    base: seat.1,
                    half: 13.0 * scale,
                };
                bank.props.add(Drawn { body, ..drawn }, actor);
            }
            let flicker = 0.88 + 0.24 * noise(time * 5.0, 61);
            let power = (0.32 + 0.6 * env.night()) * flicker * (0.3 + 0.7 * heat);
            bank.firelight(canvas, env, &place.hearth(), unit, power);
            let flame = Fire {
                x: place.fire.0,
                y: place.fire.1,
                unit: unit * FIRE_SCALE,
                heat,
            };
            flame.paint(canvas, env);
        }

        sky::motes(canvas, env, place.width, place.height, unit, time);
        if look.shows(PLANTS) {
            // ferns on the left only; the right is kept clear for the camp
            let leaf = if snowy { winter::RIMED } else { flora::FERN };
            flora::foreground_where(canvas, env, unit, time, leaf, |across| across < 0.5);
        }
        bank.vignette(canvas);
        light::undither(canvas);
    }
}

// * two ducks and three ducklings, swimming across the lake and back in single file
fn ducks(canvas: &mut Canvas, afloat: &Afloat, place: &Place) {
    let (from, to, row) = layout::DUCKS;
    let (time, unit) = (afloat.time, place.unit);
    let y = place.height * row;
    let scale = place.scale_at(y) * BIRD_SCALE;
    // seconds for there and back; each one follows where the leader was a moment ago
    let lap = 170.0;
    let pace = (to - from) * place.width * 2.0 / lap;
    for (i, gap) in [0.0f32, 12.0, 20.0, 25.5, 31.0].into_iter().enumerate().rev() {
        let phase = ((time - gap * scale / pace) / lap + 0.15).rem_euclid(1.0);
        let going = phase < 0.5;
        let along = smooth(0.0, 1.0, if going { phase * 2.0 } else { 2.0 - phase * 2.0 });
        let x = place.width * (from + (to - from) * along);
        let y = y + (time * 0.21 + i as f32 * 2.1).sin() * 1.5 * unit + (i % 2) as f32 * 1.2 * unit;
        let bob = (time * 2.3 + i as f32 * 1.7).sin() * 0.35;
        let figure = match i {
            0 => fauna::duck(true, bob),
            1 => fauna::duck(false, bob),
            _ => fauna::duckling(bob),
        };
        let heading = if going { 1.0 } else { -1.0 };
        let long = if i < 2 { 15.0 } else { 7.0 } * scale;
        water::wake(
            canvas,
            afloat.wet,
            (x - heading * 4.0 * scale, y),
            heading,
            long,
            time,
            afloat.look,
        );
        afloat.set(canvas, &figure, (x, y), scale, !going);
    }
}

fn build(state: &mut State, place: &Place, (width, height): (i32, i32), snowy: bool, look: &Look) {
    let unit = place.unit;
    state.edge = (0..width)
        .map(|x| (place.bank(x as f32) as i32).clamp(0, height))
        .collect();
    let edge = &state.edge;

    // * each depth is its own layer; the further away, the more haze in front of it
    let mut far = Stage::new(width, height, 0.0);
    if look.shows(MOUNTAINS) {
        far.layer(false, |_| 0.5, |canvas| shore::peaks(canvas, place, snowy));
        far.layer(
            false,
            |_| 0.38,
            |canvas| winter::capped(canvas, unit, snowy, |canvas| shore::foothills(canvas, place)),
        );
    }
    if look.shows(FOREST) {
        far.layer(
            false,
            |_| 0.3,
            |canvas| {
                winter::capped(canvas, unit, snowy, |canvas| {
                    shore::belt(canvas, place, (0.0, 1.0), (7.0, 15.0), 500)
                })
            },
        );
        // a wooded headland, nearer, on the right
        far.layer(
            false,
            |_| 0.17,
            |canvas| {
                winter::capped(canvas, unit, snowy, |canvas| {
                    shore::belt(canvas, place, (0.72, 1.03), (13.0, 26.0), 600)
                })
            },
        );
    }
    far.layer(false, |_| 0.22, |canvas| shore::strand(canvas, place));
    // the spit and what stands on it: marked as near, so the water can tell them from the far shore
    far.layer(
        true,
        |_| 0.03,
        |canvas| {
            winter::capped(canvas, unit, snowy, |canvas| shore::spit(canvas, place));
            if look.shows(FOREST) {
                winter::capped(canvas, unit, snowy, |canvas| shore::pines(canvas, place));
            }
            if look.shows(CABIN) {
                winter::capped(canvas, unit, snowy, |canvas| shore::cabin(canvas, place));
            }
            if look.shows(PIER) {
                winter::capped(canvas, unit, snowy, |canvas| shore::pier(canvas, place));
            }
        },
    );
    state.far = far;

    let mut bank = Stage::new(width, height, 0.6);
    let mut props = light::Props::default();
    bank.layer(
        true,
        |_| 0.0,
        |canvas| {
            shore::bank(canvas, place, edge, snowy);
            if look.shows(CAMPFIRE) {
                winter::capped(canvas, unit, snowy, |canvas| shore::tent(canvas, place));
                winter::capped(canvas, unit, snowy, |canvas| shore::camp(canvas, place));
                let (x, y) = place.fire;
                light::contact(canvas, x, y + unit, 10.0 * unit, unit);
                props::hearthstones(canvas, (x, y + unit), unit * 0.44, snowy);
                fire::ash(canvas, x, y, unit * FIRE_SCALE);
            }
        },
    );
    if look.shows(CAMPFIRE) {
        // the tent is lit by the fire: at night it gets its own colors back and its near edge glows
        let mut alone = light::blank(width, height);
        shore::tent(&mut alone, place);
        for y in 0..height {
            for x in 0..width {
                let color = alone.pixels[(y * width + x) as usize];
                if color != light::HOLE {
                    props.bodies.push((x, y, color));
                    if x > 0 && alone.pixels[(y * width + x - 1) as usize] == light::HOLE {
                        props.rims.push((x, y));
                    }
                }
            }
        }
    }
    state.still = (props.bodies.len(), props.rims.len());
    bank.props = props;
    let horizon = edge[(place.fire.0 as usize).min(edge.len() - 1)];
    bank.set_hearth(&place.hearth(), horizon);
    state.bank = bank;

    let first = edge.iter().copied().min().unwrap_or(height);
    (state.meadow, state.reeds) = if look.shows(PLANTS) {
        let cover = if snowy { 0.4 } else { 1.0 };
        let thick = |x: f32, y: f32| {
            // no grass in the shingle; short in the middle, long at the sides and at the front
            let column = (x.max(0.0) as usize).min(edge.len() - 1);
            let turf = smooth(3.0, 7.0, (y - edge[column] as f32) / unit);
            let side = smooth(0.2, 0.46, (x / place.width - 0.5).abs());
            let front = smooth(0.9, 1.0, y / place.height);
            turf * place.lush(x, y) * (0.22 + 0.4 * side + 0.5 * front).min(1.0) * cover
        };
        (
            Meadow::plant(width, height, first, unit * GRASS_SCALE, thick),
            life::Reeds::plant(place, edge),
        )
    } else {
        (Meadow::default(), life::Reeds::default())
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::Weather;
    use crate::scenes::testing::{self, differ};

    fn shot_in(env: &Env, visible: u32, options: [usize; 4], size: (i32, i32)) -> Vec<Rgb> {
        testing::shot_in::<Lake>(env, visible, &options, size)
    }

    fn shot(time: f32, visible: u32, options: [usize; 4]) -> Vec<Rgb> {
        testing::shot::<Lake>(time, visible, &options)
    }

    #[test]
    fn every_pixel_is_painted() {
        for size in [(320, 180), (640, 360), (160, 90), (400, 900), (1280, 400), (40, 24)] {
            for weather in Weather::ALL {
                for visible in [u32::MAX, 0] {
                    let pixels = shot_in(&Env::new(21.0, 3.0, weather), visible, [0; 4], size);
                    let open = pixels.iter().filter(|&&color| color == light::HOLE).count();
                    assert_eq!(open, 0, "{size:?} in {weather:?}, objects {visible:#x}");
                }
            }
        }
    }

    #[test]
    fn the_water_moves_and_the_bank_does_not() {
        let (earlier, later) = (shot(1.0, 0, [2, 2, 0, 1]), shot(1.6, 0, [2, 2, 0, 1]));
        let water = 320 * 100..320 * 135;
        assert!(differ(&earlier[water.clone()], &later[water]) > 400);
        let turf = 320 * 172..320 * 180;
        assert_eq!(differ(&earlier[turf.clone()], &later[turf]), 0);
    }

    #[test]
    fn the_water_mirrors_the_cabin() {
        // the cabin's reflection lies under the spit's waterline
        let place = Place::new(320, 180);
        let under = |pixels: &[Rgb]| {
            let rows = place.point as usize + 2..place.point as usize + 20;
            let columns = (place.cabin - 20.0 * place.unit) as usize..(place.cabin + 20.0 * place.unit) as usize;
            rows.flat_map(|y| columns.clone().map(move |x| y * 320 + x))
                .map(|i| pixels[i].luma() as u32)
                .sum::<u32>()
        };
        let with = shot(1.0, 1 << CABIN, [2, 2, 0, 1]);
        let without = shot(1.0, 0, [2, 2, 0, 1]);
        assert!(
            under(&with) * 10 < under(&without) * 9,
            "a dark cabin should darken the bright water under it"
        );
    }

    #[test]
    fn the_angler_is_where_the_option_says() {
        let all = u32::MAX;
        let shots: Vec<_> = (0..3).map(|choice| shot(1.0, all, [choice, 2, 0, 1])).collect();
        for (i, one) in shots.iter().enumerate() {
            for other in &shots[i + 1..] {
                assert!(differ(one, other) > 40, "two choices for the angler look the same");
            }
        }
    }

    #[test]
    fn every_object_can_be_seen() {
        let all = shot(1.0, u32::MAX, [0, 2, 0, 1]);
        for object in 0..9 {
            let hidden = shot(1.0, !(1 << object), [0, 2, 0, 1]);
            assert!(differ(&all, &hidden) > 20, "hiding object {object} changes nothing");
        }
    }

    #[test]
    fn the_lamps_are_lit_at_night() {
        let place = Place::new(320, 180);
        let (x0, y0, x1, y1) = place.window();
        let glass = |hour: f32| {
            let pixels = shot_in(
                &Env::new(hour, 1.0, Weather::Clear),
                1 << CABIN,
                [2, 2, 0, 1],
                (320, 180),
            );
            pixels[((y0 + y1) / 2 - 1) as usize * 320 + (x0 + (x1 - x0) / 4) as usize].luma()
        };
        assert!(glass(23.0) > glass(13.0) + 60.0);
    }

    #[test]
    fn everything_stands_inside_the_picture() {
        for (width, height) in [(320, 180), (640, 360), (1280, 400), (400, 900), (160, 90)] {
            let place = Place::new(width, height);
            let (_, end, _) = place.pier();
            let boat = place.cabin + (layout::MOORING + 24.0) * place.unit;
            let tent = place.fire.0 + (layout::TENT.0 + 36.0) * place.unit;
            assert!(
                end < place.width && boat < place.width && tent < place.width,
                "{width}x{height}: {end} {boat} {tent}"
            );
            assert!(place.cabin - 52.0 * place.unit > -12.0 * place.unit);
            assert!(place.shore < place.point && (place.point as f32) < place.bank(0.0));
        }
    }
}
