use crate::skin::Watch;
use std::path::Path;

fn write(p: &Path, bytes: &[u8]) {
    std::fs::write(p, bytes).unwrap();
}

#[test]
fn reports_a_file_once_it_holds_still() {
    let tmp = tempfile::tempdir().unwrap();
    let (a, b) = (tmp.path().join("a.png"), tmp.path().join("b.png"));
    write(&a, b"one");
    write(&b, b"one");
    let mut w = Watch::files(vec![a.clone(), b.clone()]);
    assert!(w.poll().is_empty(), "nothing changed yet");
    write(&a, b"half");
    assert!(w.poll().is_empty(), "first sight of a change waits");
    write(&a, b"half written");
    assert!(w.poll().is_empty(), "still growing");
    assert_eq!(w.poll(), vec![a.clone()], "held still for a poll");
    assert!(w.poll().is_empty(), "reported once");
}

#[test]
fn rename_saves_are_reported_after_the_file_is_back() {
    let tmp = tempfile::tempdir().unwrap();
    let a = tmp.path().join("a.png");
    write(&a, b"one");
    let mut w = Watch::files(vec![a.clone()]);
    std::fs::remove_file(&a).unwrap();
    assert!(w.poll().is_empty(), "missing is never reported");
    assert!(w.poll().is_empty());
    let tmp_file = tmp.path().join("a.png.tmp");
    write(&tmp_file, b"new pixels");
    std::fs::rename(&tmp_file, &a).unwrap();
    assert!(w.poll().is_empty(), "back, waiting one poll");
    assert_eq!(w.poll(), vec![a]);
}

#[test]
fn watches_the_work_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = super::fixtures::extracted(tmp.path(), &Default::default());
    let mut w = Watch::new(&dir).unwrap();
    write(&dir.join("skin1/b_alt.png"), b"edited");
    w.poll();
    assert_eq!(w.poll(), vec![dir.join("skin1/b_alt.png")]);
    assert!(Watch::new(tmp.path()).is_err(), "no skin.json there");
}
