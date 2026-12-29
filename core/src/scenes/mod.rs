// * each scene has its own folder here; parts that several scenes can use belong in crate::kit
use crate::canvas::Canvas;
use crate::env::Env;

mod ds_1_firelink_shrine;
mod forest;
mod lake;
mod mountain;
mod old_town;

// * a named setting of a scene with a fixed list of choices, e.g. who sits in a seat
pub struct SceneOption {
    pub id: &'static str,
    pub name: &'static str,
    pub choices: &'static [&'static str],
    pub default: usize,
}

// * what a scene is asked to show: which objects are on, and the choice for each option
#[derive(Clone, Copy)]
pub struct Look<'a> {
    objects: u32,
    choices: &'a [usize],
}

impl<'a> Look<'a> {
    pub fn new(objects: u32, choices: &'a [usize]) -> Look<'a> {
        Look { objects, choices }
    }

    // * whether the object at this index in Scene::objects is on
    pub fn shows(&self, object: u32) -> bool {
        self.objects >> object & 1 == 1
    }

    // * the choice for the option at this index in Scene::options
    pub fn choice(&self, option: usize) -> usize {
        self.choices.get(option).copied().unwrap_or(0)
    }

    // * all the switches at once, for a scene that keeps what it painted until they change
    pub fn objects(&self) -> u32 {
        self.objects
    }
}

pub trait Scene: Send {
    fn name(&self) -> &'static str;
    // ? at most 9, keys 1-9 toggle them
    fn objects(&self) -> &'static [&'static str];
    fn options(&self) -> &'static [SceneOption] {
        &[]
    }
    // * paints one frame; `&mut` so a scene can keep what it painted before
    fn paint(&mut self, canvas: &mut Canvas, env: &Env, look: &Look);
}

pub fn all() -> Vec<Box<dyn Scene>> {
    vec![
        Box::new(ds_1_firelink_shrine::FirelinkShrine::default()),
        Box::new(lake::Lake::default()),
        Box::new(mountain::Mountain::default()),
        Box::new(old_town::OldTown::default()),
        Box::new(forest::Forest::default()),
    ]
}

// * helpers for the scene tests: one frame of a scene, and how many pixels differ between two
#[cfg(test)]
pub mod testing {
    use super::{Look, Scene};
    use crate::canvas::Canvas;
    use crate::env::{Env, Weather};
    use crate::kit::light::HOLE;
    use crate::util::Rgb;

    // * one frame of a fresh scene on a canvas of this size
    pub fn shot_in<S: Scene + Default>(
        env: &Env,
        visible: u32,
        options: &[usize],
        (width, height): (i32, i32),
    ) -> Vec<Rgb> {
        let mut canvas = Canvas::default();
        canvas.resize(width, height);
        // a color nothing paints, to show what a frame leaves untouched
        canvas.pixels.fill(HOLE);
        S::default().paint(&mut canvas, env, &Look::new(visible, options));
        canvas.pixels
    }

    // * the same at 13:00 on a clear day, 320 by 180
    pub fn shot<S: Scene + Default>(time: f32, visible: u32, options: &[usize]) -> Vec<Rgb> {
        shot_in::<S>(&Env::new(13.0, time, Weather::Clear), visible, options, (320, 180))
    }

    pub fn differ(first: &[Rgb], second: &[Rgb]) -> usize {
        first
            .iter()
            .zip(second)
            .filter(|(first, second)| first != second)
            .count()
    }
}
