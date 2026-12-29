// * the far bank, painted once in daylight colors: hills, castle, houses, clock tower, bridge and quay
use super::{Place, layout};
use crate::canvas::{Canvas, bands};
use crate::env::Env;
use crate::kit::flora::{BARK, CANOPY, IVY, MOSS, foliage, vine};
use crate::kit::glass::{Pane, Panes};
use crate::kit::house::{self, ASHLAR, BLOOM, BRICK, FRAME, GLASS, House, PLASTER, ROOFS, TIMBER, TRIM};
use crate::kit::light::glow;
use crate::kit::props;
use crate::kit::stone::{Arch, SNOW, Wall};
use crate::util::{Rgb, at, noise, noise2, random, random2};
use std::f32::consts::{PI, TAU};

// * the copper of the spire, gone green
const VERDIGRIS: [Rgb; 4] = [Rgb(24, 62, 60), Rgb(40, 92, 82), Rgb(66, 126, 106), Rgb(112, 164, 136)];
const IRON: Rgb = Rgb(24, 26, 32);
// * the clock: how high its middle is above the street, and the radius of its face, in units
const DIAL: (f32, f32) = (41.5, 5.7);
// * how high the spire ends, in units; the weathervane sits on top
const SPIRE: f32 = 82.0;

impl Place {
    // * the row of the bridge's roadway at this column: it climbs toward the middle of the river
    pub fn deck(&self, x: f32) -> f32 {
        let long = ((self.width - self.bridge) * 1.2).max(60.0 * self.unit);
        let along = ((x - self.bridge) / long).clamp(0.0, 1.0);
        self.shore as f32 - (layout::DECK + layout::HUMP * (along * PI).sin()) * self.unit
    }

    // * the arches of the bridge, from the bank outward
    pub fn arches(&self) -> Vec<Arch> {
        let unit = self.unit;
        let half = layout::ARCH * unit;
        let mut out = Vec::new();
        let mut x = self.bridge + (4.0 + layout::ARCH) * unit;
        while x - half < self.width && out.len() < 64 {
            out.push(Arch {
                x,
                top: self.deck(x) + 5.0 * unit,
                half,
                foot: self.shore as f32,
            });
            x += layout::SPAN * unit;
        }
        out
    }

    // * the middles of the piers between the arches
    pub fn piers(&self) -> Vec<f32> {
        self.arches()
            .iter()
            .map(|arch| arch.x + layout::SPAN * 0.5 * self.unit)
            .collect()
    }

    // * the face of the clock: its middle and its radius, in pixels
    pub fn clock(&self) -> (f32, f32, f32) {
        (self.tower, self.floor - DIAL.0 * self.unit, DIAL.1 * self.unit)
    }

    // * the tip of the spire, where the pennant flies
    pub fn vane(&self) -> (f32, f32) {
        (self.tower, self.floor - (SPIRE + 3.4) * self.unit)
    }

    // * the lanterns of the street lamps along the far quay
    pub fn street_lamps(&self) -> Vec<(f32, f32)> {
        let unit = self.unit;
        let mut out = Vec::new();
        let mut x = 17.0 * unit;
        while x < self.bridge - 6.0 * unit && out.len() < 64 {
            if (x - self.tower).abs() > 9.0 * unit {
                out.push((x, self.floor - 11.0 * unit));
            }
            x += 43.0 * unit;
        }
        out
    }

    // * the lanterns on the bridge: one where it leaves the bank, and one over every pier
    pub fn bridge_lamps(&self) -> Vec<(f32, f32)> {
        let unit = self.unit;
        let mut at = vec![self.bridge + 2.0 * unit];
        at.extend(self.piers());
        at.into_iter()
            .filter(|&x| x < self.width + 2.0 * unit)
            .map(|x| (x, self.deck(x) - 8.6 * unit))
            .collect()
    }
}

// * far hills, with snow on the highest of them
pub fn hills(canvas: &mut Canvas, place: &Place, snowy: bool) {
    let unit = place.unit;
    for x in 0..canvas.width {
        let xf = x as f32 / unit;
        let rise = 0.1 + 0.17 * noise(xf / 52.0 + 3.0, 71) + 0.04 * noise(xf / 12.0, 72) + 0.012 * noise(xf / 3.0, 73);
        let top = place.shore as f32 - place.height * rise;
        for y in top as i32..place.shore {
            let yf = y as f32 / unit;
            let gully = noise2(xf / 5.0 + yf / 8.0, yf / 13.0, 74);
            let color = Rgb(56, 84, 104).lerp(Rgb(108, 136, 146), bands(gully, 4.0, x, y, 0.1));
            let white = snowy || y as f32 - top < place.height * 0.025 * (0.4 + gully);
            canvas.set(x, y, if white { color.lerp(SNOW, 0.6) } else { color });
        }
    }
}

