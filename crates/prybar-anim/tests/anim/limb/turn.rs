use super::body::{body, made, path, LEFT, TWIST};

/// Turning the hand around the forearm turns what shares it by its part,
/// though these bones hang on the upper arm; and they stay on the forearm.
#[test]
fn the_forearm_shares_the_turn() {
    let ir = body();
    let line = {
        let b = made(&ir, "\"seconds\": 1").unwrap();
        let [_, low, hand] = LEFT.map(|i| path(&ir, &b, i)[0].0);
        hand - low
    };
    let ask = format!(
        "\"seconds\": 1, \"reach\": [{{\"bone\": \"L Hand\", \"turn\": {{\"axis\": \
         [{}, {}, {}], \"deg\": 80}}, \"from\": 0.5}}]",
        line.x, line.y, line.z
    );
    let b = made(&ir, &ask).unwrap();
    for (i, deg) in [
        (TWIST[0], 0.0),
        (TWIST[1], 40.0),
        (LEFT[2], 80.0),
        (LEFT[1], 0.0),
    ] {
        let p = path(&ir, &b, i);
        let turned = p[0].1.angle_between(p[30].1).to_degrees();
        assert!((turned - deg).abs() < 0.2, "bone {i}: {turned}");
    }
}

#[test]
fn they_go_with_the_forearm() {
    let ir = body();
    let ask =
        "\"seconds\": 1, \"reach\": [{\"bone\": \"L Hand\", \"at\": [0, -9, 6], \"roll\": 30}]";
    let b = made(&ir, ask).unwrap();
    let [_, low, hand] = LEFT.map(|i| path(&ir, &b, i)[0].0);
    let twist = TWIST.map(|i| path(&ir, &b, i)[0].0);
    assert!(twist[0].distance(low) < 1e-3);
    assert!(twist[1].distance(low.midpoint(hand)) < 1e-3);
}
