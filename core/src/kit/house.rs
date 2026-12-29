// * town houses, no two alike, set out in units from the left foot; windows are handed on as panes that can be lit
use crate::canvas::Canvas;
use crate::kit::flora::{IVY, MOSS};
use crate::kit::glass::{Pane, Panes};
use crate::util::{Rgb, at, fbm, random, random2};

pub const TIMBER: [Rgb; 3] = [Rgb(34, 24, 20), Rgb(56, 40, 30), Rgb(84, 60, 42)];

// * painted render, shadow to light: cream, ochre, rose, sage and a faded blue
pub const PLASTER: [[Rgb; 3]; 5] = [
    [Rgb(164, 150, 118), Rgb(204, 192, 154), Rgb(230, 220, 186)],
    [Rgb(146, 108, 62), Rgb(188, 146, 82), Rgb(214, 178, 108)],
    [Rgb(142, 92, 84), Rgb(184, 126, 110), Rgb(210, 158, 138)],
    [Rgb(92, 114, 104), Rgb(126, 150, 132), Rgb(162, 182, 156)],
    [Rgb(96, 116, 130), Rgb(128, 150, 160), Rgb(166, 186, 188)],
];

// * dressed stone, warmer and paler than the old masonry of the quay
pub const ASHLAR: [Rgb; 5] = [
    Rgb(58, 58, 60),
    Rgb(86, 84, 80),
    Rgb(114, 110, 98),
    Rgb(144, 138, 118),
    Rgb(176, 168, 142),
];

pub const BRICK: [Rgb; 4] = [Rgb(70, 38, 34), Rgb(104, 56, 44), Rgb(134, 76, 54), Rgb(162, 100, 70)];

// * roofs, shadow to light: slate, red tile, and old tile gone brown
pub const ROOFS: [[Rgb; 4]; 3] = [
    [Rgb(28, 38, 52), Rgb(44, 58, 74), Rgb(66, 82, 96), Rgb(98, 114, 122)],
    [Rgb(78, 36, 30), Rgb(118, 56, 40), Rgb(154, 82, 52), Rgb(190, 116, 74)],
    [Rgb(46, 42, 34), Rgb(72, 64, 46), Rgb(100, 88, 58), Rgb(132, 118, 78)],
];

// * snow lying on a roof, shadow to light
const DRIFT: [Rgb; 3] = [Rgb(170, 188, 214), Rgb(206, 220, 236), Rgb(240, 245, 250)];

// * paint for doors and shutters
pub const TRIM: [Rgb; 5] = [
    Rgb(36, 84, 82),
    Rgb(120, 44, 40),
    Rgb(48, 82, 50),
    Rgb(44, 64, 104),
    Rgb(84, 58, 36),
];

// * a dark window, and the sky caught in it
pub const GLASS: [Rgb; 2] = [Rgb(26, 38, 52), Rgb(58, 80, 98)];

pub const FRAME: Rgb = Rgb(222, 212, 184);

pub const BLOOM: [Rgb; 3] = [Rgb(206, 70, 62), Rgb(232, 196, 92), Rgb(226, 140, 170)];

// * the height of a ground floor and of every floor above it, in units
const GROUND: f32 = 11.0;

const STORY: f32 = 10.0;

pub struct House {
    // * its left edge, in pixels
    left: f32,
    // * its width in units, and how many floors it has
    wide: f32,
    floors: u32,
    // * what it is built of: 0 timber frame, 1 painted render, 2 stone or brick
    walls: u8,
    // * whether the gable faces the street, or the eaves; a stone gable may go up in steps
    gable: bool,
    stepped: bool,
    // * which of the plasters, roofs and paints it has
    shade: usize,
    roof: usize,
    trim: usize,
    // * a shop on the ground floor: 0 none, 1 with an awning, 2 with a name board
    shop: u8,
    // * the middle of the door, in units from the left edge
    door: f32,
    seed: u32,
}

