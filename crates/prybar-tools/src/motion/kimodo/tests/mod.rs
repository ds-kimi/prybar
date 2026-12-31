mod turns;

use super::read::{read, Motion};
use super::skeleton::JOINTS;
use super::{bvh, ToolError};

fn save(dir: &std::path::Path, name: &str, numbers: &[f32]) {
    let bytes: Vec<u8> = numbers.iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(dir.join(name), bytes).unwrap();
}

#[test]
fn only_files_of_the_right_size_are_read() {
    let dir = tempfile::tempdir().unwrap();
    save(dir.path(), "root_positions.f32", &[1.0; 6]);
    save(dir.path(), "local_rotations_xyzw.f32", &[0.5; 2 * 30 * 4]);
    let m = read(dir.path(), 2).unwrap();
    assert_eq!((m.root.len(), m.turns.len()), (2, 60));
    assert!(matches!(read(dir.path(), 3), Err(ToolError::Motion(_))));
    // The skeleton of another model.
    save(dir.path(), "local_rotations_xyzw.f32", &[0.5; 2 * 22 * 4]);
    assert!(matches!(read(dir.path(), 2), Err(ToolError::Motion(_))));
    save(
        dir.path(),
        "local_rotations_xyzw.f32",
        &[f32::NAN; 2 * 30 * 4],
    );
    assert!(matches!(read(dir.path(), 2), Err(ToolError::Motion(_))));
}

/// Half a turn of 90 degrees about each axis, z then x then y.
#[test]
fn the_file_has_every_joint_and_turn() {
    let h = std::f32::consts::FRAC_1_SQRT_2;
    let mut turns = vec![[0.0, 0.0, 0.0, 1.0]; JOINTS.len()];
    turns[1] = [0.0, 0.0, h, h];
    turns[2] = [0.0, h, 0.0, h];
    turns[3] = [h * 0.5f32.sqrt(), 0.0, 0.0, (1.0 - 0.25f32).sqrt()];
    let text = bvh::write(&Motion {
        root: vec![[0.0, 0.93, 0.5]],
        turns,
    });
    let count = |what: &str| text.matches(what).count();
    assert_eq!((count("JOINT "), count("{"), count("}")), (29, 39, 39));
    let last = text.lines().last().unwrap();
    let numbers: Vec<f64> = last.split(' ').map(|v| v.parse().unwrap()).collect();
    assert_eq!(numbers.len(), 3 + 30 * 3);
    assert_eq!(numbers[..3], [0.0, 93.0, 50.0]);
    assert_eq!(numbers[6..12], [90.0, 0.0, 0.0, 0.0, 0.0, 90.0]);
    assert!((numbers[13] - 60.0).abs() < 1e-3, "{:?}", &numbers[12..15]);
}
