// * an old town on a river, seen from the quay across it; the water mirrors the town every frame
use super::{Look, Scene, SceneOption};
use crate::canvas::Canvas;
use crate::env::Env;
use crate::kit::boats;
use crate::kit::cast;
use crate::kit::fauna;
use crate::kit::fire;
use crate::kit::glass::Panes;
use crate::kit::house;
use crate::kit::light::{self, Actor, Hearth, Stage};
use crate::kit::props;
use crate::kit::sky;
use crate::kit::water::{self, Afloat, Surface, Wet};
use crate::kit::wind::Wind;
use crate::kit::winter;
use crate::util::{Rgb, Wash, noise, smooth};

mod layout;
mod quay;
mod town;

const HILLS: u32 = 0;
const HOUSES: u32 = 1;
const TOWER: u32 = 2;
const BRIDGE: u32 = 3;
const BOAT: u32 = 4;
const PEOPLE: u32 = 5;
const LAMPS: u32 = 6;
const ANIMALS: u32 = 7;
const PLANTS: u32 = 8;

// * the options, by their place in OPTIONS
const LIGHTS: usize = 0;
const WIND: usize = 1;
const AIR: usize = 2;
const VISITOR: usize = 3;

// * people and animals on the quay are drawn at this share of the unit
const PEOPLE_SCALE: f32 = 0.62;
// * chimney smoke on the far bank is drawn this much smaller
const SMOKE_SCALE: f32 = 0.7;
// * the light of an oil lamp
const LAMP: Rgb = Rgb(255, 200, 108);