// * houses for a stretch of street, left to right, between `from` and `to` in pixels; `seed` varies each house.
// * together they fill the stretch exactly; a stretch too short for a house gets none
pub fn street(from: f32, to: f32, unit: f32, seed: u32) -> Vec<House> {
    let mut out = Vec::new();
    let long = (to - from) / unit;
    if long < 15.0 {
        return out;
    }
    let count = ((long / 27.0).round().max(1.0) as u32).min(60);
    let share: Vec<f32> = (0..count).map(|i| 0.8 + 0.45 * random(seed + i * 11)).collect();
    let all: f32 = share.iter().sum();
    let mut left = from;
    for (i, part) in share.into_iter().enumerate() {
        let house_seed = seed + i as u32 * 11;
        let roll = |j: u32| random(house_seed + j);
        let wide = long * part / all;
        let walls = if roll(1) < 0.4 {
            0
        } else if roll(1) < 0.72 {
            1
        } else {
            2
        };
        let gable = roll(2) < 0.58;
        out.push(House {
            left,
            wide,
            floors: 2 + (roll(3) * 2.6) as u32,
            walls,
            gable,
            stepped: walls == 2 && gable && roll(4) < 0.7,
            shade: (roll(5) * 4.99) as usize,
            roof: (roll(6) * 2.99) as usize,
            trim: (roll(7) * 4.99) as usize,
            shop: if roll(8) < 0.45 { 1 + (roll(9) < 0.5) as u8 } else { 0 },
            door: if roll(10) < 0.5 { 4.6 } else { wide - 4.6 },
            seed: house_seed,
        });
        left += wide * unit;
    }
    out
}

impl House {
    // * the height of the wall, up to the eaves
    fn wall(&self) -> f32 {
        GROUND + STORY * (self.floors - 1) as f32
    }

    // * how far the roof rises above the wall
    fn rise(&self) -> f32 {
        if self.gable {
            self.wide * 0.5 * (0.92 + 0.2 * random(self.seed + 3))
        } else {
            10.6 + 3.4 * random(self.seed + 3)
        }
    }

    // * the windows of an upper floor: how many, and how far apart
    fn columns(&self) -> (u32, f32) {
        let count = ((self.wide - 3.0) / 8.5).floor().max(1.0);
        (count as u32, self.wide / count)
    }

    // * where dormers sit on a roof that shows its slope to the street
    fn dormers(&self) -> Vec<f32> {
        if self.gable {
            Vec::new()
        } else if self.wide > 27.0 {
            vec![self.wide * 0.27, self.wide * 0.73]
        } else {
            vec![self.wide * 0.5]
        }
    }

    // * the chimney: its middle, where it comes out of the roof, and its top; a stepped gable hides its own
    fn flue(&self) -> Option<(f32, f32, f32)> {
        let (wall, rise) = (self.wall(), self.rise());
        let side = if random(self.seed + 13) < 0.5 { 0.26 } else { 0.74 };
        if self.stepped {
            None
        } else if self.gable {
            Some((self.wide * side, wall + rise * 0.45, wall + rise * 0.52 + 7.0))
        } else {
            Some((self.wide * side, wall + rise - 1.0, wall + rise + 5.2))
        }
    }

    // * the glass of every window: left, right, bottom, top, in units from the left foot of the house
    fn glass(&self) -> Vec<(f32, f32, f32, f32)> {
        let mut out = Vec::new();
        let (wall, rise) = (self.wall(), self.rise());
        let (count, apart) = self.columns();
        for floor in 1..self.floors {
            let bottom = GROUND + (floor - 1) as f32 * STORY + 2.8;
            for i in 0..count {
                let center = apart * (i as f32 + 0.5);
                out.push((center - 2.1, center + 2.1, bottom, bottom + 5.4));
            }
        }
        // on the ground floor the door takes one end, a shop or parlor window the rest
        let (from, to) = if self.door < self.wide * 0.5 {
            (self.door + 4.6, self.wide - 2.2)
        } else {
            (2.2, self.door - 4.6)
        };
        if self.shop > 0 && to - from > 6.0 {
            out.push((from, to, 3.0, 8.0));
        } else if to - from > 4.2 {
            let center = (from + to) * 0.5;
            out.push((center - 2.1, center + 2.1, 3.6, 8.4));
        }
        if self.gable && rise > 10.6 {
            let center = self.wide * 0.5;
            out.push((center - 1.5, center + 1.5, wall + 2.4, wall + 6.0));
        }
        for center in self.dormers() {
            out.push((center - 1.5, center + 1.5, wall + 1.9, wall + 5.3));
        }
        out
    }
}

// * what is worked out about a house before painting it
struct Plan<'a> {
    house: &'a House,
    unit: f32,
    wall: f32,
    rise: f32,
    middle: f32,
    glass: Vec<(f32, f32, f32, f32)>,
    dormers: Vec<f32>,
    flue: Option<(f32, f32, f32)>,
    plants: bool,
    snowy: bool,
}

