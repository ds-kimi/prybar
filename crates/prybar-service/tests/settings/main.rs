//! Settings files shared with the desktop app. One test, as it points
//! `PRYBAR_CONFIG` at its own folder and no other may race on that.

use prybar_service::privacy::privacy;
use prybar_service::tools::{config_get, config_set, load_spec, Game, Packer};
use std::path::Path;

#[test]
fn edits_keep_what_they_do_not_change() {
    let tmp = tempfile::tempdir().unwrap();
    std::env::set_var("PRYBAR_CONFIG", tmp.path().join("config.toml"));
    packer_survives_a_new_folder(tmp.path());
    unreadable_prefs_are_not_replaced(tmp.path());
}

fn packer_survives_a_new_folder(dir: &Path) {
    let mut game = Game {
        name: "garrysmod".into(),
        game_dir: dir.join("a"),
        studiomdl: None,
        hlmv: None,
        packer: Some(Packer::Gma),
    };
    config_set(game.clone()).unwrap();
    (game.game_dir, game.packer) = (dir.join("b"), None);
    config_set(game).unwrap();
    let kept = &config_get().unwrap().games[0];
    assert_eq!(kept.game_dir, dir.join("b"));
    assert_eq!(kept.packer, Some(Packer::Gma));
}

/// Preferences that cannot be read are not empty: writing the choice
/// over them would lose the theme and the list settings.
fn unreadable_prefs_are_not_replaced(dir: &Path) {
    let prefs = dir.join("gui.txt");
    let odd = b"theme=light\nitems_search=caf\xe9\n";
    std::fs::write(&prefs, odd).unwrap();
    assert!(privacy(Some(false), false).is_err());
    assert_eq!(std::fs::read(&prefs).unwrap(), odd);
    std::fs::remove_file(&prefs).unwrap();
    assert!(!privacy(Some(false), false).unwrap().on);
}

/// Notepad and Windows PowerShell save UTF-8 with a byte order mark.
#[test]
fn a_spec_with_a_byte_order_mark_loads() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("spec.json");
    let spec = r#"{"app_id": 4000, "title": "x", "content": "a"}"#;
    std::fs::write(&path, spec).unwrap();
    let plain = load_spec(&path).map(|s| format!("{s:?}"));
    std::fs::write(&path, format!("\u{feff}{spec}")).unwrap();
    let marked = load_spec(&path).map(|s| format!("{s:?}"));
    assert_eq!(marked.unwrap(), plain.unwrap());
}
