// * windows with a lamp behind them; once all layers are down only glass still in sight can be lit
use crate::canvas::Canvas;
use crate::env::Env;
use crate::kit::light::{Stage, glow};
use crate::util::{Rgb, noise, random2};

// * share of glass that must show for a window to be lit: (big, small); a lit sliver would look like a stray spark
const SEEN: (f32, f32) = (0.7, 0.85);

// * a window that can be lit: its glass in units, measured from a place in the picture
#[derive(Clone, Copy)]
pub struct Pane {
    // * the place its units are measured from: across, and the row they stand on
    pub origin_x: f32,
    pub origin_y: f32,
    // * left, right, bottom and top of the glass
    pub left: f32,
    pub right: f32,
    pub bottom: f32,
    pub top: f32,
    // * big enough for glazing bars, and to throw light on the wall around it
    pub big: bool,
    pub seed: u32,
}

impl Pane {
    // * whether a place in units is glass, not one of the bars
    pub fn glass(&self, ux: f32, uy: f32, unit: f32) -> bool {
        let inside = ux >= self.left && ux <= self.right && uy >= self.bottom && uy <= self.top;
        let across = self.bottom + (self.top - self.bottom) * 0.58;
        let bar = self.big
            && unit >= 0.9
            && ((ux - (self.left + self.right) * 0.5).abs() < 0.42 || (uy - across).abs() < 0.42);
        inside && !bar
    }

    // * every pixel of the glass, with how far down the window it is, 0-1
    pub fn each(&self, unit: f32, mut visit: impl FnMut(i32, i32, f32)) {
        let (x0, x1) = (
            (self.origin_x + self.left * unit).floor() as i32,
            (self.origin_x + self.right * unit).ceil() as i32,
        );
        let (y0, y1) = (
            (self.origin_y - self.top * unit).floor() as i32,
            (self.origin_y - self.bottom * unit).ceil() as i32,
        );
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (ux, uy) = (
                    (x as f32 + 0.5 - self.origin_x) / unit,
                    (self.origin_y - y as f32 - 0.5) / unit,
                );
                if self.glass(ux, uy, unit) {
                    visit(x, y, (self.top - uy) / (self.top - self.bottom).max(0.1));
                }
            }
        }
    }

    // * how brightly it is lit, 0-1; `mode` is a Lights option: 0 follows the hour, 1 all on, 2 all off.
    // * by the hour each window keeps its own times; some stay dark all night, a few never go out
    pub fn lit(&self, env: &Env, mode: usize) -> f32 {
        match mode {
            1 => return 1.0,
            2 => return 0.0,
            _ => {}
        }
        let roll = |j: u32| random2(self.seed, 900 + j);
        // some rooms stay dark all night, more of them in the far streets
        if roll(0) < if self.big { 0.28 } else { 0.42 } {
            return 0.0;
        }
        // the hours of one night run on past midnight: 17 to 31
        let late = if env.hour < 12.0 { env.hour + 24.0 } else { env.hour };
        let lamp = 17.25 + 1.6 * roll(1);
        let bed = 21.5 + 6.0 * roll(2);
        let up = 28.5 + 2.0 * roll(3);
        let awake = roll(4) < 0.12 || late < bed || late > up;
        if !awake || late < lamp {
            return 0.0;
        }
        let dark = (env.night() - 0.2) / 0.15;
        ((late - lamp) / 0.04).min(dark).clamp(0.0, 1.0)
    }
}

// * one window and its glass still in sight: x, y, how far down the window 0-1, and the dark glass color there
struct Glazed {
    pane: Pane,
    pixels: Vec<(i32, i32, f32, Rgb)>,
    // * how much of its glass shows, 0-1
    share: f32,
}

impl Glazed {
    // * lamplight behind the glass, and a little of it on the wall around
    fn paint(&self, canvas: &mut Canvas, unit: f32, alpha: f32, time: f32) {
        let pane = &self.pane;
        let roll = |j: u32| random2(pane.seed, 950 + j);
        let hue = [Rgb(255, 204, 112), Rgb(252, 172, 88), Rgb(255, 226, 160)][(roll(0) * 2.99) as usize];
        // a candle flickers
        let alpha = alpha * (0.88 + 0.12 * noise(time * 2.2 + roll(1) * 40.0, 63));
        for &(x, y, down, _) in &self.pixels {
            canvas.blend(x, y, hue.lerp(Rgb(232, 124, 56), down * 0.8), alpha);
        }
        if pane.big && unit >= 0.8 {
            let (middle_x, middle_y) = (
                pane.origin_x + (pane.left + pane.right) * 0.5 * unit,
                pane.origin_y - (pane.bottom + pane.top) * 0.5 * unit,
            );
            glow(
                canvas,
                middle_x,
                middle_y,
                5.2 * unit,
                hue,
                0.2 * alpha * self.share,
                4.0,
            );
        }
    }
}

