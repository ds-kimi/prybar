use std::path::Path;

use gpui::TestAppContext;

use super::{click, open, Open};
use std::path::PathBuf;

/// The work PNG of the selected material.
pub fn work_png(o: &Open) -> PathBuf {
    o.view.read_with(&o.cx, |v, _| {
        let set = v.set.clone().unwrap();
        let w = v.skins.work.as_ref().expect("work folder");
        w.dir
            .join(&v.skins.file_of(&set, v.selected).expect("work file").file)
    })
}

/// A flat `side`x`side` PNG.
pub fn png(path: &Path, rgb: [u8; 3], side: u32) {
    let px = image::Rgba([rgb[0], rgb[1], rgb[2], 255]);
    image::RgbaImage::from_pixel(side, side, px)
        .save(path)
        .unwrap();
}

/// Replace through its dialog, then Revert: the badge comes and goes,
/// the compressed view encodes like the original.
#[gpui::test]
fn replace_compressed_and_revert(cx: &mut TestAppContext) {
    let mut o = open(cx);
    let pic = o.home.with_file_name("pic.png");
    png(&pic, [10, 200, 10], 64);
    click(&mut o.cx, "pb-skin-replace");
    let p = pic.clone();
    o.cx.simulate_path_prompt_response(move |_| Some(vec![p]));
    o.cx.run_until_parked();
    let file = work_png(&o);
    let edited = o.view.read_with(&o.cx, |v, _| v.skins.changed.len());
    assert_eq!(edited, 1, "{}", file.display());
    click(&mut o.cx, "pb-skin-compressed");
    let px = o
        .view
        .read_with(&o.cx, |v, _| v.shown.as_ref().map(|s| s.width));
    assert_eq!(px, Some(64));
    click(&mut o.cx, "pb-skin-revert");
    let (edited, note) = o
        .view
        .read_with(&o.cx, |v, _| (v.skins.changed.len(), v.skins.note.clone()));
    assert_eq!(edited, 0);
    assert!(
        matches!(&note, Some((n, false)) if n.contains("original")),
        "{note:?}"
    );
}
