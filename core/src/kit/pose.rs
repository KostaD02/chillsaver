// * timing for moving figures: a pose is a function of time, so nothing is stored between frames
use crate::util::smooth;

pub type Point = (f32, f32);

pub fn mix(from: Point, to: Point, share: f32) -> Point {
    (from.0 + (to.0 - from.0) * share, from.1 + (to.1 - from.1) * share)
}

// * 0-1: something done every `every` seconds and held for `hold`
pub fn beat(time: f32, every: f32, hold: f32, shift: f32) -> f32 {
    let phase = (time + shift).rem_euclid(every);
    smooth(0.0, 0.9, phase) * (1.0 - smooth(hold, hold + 0.9, phase))
}

// * a slow breath; `rate` is breaths per second, `size` how far the chest moves
pub fn breath(time: f32, rate: f32, shift: f32, size: f32) -> f32 {
    ((time * rate + shift).sin() * 0.5 + 0.5).powf(1.4) * size
}
