use super::model::made;

fn fails(body: &str, want: &[&str]) {
    let e = made(body).expect_err(body);
    for w in want {
        assert!(e.contains(w), "{body}\n{e}\nlacks {w}");
    }
}

fn key(rest: &str) -> String {
    format!("\"seconds\": 1, \"keys\": [{{\"t\": 0.5, \"bone\": \"gun\"}}, {{{rest}}}]").replace(
        "\"bone\": \"gun\"}, ",
        "\"bone\": \"gun\", \"move\": [1, 0, 0]}, ",
    )
}

#[test]
fn wrong_names_come_with_the_right_ones() {
    fails(
        &key("\"t\": 0, \"boen\": \"gun\""),
        &["keys[1]", "`boen`", "mean \"bone\"?"],
    );
    fails(
        &key("\"t\": 0, \"bone\": \"gnu\", \"at\": [0, 0, 0]"),
        &["keys[1].bone", "mean \"gun\"?"],
    );
    fails("\"secnods\": 1", &["mean \"seconds\"?"]);
    fails(
        "\"base\": {\"sequence\": \"wrok\"}",
        &["base.sequence", "mean \"work\"?"],
    );
    fails(
        "\"seconds\": 1, \"names\": {\"h\": \"R Hand\"}",
        &["names.h", "mean \"L Hand\"?"],
    );
    let turn = "\"turn\": {\"axis\": \"w\", \"deg\": 1}";
    fails(
        &key(&format!("\"t\": 0, \"bone\": \"gun\", {turn}")),
        &["keys[1]", "axis", "\"-x\""],
    );
}

#[test]
fn what_makes_no_sense_is_refused() {
    fails("\"seconds\": 61", &["seconds", "60"]);
    fails("\"seconds\": 60, \"fps\": 120", &["7201 frames", "4096"]);
    fails("\"seconds\": 1, \"fps\": 121", &["fps", "120"]);
    fails("\"seconds\": 1e999", &["number out of range"]);
    fails("\"fps\": 30", &["seconds", "missing"]);
    fails(
        &key("\"t\": 1.5, \"bone\": \"gun\", \"at\": [0, 0, 0]"),
        &["keys[1].t", "past the end"],
    );
    fails(
        &key("\"t\": 0.5, \"bone\": \"gun\", \"at\": [0, 0, 0]"),
        &["already has a key"],
    );
    fails(&key("\"t\": 0, \"bone\": \"gun\""), &["does nothing"]);
    fails(
        "\"seconds\": 1, \"loop\": true, \"end\": \"base\"",
        &["loop already ends"],
    );
    fails(
        "\"base\": {\"sequence\": \"work\", \"frame\": 11}, \"seconds\": 1",
        &["ends at frame 10"],
    );
    let many = vec!["{}"; 1001].join(",");
    fails(
        &format!("\"seconds\": 1, \"keys\": [{many}]"),
        &["1001", "1000"],
    );
}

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
