use crate::fixture::{json, model, prybar};
use tempfile::tempdir;

/// The line `measure` gives is the one `decompile` writes.
#[test]
fn measure_lists_attachments_with_their_qc_line() {
    let tmp = tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    let mut cmd = prybar(tmp.path());
    cmd.arg("measure").arg(&mdl);
    let r = json(cmd, 0);
    let markers = r["markers"].as_array().unwrap();
    assert_eq!(markers.last().unwrap()["kind"], "origin");
    let out = tmp.path().join("out");
    let mut cmd = prybar(tmp.path());
    cmd.arg("decompile").arg(&mdl).arg("-o").arg(&out);
    json(cmd, 0);
    let files = std::fs::read_dir(out.join("a")).unwrap().flatten();
    let mut paths = files.map(|f| f.path());
    let qc = paths.find(|p| p.extension().is_some_and(|e| e == "qc"));
    let qc = std::fs::read_to_string(qc.unwrap()).unwrap();
    let lines: Vec<_> = markers.iter().filter_map(|m| m["qc"].as_str()).collect();
    assert_eq!(lines.len(), qc.matches("$attachment ").count());
    assert!(
        !lines.is_empty() && lines.iter().all(|l| qc.contains(l)),
        "{lines:?}"
    );
}

#[test]
fn measure_refuses_what_it_cannot_read() {
    let tmp = tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    for bad in [
        ["--show", "nope"],
        ["--point", "1,2"],
        ["--probe", "3d:1,2"],
        ["--openings", "nowhere"],
        ["--point", "a=1,2,3@nobone"],
    ] {
        let mut cmd = prybar(tmp.path());
        cmd.arg("measure").arg(&mdl).args(bad);
        json(cmd, 2);
    }
}

/// A view and a coordinate may start with a dash.
#[test]
fn render_marks_points_on_exact_views() {
    let tmp = tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    let mut cmd = prybar(tmp.path());
    cmd.arg("render")
        .arg(&mdl)
        .arg("-o")
        .arg(tmp.path().join("a.png"));
    cmd.args(["--view", "-y,top", "--mark", "p=-1,2,3", "--focus", "p"]);
    cmd.args(["--span", "8", "--ruler", "--size", "256"]);
    let r = json(cmd, 0);
    let views = r["report"]["views"].as_array().unwrap();
    assert_eq!((views[0]["name"].as_str(), views.len()), (Some("-y"), 2));
    assert_eq!(views[0]["across"]["from"], -5.0);
    assert_eq!(r["report"]["markers"][0]["name"], "p");
}