// * the wooded hill beyond the bridge and the castle on it: a curtain wall between two towers, and the keep
pub fn castle(canvas: &mut Canvas, place: &Place, panes: &mut Panes) {
    let unit = place.unit;
    let middle = place.width * layout::CASTLE;
    let crest = |x: f32| {
        let dx = (x - middle) / unit;
        let lift = (1.0 - (dx / 125.0).powi(2)).max(0.0).powf(1.5);
        place.shore as f32 - (37.0 * lift + 3.0 * (noise(dx / 9.0, 81) - 0.5) * lift.sqrt()) * unit
    };
    for x in 0..canvas.width {
        let top = crest(x as f32);
        for y in top as i32..place.shore {
            let (xf, yf) = (x as f32 / unit, y as f32 / unit);
            let fold = noise2(xf / 7.0 - yf / 9.0, yf / 6.0, 82);
            canvas.set(
                x,
                y,
                Rgb(40, 70, 82).lerp(Rgb(74, 106, 104), bands(fold, 3.0, x, y, 0.1)),
            );
        }
    }
    let foot = crest(middle) + 2.0 * unit;
    let stone = [Rgb(44, 68, 86), Rgb(76, 104, 118), Rgb(126, 156, 160)];
    let slate = [Rgb(46, 74, 98), Rgb(96, 128, 146)];
    // the curtain wall, with its battlements
    for x in (middle - 22.0 * unit) as i32..=(middle + 22.0 * unit) as i32 {
        let dx = (x as f32 + 0.5 - middle) / unit;
        let merlon = (dx / 1.6).rem_euclid(2.0) < 1.0;
        let top = foot - (7.0 + if merlon { 1.3 } else { 0.0 }) * unit;
        for y in top as i32..(crest(x as f32) + unit) as i32 {
            canvas.set(x, y, stone[if (y as f32) < top + unit { 2 } else { 1 }]);
        }
    }
    // across from the middle of the hill, half width, height and the height of the roof, in units
    let parts = [
        (3.0f32, 7.5f32, 21.0f32, 7.0f32),
        (10.0, 2.6, 27.0, 5.5),
        (-22.0, 3.4, 12.0, 5.0),
        (22.0, 3.8, 14.0, 5.5),
    ];
    for (i, (dx, half, tall, roof)) in parts.into_iter().enumerate() {
        let center_x = middle + dx * unit;
        for y in (foot - (tall + roof) * unit) as i32..(foot + 2.0 * unit) as i32 {
            for x in (center_x - (half + 1.0) * unit) as i32..=(center_x + (half + 1.0) * unit) as i32 {
                let (ux, uy) = ((x as f32 + 0.5 - center_x) / unit, (foot - y as f32 - 0.5) / unit);
                let color = if uy > tall {
                    if ux.abs() > (half + 0.8) * (1.0 - (uy - tall) / roof) {
                        continue;
                    }
                    slate[(ux < 0.0) as usize]
                } else if ux.abs() <= half {
                    stone[if ux < -half * 0.3 {
                        2
                    } else if ux < half * 0.4 {
                        1
                    } else {
                        0
                    }]
                } else {
                    continue;
                };
                canvas.set(x, y, color);
            }
        }
        for j in 0..2u32 {
            let bottom = tall - 5.0 - 6.0 * j as f32;
            let across = if half > 5.0 { -3.0 + 5.0 * j as f32 } else { -0.6 };
            let pane = Pane {
                origin_x: center_x,
                origin_y: foot,
                left: across,
                right: across + 1.2,
                bottom,
                top: bottom + 2.2,
                big: false,
                seed: 3000 + i as u32 * 8 + j,
            };
            pane.each(unit, |x, y, _| canvas.set(x, y, Rgb(26, 46, 66)));
            panes.add(canvas, unit, pane);
        }
    }
}

