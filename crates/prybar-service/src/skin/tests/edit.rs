use super::fixtures::{edit, extracted};
use crate::skin::{replace, revert, status, ExtractOptions, SkinOptions};

/// Replace takes any picture and status sees it; revert puts back the
/// exact bytes extract wrote, so status calls the file unchanged again.
#[test]
fn replace_then_revert_round_trips() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = extracted(tmp.path(), &ExtractOptions::default());
    let pic = tmp.path().join("new.tga");
    image::RgbaImage::from_pixel(16, 16, image::Rgba([9, 8, 7, 255]))
        .save(&pic)
        .unwrap();
    let r = replace(&dir, "skin0/b.png", &pic).unwrap();
    assert_eq!((r.width, r.height, r.original), (16, 16, false));
    assert_eq!(status(&dir).unwrap().changed.len(), 1);
    let games = Some(vec![tmp.path().join("g1"), tmp.path().join("g2")]);
    let o = SkinOptions { game_dirs: games };
    let r = revert(&dir, "skin0/b.png", &o).unwrap();
    assert!(r.original, "revert writes what extract wrote");
    edit(&dir, "skin0/a.png", |p| p.0[0] = 1);
    let r = revert(&dir, "skin0\\a.png", &o).unwrap();
    assert!(r.original);
    let s = status(&dir).unwrap();
    assert_eq!((s.changed.len(), s.unchanged), (0, 3));
}

#[test]
fn only_listed_files_are_written() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = extracted(tmp.path(), &ExtractOptions::default());
    let pic = dir.join("skin0/a.png");
    for name in ["skin0/a_uv.png", "../evil.png", "skin.json"] {
        let e = replace(&dir, name, &pic).unwrap_err();
        assert!(e.to_string().contains("not a work file"), "{e}");
    }
    let bad = tmp.path().join("bad.png");
    std::fs::write(&bad, b"not a picture").unwrap();
    assert!(replace(&dir, "skin0/a.png", &bad).is_err());
    let e = revert(&tmp.path().join("nope"), "a.png", &SkinOptions::default()).unwrap_err();
    assert!(e.to_string().contains("skin extract"), "{e}");
}

/// A hand-edited skin.json naming a file outside the work folder is
/// refused before status (or apply) reads it.
#[test]
fn manifest_paths_stay_in_the_work_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = extracted(tmp.path(), &ExtractOptions::default());
    let man = std::fs::read_to_string(dir.join("skin.json")).unwrap();
    let bad = man.replace("\"file\": \"skin0/a.png\"", "\"file\": \"../secret.png\"");
    assert_ne!(man, bad);
    std::fs::write(dir.join("skin.json"), bad).unwrap();
    let e = status(&dir).unwrap_err();
    assert!(e.to_string().contains("leaves the work folder"), "{e}");
}
