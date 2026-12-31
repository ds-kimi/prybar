//! Sequences over time: which moments, one camera, paths, the GIF.

mod between;
mod compare;
mod moving;
mod strip;
mod trail;
mod wrong;

use prybar_mdl::ir::{Event, ModelIr};
use prybar_render::{film, Angle, Film, Filmed, NoTextures, Options, Take};

use crate::{fixtures, small};

/// The cube sliding up 10 units a frame for 11 frames at 10 a second, with
/// a sound at 0.52 s.
pub fn lift() -> ModelIr {
    let mut ir = fixtures::sliding_cube();
    let first = ir.animations[0].frames[0].clone();
    let up = |i: usize| {
        let mut f = first.clone();
        f[0].position[2] = 10.0 * i as f32;
        f
    };
    ir.animations[0].frames = (0..11).map(up).collect();
    ir.animations[0].fps = 10.0;
    ir.sequences[0].events = vec![Event {
        cycle: 0.52,
        event: 5004,
        options: "Lift.Ding".into(),
        ..Event::default()
    }];
    ir
}

pub fn strip(n: u32) -> Film {
    Film {
        cells: Some(n),
        ..Film::default()
    }
}

/// `ir`'s first sequence.
pub fn shoot(ir: &ModelIr, f: &Film, o: &Options) -> Result<Filmed, String> {
    let take = Take {
        ir,
        sequence: 0,
        name: "lift",
    };
    film(&[take], f, o, &mut NoTextures)
}

/// One view from -y.
pub fn side() -> Options {
    Options {
        size: 256,
        views: vec![Angle::NegY],
        ..small()
    }
}
