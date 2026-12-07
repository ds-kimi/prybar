//! The three writes, through the save dialog.

use std::path::PathBuf;

use gpui::{TestAppContext, VisualTestContext};
use prybar_service::texture::{EncodeSettings, FormatChoice};

use super::{click, image, open, write};

/// Clicks `id`, answers the save dialog with `to` (None cancels).
fn save(cx: &mut VisualTestContext, id: &'static str, to: Option<PathBuf>) {
    click(cx, id);
    cx.simulate_new_path_selection(move |_| to);
    cx.run_until_parked();
}

#[gpui::test]
fn save_vtf_writes_what_is_shown(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let png = write(
        dir.path(),
        "tint.png",
        image(32, 16, true),
        &Default::default(),
    );
    let (view, mut cx) = open(cx, &png);
    let vtf = dir.path().join("out/tint.vtf");
    save(&mut cx, "pb-tex-save", Some(vtf.clone()));
    let saved = std::fs::read(&vtf).expect("vtf written");
    let said = view.read_with(&cx, |v, _| {
        let ed = v.editor.as_ref().unwrap();
        assert_eq!(saved, *ed.output().unwrap().bytes, "byte for byte");
        ed.saved.clone()
    });
    assert!(matches!(said, Some((t, false)) if t.starts_with("Saved")));
    assert!(
        cx.debug_bounds("pb-tex-save-flags").is_none(),
        "flags only for a VTF"
    );
}

#[gpui::test]
fn export_png_writes_the_side(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let png = write(
        dir.path(),
        "tint.png",
        image(32, 16, true),
        &Default::default(),
    );
    let (_view, mut cx) = open(cx, &png);
    let out = dir.path().join("tint-copy.png");
    click(&mut cx, "pb-tex-side-out");
    save(&mut cx, "pb-tex-export", Some(out.clone()));
    let back = prybar_service::texture::load_image(&out).expect("png readable");
    assert_eq!((back.width, back.height), (32, 16));
}

/// Flags change, every other byte stays; a cancelled dialog writes nothing.
#[gpui::test]
fn save_flags_keeps_the_payload(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let s = EncodeSettings {
        format: Some(FormatChoice::Dxt1),
        ..Default::default()
    };
    let vtf = write(dir.path(), "crate.vtf", image(16, 16, false), &s);
    let before = std::fs::read(&vtf).unwrap();
    let (_view, mut cx) = open(cx, &vtf);
    click(&mut cx, "pb-tex-ed-no-lod");
    save(&mut cx, "pb-tex-save-flags", None);
    assert_eq!(
        std::fs::read(&vtf).unwrap(),
        before,
        "cancel writes nothing"
    );
    save(&mut cx, "pb-tex-save-flags", Some(vtf.clone()));
    let after = std::fs::read(&vtf).unwrap();
    let h = prybar_vtf::Header::parse(&after).unwrap();
    assert_eq!(h.flags & 0x200, 0x200, "no_lod set");
    assert_eq!(after[h.data..], before[h.data..], "payload untouched");
}
