// * the mountain scene: a camp on a high ledge above a sea of clouds; the still layers are painted once
use super::{Look, Scene, SceneOption};
use crate::canvas::Canvas;
use crate::env::{Env, Weather};
use crate::kit::cast;
use crate::kit::fauna;
use crate::kit::figure::Drawn;
use crate::kit::fire;
use crate::kit::flora::{GRASS, Leaf, MOSS};
use crate::kit::grass::Meadow;
use crate::kit::light::{self, Actor, Hearth, Stage};
use crate::kit::props;
use crate::kit::sky;
use crate::kit::wind::Wind;
use crate::kit::winter;
use crate::util::{Rgb, fbm, noise, smooth};

mod layout;
mod massif;
mod sea;

const RANGE: u32 = 0;
const PEAKS: u32 = 1;
const CLOUDS: u32 = 2;
const RIDGE: u32 = 3;
const CAMP: u32 = 4;
const FLAGS: u32 = 5;
const PEOPLE: u32 = 6;
const ANIMALS: u32 = 7;
const PLANTS: u32 = 8;

// * the options, by their place in OPTIONS
const WIND: usize = 0;
const AURORA: usize = 1;
const AIR: usize = 2;

// * grass size, as a share of the scene's unit: short up here
const GRASS_SCALE: f32 = 0.45;
// * people and animals are drawn at these shares of it: small, so the mountains look big
const PEOPLE_SCALE: f32 = 0.56;
const ANIMAL_SCALE: f32 = 0.6;
// * this many ranks of cloud roll behind the ridge; the rest roll in front of it
const BEHIND: usize = 5;

static OPTIONS: [SceneOption; 3] = [
    SceneOption {
        id: "wind",
        name: "Wind",
        choices: &["Breeze", "Gusty", "Still"],
        default: 0,
    },
    // * the northern lights: on clear nights only, whenever it is dark, or never
    SceneOption {
        id: "aurora",
        name: "Aurora",
        choices: &["Auto", "Always", "Never"],
        default: 0,
    },
    SceneOption {
        id: "air",
        name: "Air",
        choices: &["Hazy", "Clear"],
        default: 0,
    },
];

// * dry, yellow mountain grass
const SEDGE: Leaf = [Rgb(52, 62, 34), Rgb(92, 100, 42), Rgb(140, 138, 58), Rgb(190, 180, 92)];

#[derive(Default)]
pub struct Mountain {
    state: State,
}

#[derive(Default)]
struct State {
    // * size, objects and snow: what the still layers depend on
    key: Option<(i32, i32, u32, bool)>,
    // * the valley, the range on the horizon and the summits
    far: Stage,
    // * the ridge and the crag that stand out of the clouds
    middle: Stage,
    // * the ledge and the camp
    near: Stage,
    clouds: sky::Clouds,
    meadow: Meadow,
    // * the row where the ledge begins, for every column
    edge: Vec<i32>,
    // * the snow that glows at sunrise and sunset: which pixel, and how strongly
    glow: Vec<(u32, u8)>,
    // * the cloth of the tent, which the lamp shines through: x, y, and the color it is lit to
    tent: Vec<(i32, i32, Rgb)>,
    // * scratch space for the top edge of a rank of cloud, kept between frames
    billow: Vec<(f32, f32)>,
}

// * where everything is, worked out from the size of the picture
pub struct Place {
    width: f32,
    height: f32,
    // * pixels per unit: from the height, or from the width where that is tighter
    unit: f32,
    // * the unit the summits are drawn in: in a tall picture they grow with its height
    peak_unit: f32,
    horizon: i32,
    // * where each thing on the ledge stands: the middle of its foot
    tent: (f32, f32),
    seat: (f32, f32),
    cairn: (f32, f32),
    pole: (f32, f32),
    ibex: (f32, f32),
}

