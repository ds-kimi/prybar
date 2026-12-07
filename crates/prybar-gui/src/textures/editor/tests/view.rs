//! The preview controls on a VTF: its own settings, sides, mips and
//! channels.

use gpui::TestAppContext;
use prybar_service::texture::{EncodeSettings, FormatChoice};

use super::{click, image, open, write};
use crate::textures::editor::Side;

fn bgr888(dir: &std::path::Path) -> std::path::PathBuf {
    let s = EncodeSettings {
        format: Some(FormatChoice::Bgr888),
        version: Some(3),
        ..Default::default()
    };
    write(dir, "crate.vtf", image(32, 32, false), &s)
}

#[gpui::test]
fn vtf_opens_with_its_own_settings(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let (view, cx) = open(cx, &bgr888(dir.path()));
    view.read_with(&cx, |v, _| {
        let o = &v.editor.as_ref().unwrap().options;
        assert_eq!((o.format, o.minor, o.mips), (FormatChoice::Bgr888, 3, true));
        assert_eq!(v.mip_count(), 6, "the file's own mips");
    });
}

/// The compressed side keeps the mip; one channel off is gone from it.
#[gpui::test]
fn sides_mips_and_channels(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let (view, mut cx) = open(cx, &bgr888(dir.path()));
    for id in ["pb-tex-mip-next", "pb-tex-side-out", "pb-tex-ch-r"] {
        click(&mut cx, id);
    }
    let red = view.read_with(&cx, |v, _| {
        assert_eq!(
            (v.mip, v.editor.as_ref().unwrap().side),
            (1, Side::Compressed)
        );
        let shown = v.shown.as_ref().expect("compressed side drawn");
        assert_eq!(shown.width, 16, "same mip on the other side");
        shown
            .image
            .as_bytes(0)
            .unwrap()
            .chunks(4)
            .map(|p| p[2])
            .max()
    });
    assert_eq!(red, Some(0), "red hidden");
    for id in ["pb-tex-mip-prev", "pb-tex-side-source", "pb-tex-fit"] {
        click(&mut cx, id);
    }
    view.read_with(&cx, |v, _| {
        assert_eq!((v.mip, v.channels.0), (0, [false, true, true, false]));
        assert_eq!(v.shown.as_ref().map(|s| s.width), Some(32));
    });
}
