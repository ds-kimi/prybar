use crate::support::{find, pack, seen, write};
use prybar_service::find::Origin;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// `<tmp>/<library>/common/GarrysMod/<game>` and the item folder of
/// `<tmp>/<library>`.
fn steam(tmp: &Path, library: &str, game: &str) -> (PathBuf, PathBuf) {
    let library = tmp.join(library);
    let dir = library.join("common/GarrysMod").join(game);
    write(&dir, &["gameinfo.txt"]);
    let items = library.join("workshop/content/4000");
    std::fs::create_dir_all(items.join("5")).unwrap();
    (dir, items)
}

#[test]
fn items_and_legacy_items_the_game_unpacked() {
    let tmp = tempfile::tempdir().unwrap();
    let (dir, items) = steam(tmp.path(), "SteamApps", "garrysmod");
    pack(&items.join("1/crate.gma"), &["models/a.mdl"]);
    write(&items, &["2/20_legacy.bin", "3/30_legacy.bin"]);
    pack(&dir.join("cache/workshop/2.gma"), &["models/a.mdl"]);
    // Unsubscribed: the game's copy stays, the item is gone.
    pack(&dir.join("cache/workshop/4.gma"), &["models/a.mdl"]);
    let r = find(&dir, "a.mdl");
    assert_eq!(seen(&r), ["workshop models/a.mdl"; 2]);
    let mut ids: Vec<_> = r.hits.iter().filter_map(|h| h.addon.as_deref()).collect();
    ids.sort_unstable();
    assert_eq!(ids, ["1", "2"]);
    assert_eq!(r.searched[&Origin::Workshop], 2);
    assert_eq!(r.skipped.len(), 1, "{:?}", r.skipped);
    assert!(r.skipped[0].path.ends_with("30_legacy.bin"));
    assert!(r.skipped[0]
        .reason
        .contains("workshop download garrysmod 3 "));
}

#[test]
fn only_the_newest_file_of_an_item() {
    let tmp = tempfile::tempdir().unwrap();
    let (dir, items) = steam(tmp.path(), "steamapps", "garrysmod");
    pack(&items.join("1/new.gma"), &["models/a_new.mdl"]);
    let old = items.join("1/old.gma");
    pack(&old, &["models/a_old.mdl"]);
    let file = std::fs::File::options().write(true).open(&old).unwrap();
    let hour_ago = SystemTime::now() - Duration::from_secs(3600);
    file.set_modified(hour_ago).unwrap();
    assert_eq!(seen(&find(&dir, "a_")), ["workshop models/a_new.mdl"]);
}

#[test]
fn other_games_and_other_places_have_no_workshop() {
    let tmp = tempfile::tempdir().unwrap();
    for (library, game) in [("steamapps", "hl2"), ("server", "garrysmod")] {
        let (dir, items) = steam(tmp.path(), library, game);
        pack(&items.join("1/a.gma"), &["models/a.mdl"]);
        let r = find(&dir, "a.mdl");
        assert_eq!((r.total, r.searched[&Origin::Workshop]), (0, 0));
        assert!(r.skipped.is_empty(), "{:?}", r.skipped);
    }
}
