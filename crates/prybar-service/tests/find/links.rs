use crate::support::{find, game, seen, write};
use std::os::unix::fs::{symlink, PermissionsExt};

#[test]
fn an_addon_may_be_a_link_but_links_inside_are_not_followed() {
    let (tmp, dir) = game(&["addons/readme.txt"]);
    let work = tmp.path().join("work");
    write(&work, &["mine/models/a.mdl", "other/a.mdl"]);
    symlink(work.join("mine"), dir.join("addons/mine")).unwrap();
    symlink(work.join("other"), work.join("mine/linked")).unwrap();
    // A loop back to the addon itself.
    symlink(work.join("mine"), work.join("mine/models/loop")).unwrap();
    symlink(work.join("gone"), dir.join("addons/gone")).unwrap();
    let r = find(&dir, "a.mdl");
    assert_eq!(seen(&r), ["addon_folder models/a.mdl"]);
    // The path under `addons/`, not where the link leads.
    let addon = dir.join("addons/mine");
    assert_eq!(r.hits[0].container, addon.to_string_lossy());
    let skipped: Vec<_> = r.skipped.iter().map(|s| s.path.as_str()).collect();
    let ends = [
        "addons/gone",
        "addons/mine/linked",
        "addons/mine/models/loop",
    ];
    assert_eq!(skipped.len(), 3, "{skipped:?}");
    assert!(skipped.iter().zip(ends).all(|(s, e)| s.ends_with(e)));
}

#[test]
fn an_unreadable_folder_is_skipped() {
    let (_tmp, dir) = game(&["models/a.mdl", "models/shut/a.mdl"]);
    let shut = dir.join("models/shut");
    let mode = |m| std::fs::set_permissions(&shut, PermissionsExt::from_mode(m)).unwrap();
    mode(0o000);
    // Root reads it anyway.
    let readable = std::fs::read_dir(&shut).is_ok();
    let r = find(&dir, "a.mdl");
    mode(0o755);
    if !readable {
        assert_eq!(seen(&r), ["game_folder models/a.mdl"]);
        assert_eq!(r.skipped[0].path, shut.to_string_lossy());
    }
}

#[test]
fn workshop_items_on_a_missing_drive_are_reported() {
    let tmp = tempfile::tempdir().unwrap();
    let steam = tmp.path().join("steamapps");
    let dir = steam.join("common/GarrysMod/garrysmod");
    write(&dir, &["gameinfo.txt"]);
    std::fs::create_dir_all(steam.join("workshop/content")).unwrap();
    let items = steam.join("workshop/content/4000");
    symlink(tmp.path().join("drive"), &items).unwrap();
    let r = find(&dir, "a.mdl");
    assert_eq!(r.skipped.len(), 1);
    assert_eq!(r.skipped[0].path, items.to_string_lossy());
}

#[test]
fn a_link_that_cannot_be_followed_is_not_called_missing() {
    let (_tmp, dir) = game(&["addons/readme.txt"]);
    // Links to themselves: they exist, and the system refuses them.
    symlink("loop", dir.join("addons/loop")).unwrap();
    symlink("gone", dir.join("addons/dead")).unwrap();
    symlink("models", dir.join("models")).unwrap();
    let r = find(&dir, "a.mdl");
    let why: Vec<_> = r.skipped.iter().map(|s| s.reason.as_str()).collect();
    assert_eq!(why.len(), 3, "{why:?}");
    assert_eq!(why[0], "link to something that is not there");
    assert!(why[1].starts_with("cannot be opened: "), "{why:?}");
    assert_eq!(why[2], "link, not followed");
}
