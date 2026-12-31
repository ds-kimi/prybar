use super::body::{body, made};

fn fails(rest: &str, want: &[&str]) {
    let e = made(&body(), &format!("\"seconds\": 1, {rest}")).expect_err(rest);
    for w in want {
        assert!(e.contains(w), "{rest}\n{e}\nlacks {w}");
    }
}

#[test]
fn a_reach_that_cannot_be() {
    let reach = |rest: &str| format!("\"reach\": [{{\"bone\": \"L Hand\"{rest}}}]");
    fails(&reach(", \"too\": \"gun\""), &["reach[0]", "mean \"to\"?"]);
    fails(
        &reach(", \"to\": \"gnu\""),
        &["reach[0].to", "mean \"gun\"?"],
    );
    fails(
        &reach(", \"at\": [0, 0, 0], \"like\": {\"sequence\": \"grip\", \"frame\": 0}"),
        &["one of them"],
    );
    fails(
        &reach(", \"like\": {\"sequence\": \"grip\"}"),
        &["\"frame\" or \"t\""],
    );
    fails(
        &reach(", \"like\": {\"sequence\": \"grip\", \"t\": 0.5}"),
        &["0.400 s"],
    );
    fails(
        &reach(", \"like\": {\"t\": 0.5}, \"from\": 0.4"),
        &["reach[0].like.t", "after it sets out"],
    );
    fails(&reach(", \"from\": 0.5, \"till\": 0.4"), &["lets go"]);
}

#[test]
fn limbs_that_cannot_be() {
    let reach = |rest: &str| format!("\"reach\": [{{\"bone\": \"L Hand\"{rest}}}]");
    fails(&reach(", \"root\": \"R Hand\""), &["R Hand", "above"]);
    fails(&reach("}, {\"bone\": \"L Hand\""), &["reach[1]", "already"]);
    fails(
        "\"reach\": [{\"bone\": \"gun\"}]",
        &["no two bones above", "follow"],
    );
    fails(
        "\"reach\": [{\"bone\": \"L Hand\"}, {\"bone\": \"L Finger1\"}]",
        &["bends \"L Forearm\""],
    );
}

#[test]
fn a_shape_or_path_that_cannot_be() {
    let hand =
        |shape: &str| format!("\"hand\": [{{\"t\": 0, \"bone\": \"L Hand\", \"shape\": {shape}}}]");
    fails(&hand("\"claw\""), &["hand[0]", "\"fist\""]);
    fails(
        &hand("{\"sequence\": \"gripp\", \"t\": 0}"),
        &["mean \"grip\"?"],
    );
    fails(
        &hand("{\"sequence\": \"grip\", \"fram\": 0}"),
        &["mean \"frame\"?"],
    );
    fails(
        "\"hand\": [{\"t\": 0, \"bone\": \"gun\", \"shape\": \"open\"}]",
        &["nothing is below"],
    );
    fails(
        "\"keys\": [{\"t\": 0, \"bone\": \"gun\", \"move\": [1, 0, 0], \"through\": [[0, 0, 0]]}]",
        &["give \"at\" too"],
    );
}
