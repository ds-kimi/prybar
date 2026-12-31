use crate::limb::body::{body, made, path, LEFT};
use glam::Vec3;

fn face(all: &str) -> String {
    format!(
        "\"seconds\": 1, \"reach\": [{{\"bone\": \"L Hand\", \"at\": [2, -9, 6], \"face\": {all}}}]"
    )
}

/// The first direction is exact, the second as near as the first allows.
#[test]
fn a_hand_faces_where_it_is_told() {
    let ir = body();
    let ask = face("[{\"axis\": \"x\", \"to\": [0, -1, 1]}, {\"axis\": \"-y\", \"to\": \"z\"}]");
    let b = made(&ir, &ask).unwrap();
    for (_, turn) in path(&ir, &b, LEFT[2]) {
        let fingers = turn * Vec3::X;
        assert!(fingers.distance(Vec3::new(0.0, -1.0, 1.0).normalize()) < 1e-3);
        // Up, less the part of it that is along the fingers.
        let palm = turn * Vec3::NEG_Y;
        assert!(palm.distance(Vec3::new(0.0, 1.0, 1.0).normalize()) < 1e-3);
    }
}

/// One alone leaves the turn around it as it was: the shortest way there.
#[test]
fn one_direction_is_enough() {
    let ir = body();
    let rest = made(&ir, "\"seconds\": 1").unwrap();
    let was = path(&ir, &rest, LEFT[2])[0].1;
    let b = made(&ir, &face("[{\"axis\": \"x\", \"to\": \"-y\"}]")).unwrap();
    let now = path(&ir, &b, LEFT[2])[0].1;
    assert!((now * Vec3::X).distance(Vec3::NEG_Y) < 1e-3);
    let least = (was * Vec3::X).angle_between(Vec3::NEG_Y);
    assert!((was.angle_between(now) - least).abs() < 1e-3);
}

#[test]
fn directions_that_cannot_be() {
    let one = "{\"axis\": \"x\", \"to\": \"z\"}";
    let bad = [
        (format!("[{one}, {one}]"), "same line twice"),
        (format!("[{one}, {one}, {one}]"), "over 2 directions"),
        (
            "[{\"axis\": [0, 0, 0], \"to\": \"z\"}]".into(),
            "no direction",
        ),
    ];
    for (all, why) in bad {
        let e = made(&body(), &face(&all)).unwrap_err();
        assert!(e.contains("reach[0].face") && e.contains(why), "{e}");
    }
}