// * every window of a scene that can be lit
#[derive(Default)]
pub struct Panes {
    all: Vec<Glazed>,
}

impl Panes {
    // * takes a window whose dark glass was just painted on `canvas`, its layer's canvas
    pub fn add(&mut self, canvas: &Canvas, unit: f32, pane: Pane) {
        let mut pixels = Vec::new();
        pane.each(unit, |x, y, down| {
            if x >= 0 && y >= 0 && x < canvas.width && y < canvas.height {
                pixels.push((x, y, down, canvas.get(x, y)));
            }
        });
        self.all.push(Glazed {
            pane,
            pixels,
            share: 1.0,
        });
    }

    // * call once every layer is painted: keeps the glass nothing has painted over, drops windows mostly out of sight
    pub fn settle(&mut self, stage: &Stage) {
        for glazed in &mut self.all {
            let whole = glazed.pixels.len().max(1) as f32;
            glazed
                .pixels
                .retain(|&(x, y, _, color)| stage.painted(x, y) == Some(color));
            glazed.share = glazed.pixels.len() as f32 / whole;
        }
        self.all
            .retain(|glazed| glazed.share >= if glazed.pane.big { SEEN.0 } else { SEEN.1 });
    }

    // * lamplight in every window lit at this hour; `mode` as for `Pane::lit`
    // * goes on before water is painted, so the water mirrors it
    pub fn paint(&self, canvas: &mut Canvas, env: &Env, mode: usize, unit: f32) {
        for glazed in &self.all {
            let alpha = glazed.pane.lit(env, mode);
            if alpha > 0.0 {
                glazed.paint(canvas, unit, alpha, env.time);
            }
        }
    }

    pub fn len(&self) -> usize {
        self.all.len()
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Pane> {
        self.all.iter().map(|glazed| &glazed.pane)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::Weather;

    const DARK: Rgb = Rgb(26, 38, 52);
    const WALL: Rgb = Rgb(200, 190, 150);
    const ROOF: Rgb = Rgb(120, 56, 40);

    fn window(origin_x: f32) -> Pane {
        Pane {
            origin_x,
            origin_y: 40.0,
            left: 0.0,
            right: 10.0,
            bottom: 0.0,
            top: 8.0,
            big: false,
            seed: origin_x as u32,
        }
    }

    // * three windows in a back wall; a roof in front hides the first and most of the second
    fn street() -> (Stage, Panes) {
        let (mut stage, mut panes) = (Stage::new(80, 60, 0.0), Panes::default());
        stage.layer(
            false,
            |_| 0.0,
            |canvas| {
                canvas.rect(0, 20, 80, 50, WALL);
                for origin_x in [10.0, 30.0, 50.0] {
                    let pane = window(origin_x);
                    pane.each(1.0, |x, y, _| canvas.set(x, y, DARK));
                    panes.add(canvas, 1.0, pane);
                }
            },
        );
        stage.layer(true, |_| 0.0, |canvas| canvas.rect(0, 0, 34, 60, ROOF));
        // the third has a post in front of it
        stage.layer(true, |_| 0.0, |canvas| canvas.rect(53, 0, 54, 60, ROOF));
        panes.settle(&stage);
        (stage, panes)
    }

    #[test]
    fn a_window_behind_something_is_never_lit() {
        let (stage, panes) = street();
        let seen: Vec<f32> = panes.iter().map(|pane| pane.origin_x).collect();
        assert_eq!(seen, [50.0], "only the window in the open is kept");

        let mut canvas = Canvas::default();
        canvas.resize(80, 60);
        let night = Env::new(23.0, 0.0, Weather::Clear);
        panes.paint(&mut canvas, &night, 1, 1.0);
        let lit: Vec<(i32, i32)> = (0..80 * 60)
            .map(|i| (i % 80, i / 80))
            .filter(|&(x, y)| canvas.get(x, y) != Rgb::BLACK)
            .collect();
        assert!(lit.len() > 30, "the window in the open is lit");
        // lamplight falls only on the dark glass: not on the roof, not on the post
        assert!(lit.iter().all(|&(x, y)| stage.painted(x, y) == Some(DARK)));
        assert!(lit.iter().all(|&(x, _)| x >= 50 && x != 53));
    }

    #[test]
    fn the_lights_option_overrules_the_hour() {
        let pane = window(10.0);
        let noon = Env::new(12.0, 0.0, Weather::Clear);
        assert_eq!(
            (pane.lit(&noon, 0), pane.lit(&noon, 1), pane.lit(&noon, 2)),
            (0.0, 1.0, 0.0)
        );
    }
}