impl Place {
    fn new(width: i32, height: i32) -> Place {
        let (width, height) = (width.max(1) as f32, height.max(1) as f32);
        let unit = (height / 180.0).min(width / 260.0);
        let mut place = Place {
            width,
            height,
            unit,
            peak_unit: (unit * height / 180.0).sqrt(),
            horizon: (height * layout::HORIZON) as i32,
            tent: (0.0, 0.0),
            seat: (0.0, 0.0),
            cairn: (0.0, 0.0),
            pole: (0.0, 0.0),
            ibex: (0.0, 0.0),
        };
        let stand = |at: (f32, f32)| place.on(at.0, at.1);
        (place.tent, place.seat, place.cairn, place.pole, place.ibex) = (
            stand(layout::TENT),
            stand(layout::SEAT),
            stand(layout::CAIRN),
            stand(layout::POLE),
            stand(layout::IBEX),
        );
        place
    }

    // * the row of an outline of (across, row) points at this place across, eased between the points
    fn along(line: &[(f32, f32)], across: f32) -> f32 {
        let at = line
            .windows(2)
            .find(|pair| across <= pair[1].0)
            .unwrap_or(&line[line.len() - 2..]);
        at[0].1 + (at[1].1 - at[0].1) * smooth(at[0].0, at[1].0, across)
    }

    // * the row where the ledge begins at this column, with a ragged rim
    fn rim(&self, x: f32) -> f32 {
        let row = Place::along(&layout::LEDGE, (x / self.width).clamp(0.0, 1.0));
        let chip = (noise(x / (9.0 * self.unit), 713) - 0.5) * 3.4 + (noise(x / (2.6 * self.unit), 714) - 0.5) * 1.2;
        self.height * row + chip * self.unit
    }

    // * a spot on the ledge: this far across, and this many units below its rim
    fn on(&self, across: f32, down: f32) -> (f32, f32) {
        let x = across * self.width;
        (x, self.rim(x) + down * self.unit)
    }

    // * the crest of the ridge at this column; None where it is under the clouds
    fn ridge(&self, x: f32) -> Option<f32> {
        let across = x / self.width;
        let from = layout::RIDGE[0];
        if across < from.0 - 0.03 {
            return None;
        }
        // it drops steeply at its end
        let row = if across < from.0 {
            from.1 + (from.0 - across) * 3.0
        } else {
            Place::along(&layout::RIDGE, across.min(1.0))
        };
        let notch = (noise(x / (9.0 * self.unit), 780) - 0.5) * 6.0 + (noise(x / (2.6 * self.unit), 779) - 0.5) * 1.8;
        Some(self.height * row + notch * self.unit)
    }

    // * how much of the ground is bare rock here, 0-1: the knoll, and slabs in the turf
    fn bare(&self, x: f32, y: f32) -> f32 {
        let unit = self.unit;
        let (from, to) = layout::KNOLL;
        let knoll = smooth(from, to, x / self.width + (noise(y / (9.0 * unit), 715) - 0.5) * 0.05);
        let slab = smooth(0.62, 0.7, fbm(x / (24.0 * unit), y / (7.0 * unit), 716));
        knoll.max(slab)
    }

    // * how much grows here, 0-1: nothing on rock, under the tent, or where the camp has trampled it
    fn lush(&self, x: f32, y: f32) -> f32 {
        let unit = self.unit;
        let far = |center: (f32, f32), radius: (f32, f32)| {
            (((x - center.0) / radius.0).powi(2) + ((y - center.1) / radius.1).powi(2)).sqrt()
        };
        let tent = (self.tent.0 - 24.0 * unit..self.tent.0 + 24.0 * unit).contains(&x) && y < self.tent.1 + 1.5 * unit;
        if tent {
            return 0.0;
        }
        let trodden = smooth(
            0.8,
            1.3,
            far(
                (self.seat.0 - 5.0 * unit, self.seat.1 + unit),
                (22.0 * unit, 5.0 * unit),
            ),
        )
        .min(smooth(
            0.8,
            1.2,
            far((self.cairn.0, self.cairn.1 + unit), (12.0 * unit, 3.6 * unit)),
        ));
        (1.0 - self.bare(x, y)) * trodden
    }