// * the river bank above the bridge: a low line of far trees
pub fn reach(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    for x in ((place.bridge - 26.0 * unit) as i32).max(0)..canvas.width {
        let xf = x as f32 / unit;
        let (trees, lump) = (noise(xf / 5.0, 85), noise(xf / 19.0, 86));
        let top = place.shore as f32 - (1.6 + 5.5 * trees * trees * (0.4 + lump)) * unit;
        for y in top as i32..place.shore {
            let strand = (place.shore - y) as f32 <= 1.2 * unit;
            let leaf = noise2(xf / 3.0, y as f32 / (2.0 * unit), 87);
            let color = if strand {
                Rgb(104, 118, 104)
            } else {
                Rgb(42, 72, 76).lerp(Rgb(70, 100, 90), bands(leaf, 2.0, x, y, 0.1))
            };
            canvas.set(x, y, color);
        }
    }
}

// * the streets behind: roofs and gables over the quay houses, and a church steeple
pub fn back_row(canvas: &mut Canvas, place: &Place, panes: &mut Panes) {
    let unit = place.unit;
    let every = 21.0 * unit;
    for i in 0..((place.bridge + 8.0 * unit) / every).ceil().min(80.0) as u32 {
        let roll = |j: u32| random2(i + 2000, j);
        let center_x = (i as f32 + 0.2 + 0.6 * roll(0)) * every - 4.0 * unit;
        let half = (8.0 + 5.0 * roll(1)) * unit;
        let wall = (42.0 + 17.0 * roll(2)) * unit;
        let rise = half * (0.9 + 0.5 * roll(3));
        let (body, roof) = (PLASTER[(roll(4) * 4.99) as usize], ROOFS[(roll(5) * 2.99) as usize]);
        for y in (place.floor - wall - rise) as i32..place.floor as i32 {
            for x in (center_x - half - unit) as i32..=(center_x + half + unit) as i32 {
                let (dx, up) = (x as f32 + 0.5 - center_x, place.floor - y as f32 - 0.5 - wall);
                let color = if up > 0.0 {
                    if dx.abs() > (half + unit) * (1.0 - up / rise) {
                        continue;
                    }
                    roof[if dx < 0.0 { 2 } else { 1 }]
                } else if dx.abs() <= half {
                    if up > -1.2 * unit {
                        body[0]
                    } else {
                        body[if dx > half * 0.5 { 0 } else { 1 }]
                    }
                } else {
                    continue;
                };
                canvas.set(x, y, color);
            }
        }
        // a chimney, and rows of small windows; only the highest show over the roofs in front
        if roll(6) < 0.6 {
            let chimney_x = center_x + half * 0.5;
            canvas.rect(
                (chimney_x - 1.2 * unit) as i32,
                (place.floor - wall - rise * 0.5 - 6.0 * unit) as i32,
                (chimney_x + 1.2 * unit).ceil() as i32,
                (place.floor - wall - rise * 0.4) as i32,
                BRICK[1],
            );
        }
        let columns = ((half * 2.0 / unit - 3.0) / 4.8).floor().max(1.0) as u32;
        for j in 0..columns * 3 {
            let (column, row) = ((j % columns) as f32, (j / columns) as f32);
            if roll(8 + j) < 0.8 {
                let left = (column - (columns - 1) as f32 * 0.5) * 4.8 - 0.9;
                let bottom = wall / unit - 6.2 - 7.0 * row;
                let pane = Pane {
                    origin_x: center_x,
                    origin_y: place.floor,
                    left,
                    right: left + 1.8,
                    bottom,
                    top: bottom + 2.8,
                    big: false,
                    seed: 2500 + i * 16 + j,
                };
                pane.each(unit, |x, y, _| canvas.set(x, y, GLASS[0].lerp(body[0], 0.3)));
                panes.add(canvas, unit, pane);
            }
        }
    }
    // the church: a square steeple with louvers for the bells, and a slate spire
    let (center_x, foot) = (place.tower + 41.0 * unit, place.floor);
    if center_x < place.bridge - 4.0 * unit {
        for y in (foot - 80.0 * unit) as i32..foot as i32 {
            for x in (center_x - 7.0 * unit) as i32..=(center_x + 7.0 * unit) as i32 {
                let (ux, uy) = ((x as f32 + 0.5 - center_x) / unit, (foot - y as f32 - 0.5) / unit);
                let color = if uy > 61.0 {
                    let share = (uy - 61.0) / 17.0;
                    if ux.abs() > 5.6 * (1.0 - share) + 0.9 * (1.0 - share).powi(5) {
                        continue;
                    }
                    ROOFS[0][if ux < -0.3 { 3 } else { 1 }]
                } else if ux.abs() > 4.8 {
                    continue;
                } else if (52.0..58.0).contains(&uy) && ux.abs() < 1.6 {
                    if (uy * 1.1).fract() < 0.4 { ASHLAR[0] } else { ASHLAR[1] }
                } else if uy > 59.8 || (49.0..50.0).contains(&uy) {
                    ASHLAR[4]
                } else {
                    ASHLAR[if ux < -1.6 { 3 } else { 2 }]
                };
                canvas.set(x, y, color);
            }
        }
        // the cross on top
        let top = foot - 78.0 * unit;
        canvas.line(center_x, top, center_x, top - 4.0 * unit, 0.3, 0.3, Rgb(150, 130, 70));
        canvas.line(
            center_x - 1.3 * unit,
            top - 2.6 * unit,
            center_x + 1.3 * unit,
            top - 2.6 * unit,
            0.3,
            0.3,
            Rgb(150, 130, 70),
        );
    }
}

