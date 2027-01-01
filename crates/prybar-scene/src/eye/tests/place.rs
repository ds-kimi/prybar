use super::eye;
use crate::eye::faces;

const AHEAD: [f32; 3] = [0.0, -1.0, 0.0];

fn iris(ir: &prybar_mdl::ir::ModelIr) -> [[f32; 2]; 3] {
    faces(ir, 0)[0].map(|c| c.iris)
}

#[test]
fn the_iris_is_centred_on_the_ball_and_upright() {
    // The corners at bottom left, top left and top right; the iris is one
    // unit wide on a mesh of two.
    let want = [[-0.5, 1.5], [-0.5, -0.5], [1.5, -0.5]];
    assert_eq!(iris(&eye(AHEAD, 0.0)), want);
}

/// Kleiner's eyeballs look out of the back of the head.
#[test]
fn a_forward_that_points_into_the_head_is_turned_round() {
    let back = [0.0, 1.0, 0.0];
    for turned in [0.0, 0.07] {
        assert_eq!(iris(&eye(back, turned)), iris(&eye(AHEAD, turned)));
    }
}

/// A positive offset is a right eye, at -X: the iris moves there, so the
/// mesh is further along the texture.
#[test]
fn the_offset_turns_the_eye_out() {
    let straight = iris(&eye(AHEAD, 0.0));
    let turned = iris(&eye(AHEAD, 0.07));
    assert!(turned[1][0] > straight[1][0] + 0.05, "{turned:?}");
    assert!((turned[1][1] - straight[1][1]).abs() < 1e-5);
}