static OPTIONS: [SceneOption; 4] = [
    // * windows and lamps: lit by the hour, all on, or all off
    SceneOption {
        id: "lights",
        name: "Lights",
        choices: &["Auto", "On", "Off"],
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
    // * who is out on the quay
    SceneOption {
        id: "visitor",
        name: "Visitor",
        choices: &["Lampwright", "Cooper", "Warden"],
        default: 0,
    },
];

#[derive(Default)]
pub struct OldTown {
    state: State,
}

#[derive(Default)]
struct State {
    // * size, objects and snow: what the still layers depend on
    key: Option<(i32, i32, u32, bool)>,
    // * the far bank; its mask marks the town, which the mist drifts behind
    far: Stage,
    // * the near quay
    quay: Stage,
    clouds: sky::Clouds,
    // * the row where the near quay begins, for every column
    edge: Vec<i32>,
    // * the picture above the water, which the water is painted from
    above: Vec<Rgb>,
    // * windows that can be lit, lanterns across the river, chimneys that smoke
    panes: Panes,
    lamps: Vec<(f32, f32)>,
    smokes: Vec<(f32, f32)>,
    // * how many lit pixels (bodies, rims) belong to things that never move
    still: (usize, usize),
}

// * where everything is, worked out from the size of the picture
pub struct Place {
    width: f32,
    height: f32,
    // * pixels per unit: from the height, or from the width where that is tighter
    unit: f32,
    // * the far waterline
    shore: i32,
    // * the row of the street on the far bank
    floor: f32,
    // * the middle of the clock tower, and where the bridge leaves the bank
    tower: f32,
    bridge: f32,
    // * the edge of the near quay: its row, its row in the basin, and where the basin ends
    quay: f32,
    basin: f32,
    basin_end: f32,
    // * the foot of the lamp post
    lamp: (f32, f32),
}

impl Place {
    fn new(width: i32, height: i32) -> Place {
        let (width, height) = (width.max(1) as f32, height.max(1) as f32);
        let unit = (height / 180.0).min(width / 260.0);
        let shore = (height * layout::SHORE) as i32;
        let quay = (height * layout::QUAY).max(height - layout::DEEP * unit);
        Place {
            width,
            height,
            unit,
            shore,
            floor: shore as f32 - layout::WALL * unit,
            tower: width * layout::TOWER,
            bridge: width * layout::BRIDGE,
            quay,
            basin: quay + layout::BASIN.1 * unit,
            basin_end: width * layout::BASIN.0,
            lamp: (width * layout::LAMP.0, quay + layout::LAMP.1 * unit),
        }
    }

    // * the row where the near quay begins at this column
    fn edge(&self, x: f32) -> f32 {
        if x < self.basin_end { self.basin } else { self.quay }
    }

    // * how near a row of the water is: 0 at the far bank, 1 at the edge of the quay
    fn depth(&self, y: f32) -> f32 {
        ((y - self.shore as f32) / (self.quay - self.shore as f32).max(1.0)).clamp(0.0, 1.2)
    }

    // * the size of something afloat at this row, in pixels per figure unit
    fn scale_at(&self, y: f32) -> f32 {
        self.unit * (0.28 + 0.48 * self.depth(y))
    }

    // * the pool of light under the lamp post
    fn hearth(&self) -> Hearth {
        Hearth {
            x: self.lamp.0,
            y: self.lamp.1 + 2.0 * self.unit,
            radius_x: 72.0 * self.unit,
            radius_y: 17.0 * self.unit,
        }
    }
}

impl Scene for OldTown {
    fn name(&self) -> &'static str {
        "Old Town"
    }

    fn objects(&self) -> &'static [&'static str] {
        &[
            "Hills", "Houses", "Tower", "Bridge", "Boat", "People", "Lamps", "Animals", "Plants",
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
        let mode = pick(LIGHTS, 2);

        let state = &mut self.state;
        let now = (canvas.width, canvas.height, look.objects(), snowy);
        if state.key != Some(now) {
            build(state, &place, (canvas.width, canvas.height), snowy, look);
            state.key = Some(now);
        }
        let State {
            far,
            quay,
            clouds,
            edge,
            above,
            panes,
            lamps,
            smokes,
            still,
            ..
        } = &mut *state;

        // the sky, and the far bank under it
        let misty = pick(AIR, 1) == 0;
        let day = env.day * (1.0 - env.overcast * 0.6);
        let shade = env.light.min(1.0);
        let haze = env.sky_low.lerp(Rgb(116, 158, 184).scale(shade), 0.5);
        let haze = if misty {
            haze.lerp(Rgb(156, 190, 204).scale(shade), 0.35)
        } else {
            haze
        };
        let top = env.sky_top.lerp(Rgb(26, 88, 152), 0.6 * day);
        let low = env.sky_low.lerp(Rgb(176, 220, 228), 0.5 * day);
        sky::sky_with(canvas, top, low, place.shore);
        sky::stars(canvas, env, place.shore);
        sky::celestial(canvas, env, place.shore);
        clouds.scroll(canvas.width, canvas.height, (place.height * 0.36) as i32, time);
        clouds.paint(canvas, env);
        sky::shine_through(canvas, env, place.shore);
        far.show(canvas, env, haze, misty as usize);
        // mist in the streets behind the quay houses
        light::fog_band(
            canvas,
            (place.floor - 30.0 * unit) as i32,
            (place.height * 0.13) as i32,
            haze,
            time,
            if misty { 0.5 } else { 0.16 },
            unit,
            Some(far.mask()),
        );

        // by night the moon lifts the house fronts out of the dark a little
        let night = env.night();
        let moonlit = Wash::of(|value| {
            let up = |gain: f32, add: f32| (value as f32 * (1.0 + gain * night) + add * night).min(255.0) as u8;
            Rgb(up(0.5, 2.0), up(0.62, 5.0), up(0.8, 11.0))
        });
        if night > 0.0 {
            let width = canvas.width as usize;
            let rows = (
                (place.floor - 92.0 * unit).max(0.0) as usize,
                (place.shore.max(0) as usize).min(canvas.height as usize),
            );
            for (color, near) in canvas.pixels[rows.0 * width..rows.1 * width]
                .iter_mut()
                .zip(&far.mask()[rows.0 * width..])
            {
                if *near {
                    *color = moonlit.on(*color);
                }
            }
        }

        // windows, clock and lamps are lit before the water goes in, so it mirrors them
        let dusk = match mode {
            1 => 1.0,
            2 => 0.0,
            _ => smooth(0.3, 0.62, env.night()),
        };
        panes.paint(canvas, env, mode, unit);
        if look.shows(TOWER) {
            town::clock(canvas, &place, env, dusk, |color| far.tint(color));
            // the pennant on the spire streams in the wind and hangs without it
            let (vane_x, vane_y) = place.vane();
            let red = far.tint(Rgb(176, 50, 44));
            let long = (7.0 * unit).max(3.0);
            let slack = (1.0 - wind.force).clamp(0.0, 1.0);
            for j in 0..long as i32 {
                let along = j as f32 / long;
                let wave = (j as f32 / unit.max(0.5) * 0.9 - time * 8.0).sin() * 0.9 * unit * along;
                let y = vane_y + wave + slack * j as f32 * 0.9;
                let deep = ((2.0 - 1.2 * along) * unit).max(1.0) as i32;
                canvas.rect(
                    (vane_x + j as f32 * (1.0 - 0.6 * slack)) as i32,
                    y as i32,
                    (vane_x + j as f32 * (1.0 - 0.6 * slack)) as i32 + 1,
                    y as i32 + deep,
                    red,
                );
            }
        }
        let flicker = 0.93 + 0.07 * noise(time * 3.0, 62);
        if dusk > 0.0 {
            for &at in lamps.iter() {
                props::lamp_lit(canvas, at, unit, dusk);
                // a bright glow at the flame; in the street also a wide, faint one on the walls
                if at.0 < place.bridge {
                    light::glow(
                        canvas,
                        at.0,
                        at.1 + 3.0 * unit,
                        19.0 * unit,
                        LAMP,
                        0.2 * dusk * flicker,
                        6.0,
                    );
                }
                light::glow(canvas, at.0, at.1, 6.0 * unit, LAMP, 0.3 * dusk * flicker, 4.0);
            }
        }
        for &at in smokes.iter() {
            fire::chimney(canvas, env, at, unit * SMOKE_SCALE, wind.force);
        }
        if look.shows(ANIMALS) && env.calm() {
            let roost = (place.tower + 8.0 * unit, place.floor - 78.0 * unit);
            if env.night() > 0.6 {
                fauna::bats(canvas, env, roost, unit);
            } else if env.night() < 0.3 {
                sky::circling(canvas, env, roost, unit);
            }
        }

        // the river, and the light on it
        let wet = Wet {
            width: canvas.width,
            unit,
            shore: place.shore,
            point: place.shore,
            land: far.mask(),
            edge,
        };
        let surface = Surface {
            rough: (0.1 + 0.62 * wind.force).min(1.9),
            deep: far.tint(Rgb(18, 52, 66)),
            gleam: low.lerp(Rgb::WHITE, 0.3),
            shallow: far.tint(Rgb(14, 40, 52)),
        };
        water::paint(canvas, above, &wet, time, &surface);
        // the sun or moon glitters on the water only when it is low and the town is not in the way
        let reach = (place.quay - place.shore as f32) * 1.2;
        let hidden = sky::orbit(canvas, env, place.shore, env.night() > 0.5).is_none_or(|(x, y, ..)| {
            let high = place.shore as f32 - y > reach;
            let (x, y) = (x as i32, y as i32);
            high || (x >= 0
                && x < canvas.width
                && y >= 0
                && y < canvas.height
                && far.mask()[(y * canvas.width + x) as usize])
        });
        if !hidden {
            water::glitter(canvas, env, &wet, time);
        }
        water::rain(canvas, env, &wet, &surface);
        if dusk > 0.0 {
            for &(x, _) in lamps.iter() {
                water::streak(
                    canvas,
                    &wet,
                    (x, place.shore),
                    30.0 * unit,
                    unit,
                    (LAMP, 0.62 * dusk),
                    time,
                );
            }
        }

        // what is on the water, far to near
        let afloat = Afloat {
            stage: far,
            wet: &wet,
            look: &surface,
            wash: Some(&moonlit),
            unit,
            time,
        };
        if look.shows(ANIMALS) {
            swans(canvas, &afloat, &place);
        }
        if look.shows(BOAT) {
            let line = place.basin - 4.5 * unit + (time * 0.9).sin() * 0.35 * unit;
            let at = (place.width * layout::BERTH, line);
            let scale = place.scale_at(line) * 1.18;
            let rock = (time * 0.8).sin() * 0.022 * surface.rough.min(1.5);
            let lit = dusk > 0.4;
            // tied to the bollard at the corner of the basin
            let bollard = (place.basin_end + 6.0 * unit, place.quay - 1.6 * unit);
            let bow = (at.0 + 22.5 * scale, at.1 - 7.4 * scale);
            props::rope(canvas, bow, bollard, 2.0 * unit, far.tint(Rgb(176, 158, 116)), 0.9);
            let drawn = afloat.set(canvas, &boats::barge(rock, lit), at, scale, false);
            if let Some((lamp_x, lamp_y)) = drawn.lamp {
                // the lantern gives the boat its own colors back
                for &(x, y, own) in &drawn.body {
                    let far = ((x as f32 - lamp_x).powi(2) + (y as f32 - lamp_y).powi(2)).sqrt() / (26.0 * scale);
                    if far < 1.0 {
                        canvas.map(x, y, |color| {
                            color.lerp(light::warm(own, 0.3, 0.0), (1.0 - far).powi(2) * 0.85 * dusk)
                        });
                    }
                }
                light::glow(canvas, lamp_x, lamp_y, 13.0 * unit, LAMP, 0.36 * dusk * flicker, 4.0);
                water::streak(
                    canvas,
                    &wet,
                    (lamp_x, line as i32 + 1),
                    14.0 * unit,
                    unit,
                    (LAMP, 0.6 * dusk),
                    time,
                );
            }
        }
        if misty {
            // thinner mist over the open water
            light::fog_band(
                canvas,
                (place.shore as f32 + (place.quay - place.shore as f32) * 0.45) as i32,
                (place.height * 0.05) as i32,
                haze,
                time * 1.4,
                0.15,
                unit,
                None,
            );
        }

        // the near quay, and everything on it
        quay.show(canvas, env, haze, 0);
        quay.props.bodies.truncate(still.0);
        quay.props.rims.truncate(still.1);
        quay.props.actors.clear();
        quay.props.lamps.clear();
        if look.shows(ANIMALS) {
            let scale = unit * PEOPLE_SCALE;
            let (perch_x, perch_y) = place.perch();
            let cat = quay.place(canvas, &fauna::cat(time), (perch_x, perch_y), scale, false, 1);
            quay.props.bodies.extend(cat.body);
            quay.props.rims.extend(cat.rim);
            // pigeons are out by day, when it is dry
            if env.night() < 0.5 && env.calm() {
                let (stack_x, stack_y) = place.stack();
                for i in 0..3 {
                    let index = i as f32;
                    let stroll = (time * 0.17 + index * 2.1).sin();
                    let x = stack_x + (44.0 + index * 7.5 + stroll * 5.0) * unit;
                    let y = stack_y + (2.0 + [3.0, -1.5, 5.5][i]) * unit;
                    let facing = (time * 0.17 + index * 2.1).cos() < 0.0;
                    quay.place(
                        canvas,
                        &fauna::pigeon(time, index * 1.3),
                        (x, y),
                        scale * 0.8,
                        facing,
                        0,
                    );
                }
            }
        }
        if look.shows(PEOPLE) {
            let scale = unit * PEOPLE_SCALE;
            let at = (place.lamp.0 - layout::VISITOR * unit, place.lamp.1 + 5.0 * unit);
            let figure = match pick(VISITOR, 2) {
                0 => cast::lampwright(false),
                1 => cast::cooper(false),
                _ => cast::warden(false),
            };
            light::contact(canvas, at.0, at.1, 11.0 * scale, unit);
            let drawn = quay.place(canvas, &figure, at, scale, true, 1);
            let actor = Actor {
                center_x: at.0,
                base: at.1,
                half: 9.0 * scale,
            };
            quay.props.add(drawn, actor);
        }
        if look.shows(LAMPS) && dusk > 0.0 {
            let power = dusk * (0.25 + 0.65 * env.night()) * flicker;
            quay.firelight(canvas, env, &place.hearth(), unit, power);
            let (x0, y0, x1, y1) = place.lantern();
            for y in y0..y1 {
                for x in x0..x1 {
                    canvas.blend(x, y, Rgb(255, 236, 170), dusk);
                }
            }
            let (middle_x, middle_y) = ((x0 + x1) as f32 * 0.5, (y0 + y1) as f32 * 0.5);
            light::glow(
                canvas,
                middle_x,
                middle_y,
                26.0 * unit,
                LAMP,
                0.34 * dusk * flicker,
                5.0,
            );
            light::glow(
                canvas,
                middle_x,
                middle_y,
                8.0 * unit,
                Rgb(255, 226, 150),
                0.4 * dusk * flicker,
                4.0,
            );
        }
        quay.lamps(canvas, env, unit);
        if look.shows(PLANTS) && !snowy {
            sky::leaves(canvas, env, &wind, unit, 5);
        }
        quay.vignette(canvas);
        light::undither(canvas);
    }
}