// * the masonry: the wall of the far quay, and the bridge on round arches
pub fn masonry(canvas: &mut Canvas, place: &Place, bridge: bool, snowy: bool) {
    let unit = place.unit;
    // a drain in the quay wall: dark, so nothing shows through it
    let drain = Arch {
        x: place.tower - 24.0 * unit,
        top: place.shore as f32 - 5.0 * unit,
        half: 2.4 * unit,
        foot: place.shore as f32,
    };
    canvas.rect(
        (drain.x - drain.half) as i32 - 1,
        drain.top as i32,
        (drain.x + drain.half) as i32 + 2,
        place.shore,
        Rgb(12, 18, 22),
    );
    let mut openings = if bridge { place.arches() } else { Vec::new() };
    openings.push(drain);
    let piers = if bridge { place.piers() } else { Vec::new() };
    // ? the kit's wall stones are sized for something near, so they are laid at about half size here
    let wall = Wall {
        ground: place.shore,
        unit: unit * 0.55,
        snowy,
        openings: &openings,
        piers: &piers,
    };
    wall.paint(canvas, |x| {
        let xf = x as f32;
        if xf < place.bridge {
            place.floor as i32
        } else if bridge {
            place.deck(xf) as i32
        } else {
            place.shore
        }
    });
    // steps down to the water beside the tower
    let (steps_x, wide) = (place.tower + 16.0 * unit, 9.0 * unit);
    for x in steps_x as i32..(steps_x + wide) as i32 {
        let along = (x as f32 - steps_x) / wide;
        let tread = place.floor + (along * 5.0).floor() / 5.0 * (layout::WALL - 0.6) * unit;
        for y in place.floor as i32..place.shore {
            let color = if (y as f32) < tread {
                Rgb(14, 20, 24)
            } else if (y as f32) < tread + (0.8 * unit).max(1.0) {
                ASHLAR[4]
            } else {
                ASHLAR[1]
            };
            canvas.set(x, y, color);
        }
    }
    if !bridge {
        return;
    }
    // the cutwaters: a prow on every pier
    for pier in piers {
        for y in place.shore - (8.0 * unit) as i32..place.shore {
            let up = (place.shore - y) as f32 / unit;
            let half = (3.6 - up * 0.3) * unit;
            for x in (pier - half) as i32..=(pier + half) as i32 {
                let side = (x as f32 + 0.5 - pier) / half.max(0.5);
                let color = if up > 7.0 {
                    ASHLAR[3]
                } else if up < 1.0 {
                    MOSS[0]
                } else {
                    crate::kit::stone::tone(if side < 0.0 { 3.4 } else { 1.6 }, x, y)
                };
                canvas.set(x, y, color);
            }
        }
    }
    // the coping of the parapet
    for x in (place.bridge as i32).max(0)..canvas.width {
        let top = place.deck(x as f32) as i32;
        let lip = (0.9 * unit).max(1.0) as i32;
        canvas.rect(x, top - lip, x + 1, top, if snowy { SNOW } else { ASHLAR[3] });
    }
}

// * the houses along the quay, left to right: both sides of the tower, up to the bridge
pub fn row(place: &Place) -> Vec<House> {
    let unit = place.unit;
    let mut out = house::street(-5.0 * unit, place.tower - 12.5 * unit, unit, 40);
    out.extend(house::street(
        place.tower + 12.5 * unit,
        place.bridge - 17.0 * unit,
        unit,
        140,
    ));
    out
}

