// * one wind for the whole scene, so everything bends to the same gusts
use crate::env::{Env, Weather};
use crate::util::noise;

pub struct Wind {
    // * how far things bend at each column, about 0-1
    gusts: Vec<f32>,
    time: f32,
    pub force: f32,
}

impl Wind {
    pub fn new(env: &Env, strength: f32, width: i32, unit: f32) -> Wind {
        let force = strength
            * match env.weather {
                Weather::Storm => 2.2,
                Weather::Rain => 1.5,
                Weather::Fog => 0.5,
                _ => 1.0,
            };
        // gusts are wide, slow waves that travel to the right
        let gust = |x: i32| {
            let ux = x as f32 / unit.max(0.1);
            let wide = noise(ux / 70.0 - env.time * 0.55, 401);
            let small = noise(ux / 19.0 - env.time * 1.3, 402);
            force * (0.08 + 0.8 * wide * wide + 0.22 * small)
        };
        Wind {
            gusts: (0..width.max(1)).map(gust).collect(),
            time: env.time,
            force,
        }
    }

    // * the bend at a column; `phase` gives each blade or leaf its own flutter
    pub fn at(&self, x: f32, phase: f32) -> f32 {
        let column = (x.max(0.0) as usize).min(self.gusts.len() - 1);
        let gust = self.gusts[column];
        gust + (self.time * 4.2 + phase).sin() * (0.05 * self.force + 0.13 * gust)
    }
}
