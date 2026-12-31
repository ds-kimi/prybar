//! Things that go wrong only at a certain time.

use crate::model::{at, made, near};

/// Held from the start means held as in the base, even when the first
/// key has the holder somewhere else already.
#[test]
fn a_key_at_the_start_takes_its_followers_along() {
    let b = made(
        "\"seconds\": 1, \"keys\": [{\"t\": 0, \"bone\": \"gun\", \"in\": \"model\", \
         \"turn\": {\"axis\": \"z\", \"deg\": 90}}, {\"t\": 1, \"bone\": \"gun\", \"in\": \"model\", \
         \"turn\": {\"axis\": \"z\", \"deg\": 0}}], \"follow\": [{\"bones\": [\"mag\"], \"to\": \"gun\"}]",
    )
    .unwrap();
    let rest = made("\"seconds\": 1").unwrap();
    assert!(near(at(&b, 30, 1), at(&rest, 0, 1)));
    let apart = |b, f| at(b, f, 0).0.distance(at(b, f, 1).0);
    assert!((apart(&b, 0) - apart(&rest, 0)).abs() < 1e-3);
    assert!(!near(at(&b, 0, 1), at(&rest, 0, 1)));
}

/// 20 * 0.7 / 0.7 is not 20, and a jump would come a frame late.
#[test]
fn a_jump_is_on_its_frame() {
    let key = "{\"t\": 0.4, \"bone\": \"gun\", \"ease\": \"hold\", \"move\": [5, 0, 0]}";
    for speed in [0.27, 0.31, 0.35, 0.54, 0.61, 0.7] {
        let base = format!("\"base\": {{\"sequence\": \"work\", \"speed\": {speed}}}");
        let b = made(&format!("{base}, \"keys\": [{key}]")).unwrap();
        assert_eq!(b.fps, 20.0);
        assert!(near(at(&b, 7, 0), at(&b, 0, 0)) && !near(at(&b, 8, 0), at(&b, 0, 0)));
    }
}

/// `describe` rounds lengths to a millisecond.
#[test]
fn a_rounded_end_is_the_end() {
    let key =
        |t: f64| format!("\"keys\": [{{\"t\": {t}, \"bone\": \"gun\", \"move\": [5, 0, 0]}}]");
    let base = "\"base\": {\"sequence\": \"work\", \"speed\": 1.5}";
    let b = made(&format!("{base}, {}", key(0.334))).unwrap();
    assert!((at(&b, 7, 0).0.distance(at(&b, 0, 0).0) - 5.0).abs() < 1e-3);
    assert!(made(&format!("{base}, {}", key(0.336))).is_err());
}

/// The arm of `work` is brought back at the end, the gun in its hand.
#[test]
fn what_is_held_stays_held_while_the_end_is_made() {
    let b = made(
        "\"base\": {\"sequence\": \"work\", \"speed\": 0.5}, \"loop\": true, \"follow\": \
         [{\"bones\": [\"gun\"], \"to\": \"L Hand\"}]",
    )
    .unwrap();
    let seen = |f| {
        let ((p, q), (g, r)) = (at(&b, f, 4), at(&b, f, 0));
        (q.inverse() * (g - p), q.inverse() * r)
    };
    let last = b.frames.len() - 1;
    assert!(near(at(&b, 0, 4), at(&b, last, 4)));
    assert!((0..=last).all(|f| near(seen(f), seen(0))));
}