// * the clock tower: a gateway at its foot, the clock, the belfry and a green copper spire
pub fn tower(canvas: &mut Canvas, place: &Place, panes: &mut Panes) {
    let unit = place.unit;
    let (middle_x, base) = (place.tower, place.floor);
    for y in (base - (SPIRE + 5.0) * unit) as i32..base.ceil() as i32 {
        for x in (middle_x - 14.0 * unit) as i32..=(middle_x + 14.0 * unit) as i32 {
            let (ux, uy) = ((x as f32 + 0.5 - middle_x) / unit, (base - y as f32 - 0.5) / unit);
            if let Some(color) = spire(ux, uy).or_else(|| shaft(ux, uy)) {
                canvas.set(x, y, color);
            }
        }
    }
    // two narrow windows on the stair
    for (i, bottom) in [16.5f32, 24.5].into_iter().enumerate() {
        let pane = Pane {
            origin_x: middle_x,
            origin_y: base,
            left: -0.8,
            right: 0.8,
            bottom,
            top: bottom + 4.2,
            big: false,
            seed: 3500 + i as u32,
        };
        pane.each(unit, |x, y, _| canvas.set(x, y, GLASS[0]));
        panes.add(canvas, unit, pane);
    }
}

// * the roof of the tower: its three faces, the rod on top and the ball on the rod
fn spire(ux: f32, uy: f32) -> Option<Rgb> {
    let foot = 63.2;
    if uy <= foot {
        return None;
    }
    let gold = Rgb(196, 164, 84);
    if uy > SPIRE {
        let ball = ux * ux + (uy - SPIRE - 1.2).powi(2) < 1.0;
        return (ball || (ux.abs() < 0.45 && uy < SPIRE + 4.0)).then_some(gold);
    }
    let share = (uy - foot) / (SPIRE - foot);
    let half = 10.2 * (1.0 - share) + 1.8 * (1.0 - share).powi(6);
    if ux.abs() > half {
        return None;
    }
    let seam = ((uy - foot) / 1.7).fract() < 0.24;
    let face = if ux < -half * 0.3 {
        3
    } else if ux < half * 0.36 {
        2
    } else {
        1
    };
    Some(VERDIGRIS[face - seam as usize])
}

// * the stonework of the tower below its roof
fn shaft(ux: f32, uy: f32) -> Option<Rgb> {
    let away = ux.abs();
    if !(0.0..=63.2).contains(&uy) {
        return None;
    }
    // the two cornices stand out; the belfry between them is a little narrower than the shaft
    if (62.0..=63.2).contains(&uy) {
        return (away <= 10.9).then_some(ASHLAR[4]);
    }
    if (50.0..=51.6).contains(&uy) {
        return (away <= 12.4).then_some(ASHLAR[if uy < 50.6 { 2 } else { 4 }]);
    }
    let belfry = uy > 51.6;
    if away > if belfry { 9.6 } else { 11.0 } {
        return None;
    }
    if belfry {
        // the openings, and the bells in them
        let from = (away - 4.3).abs();
        if ((53.4..=57.8).contains(&uy) && from <= 2.2) || (uy > 57.8 && from * from + (uy - 57.8).powi(2) <= 4.84) {
            let bell = from < 1.2 && (54.6..57.0).contains(&uy);
            return Some(if bell { Rgb(128, 100, 52) } else { Rgb(14, 18, 24) });
        }
    }
    // the gateway, with cut stones around its arch
    let gate = |half: f32| away <= half && (uy <= 7.4 || away * away + (uy - 7.4).powi(2) <= half * half);
    if gate(4.6) {
        return Some(if uy < 3.0 && away < 2.4 {
            Rgb(54, 62, 66)
        } else {
            Rgb(14, 18, 22)
        });
    }
    if gate(6.0) {
        let turn = if uy > 7.4 { (uy - 7.4).atan2(ux) * 4.0 } else { uy / 1.6 };
        return Some(ASHLAR[if turn.rem_euclid(1.0) < 0.14 { 2 } else { 4 }]);
    }
    // the clock: a pale face in a dark rim, with a stroke for every hour
    let (dx, dy) = (ux, uy - DIAL.0);
    let distance = (dx * dx + dy * dy).sqrt();
    if distance <= DIAL.1 + 0.9 {
        let hour = dx.atan2(dy).rem_euclid(TAU / 12.0);
        let stroke = !(0.11..TAU / 12.0 - 0.11).contains(&hour) && distance > DIAL.1 * 0.7 && distance < DIAL.1 * 0.92;
        return Some(if distance > DIAL.1 {
            Rgb(60, 48, 38)
        } else if stroke {
            Rgb(60, 52, 46)
        } else {
            Rgb(228, 218, 186)
        });
    }
    if (32.4..=33.6).contains(&uy) {
        return Some(ASHLAR[4]);
    }
    let course = (uy / 2.2).floor();
    let along = (ux + 40.0 + course * 1.7) / 4.2;
    let joint = (uy / 2.2).fract() < 0.17 || along.fract() < 0.09;
    let mut tone = 2.9 - ux * 0.09 + (random2(at(along as i32, course as i32), 97) - 0.5) * 1.2;
    if away > 9.2 && !belfry && course as i32 % 2 == 0 {
        tone += 0.9;
    }
    if joint {
        tone -= 1.3;
    }
    // each cornice throws a shadow on the wall under it
    if (48.4..50.0).contains(&uy) || uy > 60.6 {
        tone -= 1.2;
    }
    Some(ASHLAR[(tone.clamp(0.0, 4.0) + 0.3) as usize])
}

