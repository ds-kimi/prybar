mod face;
mod only;
mod palm;

use super::body::{body, made, FINGER};

/// The turn of a finger on its parent, in degrees, in frame `f`.
fn bent(rest: &str, f: usize) -> Vec<f32> {
    let b = made(&body(), &format!("\"seconds\": 1, \"hand\": [{rest}]")).unwrap();
    let one = |i: usize| {
        let q = glam::Quat::from_array(b.frames[f][i].quat);
        q.to_scaled_axis().z.to_degrees()
    };
    FINGER.map(one).into()
}

#[test]
fn fingers_as_in_a_sequence() {
    let close = |a: Vec<f32>, deg: f32| a.iter().all(|x| (x - deg).abs() < 0.05);
    let full = 1.2f32.to_degrees();
    let ask = |shape: &str| format!("{{\"t\": 0.5, \"bone\": \"L Hand\", \"shape\": {shape}}}");
    assert!(close(bent(&ask("\"fist\""), 0), 0.0));
    assert!(close(bent(&ask("\"fist\""), 15), full));
    assert!(close(
        bent(&ask("\"fist\", \"amount\": 0.5"), 30),
        full / 2.0
    ));
    assert!(close(bent(&ask("\"open\""), 15), 0.0));
    let at = "{\"sequence\": \"grip\", \"t\": 0.2}";
    assert!(close(bent(&ask(at), 15), full / 2.0));
    let back = "{\"t\": 1, \"bone\": \"L Hand\", \"shape\": \"base\"}";
    assert!(close(bent(&format!("{}, {back}", ask(at)), 30), 0.0));
}

#[test]
fn a_hand_that_never_moves_is_told() {
    let mut ir = body();
    ir.sequences.truncate(1);
    let ask = "\"seconds\": 1, \"hand\": [{\"t\": 0, \"bone\": \"L Hand\", \"shape\": \"fist\"}]";
    let b = made(&ir, ask).unwrap();
    assert!(b.warnings[0].contains("hardly move"), "{:?}", b.warnings);
}
