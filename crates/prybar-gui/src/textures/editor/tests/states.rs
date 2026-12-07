//! Empty, loading, ready, broken and not-a-power-of-two.

use gpui::TestAppContext;

use super::{click, image, open, write};
use crate::state::{Document, Screen};
use crate::textures::editor::Encoding;
use crate::textures::view::Status;

#[gpui::test]
fn image_loads_then_encodes(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let png = write(
        dir.path(),
        "tint.png",
        image(64, 32, true),
        &Default::default(),
    );
    let (view, mut cx) = open(cx, &png);
    view.update(&mut cx, |v, cx| {
        v.show(None, cx);
        assert_eq!(v.status, Status::Idle, "nothing open");
        v.show(Some(png.clone()), cx);
        assert_eq!(v.status, Status::Loading, "decoding off the UI thread");
    });
    cx.run_until_parked();
    view.read_with(&cx, |v, _| {
        let ed = v.editor.as_ref().expect("editor mode");
        assert_eq!(v.status, Status::Ready);
        assert_eq!(
            v.shown.as_ref().map(|s| (s.width, s.height)),
            Some((64, 32))
        );
        let out = ed.output().expect("encoded with the defaults");
        assert_eq!(out.format, "DXT5", "auto keeps the transparency");
        assert_eq!(out.vtf.header.mips, 7);
    });
    assert!(cx.debug_bounds("pb-tex-panel").is_some());
    assert!(cx.debug_bounds("pb-tex-list").is_none(), "no material list");
}

#[gpui::test]
fn broken_file_says_why(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let bad = dir.path().join("bad.vtf");
    std::fs::write(&bad, b"VTF\0nonsense").unwrap();
    let (view, cx) = open(cx, &bad);
    let status = view.read_with(&cx, |v, _| v.status.clone());
    assert!(matches!(status, Status::Failed(e) if e.contains("bad.vtf")));
    assert!(
        crate::textures::editor::probe(&bad).is_err(),
        "refused at open"
    );
}

/// The size error names the nearest sizes; the resize chip appears and
/// fixes it.
#[gpui::test]
fn odd_size_offers_resize(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let png = write(
        dir.path(),
        "odd.png",
        image(100, 60, false),
        &Default::default(),
    );
    let (view, mut cx) = open(cx, &png);
    let failed = view.read_with(&cx, |v, _| match &v.editor.as_ref().unwrap().encoding {
        Encoding::Failed(e) => e.clone(),
        _ => String::new(),
    });
    assert!(
        failed.contains("power of two") && failed.contains("128x64"),
        "{failed}"
    );
    click(&mut cx, "pb-tex-ed-resize");
    view.read_with(&cx, |v, _| {
        let out = v
            .editor
            .as_ref()
            .unwrap()
            .output()
            .expect("resized and encoded");
        assert_eq!((out.vtf.header.width, out.vtf.header.height), (128, 64));
        assert_eq!(out.resized_from, Some([100, 60]));
    });
}

/// Opening a texture file goes to the Textures screen as its own document.
#[gpui::test]
fn texture_file_opens_on_the_texture_screen(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let dir = tempfile::tempdir().unwrap();
    let png = write(
        dir.path(),
        "tint.png",
        image(16, 16, false),
        &Default::default(),
    );
    let (state, mut cx) = crate::designs::prybar::tests::window(cx, false);
    state.update(&mut cx, |s, cx| s.open(png.clone(), cx));
    cx.run_until_parked();
    state.read_with(&cx, |s, _| {
        assert_eq!(s.screen, Screen::TexturePreview);
        assert!(matches!(s.documents.last(), Some(Document::Texture { summary, .. }) if summary == "16×16 PNG"));
        assert_eq!(s.input_arg(), None, "nothing to decompile or export");
    });
    assert!(
        cx.debug_bounds("pb-tex-panel").is_some(),
        "the editor shows"
    );
}
