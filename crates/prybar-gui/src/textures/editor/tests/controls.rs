//! Every panel chip and Cancel, clicked.

use gpui::{Entity, TestAppContext, VisualTestContext};
use prybar_vtf::encode::NORMAL;

use super::{click, image, open, write};
use crate::textures::editor::{Encoding, Output};
use crate::textures::view::TextureView;

fn output(view: &Entity<TextureView>, cx: &VisualTestContext) -> std::sync::Arc<Output> {
    view.read_with(cx, |v, _| {
        v.editor
            .as_ref()
            .unwrap()
            .output()
            .expect("encoded")
            .clone()
    })
}

#[gpui::test]
fn format_version_and_mips(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let png = write(
        dir.path(),
        "tint.png",
        image(64, 64, true),
        &Default::default(),
    );
    let (view, mut cx) = open(cx, &png);
    for id in ["pb-tex-ed-dxt1", "pb-tex-ed-v2", "pb-tex-ed-mips"] {
        click(&mut cx, id);
    }
    let out = output(&view, &cx);
    let h = &out.vtf.header;
    assert_eq!((out.format, h.minor, h.mips), ("DXT1", 2, 1));
    assert!(
        out.notes.iter().any(|n| n.contains("no alpha")),
        "{:?}",
        out.notes
    );
    click(&mut cx, "pb-tex-ed-bgra8888");
    let out = output(&view, &cx);
    assert_eq!(out.format, "BGRA8888");
    assert!(out.notes.is_empty(), "BGRA keeps alpha");
}

#[gpui::test]
fn flags_and_normal_map(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let png = write(
        dir.path(),
        "n.png",
        image(16, 16, false),
        &Default::default(),
    );
    let (view, mut cx) = open(cx, &png);
    click(&mut cx, "pb-tex-ed-normal");
    click(&mut cx, "pb-tex-ed-clamp-s");
    click(&mut cx, "pb-tex-ed-no-lod");
    assert_eq!(
        output(&view, &cx).vtf.header.flags & (NORMAL | 0x204),
        NORMAL | 0x204
    );
    click(&mut cx, "pb-tex-ed-clamp-s");
    assert_eq!(
        output(&view, &cx).vtf.header.flags & 0x4,
        0,
        "a second click clears"
    );
}

/// Cancel drops a slow encode: its late answer never lands.
#[gpui::test]
fn cancel_drops_the_running_encode(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let s = prybar_service::texture::EncodeSettings::default();
    let png = write(dir.path(), "b.png", image(16, 16, false), &s);
    let (view, mut cx) = open(cx, &png);
    let (tx, rx) = async_channel::bounded::<()>(1);
    view.update(&mut cx, |v, cx| {
        let ed = v.editor.as_mut().unwrap();
        ed.encoding = Encoding::Busy;
        ed.job = Some(cx.spawn(async move |this, cx| {
            let _ = rx.recv().await;
            let _ = this.update(cx, |v, cx| v.encoded(Err("late".into()), cx));
        }));
        cx.notify();
    });
    cx.run_until_parked();
    click(&mut cx, "pb-tex-cancel");
    let _ = tx.try_send(());
    cx.run_until_parked();
    let enc = view.read_with(&cx, |v, _| {
        matches!(v.editor.as_ref().unwrap().encoding, Encoding::Cancelled)
    });
    assert!(enc, "the late answer was dropped");
    assert!(
        cx.debug_bounds("pb-tex-cancel").is_none(),
        "no cancel when idle"
    );
}