// * a pair of swans, going from the bridge to the tower and back
fn swans(canvas: &mut Canvas, afloat: &Afloat, place: &Place) {
    let (from, to, over) = layout::SWANS;
    let (time, unit) = (afloat.time, place.unit);
    let row = place.shore as f32 + (place.quay - place.shore as f32) * over;
    let scale = place.scale_at(row);
    // how long there and back takes; the second swan trails the first
    let lap = 230.0;
    let pace = (to - from) * place.width * 2.0 / lap;
    for (i, gap) in [0.0f32, 30.0].into_iter().enumerate().rev() {
        let phase = ((time - gap * scale / pace) / lap + 0.2).rem_euclid(1.0);
        let going = phase < 0.5;
        let along = smooth(0.0, 1.0, if going { phase * 2.0 } else { 2.0 - phase * 2.0 });
        let x = place.width * (from + (to - from) * along);
        let y = row + (time * 0.19 + i as f32 * 2.1).sin() * 2.0 * unit + i as f32 * 2.4 * unit;
        let heading = if going { 1.0 } else { -1.0 };
        water::wake(
            canvas,
            afloat.wet,
            (x - heading * 7.0 * scale, y),
            heading,
            17.0 * scale,
            time,
            afloat.look,
        );
        afloat.set(canvas, &fauna::swan(time, i as f32 * 11.0), (x, y), scale, !going);
    }
}

