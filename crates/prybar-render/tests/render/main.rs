//! Renders synthetic models and checks the pixels: colors where the
//! camera convention puts them, the missing checker, alpha modes, the
//! grid, reference images within a tolerance, and arbitrary input.

mod arbitrary;
mod cache;
mod colors;
mod film;
mod fixtures;
mod layers;
mod options;
mod overdraw;
mod positions;
mod sampling;
mod snapshot;

use prybar_render::{Image, Options};

pub fn small() -> Options {
    Options {
        size: 64,
        yaw: 0.0,
        pitch: 0.0,
        ..Options::default()
    }
}

pub fn pixel(img: &Image, x: u32, y: u32) -> [u8; 4] {
    let at = ((y * img.width + x) * 4) as usize;
    img.rgba[at..at + 4].try_into().unwrap()
}

pub fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}