// * the hands of the clock at the scene's hour; after dark a lamp lights its face
pub fn clock(canvas: &mut Canvas, place: &Place, env: &Env, lamp: f32, tint: impl Fn(Rgb) -> Rgb) {
    let unit = place.unit;
    let (center_x, center_y, radius) = place.clock();
    if lamp > 0.0 {
        for y in (center_y - radius) as i32..=(center_y + radius) as i32 {
            for x in (center_x - radius) as i32..=(center_x + radius) as i32 {
                let distance = ((x as f32 + 0.5 - center_x).powi(2) + (y as f32 + 0.5 - center_y).powi(2)).sqrt();
                if distance < radius - 0.3 {
                    canvas.blend(x, y, Rgb(255, 232, 168), 0.82 * lamp);
                }
            }
        }
        glow(
            canvas,
            center_x,
            center_y,
            radius * 2.3,
            Rgb(255, 214, 140),
            0.22 * lamp,
            4.0,
        );
    }
    let ink = Rgb(26, 22, 24).lerp(tint(Rgb(40, 34, 34)), 1.0 - lamp);
    let hour = env.hour.rem_euclid(12.0) / 12.0 * TAU;
    let minute = env.hour.fract() * TAU;
    for (turn, long, stout) in [(minute, 0.82, 0.32), (hour, 0.54, 0.5)] {
        canvas.line(
            center_x,
            center_y,
            center_x + turn.sin() * radius * long,
            center_y - turn.cos() * radius * long,
            stout * unit,
            stout * unit,
            ink,
        );
    }
}

// * what stands in the street and on the bridge: lamps, a market stall, bollards along the water
pub fn street(canvas: &mut Canvas, place: &Place, lamps: bool, bridge: bool) {
    let unit = place.unit;
    // bollards along the edge of the quay
    let mut x = 6.0 * unit;
    while x < place.bridge - 4.0 * unit {
        canvas.rect(
            x as i32,
            (place.floor - 1.8 * unit) as i32,
            (x + (1.1 * unit).max(1.0)) as i32,
            place.floor as i32,
            IRON,
        );
        x += 14.5 * unit;
    }
    // a stall under the tower, with a striped awning
    let (stall_x, stall_y) = (place.tower - 19.5 * unit, place.floor);
    for y in (stall_y - 8.6 * unit) as i32..stall_y as i32 {
        for x in stall_x as i32..(stall_x + 8.0 * unit) as i32 {
            let (ux, uy) = ((x as f32 + 0.5 - stall_x) / unit, (stall_y - y as f32 - 0.5) / unit);
            let color = if uy > 6.2 {
                let stripe = ((ux + (uy - 6.2) * 0.4) / 1.6).floor() as i32 % 2 == 0;
                if stripe { FRAME } else { TRIM[1] }
            } else if !(0.5..7.5).contains(&ux) {
                TIMBER[1]
            } else if uy < 3.4 {
                TIMBER[2]
            } else if uy < 4.4 {
                BLOOM[(ux * 0.7) as usize % 3]
            } else {
                continue;
            };
            canvas.set(x, y, color);
        }
    }
    if lamps {
        for at in place.street_lamps() {
            props::lamp(canvas, at, 11.0 * unit, unit);
        }
        if bridge {
            for at in place.bridge_lamps() {
                props::lamp(canvas, at, 8.6 * unit, unit);
            }
        }
    }
}

