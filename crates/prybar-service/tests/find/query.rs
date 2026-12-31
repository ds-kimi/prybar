use crate::support::{find, game, seen, try_find};
use prybar_service::ExitCode;

const DRUMS: [&str; 3] = [
    "models/props/OilDrum001.mdl",
    "models/props/oildrum001.vvd",
    "materials/props/drum.vmt",
];

#[test]
fn words_wildcards_and_case() {
    let (_tmp, dir) = game(&DRUMS);
    assert_eq!(find(&dir, "OILDRUM").total, 2);
    // A word matches anywhere in the path, a wildcard all of it.
    assert_eq!(find(&dir, r"props\oil").total, 2);
    assert_eq!(find(&dir, "oildrum*").total, 0);
    let r = find(&dir, "models/*drum*.mdl");
    assert_eq!(seen(&r), ["game_folder models/props/OilDrum001.mdl"]);
    assert_eq!(r.hits[0].size, DRUMS[0].len() as u64);
}

#[test]
fn extension_with_or_without_its_dot() {
    let (_tmp, dir) = game(&DRUMS);
    for ext in ["mdl", ".MDL"] {
        let r = try_find(&dir, "drum", Some(ext), 200).unwrap();
        assert_eq!(seen(&r), ["game_folder models/props/OilDrum001.mdl"]);
    }
}

#[test]
fn the_limit_cuts_hits_but_not_the_total() {
    let (_tmp, dir) = game(&DRUMS);
    let r = try_find(&dir, "drum", None, 2).unwrap();
    assert_eq!((r.total, r.hits.len(), r.truncated), (3, 2, true));
    // Sorted by path before the cut.
    assert_eq!(r.hits[0].path, "materials/props/drum.vmt");
    let r = try_find(&dir, "drum", None, 3).unwrap();
    assert!(!r.truncated);
}

#[test]
fn bad_requests_and_no_match() {
    let (tmp, dir) = game(&DRUMS);
    let code = |q, limit| try_find(&dir, q, None, limit).unwrap_err().exit_code();
    assert_eq!(code(" ", 200), ExitCode::Usage);
    assert_eq!(code("drum", 5001), ExitCode::Usage);
    let gone = try_find(&tmp.path().join("gone"), "drum", None, 200);
    assert_eq!(gone.unwrap_err().exit_code(), ExitCode::NotFound);
    let r = find(&dir, "nothing");
    assert_eq!((r.total, r.truncated), (0, false));
    assert!(r.hits.is_empty() && r.skipped.is_empty());
}