impl Plan<'_> {
    // * the color of the house at a place in units from its left foot; None outside it
    fn ink(&self, ux: f32, uy: f32) -> Option<Rgb> {
        let house = self.house;
        let (wall, rise, middle) = (self.wall, self.rise, self.middle);
        let (from_middle, up) = (ux - middle, uy - wall);
        let roof = ROOFS[house.roof];
        // windows first: a frame, and dark glass until a lamp is lit behind it
        for &(left, right, bottom, top) in &self.glass {
            if ux >= left - 0.8 && ux <= right + 0.8 && uy >= bottom - 0.8 && uy <= top + 0.8 {
                let pane = Pane {
                    origin_x: 0.0,
                    origin_y: 0.0,
                    left,
                    right,
                    bottom,
                    top,
                    big: true,
                    seed: 0,
                };
                return Some(if !pane.glass(ux, uy, self.unit) {
                    if house.walls == 0 { TIMBER[2] } else { FRAME }
                } else if ((ux - left) + (uy - bottom)).rem_euclid(4.6) < 0.8 {
                    GLASS[1]
                } else {
                    GLASS[0]
                });
            }
        }
        if house.stepped {
            // a stone gable that goes up in steps, each with a pale cap
            if up > 0.0 {
                let steps = (rise / 3.2).ceil();
                let step = (up / 3.2).floor();
                let half = |level: f32| middle - level * (middle - 2.4) / steps;
                if step < steps && from_middle.abs() <= half(step) {
                    let open = step + 1.0 >= steps || from_middle.abs() > half(step + 1.0);
                    let cap = (up / 3.2).fract() > 0.74 && open;
                    return Some(if cap { ASHLAR[4] } else { self.stone(ux, uy) });
                }
            }
        } else if house.gable {
            if (-1.0..=rise + 2.2).contains(&up) {
                let outer = (middle + 1.8) * (1.0 - up / (rise + 2.2));
                let inner = middle * (1.0 - up / rise);
                if from_middle.abs() <= outer && from_middle.abs() >= inner - 0.4 {
                    // roof edge: lit on the left slope, dark under the overhang
                    let tone = if from_middle.abs() < inner + 0.3 {
                        0
                    } else if from_middle.abs() > outer - 0.75 {
                        if from_middle < 0.0 { 3 } else { 2 }
                    } else if from_middle < 0.0 {
                        2
                    } else {
                        1
                    };
                    return Some(roof[tone]);
                }
                if up > 0.0 && from_middle.abs() < inner - 0.4 {
                    let color = self.attic(from_middle, up, ux, uy);
                    return Some(if from_middle.abs() > inner - 1.7 {
                        color.scale(0.76)
                    } else {
                        color
                    });
                }
            }
        } else if up >= 0.0 {
            for &dormer in &self.dormers {
                let local = ux - dormer;
                if (5.9..=9.4).contains(&up) && local.abs() <= 3.7 * (1.0 - (up - 5.9) / 3.5) {
                    return Some(roof[if local < 0.0 { 3 } else { 1 }]);
                }
                if (0.5..5.9).contains(&up) && local.abs() <= 2.6 {
                    return Some(PLASTER[house.shade][if local > 1.9 { 0 } else { 2 }]);
                }
            }
            if up <= rise && from_middle.abs() <= middle + 1.4 - up * 0.1 {
                return Some(self.tiles(ux, up));
            }
        }
        // the chimney stands behind the roof, with two pots on it
        if let Some((flue_x, foot, top)) = self.flue {
            let offset = ux - flue_x;
            if uy > top && uy <= top + 1.5 && (offset.abs() - 0.9).abs() < 0.5 {
                return Some(ROOFS[1][1]);
            }
            let cap = uy > top - 1.1;
            if uy >= foot && uy <= top && offset.abs() <= if cap { 2.3 } else { 1.8 } {
                let course = (uy / 1.3).fract() < 0.2;
                let lit = 2 - (offset > 0.3) as usize - course as usize;
                return Some(if cap {
                    ASHLAR[4]
                } else if house.walls == 2 {
                    ASHLAR[1 + lit]
                } else {
                    BRICK[lit]
                });
            }
        }
        if !(0.0..=house.wide).contains(&ux) || !(0.0..=wall).contains(&uy) {
            return None;
        }
        let mut color = self.front(ux, uy);
        // the eaves shade the top of the wall, the next house shades the right edge
        if uy > wall - 1.3 && !house.gable {
            color = color.scale(0.76);
        }
        Some(if ux > house.wide - 0.8 { color.scale(0.8) } else { color })
    }

    // * the front below the roof: the door, what goes around the windows, the shop, and the wall
    fn front(&self, ux: f32, uy: f32) -> Rgb {
        let house = self.house;
        let from_door = ux - house.door;
        // the door: boards in the house's paint, framed in timber or stone; a stone house has an arch
        if from_door.abs() <= 3.3 && uy <= 9.3 {
            let arched = house.walls == 2;
            let within = |half: f32, top: f32| {
                from_door.abs() <= half
                    && if arched {
                        uy <= 6.0 || from_door * from_door + (uy - 6.0).powi(2) <= half * half
                    } else {
                        uy <= top
                    }
            };
            if within(2.5, 8.5) {
                return if uy < 0.8 {
                    ASHLAR[4]
                } else if (from_door - 1.5).abs() < 0.45 && (uy - 4.4).abs() < 0.45 {
                    Rgb(214, 178, 96)
                } else if ((from_door + 2.5) / 1.25).fract() < 0.2 || (uy - 6.4).abs() < 0.3 {
                    TRIM[house.trim].scale(0.6)
                } else {
                    TRIM[house.trim]
                };
            }
            if within(3.3, 9.3) {
                return if house.walls == 0 { TIMBER[2] } else { ASHLAR[4] };
            }
        }
        let (_, apart) = house.columns();
        for &(left, right, bottom, top) in &self.glass {
            if bottom >= self.wall {
                continue;
            }
            let shop = bottom < GROUND && right - left > 6.0;
            if shop {
                // a two-color awning, or a name board in gold
                if house.shop == 1 && (8.8..10.9).contains(&uy) && ux >= left - 1.6 && ux <= right + 1.6 {
                    let stripe = (ux / 1.7).floor() as i32 % 2 == 0;
                    let color = if stripe { FRAME } else { TRIM[(house.trim + 1) % 5] };
                    return if uy < 9.4 { color.scale(0.7) } else { color };
                }
                if house.shop == 2 && (9.0..10.8).contains(&uy) && ux >= left - 0.8 && ux <= right + 0.8 {
                    let letter = (ux * 1.2).floor() as i32 % 2 == 0 && (uy - 9.9).abs() < 0.45;
                    let edge = ux < left - 0.2 || ux > right + 0.2;
                    return if letter && !edge {
                        Rgb(214, 178, 96)
                    } else {
                        TRIM[house.trim].scale(0.55)
                    };
                }
            }
            // under the window a stone sill, or a flower box
            if ux >= left - 1.4 && ux <= right + 1.4 && uy < bottom - 0.8 {
                let boxed = self.plants && !shop && random2(house.seed, (left * 3.0 + bottom) as u32) < 0.55;
                if boxed && uy >= bottom - 1.9 {
                    let bloom = random2(at((ux * 1.5) as i32, (uy * 1.5) as i32), house.seed + (bottom as u32));
                    return if bloom < 0.5 {
                        BLOOM[((left + bottom) as usize + house.trim) % 3]
                    } else {
                        IVY[1 + (bloom > 0.8) as usize]
                    };
                }
                if boxed && uy >= bottom - 3.0 {
                    return TIMBER[2];
                }
                if !boxed && uy >= bottom - 1.6 {
                    return ASHLAR[4];
                }
            }
            // shutters, where there is room between windows
            let fits = house.walls != 0 && apart >= 10.4 && bottom > GROUND;
            let beside = (ux >= left - 2.9 && ux < left - 0.8) || (ux > right + 0.8 && ux <= right + 2.9);
            if fits && beside && uy >= bottom - 0.6 && uy <= top + 0.6 {
                let slat = (uy * 1.25).fract() < 0.3;
                let hinge = (ux - (left - 2.9)).abs() < 0.3 || (ux - (right + 2.9)).abs() < 0.3;
                let color = TRIM[house.trim];
                return if slat || hinge { color.scale(0.68) } else { color };
            }
        }
        match house.walls {
            0 => self.timber(ux, uy),
            1 => self.render(ux, uy),
            _ => self.stone(ux, uy),
        }
    }

    // * a timber frame: stone ground floor, a beam under each upper floor, posts at the corners and beside
    // * each window, painted panels between them
    fn timber(&self, ux: f32, uy: f32) -> Rgb {
        let house = self.house;
        if uy < GROUND - 0.9 {
            return self.stone(ux, uy);
        }
        let plaster = PLASTER[house.shade];
        // how far above the beam of its own floor this is
        let over = (uy - GROUND + 0.9).rem_euclid(STORY);
        let (count, apart) = house.columns();
        let column = (ux / apart).floor().clamp(0.0, count as f32 - 1.0);
        let from = (ux - apart * (column + 0.5)).abs();
        let corner = ux < 1.1 || ux > house.wide - 1.1;
        let post = (from - 3.6).abs() < 0.55;
        if over < 1.6 || corner || post {
            return TIMBER[if over < 0.5 { 0 } else { 1 }];
        }
        // a brace crosses the panel between two windows, or between a window and the corner
        if from > 4.2 && apart - 8.4 > 2.4 {
            let (wide, tall) = (apart - 8.4, STORY - 1.6);
            let across = (ux + apart * 0.5).rem_euclid(apart);
            let panel_x = ((across - 4.2) / wide).clamp(0.0, 1.0);
            let panel_y = (over - 1.6) / tall;
            let lean = if (ux / apart + 0.5).floor() as i32 % 2 == 0 {
                panel_x
            } else {
                1.0 - panel_x
            };
            if (lean - panel_y).abs() * wide.min(tall) < 0.6 {
                return TIMBER[1];
            }
        }
        if over < 2.3 { plaster[0] } else { plaster[1] }
    }

    // * painted render: stone corners, a pale band at every floor, damp at the foot
    fn render(&self, ux: f32, uy: f32) -> Rgb {
        let house = self.house;
        let plaster = PLASTER[house.shade];
        let edge = ux.min(house.wide - ux);
        let long = (uy / 2.2).floor() as i32 % 2 == 0;
        if edge < if long { 2.2 } else { 1.3 } {
            return ASHLAR[if (uy / 2.2).fract() < 0.16 { 2 } else { 4 }];
        }
        if uy > GROUND - 0.9 && (uy - GROUND + 0.9).rem_euclid(STORY) < 0.9 {
            return plaster[2];
        }
        let worn = fbm(ux / 9.0 + house.seed as f32, uy / 6.0, 93);
        if uy < 1.6 + 2.0 * worn {
            plaster[0]
        } else if worn > 0.62 {
            plaster[2]
        } else {
            plaster[1]
        }
    }

    // * dressed stone in courses, or brick
    fn stone(&self, ux: f32, uy: f32) -> Rgb {
        let house = self.house;
        if house.walls == 2 && random(house.seed + 12) < 0.45 {
            let course = (uy / 1.25).floor();
            let along = (ux + 40.0 + course * 1.3) / 2.6;
            if (uy / 1.25).fract() < 0.2 || along.fract() < 0.12 {
                return BRICK[0];
            }
            let shade = random2(at(along as i32, course as i32), house.seed);
            return BRICK[1 + (shade * 2.99) as usize];
        }
        let course = (uy / 2.1).floor();
        let along = (ux + 40.0 + course * 1.9) / 3.8;
        let joint = (uy / 2.1).fract() < 0.16 || along.fract() < 0.08;
        let shade = 2.2 + 1.5 * random2(at(along as i32, course as i32), house.seed) - if joint { 1.4 } else { 0.0 };
        ASHLAR[(shade.clamp(0.0, 4.0) + 0.3) as usize]
    }

    // * the wall inside a gable
    fn attic(&self, from_middle: f32, up: f32, ux: f32, uy: f32) -> Rgb {
        let house = self.house;
        match house.walls {
            0 => {
                let collar = self.rise * 0.46;
                let strut = (from_middle.abs() - (self.middle * 0.52 - up * 0.34)).abs() < 0.5 && up < collar;
                if from_middle.abs() < 0.55 || (up - collar).abs() < 0.5 || up < 1.1 || strut {
                    TIMBER[1]
                } else {
                    PLASTER[house.shade][1]
                }
            }
            1 => PLASTER[house.shade][if up < 0.9 { 2 } else { 1 }],
            _ => self.stone(ux, uy),
        }
    }

    // * a roof slope: overlapping courses of tile, moss in the old ones, or snow with tiles showing through
    fn tiles(&self, ux: f32, up: f32) -> Rgb {
        let house = self.house;
        let roof = ROOFS[house.roof];
        let patch = fbm(ux / 6.0 + house.seed as f32, up / 4.0, 91);
        let (course, within) = ((up / 1.5).floor(), (up / 1.5).fract());
        let tile = (ux + 40.0 + course * 0.9) / 1.8;
        let mut shade =
            1.5 + 0.9 * up / self.rise + (random2(at(tile as i32, course as i32), house.seed + 5) - 0.5) * 1.2;
        if within < 0.28 {
            shade -= 1.0;
        }
        if tile.fract() < 0.2 {
            shade -= 0.5;
        }
        if self.snowy && patch < 0.68 {
            return DRIFT[if up < 0.8 {
                0
            } else {
                1 + (patch < 0.5 && within >= 0.28) as usize
            }];
        }
        if up > self.rise - 0.9 {
            return roof[3];
        }
        if up < 0.7 {
            return roof[0];
        }
        if patch > 0.66 && house.roof != 1 && !self.snowy {
            return MOSS[(shade as usize).min(2)];
        }
        roof[(shade.clamp(0.0, 3.4) + 0.3) as usize]
    }
}

