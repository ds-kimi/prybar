use crate::errors::fails;
use crate::model::{at, made};

/// How far the gun is at each tenth of a second, of 10 units.
fn way(ease: &str) -> Vec<f32> {
    let b = made(&format!(
        "\"seconds\": 1, \"fps\": 10, \"keys\": [{{\"t\": 1, \"bone\": \"gun\", \
         \"move\": [10, 0, 0], \"in\": \"model\", \"ease\": {ease}}}]"
    ))
    .unwrap();
    (0..11).map(|f| at(&b, f, 0).0.x - 2.0).collect()
}

#[test]
fn handles_shape_the_way() {
    let line = way("[0.3, 0.3, 0.7, 0.7]");
    let even = line.iter().enumerate();
    assert!(even.into_iter().all(|(f, x)| (x - f as f32).abs() < 1e-3));
    // The CSS curve `ease`: 0.8024 at half of the time.
    assert!((way("[0.25, 0.1, 0.25, 1]")[5] - 8.024).abs() < 5e-3);
    let far = way("[0.3, -0.6, 0.4, 1.5]");
    assert!(far.iter().any(|x| *x < -0.3) && far.iter().any(|x| *x > 10.3));
    assert!((far[10] - 10.0).abs() < 1e-4 && far[0].abs() < 1e-4);
}

/// A way through places goes straight on past its ends.
#[test]
fn a_path_can_go_too_far() {
    let b = made(
        "\"seconds\": 1, \"fps\": 10, \"keys\": [{\"t\": 1, \"bone\": \"gun\", \"at\": [12, -10, 3], \
         \"through\": [[7, -10, 3]], \"ease\": [0.3, -0.6, 0.4, 1.5]}]",
    )
    .unwrap();
    let x: Vec<f32> = (0..11).map(|f| at(&b, f, 0).0.x).collect();
    assert!(
        x.iter().any(|x| *x < 1.7) && x.iter().any(|x| *x > 12.3),
        "{x:?}"
    );
    assert!((x[10] - 12.0).abs() < 1e-3);
}

#[test]
fn wrong_ones_are_told() {
    let bad = |ease: &str, want: &[&str]| {
        let key = "\"t\": 1, \"bone\": \"gun\", \"move\": [1, 0, 0]";
        let body = format!("\"seconds\": 1, \"keys\": [{{{key}, \"ease\": {ease}}}]");
        fails(&body, want);
    };
    bad("\"inotu\"", &["keys[0]", "mean \"inout\"?"]);
    bad("[0.1, 0, 1.2, 1]", &["keys[0].ease", "1.2", "from 0 to 1"]);
    bad("[0.1, 0, 0.9]", &["keys[0]", "[x1, y1, x2, y2]"]);
    bad("[0.1, 0, 0.9, 1, 1]", &["[x1, y1, x2, y2]"]);
}
