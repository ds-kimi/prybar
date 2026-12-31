use glam::{Quat, Vec3};

use super::model::{at, made, near};

const STILL: &str = "\"seconds\": 1, \"fps\": 10";

/// Asks for a place and a turn in the model, of a root and of a child.
#[test]
fn a_key_gives_the_asked_pose() {
    for (i, name) in [(0, "gun"), (4, "L Hand")] {
        let b = made(&format!(
            "{STILL}, \"keys\": [{{\"t\": 0.5, \"bone\": \"{name}\", \"at\": [1, 2, 3], \
             \"turn\": {{\"axis\": \"z\", \"deg\": 40}}, \"in\": \"model\"}}]"
        ))
        .unwrap();
        let turn = Quat::from_rotation_z(40f32.to_radians());
        let asked = (Vec3::new(1.0, 2.0, 3.0), turn * at(&b, 0, i).1);
        assert!(near(at(&b, 5, i), asked), "{name}");
        // Nothing after it: it stays.
        assert!(near(at(&b, 10, i), asked), "{name}");
    }
}

#[test]
fn spaces_are_whose_axes_count() {
    let run = |space: &str| {
        let key = format!("{{\"t\": 1, \"bone\": \"L Hand\", \"move\": [0, 2, 0]{space}}}");
        let b = made(&format!("{STILL}, \"keys\": [{key}]")).unwrap();
        (at(&b, 10, 4).0 - at(&b, 0, 4).0, b)
    };
    for (space, i) in [
        ("", 4),
        (", \"in\": \"parent\"", 3),
        (", \"in\": \"gun\"", 0),
    ] {
        let (moved, b) = run(space);
        let asked = at(&b, 0, i).1 * Vec3::Y * 2.0;
        assert!(moved.distance(asked) < 1e-3, "{space}: {moved}");
    }
    assert!(run(", \"in\": \"model\"").0.distance(Vec3::Y * 2.0) < 1e-3);
}

/// Turns count in degrees, not the short way, and `hold` waits.
#[test]
fn a_wheel_can_turn_twice() {
    let b = made(&format!(
        "{STILL}, \"keys\": [{{\"t\": 1, \"bone\": \"gun\", \"ease\": \"linear\", \
         \"turn\": {{\"axis\": \"x\", \"deg\": 720}}}}, \
         {{\"t\": 0.5, \"bone\": \"gun\", \"ease\": \"hold\", \"move\": [5, 0, 0]}}]"
    ))
    .unwrap();
    let turned = |f: usize| at(&b, 0, 0).1.inverse() * at(&b, f, 0).1;
    let quarter = Quat::from_rotation_x(72f32.to_radians());
    assert!(turned(1).dot(quarter).abs() > 1.0 - 1e-6);
    assert!(turned(5).dot(Quat::IDENTITY).abs() > 1.0 - 1e-6);
    let moved = |f: usize| at(&b, f, 0).0.distance(at(&b, 0, 0).0);
    assert!(moved(4) < 1e-4 && (moved(5) - 5.0).abs() < 1e-3);
}
