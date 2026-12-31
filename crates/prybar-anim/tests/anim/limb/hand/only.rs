use super::bent;
use crate::limb::body::{body, made};

/// One finger has its own shape, whatever the whole hand does then.
#[test]
fn one_finger_by_itself() {
    let whole = "{\"t\": 0.5, \"bone\": \"L Hand\", \"shape\": \"open\"}";
    let one = "{\"t\": 0.5, \"bone\": \"L Hand\", \"shape\": \"fist\", \"only\": [\"L Finger11\"]}";
    let full = 1.2f32.to_degrees();
    for both in [format!("{whole}, {one}"), format!("{one}, {whole}")] {
        let deg = bent(&both, 30);
        assert!(
            deg[0].abs() < 0.05 && (deg[1] - full).abs() < 0.05,
            "{deg:?}"
        );
    }
}

#[test]
fn a_finger_of_another_hand_is_an_error() {
    for (name, why) in [("gun", "gun"), ("L Fingr11", "mean \"L Finger11\"?")] {
        let ask = format!(
            "\"seconds\": 1, \"hand\": [{{\"t\": 0, \"bone\": \"L Hand\", \"shape\": \"fist\", \
             \"only\": [\"{name}\"]}}]"
        );
        let e = made(&body(), &ask).unwrap_err();
        assert!(e.contains("hand[0].only") && e.contains(why), "{e}");
    }
}

/// Its last bone alone, and a finger given as `bone` beside the hand.
#[test]
fn the_smaller_part_counts() {
    let full = 1.2f32.to_degrees();
    let tip = "{\"t\": 0.5, \"bone\": \"L Hand\", \"shape\": \"fist\", \"only\": [\"L Finger11\"]}";
    assert!((bent(tip, 30)[1] - full).abs() < 0.05);
    let hand = "{\"t\": 0.5, \"bone\": \"L Hand\", \"shape\": \"base\"}";
    let part =
        "{\"t\": 0.5, \"bone\": \"L Finger1\", \"shape\": {\"sequence\": \"grip\", \"t\": 0.4}}";
    let deg = bent(&format!("{hand}, {part}"), 30);
    assert!(
        deg[0].abs() < 0.05 && (deg[1] - full).abs() < 0.05,
        "{deg:?}"
    );
}