fn build(state: &mut State, place: &Place, (width, height): (i32, i32), snowy: bool, look: &Look) {
    let unit = place.unit;
    state.edge = (0..width)
        .map(|x| (place.edge(x as f32) as i32).clamp(0, height))
        .collect();
    let edge = &state.edge;
    let (mut panes, mut smokes) = (Panes::default(), Vec::new());
    let (lamps, plants) = (look.shows(LAMPS), look.shows(PLANTS));
    let (tower, bridge) = (look.shows(TOWER), look.shows(BRIDGE));

    // * each depth is its own layer; the farther away, the more haze in front of it
    let mut far = Stage::new(width, height, 0.0);
    if look.shows(HILLS) {
        far.layer(false, |_| 0.5, |canvas| town::hills(canvas, place, snowy));
        far.layer(
            false,
            |_| 0.33,
            |canvas| winter::capped(canvas, unit, snowy, |canvas| town::castle(canvas, place, &mut panes)),
        );
    }
    far.layer(
        false,
        |_| 0.34,
        |canvas| winter::capped(canvas, unit, snowy, |canvas| town::reach(canvas, place)),
    );
    if look.shows(HOUSES) {
        far.layer(
            false,
            |_| 0.22,
            |canvas| winter::capped(canvas, unit, snowy, |canvas| town::back_row(canvas, place, &mut panes)),
        );
    }
    // the town on the quay: marked as near, so the mist stays behind it
    far.layer(
        true,
        |_| 0.04,
        |canvas| {
            town::masonry(canvas, place, bridge, snowy);
            if plants {
                winter::capped(canvas, unit, snowy, |canvas| town::lime(canvas, place));
            }
            if look.shows(HOUSES) {
                for house in town::row(place) {
                    winter::capped(canvas, unit, snowy, |canvas| {
                        smokes.extend(house::paint(
                            canvas,
                            &house,
                            (unit, place.floor),
                            (plants, snowy),
                            &mut panes,
                        ))
                    });
                }
            }
            if tower {
                winter::capped(canvas, unit, snowy, |canvas| town::tower(canvas, place, &mut panes));
            }
            winter::capped(canvas, unit, snowy, |canvas| town::street(canvas, place, lamps, bridge));
            if look.shows(BOAT) {
                winter::capped(canvas, unit, snowy, |canvas| town::moorings(canvas, place));
            }
            if plants {
                winter::capped(canvas, unit, snowy, |canvas| town::ivy(canvas, place, tower, bridge));
            }
        },
    );
    // drop the windows that ended up behind a roof, the tower or a tree
    panes.settle(&far);
    state.far = far;
    state.panes = panes;
    state.smokes = smokes;
    state.lamps = if lamps { place.street_lamps() } else { Vec::new() };
    if lamps && bridge {
        state.lamps.extend(place.bridge_lamps());
    }

    // what stands on the quay and is lit by its lamp
    let furnish = |canvas: &mut Canvas| {
        quay::cargo(canvas, place);
        quay::bollards(canvas, place);
        if lamps {
            quay::lamp_post(canvas, place);
        }
        if plants {
            quay::tub(canvas, place);
        }
    };
    let mut near = Stage::new(width, height, 0.55);
    near.layer(
        true,
        |_| 0.0,
        |canvas| {
            quay::paving(canvas, place, edge, snowy);
            quay::shadows(canvas, place, lamps);
            winter::capped(canvas, unit, snowy, furnish);
            if plants {
                winter::capped(canvas, unit, snowy, |canvas| quay::bough(canvas, place));
            }
        },
    );
    // lamplight brings back its true colors, and the edges facing the lamp glow
    let mut props = light::Props::default();
    let mut alone = light::blank(width, height);
    furnish(&mut alone);
    for y in 0..height {
        for x in 0..width {
            let color = alone.pixels[(y * width + x) as usize];
            if color != light::HOLE {
                props.bodies.push((x, y, color));
                let side = if (x as f32) < place.lamp.0 { 1 } else { -1 };
                if x + side >= 0 && x + side < width && alone.pixels[(y * width + x + side) as usize] == light::HOLE {
                    props.rims.push((x, y));
                }
            }
        }
    }
    state.still = (props.bodies.len(), props.rims.len());
    near.props = props;
    near.set_hearth(&place.hearth(), place.quay as i32);
    state.quay = near;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::Weather;
    use crate::scenes::testing::{self, differ};

    fn shot_in(env: &Env, visible: u32, options: [usize; 4], size: (i32, i32)) -> Vec<Rgb> {
        testing::shot_in::<OldTown>(env, visible, &options, size)
    }

    fn shot(time: f32, visible: u32, options: [usize; 4]) -> Vec<Rgb> {
        testing::shot::<OldTown>(time, visible, &options)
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
    fn the_water_moves_and_the_quay_does_not() {
        let (before, after) = (shot(1.0, 0, [2, 2, 1, 0]), shot(1.6, 0, [2, 2, 1, 0]));
        let water = 320 * 110..320 * 140;
        assert!(differ(&before[water.clone()], &after[water]) > 400);
        let stones = 320 * 168..320 * 180;
        assert_eq!(differ(&before[stones.clone()], &after[stones]), 0);
    }

    #[test]
    fn the_water_mirrors_the_town() {
        // the tower's reflection lies under the waterline
        let place = Place::new(320, 180);
        let under = |pixels: &[Rgb]| {
            let rows = place.shore as usize + 2..place.shore as usize + 30;
            let columns = (place.tower - 8.0 * place.unit) as usize..(place.tower + 8.0 * place.unit) as usize;
            rows.flat_map(|y| columns.clone().map(move |x| y * 320 + x))
                .map(|i| pixels[i].luma() as u32)
                .sum::<u32>()
        };
        let with = shot(1.0, 1 << TOWER, [2, 2, 1, 0]);
        let without = shot(1.0, 0, [2, 2, 1, 0]);
        assert!(
            under(&with) * 10 < under(&without) * 9,
            "a dark tower should darken the bright water under it"
        );
    }

    #[test]
    fn every_object_can_be_seen() {
        let all = shot(1.0, u32::MAX, [0, 2, 1, 0]);
        for object in 0..9 {
            let hidden = shot(1.0, !(1 << object), [0, 2, 1, 0]);
            assert!(differ(&all, &hidden) > 20, "hiding object {object} changes nothing");
        }
    }

    #[test]
    fn every_option_changes_the_picture() {
        let hour = |when: f32, options| shot_in(&Env::new(when, 1.0, Weather::Clear), u32::MAX, options, (320, 180));
        let base = hour(19.0, [0; 4]);
        assert!(differ(&base, &hour(19.0, [2, 0, 0, 0])) > 200, "lights off");
        assert!(
            differ(&hour(13.0, [0; 4]), &hour(13.0, [1, 0, 0, 0])) > 200,
            "lights on"
        );
        assert!(differ(&base, &hour(19.0, [0, 2, 0, 0])) > 200, "wind");
        assert!(differ(&base, &hour(19.0, [0, 0, 1, 0])) > 200, "air");
        for who in 1..3 {
            assert!(differ(&base, &hour(19.0, [0, 0, 0, who])) > 40, "visitor {who}");
        }
    }

    #[test]
    fn windows_and_lamps_are_lit_at_night_and_not_at_noon() {
        let place = Place::new(320, 180);
        let mut state = State::default();
        build(&mut state, &place, (320, 180), false, &Look::new(u32::MAX, &[0; 4]));
        let (noon, night) = (Env::new(12.0, 1.0, Weather::Clear), Env::new(20.0, 1.0, Weather::Clear));
        assert!(state.panes.len() > 30);
        assert!(state.panes.iter().all(|pane| pane.lit(&noon, 0) == 0.0));
        let lit = state.panes.iter().filter(|pane| pane.lit(&night, 0) > 0.9).count();
        assert!(lit * 2 > state.panes.len(), "{lit} of {} at eight", state.panes.len());
        // by three in the morning most windows are dark
        let small = Env::new(3.0, 1.0, Weather::Clear);
        let late = state.panes.iter().filter(|pane| pane.lit(&small, 0) > 0.0).count();
        assert!(late > 0 && late * 3 < lit, "{late} at three, {lit} at eight");

        // the glass of the lamp on the quay
        let (x0, y0, x1, y1) = place.lantern();
        let at = ((y0 + y1) / 2 * 320 + (x0 + x1) / 2) as usize;
        let glass = |hour: f32| {
            shot_in(
                &Env::new(hour, 1.0, Weather::Clear),
                1 << LAMPS,
                [0, 2, 1, 0],
                (320, 180),
            )[at]
                .luma()
        };
        assert!(glass(23.0) > glass(13.0) + 60.0);
    }

    #[test]
    fn everything_stands_inside_the_picture() {
        for (width, height) in [(320, 180), (640, 360), (1280, 400), (400, 900), (160, 90)] {
            let place = Place::new(width, height);
            let (stack_x, stack_y) = place.stack();
            assert!(
                stack_x > place.basin_end && stack_x + 36.0 * place.unit < place.lamp.0 - 34.0 * place.unit,
                "{width}x{height}: the crates"
            );
            assert!(
                place.lamp.0 + 20.0 * place.unit < place.width && stack_y < place.height && place.lamp.1 < place.height
            );
            assert!(
                place.width * layout::BERTH + 24.0 * place.unit < place.basin_end,
                "{width}x{height}: the boat"
            );
            assert!(place.floor - 88.0 * place.unit > 0.0, "{width}x{height}: the spire");
            assert!((place.shore as f32) < place.quay && place.quay < place.basin && place.basin < place.height);
            assert!(!town::row(&place).is_empty() && !place.arches().is_empty());
            assert!(place.tower + 12.5 * place.unit < place.bridge);
        }
    }
}
