use super::eye;
use super::pictures::{disc, plain, WHITE};
use crate::eye::{faces, paint, Corner, Picture};

const AHEAD: [f32; 3] = [0.0, -1.0, 0.0];

#[test]
fn broken_eyeballs_and_other_materials_have_no_faces() {
    assert!(faces(&eye(AHEAD, 0.0), 1).is_empty());
    assert!(faces(&eye([0.0; 3], 0.0), 0).is_empty());
    assert!(faces(&eye([0.0, 0.0, 1.0], 0.0), 0).is_empty());
    for (scale, bone) in [(0.0, 0), (f32::NAN, 0), (1.0, 7), (1.0, -1)] {
        let mut ir = eye(AHEAD, 0.0);
        let ball = &mut ir.body_parts[0].models[0].eyeballs[0];
        (ball.iris_scale, ball.bone) = (scale, bone);
        assert!(faces(&ir, 0).is_empty(), "{scale} {bone}");
    }
}

#[test]
fn hostile_faces_do_not_paint_or_panic() {
    let base = plain(WHITE, 4);
    let odd = [f32::NAN, f32::INFINITY, 1e30, -1e30, 0.0];
    for (i, &a) in odd.iter().enumerate() {
        let corner = |k: usize| Corner {
            uv: [a, odd[(i + k) % 5]],
            iris: [odd[(i + 2 * k) % 5], a],
        };
        let face = [corner(0), corner(1), corner(2)];
        for clamp in [[true; 2], [false; 2]] {
            let made = paint((&base, clamp), (&disc(), false), &[face; 3]);
            assert!(made.rgba().chunks(4).all(|p| p == WHITE));
        }
    }
    assert!(Picture::new(2, 2, vec![0; 15]).is_none());
    assert!(Picture::new(0, 2, Vec::new()).is_none());
}
