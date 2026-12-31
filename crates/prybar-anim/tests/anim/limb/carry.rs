use super::body::{body, made, path, LEFT};

const TAKE: &str = "\"seconds\": 2, \"fps\": 100, \"end\": \"base\", \"follow\": [\
    {\"bones\": [\"mag\"], \"to\": \"gun\"}, \
    {\"bones\": [\"mag\"], \"to\": \"L Hand\", \"from\": 0.5, \"till\": 1.4}, \
    {\"bones\": [\"mag\"], \"to\": \"gun\", \"from\": 1.4}], \"keys\": [\
    {\"t\": 0.7, \"bone\": \"gun\", \"turn\": {\"axis\": \"x\", \"deg\": -20}, \"in\": \"model\"}], ";

/// Takes the mag, carries it down and back, lets go: the hand is on the mag
/// when it takes it, and nothing jumps on the way.
#[test]
fn a_hand_takes_and_brings_back() {
    let ir = body();
    let b = made(
        &ir,
        &format!(
            "{TAKE} \"reach\": [\
             {{\"bone\": \"L Hand\", \"to\": \"mag\", \"at\": [0, 0, -1], \"from\": 0.5, \"till\": 0.5}}, \
             {{\"bone\": \"L Hand\", \"to\": \"gun\", \"move\": [2, 1, -5], \"from\": 0.9, \"blend\": 0.4}}, \
             {{\"bone\": \"L Hand\", \"to\": \"gun\", \"like\": {{\"t\": 0.5}}, \"from\": 1.4, \"till\": 1.4, \
             \"blend\": 0.3}}]"
        ),
    )
    .unwrap();
    assert!(b.warnings.is_empty(), "{:?}", b.warnings);
    let (hand, mag) = (path(&ir, &b, LEFT[2]), path(&ir, &b, 1));
    assert!((hand[50].0.distance(mag[50].0) - 1.0).abs() < 1e-3);
    for i in LEFT.into_iter().chain([1]) {
        let p = path(&ir, &b, i);
        let far: Vec<f32> = p.windows(2).map(|w| w[0].0.distance(w[1].0)).collect();
        let turn = p.windows(2).map(|w| w[0].1.angle_between(w[1].1));
        assert!(turn.fold(0.0, f32::max) < 0.2, "bone {i}");
        for (f, w) in far.windows(2).enumerate() {
            assert!((w[1] - w[0]).abs() < 0.25, "bone {i} frame {f}: {w:?}");
        }
    }
    let first = hand[0];
    assert!(hand[200].0.distance(first.0) < 1e-3);
}

/// What a hand reaches for cannot hang on that hand.
#[test]
fn a_circle_says_what_to_do() {
    let e = made(
        &body(),
        &format!("{TAKE} \"reach\": [{{\"bone\": \"L Hand\", \"to\": \"mag\", \"from\": 0.4}}]"),
    )
    .unwrap_err();
    for w in ["at 0.5 s", "\"mag\"", "\"L Hand\"", "till"] {
        assert!(e.contains(w), "{e}");
    }
}

/// A hand that takes something the moment it should be there: that is the
/// only moment it can be too far.
#[test]
fn a_hand_that_takes_from_too_far_says_so() {
    let ir = body();
    let ask = "\"seconds\": 1, \"follow\": [{\"bones\": [\"mag\"], \"to\": \"L Hand\", \"from\": 0.5}], \
               \"reach\": [{\"bone\": \"L Hand\", \"at\": [7, -25, 0], \"from\": 0.5, \"till\": 0.5}]";
    let b = made(&ir, ask).unwrap();
    let why = &b.warnings[0];
    assert!(
        why.contains("6.00 units short") && why.contains("0.50 s"),
        "{why}"
    );
}