    // * the light of the lantern on the turf
    fn hearth(&self) -> Hearth {
        let (x, y) = self.lantern();
        Hearth {
            x,
            y,
            radius_x: 46.0 * self.unit,
            radius_y: 13.0 * self.unit,
        }
    }
}

impl Scene for Mountain {
    fn name(&self) -> &'static str {
        "Mountain"
    }

    fn objects(&self) -> &'static [&'static str] {
        &[
            "Range", "Peaks", "Clouds", "Ridge", "Camp", "Flags", "People", "Animals", "Plants",
        ]
    }

    fn options(&self) -> &'static [SceneOption] {
        &OPTIONS
    }

    fn paint(&mut self, canvas: &mut Canvas, env: &Env, look: &Look) {
        let pick = |option: usize, most: usize| look.choice(option).min(most);
        let place = Place::new(canvas.width, canvas.height);
        let (unit, time) = (place.unit, env.time);
        let wind = Wind::new(env, [0.8, 1.6, 0.1][pick(WIND, 2)], canvas.width, unit);
        let snowy = env.snowy();

        let state = &mut self.state;
        let now = (canvas.width, canvas.height, look.objects(), snowy);
        if state.key != Some(now) {
            build(state, &place, (canvas.width, canvas.height), snowy, look);
            state.key = Some(now);
        }
        let State {
            far,
            middle: mid,
            near,
            clouds,
            meadow,
            edge,
            glow,
            tent,
            billow,
            ..
        } = &mut *state;

        // the sky: darker overhead than in the valley, with an aurora on some nights
        let hazy = pick(AIR, 1) == 0;
        let foggy = env.weather == Weather::Fog;
        let day = env.day * (1.0 - env.overcast * 0.6);
        let shade = env.light.min(1.0);
        let haze = env.sky_low.lerp(Rgb(118, 164, 198).scale(shade), 0.5);
        let haze = if hazy {
            haze.lerp(Rgb(170, 200, 222).scale(shade), 0.3)
        } else {
            haze
        };
        let top = env.sky_top.lerp(Rgb(14, 62, 142), 0.7 * day);
        let low = env.sky_low.lerp(Rgb(150, 206, 234), 0.5 * day);
        sky::sky_with(canvas, top, low, place.horizon);
        sky::stars(canvas, env, place.horizon);
        let dark = smooth(0.7, 0.95, env.night());
        let lights = match pick(AURORA, 2) {
            // they come and go over a few minutes
            0 => dark * (1.0 - env.overcast * 1.4).max(0.0) * (0.7 + 0.3 * (time * 0.021).sin()),
            1 => dark,
            _ => 0.0,
        };
        sky::aurora(canvas, place.horizon, unit, time, lights);
        sky::celestial(canvas, env, place.horizon);
        clouds.scroll(canvas.width, canvas.height, (place.height * 0.42) as i32, time);
        clouds.paint(canvas, env);
        sky::shine_through(canvas, env, place.horizon);

        // the peaks: at sunrise and sunset their snow glows while everything below is still blue
        far.show(canvas, env, haze, hazy as usize);
        let night = env.night();
        let (rosy, moonlit) = (env.warm * 0.66, 0.4 * night * (1.0 - env.overcast).max(0.0));
        if rosy > 0.02 || moonlit > 0.02 {
            // at night the moon lights them instead
            let (rose, silver) = (Rgb(255, 156, 126), Rgb(146, 170, 222));
            for &(i, strength) in glow.iter() {
                if let Some(color) = canvas.pixels.get_mut(i as usize) {
                    let share = strength as f32 / 255.0;
                    *color = color.lerp(rose, rosy * share).lerp(silver, moonlit * share);
                }
            }
        }
        if look.shows(PEAKS) {
            let great = place.summits().pop().map_or((0.0, 0.0), |cone| (cone.x, cone.top));
            winter::spindrift(canvas, env, great, place.peak_unit, wind.force);
        }
        let thick = if foggy {
            0.5
        } else if hazy {
            0.3
        } else {
            0.1
        };
        light::fog_band(
            canvas,
            (place.height * layout::SEA.0) as i32,
            (place.height * 0.06) as i32,
            haze,
            time,
            thick,
            unit,
            None,
        );

        // the clouds below, and the ridge that stands out of them
        let storm = if env.weather == Weather::Storm { 0.62 } else { 1.0 };
        let cloud = |color: Rgb| {
            let color = env.lit(color.scale(storm));
            // blue by moonlight, with a little green from the aurora
            let blue = Rgb(
                (color.0 as f32 * 0.62) as u8,
                (color.1 as f32 * 0.86) as u8,
                color.2.saturating_add(26),
            );
            color
                .lerp(blue, night)
                .lerp(Rgb(150, 172, 224), 0.26 * night * (1.0 - env.overcast).max(0.0))
                .lerp(low, 0.3 * env.warm)
                .lerp(Rgb(96, 236, 170), 0.12 * lights)
        };
        let sun = Rgb(255, 172, 124).scale(env.light);
        let tones = sea::Tones {
            lit: cloud(Rgb(250, 252, 252)).lerp(sun, env.warm * 0.55),
            body: cloud(Rgb(208, 228, 242)).lerp(sun, env.warm * 0.25),
            middle: cloud(Rgb(152, 186, 216)),
            shade: cloud(Rgb(100, 136, 182)),
            far: low.lerp(haze, 0.5),
        };
        let rolling = sea::Sea {
            place: &place,
            time,
            lift: if foggy { 0.05 } else { 0.0 },
            speed: 0.8 + 1.6 * wind.force.min(2.0),
            tones: &tones,
            edge,
        };
        if look.shows(CLOUDS) {
            rolling.paint(canvas, 0..BEHIND, billow);
        }
        if look.shows(ANIMALS) {
            fauna::eagle(
                canvas,
                env,
                (place.width * layout::EAGLE.0, place.height * layout::EAGLE.1),
                unit,
            );
        }
        mid.show(canvas, env, haze, hazy as usize);
        if look.shows(CLOUDS) {
            rolling.paint(canvas, BEHIND..sea::RANKS, billow);
        }

        // the ledge, and the lights of the camp
        near.show(canvas, env, haze, 0);
        let dusk = smooth(0.35, 0.7, night);
        let lamp = Rgb(255, 200, 108);
        if dusk > 0.0 && look.shows(CAMP) {
            // the lamp in the tent shines through the cloth
            let (lamp_x, lamp_y) = place.lamp();
            let flicker = 0.9 + 0.1 * noise(time * 3.0, 63);
            for &(x, y, lit) in tent.iter() {
                let far = (((x as f32 - lamp_x) / (24.0 * unit)).powi(2)
                    + ((y as f32 - lamp_y) / (16.0 * unit)).powi(2))
                .sqrt();
                canvas.blend(x, y, lit, dusk * flicker * (1.0 - 0.45 * far).max(0.25));
            }
            light::glow(
                canvas,
                lamp_x,
                lamp_y,
                32.0 * unit,
                Rgb(255, 170, 88),
                0.2 * dusk * flicker,
                4.0,
            );
        }
        if look.shows(FLAGS) {
            let tint = |color: Rgb| near.tint(color);
            props::flags(
                canvas,
                (place.mast(), place.stake(), 5.0 * unit),
                unit,
                &wind,
                time,
                tint,
            );
            props::flags(canvas, (place.peg(), place.mast(), 2.0 * unit), unit, &wind, time, tint);
        }

        let tint = |palette: Leaf| palette.map(|color| near.tint(color));
        let blades = if snowy {
            [winter::STUBBLE; 3]
        } else {
            [GRASS, MOSS, SEDGE]
        }
        .map(tint);
        // the hiker sits in the grass: blades behind them are painted first, the rest after
        let seat = place.seat;
        let scale = unit * PEOPLE_SCALE;
        let mut sitter: Option<Drawn> = None;
        if look.shows(PEOPLE) {
            meadow.paint(canvas, &wind, &blades, (0.0, seat.1));
            let (figure, mug) = cast::hiker(time);
            sitter = Some(near.place(canvas, &figure, seat, scale, true, -1));
            if env.calm() {
                fire::steam(canvas, env, (seat.0 - mug.0 * scale, seat.1 + mug.1 * scale), unit);
            }
        }
        meadow.paint(
            canvas,
            &wind,
            &blades,
            (if sitter.is_some() { seat.1 } else { 0.0 }, f32::MAX),
        );
        if look.shows(ANIMALS) {
            let (x, y) = place.ibex;
            light::contact(canvas, x, y, 9.0 * unit * ANIMAL_SCALE, unit);
            near.place(canvas, &fauna::ibex(time), (x, y), unit * ANIMAL_SCALE, true, 0);
        }

        if dusk > 0.0 && look.shows(CAMP) {
            // the lantern lights the hiker and casts their shadow on the turf
            near.props.bodies.clear();
            near.props.rims.clear();
            near.props.actors.clear();
            if let Some(drawn) = sitter {
                // skip the pixels that grass has covered, so they keep their own color
                let mut last = (Rgb::BLACK, near.tint(Rgb::BLACK));
                let body: Vec<_> = drawn
                    .body
                    .into_iter()
                    .filter(|&(x, y, color)| {
                        if color != last.0 {
                            last = (color, near.tint(color));
                        }
                        canvas.get(x, y) == last.1
                    })
                    .collect();
                let actor = Actor {
                    center_x: seat.0,
                    base: seat.1,
                    half: 11.0 * scale,
                };
                near.props.add(Drawn { body, ..drawn }, actor);
            }
            let flicker = 0.9 + 0.2 * noise(time * 4.0, 62);
            near.firelight(canvas, env, &place.hearth(), unit, 0.62 * dusk * flicker);
            let (x, y) = place.lantern();
            let half = (1.1 * unit).max(0.5);
            canvas.rect(
                (x - half).round() as i32,
                (y - 3.6 * unit) as i32,
                (x + half).round().max(x.round() + 1.0) as i32,
                (y - 0.8 * unit).ceil() as i32,
                Rgb(255, 232, 160).lerp(lamp, 1.0 - dusk),
            );
            light::glow(canvas, x, y - 2.2 * unit, 12.0 * unit, lamp, 0.36 * dusk * flicker, 4.0);
        }
        if foggy {
            // some cloud drifts over the ledge itself
            light::fog_band(
                canvas,
                (place.height * 0.8) as i32,
                (place.height * 0.08) as i32,
                haze,
                time * 1.6,
                0.3,
                unit,
                None,
            );
        }
        near.vignette(canvas);
        light::undither(canvas);
    }
}