// * the small boats tied up under the far quay
pub fn moorings(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let paint = [TRIM[0], TRIM[4], TRIM[1], TRIM[3]];
    let mut i = 0u32;
    let mut left = 30.0 * unit;
    while left < place.bridge - 22.0 * unit && i < 40 {
        let long = (11.0 + 5.0 * random(i + 3700)) * unit;
        // nothing ties up across the steps
        if (left + long * 0.5 - (place.tower + 20.0 * unit)).abs() > 12.0 * unit {
            let hull = paint[i as usize % 4];
            for y in place.shore - (2.8 * unit).max(2.0) as i32..place.shore {
                let up = (place.shore - y) as f32 / unit;
                let (bow, stern) = ((2.8 - up) * 0.9 * unit, (2.8 - up) * 0.4 * unit);
                for x in (left + stern) as i32..(left + long - bow) as i32 {
                    canvas.set(x, y, if up > 2.0 { FRAME } else { hull.scale(0.4 + 0.25 * up) });
                }
            }
            if i % 2 == 0 {
                let mast = left + long * 0.45;
                canvas.line(
                    mast,
                    place.shore as f32 - 2.0 * unit,
                    mast,
                    place.shore as f32 - 12.0 * unit,
                    0.3,
                    0.3,
                    TIMBER[2],
                );
            }
        }
        left += long + (16.0 + 30.0 * random(i + 3800)) * unit;
        i += 1;
    }
}

// * the lime tree in the square where the bridge begins
pub fn lime(canvas: &mut Canvas, place: &Place) {
    let unit = place.unit;
    let (trunk, base) = (place.bridge - 8.5 * unit, place.floor);
    let girth = (1.1 * unit).max(0.5);
    for y in (base - 15.0 * unit) as i32..base as i32 {
        for x in (trunk - girth).round() as i32..(trunk + girth).round().max(trunk.round() + 1.0) as i32 {
            canvas.set(x, y, BARK[if (x as f32) < trunk { 3 } else { 1 }]);
        }
    }
    for (i, (dx, up, radius)) in [
        (0.0f32, 20.0f32, 7.5f32),
        (-4.6, 16.5, 5.4),
        (4.4, 17.0, 5.6),
        (0.6, 25.0, 5.2),
    ]
    .into_iter()
    .enumerate()
    {
        foliage(
            canvas,
            (trunk + dx * unit, base - up * unit),
            (radius * unit, radius * 0.78 * unit),
            unit,
            3900 + i as u32,
            &CANOPY,
        );
    }
}

// * ivy: up one corner of the tower, and hanging over the bridge parapet
pub fn ivy(canvas: &mut Canvas, place: &Place, tower: bool, bridge: bool) {
    let unit = place.unit;
    if tower {
        for (i, (dx, up, radius)) in [
            (9.4f32, 4.0f32, 3.6f32),
            (10.0, 10.0, 3.0),
            (9.2, 16.0, 2.6),
            (10.2, 22.0, 2.0),
        ]
        .into_iter()
        .enumerate()
        {
            foliage(
                canvas,
                (place.tower + dx * unit, place.floor - up * unit),
                (radius * unit, radius * 1.2 * unit),
                unit,
                3950 + i as u32,
                &IVY,
            );
        }
    }
    if bridge {
        for (i, x) in place.piers().into_iter().enumerate() {
            let x = x - (9.0 + 5.0 * random(i as u32 + 3960)) * unit;
            let top = place.deck(x);
            foliage(
                canvas,
                (x, top + 1.5 * unit),
                (4.2 * unit, 2.0 * unit),
                unit,
                3970 + i as u32,
                &IVY,
            );
            for j in 0..3 {
                let vine_x = x + (j as f32 - 1.0) * 2.6 * unit;
                vine(
                    canvas,
                    vine_x,
                    top + 2.0 * unit,
                    (4.0 + 4.0 * random(i as u32 * 3 + j + 3980)) * unit,
                    unit,
                    0.1,
                    &IVY,
                );
            }
        }
    }
}
