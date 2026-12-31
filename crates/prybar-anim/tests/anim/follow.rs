use super::model::{at, made, near};
use glam::Quat;

const HANDS: &str = "\"seconds\": 1, \"fps\": 100, \"keys\": [\
    {\"t\": 0.3, \"bone\": \"gun\", \"turn\": {\"axis\": \"x\", \"deg\": 50}, \"move\": [1, 2, 3]}, \
    {\"t\": 0.8, \"bone\": \"shoulder\", \"turn\": {\"axis\": \"y\", \"deg\": -60}}]";

/// The mag goes from the gun to the hand and back, off the frame times.
#[test]
fn changing_hands_twice_never_jumps() {
    let b = made(&format!(
        "{HANDS}, \"follow\": [{{\"bones\": [\"mag\"], \"to\": \"gun\"}}, \
         {{\"bones\": [\"mag\"], \"to\": \"L Hand\", \"from\": 0.333, \"till\": 0.717}}]"
    ))
    .unwrap();
    let seen = |f: usize, by: usize| {
        let (p, q) = at(&b, f, by);
        let (m, n) = at(&b, f, 1);
        (q.inverse() * (m - p), q.inverse() * n)
    };
    assert!(near(seen(0, 0), seen(33, 0)));
    assert!(near(seen(34, 4), seen(71, 4)));
    assert!(near(seen(72, 0), seen(100, 0)));
    let step = |f: usize| at(&b, f, 1).0.distance(at(&b, f + 1, 1).0);
    let hand = |f: usize| at(&b, f, 4).0.distance(at(&b, f + 1, 4).0);
    let gun = |f: usize| at(&b, f, 0).0.distance(at(&b, f + 1, 0).0);
    for f in 0..100 {
        let most = 2.0 * (hand(f) + gun(f)) + 0.3;
        assert!(step(f) < most, "frame {f}: {}", step(f));
    }
}

/// `seat` ends where the base has it on the gun; without anything after
/// it a bone stays where it was let go.
#[test]
fn seated_and_let_go() {
    let run = |rest: &str| {
        made(&format!(
            "{HANDS}, \"follow\": [{{\"bones\": [\"mag\"], \"to\": \"L Hand\", \"till\": 0.6}}{rest}]"
        ))
        .unwrap()
    };
    let b = run(", {\"bones\": [\"mag\"], \"to\": \"gun\", \"from\": 0.6, \"seat\": 0.1}");
    let on = |f: usize| {
        let ((p, q), (m, n)) = (at(&b, f, 0), at(&b, f, 1));
        (q.inverse() * (m - p), q.inverse() * n)
    };
    assert!(near(on(0), on(70)) && near(on(0), on(100)) && !near(on(0), on(60)));
    let b = run("");
    assert!(near(at(&b, 60, 1), at(&b, 100, 1)));
}

/// Over a base in which the mag slides on the gun, `motion` lets it.
#[test]
fn motion_goes_on_while_held() {
    let run = |keep: &str| {
        made(&format!(
            "\"base\": {{\"sequence\": \"work\"}}, \"keys\": [{{\"t\": 0.2, \"bone\": \"gun\", \
             \"in\": \"model\", \"turn\": {{\"axis\": \"x\", \"deg\": 90}}}}], \"follow\": \
             [{{\"bones\": [\"mag\"], \"to\": \"gun\", \"keep\": \"{keep}\"}}]"
        ))
        .unwrap()
    };
    let turn = Quat::from_rotation_x(90f32.to_radians());
    for (keep, down) in [("motion", 2.0), ("offset", 0.0)] {
        let b = run(keep);
        let off = |f: usize| at(&b, f, 1).0 - at(&b, f, 0).0;
        let slid = off(10) - turn * off(0);
        let asked = turn * glam::Vec3::NEG_Z * down;
        assert!(slid.distance(asked) < 1e-3, "{keep}: {slid}");
    }
}
