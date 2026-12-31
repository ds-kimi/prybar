use crate::support::{find, game, pack, seen};
use prybar_service::find::Origin;
use prybar_service::package::Package;
use prybar_service::source::ModelRef;

#[test]
fn every_ref_reads_back_to_its_file() {
    let (tmp, dir) = game(&["models/a.mdl", "addons/x/models/a.mdl"]);
    pack(&dir.join("garrysmod_dir.vpk"), &["models/a.mdl"]);
    let shared = tmp.path().join("sourceengine/hl2_misc_dir.vpk");
    pack(&shared, &["models/a.mdl"]);
    pack(&dir.join("addons/y.gma"), &["models/a.mdl"]);
    pack(&dir.join("addons/z.vpk"), &["models/a.mdl"]);
    let r = find(&dir, "a.mdl");
    let origins: Vec<_> = r.hits.iter().map(|h| h.origin.name()).collect();
    let folders_then_packages = "game_folder game_vpk game_vpk addon_folder addon_gma addon_vpk";
    assert_eq!(origins.join(" "), folders_then_packages);
    for h in &r.hits {
        let data = match ModelRef::parse(&h.reference) {
            ModelRef::Path(p) => std::fs::read(p).unwrap(),
            ModelRef::Packed { package, inner } => {
                assert_eq!(package.to_string_lossy(), h.container);
                Package::open(&package)
                    .unwrap()
                    .read(&inner)
                    .unwrap()
                    .unwrap()
            }
        };
        assert_eq!(data.len() as u64, h.size, "{}", h.reference);
    }
}

#[test]
fn a_broken_addon_is_skipped_and_the_rest_found() {
    let (_tmp, dir) = game(&["models/a.mdl", "addons/junk.gma"]);
    let cut = dir.join("addons/cut.gma");
    pack(&cut, &["models/a.mdl"]);
    let data = std::fs::read(&cut).unwrap();
    std::fs::write(&cut, &data[..data.len() / 2]).unwrap();
    let r = find(&dir, "a.mdl");
    assert_eq!(seen(&r), ["game_folder models/a.mdl"]);
    let skipped: Vec<_> = r.skipped.iter().map(|s| s.path.clone()).collect();
    let at = |n: &str| dir.join("addons").join(n).to_string_lossy().into_owned();
    assert_eq!(skipped, [at("cut.gma"), at("junk.gma")]);
    assert_eq!(r.searched[&Origin::AddonGma], 0);
}

#[test]
fn data_parts_of_a_split_vpk_are_not_opened() {
    let (_tmp, dir) = game(&["addons/big_000.vpk", "addons/readme.txt"]);
    pack(&dir.join("addons/weapons_357.vpk"), &["models/a.mdl"]);
    let r = find(&dir, "a.mdl");
    assert_eq!(seen(&r), ["addon_vpk models/a.mdl"]);
    assert!(r.skipped.is_empty(), "{:?}", r.skipped);
}
