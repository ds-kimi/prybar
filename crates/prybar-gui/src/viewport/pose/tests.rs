use prybar_mdl::ir::{Animation, Bone, ModelIr, Pose, Sequence};

use super::*;

/// One bone sliding from 0 to 1 over two frames at 10 fps, looping.
fn rig() -> ModelIr {
    let frame = |z| {
        vec![Pose {
            position: [0.0, 0.0, z],
            quat: [0.0, 0.0, 0.0, 1.0],
        }]
    };
    ModelIr {
        bones: vec![Bone {
            parent: -1,
            ..Bone::default()
        }],
        animations: vec![Animation {
            fps: 10.0,
            frames: vec![frame(0.0), frame(1.0)],
            ..Animation::default()
        }],
        sequences: vec![Sequence {
            anims: vec![0],
            flags: 1,
            ..Sequence::default()
        }],
        ..ModelIr::default()
    }
}

#[test]
fn playback_loops_or_stops_and_toggles() {
    let mut clip = Clip::new(&rig(), 0).unwrap();
    let mut play = Play {
        clip: Some(std::sync::Arc::new(clip.clone())),
        ..Play::default()
    };
    assert!(play.advance(0.15));
    assert!((play.time - 0.05).abs() < 1e-4, "looped: {}", play.time);
    clip.looping = false;
    play.clip = Some(std::sync::Arc::new(clip));
    play.speed = 1; // 2x
    assert!(play.advance(0.1));
    assert!(play.paused && (play.progress() - 1.0).abs() < 1e-6);
    assert!(!play.advance(0.1));
    play.toggle();
    assert!(!play.paused && play.time == 0.0, "replays from the start");
}
