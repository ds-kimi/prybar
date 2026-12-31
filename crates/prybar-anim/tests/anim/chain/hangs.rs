use super::rope::{frames, made, rope};

/// Held at both ends it hangs as a chain does: the curve a cosh(x / a) of
/// its length and width.
#[test]
fn it_hangs_in_the_right_curve() {
    let (ir, first) = rope(21);
    let ask = "\"seconds\": 1, \"chain\": [{\"from\": \"rope0\", \"to\": \"rope20\", \"pins\": [\
               {\"bone\": \"rope0\"}, {\"bone\": \"rope20\", \"to\": \"model\", \"at\": [24, -12, 10]}]}]";
    let b = made(&ir, ask);
    let all = frames(&ir, &b, first);
    // 2 a sinh(12 / a) is its length, 40.
    let long = |a: f64| 2.0 * a * (12.0 / a).sinh();
    let (mut low, mut high) = (1.0, 100.0);
    for _ in 0..60 {
        let a = (low + high) / 2.0;
        (low, high) = if long(a) > 40.0 { (a, high) } else { (low, a) };
    }
    let deep = (low * ((12.0 / low).cosh() - 1.0)) as f32;
    for row in [&all[0], &all[30]] {
        assert!(
            (10.0 - row[10].0.z - deep).abs() < deep * 0.02,
            "{} {deep}",
            row[10].0
        );
        assert!((row[10].0.x - 12.0).abs() < 0.05, "{row:?}");
        assert!(row[20].0.distance(glam::Vec3::new(24.0, -12.0, 10.0)) < 0.01);
    }
}

/// From its own pose it falls and swings; at rest it hangs straight down.
#[test]
fn it_falls_only_when_asked() {
    let (ir, first) = rope(8);
    let ask = |start: &str| {
        format!("\"seconds\": 1, \"chain\": [{{\"from\": \"rope0\", \"to\": \"rope7\"{start}}}]")
    };
    let rest = frames(&ir, &made(&ir, &ask("")), first);
    for row in [&rest[0], &rest[30]] {
        assert!(
            (row[7].0.z + 4.0).abs() < 0.02 && row[7].0.x.abs() < 0.3,
            "{}",
            row[7].0
        );
        // Turned down with it.
        assert!((row[3].1 * glam::Vec3::X).z < -0.99);
    }
    let falls = frames(&ir, &made(&ir, &ask(", \"start\": \"base\"")), first);
    assert!((falls[0][7].0.x - 14.0).abs() < 1e-3);
    assert!((1..16).any(|f| falls[f][7].0.z < -2.0));
}

/// With a floor it lies on it.
#[test]
fn it_lies_on_the_floor() {
    let (ir, first) = rope(12);
    let ask =
        "\"seconds\": 1, \"chain\": [{\"from\": \"rope0\", \"to\": \"rope11\", \"floor\": 0, \
               \"start\": \"base\"}]";
    let all = frames(&ir, &made(&ir, ask), first);
    assert!(all.iter().flatten().all(|b| b.0.z > -0.05));
    assert!(all[30][11].0.z < 0.2, "{}", all[30][11].0);
}
