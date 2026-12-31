use crate::errors::fails;
use crate::model::{at, made, near};

#[test]
fn a_circle_names_both() {
    let f = |a: &str, b: &str| format!("{{\"bones\": [\"{a}\"], \"to\": \"{b}\", \"from\": 0.5}}");
    let list = [f("gun", "mag"), f("mag", "gun")].join(",");
    fails(
        &format!("\"seconds\": 1, \"follow\": [{list}]"),
        &["at 0.5 s", "\"gun\"", "\"mag\""],
    );
    let own = f("shoulder", "L Hand");
    fails(
        &format!("\"seconds\": 1, \"follow\": [{own}]"),
        &["\"shoulder\"", "depends on"],
    );
    fails(
        &format!("\"seconds\": 1, \"follow\": [{}]", f("gun", "gun")),
        &["itself"],
    );
}

/// The hand is under the shoulder, but not while it is held in place.
#[test]
fn a_hold_can_open_a_circle() {
    let b = made(
        "\"seconds\": 1, \"follow\": [{\"bones\": [\"L Hand\"], \"to\": \"model\"}], \"keys\": \
         [{\"t\": 1, \"bone\": \"shoulder\", \"move\": [1, 0, 0], \"in\": \"L Hand\"}]",
    )
    .unwrap();
    assert!(near(at(&b, 0, 4), at(&b, 30, 4)) && !near(at(&b, 0, 2), at(&b, 30, 2)));
}