fn build(state: &mut State, place: &Place, (width, height): (i32, i32), snowy: bool, look: &Look) {
    let unit = place.unit;
    state.edge = (0..width)
        .map(|x| (place.rim(x as f32) as i32).clamp(0, height))
        .collect();
    let edge = &state.edge;
    let size = (width.max(0) * height.max(0)) as usize;

    // * each depth is its own layer; the further away, the more haze in front of it
    let mut far = Stage::new(width, height, 0.0);
    far.layer(false, |_| 0.62, |canvas| massif::valley(canvas, place));
    if look.shows(RANGE) {
        far.layer(false, |_| 0.6, |canvas| massif::range(canvas, place, snowy));
    }
    let mut glow = vec![0u8; size];
    if look.shows(PEAKS) {
        for (cone, air) in place.summits().iter().zip([0.5f32, 0.48, 0.42, 0.36, 0.3]) {
            // the air is thickest down in the valley
            let deep = |y: f32| air + 0.3 * smooth(place.horizon as f32, place.height * layout::SEA.1, y);
            far.layer(false, deep, |canvas| {
                massif::peak(canvas, place, cone, place.peak_unit, (snowy, false), &mut glow)
            });
        }
    }
    state.glow = glow
        .iter()
        .enumerate()
        .filter(|&(_, &lit)| lit > 0)
        .map(|(i, &lit)| (i as u32, lit))
        .collect();
    state.far = far;

    let mut middle = Stage::new(width, height, 0.0);
    if look.shows(RIDGE) {
        let mut unlit = vec![0u8; size];
        middle.layer(
            false,
            |_| 0.2,
            |canvas| massif::peak(canvas, place, &place.crag(), unit, (snowy, true), &mut unlit),
        );
        middle.layer(
            false,
            |_| 0.15,
            |canvas| {
                massif::ridge(canvas, place, snowy);
                winter::capped(canvas, unit, snowy, |canvas| massif::pines(canvas, place));
            },
        );
    }
    state.middle = middle;

    let mut near = Stage::new(width, height, 0.6);
    near.layer(
        true,
        |_| 0.0,
        |canvas| {
            massif::ledge(canvas, place, edge, snowy);
            winter::capped(canvas, unit, snowy, |canvas| massif::stones(canvas, place, edge));
            if look.shows(PLANTS) && !snowy {
                massif::flowers(canvas, place, edge);
            }
            winter::capped(canvas, unit, snowy, |canvas| {
                massif::seat(canvas, place, unit * PEOPLE_SCALE)
            });
            if look.shows(CAMP) {
                winter::capped(canvas, unit, snowy, |canvas| massif::tent(canvas, place));
                massif::lantern(canvas, place);
            }
            if look.shows(FLAGS) {
                winter::capped(canvas, unit, snowy, |canvas| massif::cairn(canvas, place));
            }
        },
    );
    state.tent.clear();
    if look.shows(CAMP) {
        // the tent painted alone, to find which pixels are its cloth
        let mut alone = light::blank(width, height);
        winter::capped(&mut alone, unit, snowy, |canvas| massif::tent(canvas, place));
        for y in 0..height {
            for x in 0..width {
                if let Some(lit) = massif::lamplit(alone.pixels[(y * width + x) as usize]) {
                    state.tent.push((x, y, lit));
                }
            }
        }
    }
    let (x, _) = place.lantern();
    near.set_hearth(
        &place.hearth(),
        edge[(x.max(0.0) as usize).min(edge.len().saturating_sub(1))],
    );
    state.near = near;

    let first = edge.iter().copied().min().unwrap_or(height);
    state.meadow = if look.shows(PLANTS) {
        let cover = if snowy { 0.35 } else { 1.0 };
        let thick = |x: f32, y: f32| {
            // nothing grows on the rim; the grass is thin, and thickest at the front
            let column = (x.max(0.0) as usize).min(edge.len() - 1);
            let turf = smooth(3.0, 7.0, (y - edge[column] as f32) / unit);
            let front = smooth(0.88, 1.0, y / place.height);
            turf * place.lush(x, y) * (0.3 + 0.6 * front) * cover
        };
        Meadow::plant(width, height, first, unit * GRASS_SCALE, thick)
    } else {
        Meadow::default()
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenes::testing::{self, differ};

    fn shot_in(env: &Env, visible: u32, options: [usize; 3], size: (i32, i32)) -> Vec<Rgb> {
        testing::shot_in::<Mountain>(env, visible, &options, size)
    }

    fn shot(time: f32, visible: u32, options: [usize; 3]) -> Vec<Rgb> {
        testing::shot::<Mountain>(time, visible, &options)
    }

    #[test]
    fn every_pixel_is_painted() {
        for size in [(320, 180), (640, 360), (160, 90), (400, 900), (1280, 400), (40, 24)] {
            for weather in Weather::ALL {
                for visible in [u32::MAX, 0] {
                    let pixels = shot_in(&Env::new(21.0, 3.0, weather), visible, [0; 3], size);
                    let open = pixels.iter().filter(|&&color| color == light::HOLE).count();
                    assert_eq!(open, 0, "{size:?} in {weather:?}, objects {visible:#x}");
                }
            }
        }
    }

    #[test]
    fn the_clouds_roll_and_the_ledge_does_not() {
        let only = 1 << CLOUDS;
        let (earlier, later) = (shot(1.0, only, [2, 2, 1]), shot(3.0, only, [2, 2, 1]));
        let sea = 320 * 105..320 * 135;
        assert!(differ(&earlier[sea.clone()], &later[sea]) > 400);
        let turf = 320 * 172..320 * 180;
        assert_eq!(differ(&earlier[turf.clone()], &later[turf]), 0);
    }

    #[test]
    fn every_object_can_be_seen() {
        let all = shot(1.0, u32::MAX, [0, 2, 1]);
        for object in 0..9 {
            let hidden = shot(1.0, !(1 << object), [0, 2, 1]);
            assert!(differ(&all, &hidden) > 20, "hiding object {object} changes nothing");
        }
    }

    #[test]
    fn the_tent_is_lit_at_night() {
        let place = Place::new(320, 180);
        let (x, y) = (place.tent.0 - 14.0 * place.unit, place.tent.1 - 6.0 * place.unit);
        let cloth = |hour: f32| {
            let pixels = shot_in(&Env::new(hour, 1.0, Weather::Clear), 1 << CAMP, [2, 2, 1], (320, 180));
            pixels[y as usize * 320 + x as usize]
        };
        let (noon, night) = (cloth(13.0), cloth(23.0));
        let warm = |color: Rgb| color.0 as i32 - color.2 as i32;
        assert!(night.0 > 140 && warm(night) > 60, "the cloth glows warm: {night:?}");
        assert!(warm(noon) > 60, "and is orange by day: {noon:?}");
        // with the lamp out it would be as dark as everything else
        let unlit = shot_in(&Env::new(23.0, 1.0, Weather::Clear), 0, [2, 2, 1], (320, 180));
        assert!(unlit[y as usize * 320 + x as usize].0 < 60);
    }

    #[test]
    fn the_aurora_follows_its_option() {
        let sky = |weather: Weather, choice: usize| {
            let pixels = shot_in(&Env::new(0.5, 40.0, weather), 0, [2, choice, 1], (320, 180));
            pixels[..320 * 90]
                .iter()
                .filter(|color| color.1 as i32 > color.0 as i32 + 30 && color.1 > color.2)
                .count()
        };
        assert!(sky(Weather::Clear, 0) > 300, "green in a clear night sky");
        assert_eq!(sky(Weather::Clear, 2), 0, "none when it is switched off");
        assert!(sky(Weather::Clear, 1) >= sky(Weather::Clear, 0));
    }

    #[test]
    fn the_snow_glows_at_sunset() {
        // the snow under the great summit is blue-white at noon and red at sunset
        let place = Place::new(320, 180);
        let great = place.summits().pop().unwrap();
        let rosy = |hour: f32| {
            let pixels = shot_in(&Env::new(hour, 1.0, Weather::Clear), 1 << PEAKS, [2, 2, 1], (320, 180));
            let rows = great.top as usize + 2..(great.top + 24.0 * place.peak_unit) as usize;
            let columns = (great.x - 9.0 * place.peak_unit) as usize..(great.x + 9.0 * place.peak_unit) as usize;
            rows.flat_map(|y| columns.clone().map(move |x| y * 320 + x))
                .filter(|&i| pixels[i].0 as i32 > pixels[i].2 as i32 + 15)
                .count()
        };
        assert_eq!(rosy(13.0), 0);
        assert!(rosy(17.6) > 60, "{}", rosy(17.6));
    }

    #[test]
    fn everything_stands_inside_the_picture() {
        for (width, height) in [(320, 180), (640, 360), (1280, 400), (400, 900), (160, 90)] {
            let place = Place::new(width, height);
            let great = place.summits().pop().unwrap();
            assert!(
                great.top > 0.0 && great.top < place.horizon as f32,
                "{width}x{height}: {}",
                great.top
            );
            for (x, y) in [
                place.tent,
                place.seat,
                place.cairn,
                place.pole,
                place.ibex,
                place.peg(),
                place.lantern(),
            ] {
                assert!(
                    x > 0.0 && x < place.width && y > place.horizon as f32 && y < place.height,
                    "{width}x{height}: {x} {y}"
                );
            }
            assert!(place.mast().1 > 0.0 && place.stake().1 > 0.0);
            assert!(place.tent.0 - 30.0 * place.unit > -12.0 * place.unit);
        }
    }
}
