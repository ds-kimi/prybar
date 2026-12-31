use crate::support::{find, game, pack, seen, write};
use prybar_service::find::Origin;

#[test]
fn addons_and_downloads_are_not_the_game_folder() {
    let (_tmp, dir) = game(&[
        "models/a.mdl",
        "data/a.mdl",
        "download/models/a.mdl",
        "addons/x/models/a.mdl",
        "addons/x/.git/a.mdl",
    ]);
    let r = find(&dir, "a.mdl");
    assert_eq!(
        seen(&r),
        ["game_folder models/a.mdl", "addon_folder models/a.mdl"]
    );
    assert_eq!(r.hits[0].addon, None);
    assert_eq!(r.hits[1].addon.as_deref(), Some("x"));
    assert_eq!(
        r.hits[1].container,
        dir.join("addons").join("x").to_string_lossy()
    );
    let on_disk = std::fs::read_to_string(&r.hits[1].reference).unwrap();
    assert_eq!(on_disk, "addons/x/models/a.mdl");
}

#[test]
fn one_path_in_two_addons_is_two_hits() {
    let (_tmp, dir) = game(&[]);
    write(&dir.join("addons/b"), &["models/Crate.mdl"]);
    write(&dir.join("addons/a"), &["models/crate.mdl"]);
    let r = find(&dir, "crate");
    let addons: Vec<_> = r.hits.iter().filter_map(|h| h.addon.as_deref()).collect();
    assert_eq!(addons, ["a", "b"]);
    assert_eq!(r.searched[&Origin::AddonFolder], 2);
    assert_eq!(r.searched[&Origin::GameVpk], 0);
}

#[test]
fn the_shared_folder_as_the_game_is_searched_once() {
    let (tmp, _) = game(&[]);
    let dir = tmp.path().join("sourceengine");
    pack(&dir.join("hl2_misc_dir.vpk"), &["models/a.mdl"]);
    assert_eq!(find(&dir, "a.mdl").total, 1);
}