// * paints one house standing on the row `floor`, with window flowers if `plants` and roof snow if `snowy`;
// * hands its windows to `panes` and returns the chimney top if a fire burns under it
pub fn paint(
    canvas: &mut Canvas,
    house: &House,
    (unit, floor): (f32, f32),
    (plants, snowy): (bool, bool),
    panes: &mut Panes,
) -> Option<(f32, f32)> {
    let plan = Plan {
        house,
        unit,
        wall: house.wall(),
        rise: house.rise(),
        middle: house.wide * 0.5,
        glass: house.glass(),
        dormers: house.dormers(),
        flue: house.flue(),
        plants,
        snowy,
    };
    let (left, base) = (house.left, floor);
    let (x0, x1) = ((left - 3.0 * unit) as i32, (left + (house.wide + 3.0) * unit) as i32);
    let y0 = (base - (plan.wall + plan.rise + 10.0) * unit) as i32;
    for y in y0..base.ceil() as i32 {
        for x in x0..=x1 {
            let (ux, uy) = ((x as f32 + 0.5 - left) / unit, (base - y as f32 - 0.5) / unit);
            if let Some(color) = plan.ink(ux, uy) {
                canvas.set(x, y, color);
            }
        }
    }
    for (i, &(window_left, window_right, window_bottom, window_top)) in plan.glass.iter().enumerate() {
        let pane = Pane {
            origin_x: left,
            origin_y: base,
            left: window_left,
            right: window_right,
            bottom: window_bottom,
            top: window_top,
            big: true,
            seed: house.seed * 64 + i as u32,
        };
        panes.add(canvas, unit, pane);
    }
    plan.flue
        .filter(|_| random(house.seed + 9) < 0.55)
        .map(|(flue_x, _, top)| (left + flue_x * unit, base - (top + 2.0) * unit))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::light::{HOLE, Stage};

    #[test]
    fn a_street_is_filled_from_end_to_end_and_every_house_has_windows() {
        for (unit, long) in [(1.0f32, 300.0f32), (2.5, 900.0), (0.5, 60.0)] {
            let houses = street(10.0, 10.0 + long, unit, 40);
            assert!(!houses.is_empty());
            assert_eq!(houses[0].left, 10.0);
            let end = houses.last().map(|house| house.left + house.wide * unit).unwrap();
            assert!((end - (10.0 + long)).abs() < 1.0, "the street ends at {end}");

            let (width, height) = (long as i32 + 20, (70.0 * unit) as i32 + 4);
            let (mut stage, mut panes, mut smoking) = (Stage::new(width, height, 0.0), Panes::default(), 0);
            stage.layer(
                true,
                |_| 0.0,
                |canvas| {
                    for house in &houses {
                        let before = panes.len();
                        smoking += paint(canvas, house, (unit, height as f32 - 2.0), (true, false), &mut panes)
                            .is_some() as u32;
                        assert!(panes.len() > before, "a house without a window");
                    }
                    assert!(
                        canvas.pixels.iter().filter(|color| **color != HOLE).count() > (long * 20.0 * unit) as usize
                    );
                },
            );
            // nothing stands in front of these houses, so every window can be lit
            let all = panes.len();
            panes.settle(&stage);
            assert_eq!(panes.len(), all);
            assert!(
                houses.len() < 4 || smoking > 0,
                "no chimney smokes in a street of {}",
                houses.len()
            );
        }
        assert!(
            street(0.0, 20.0, 2.0, 40).is_empty(),
            "ten units is too short for a house"
        );
    }
}
