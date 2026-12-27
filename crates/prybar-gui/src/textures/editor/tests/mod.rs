//! The lone-texture editor driven by simulated clicks, as a person uses it.

mod controls;
mod pictures;
mod save;
mod states;
mod view;

use std::path::{Path, PathBuf};

use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use prybar_service::texture::{encode_image, export_image, write_file, EncodeSettings};
use prybar_vtf::Image;

use crate::textures::view::TextureView;

/// A `w`×`h` gradient; the left half half-transparent when `alpha`.
pub fn image(w: u32, h: u32, alpha: bool) -> Image {
    let mut rgba = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let a = if alpha && x < w / 2 { 128 } else { 255 };
            rgba.extend([
                (x * 255 / w.max(1)) as u8,
                (y * 255 / h.max(1)) as u8,
                90,
                a,
            ]);
        }
    }
    Image {
        width: w,
        height: h,
        rgba,
    }
}

/// Writes `img` as `name` in `dir`: PNG, or a VTF with `s` when the name
/// ends in `.vtf`.
pub fn write(dir: &Path, name: &str, img: Image, s: &EncodeSettings) -> PathBuf {
    let path = dir.join(name);
    if name.ends_with(".vtf") {
        let e = encode_image(img, None, s).expect("fixture encodes");
        write_file(&path, &e.bytes).expect("fixture written");
    } else {
        export_image(img, &path).expect("fixture written");
    }
    path
}

/// A window holding only the texture screen, showing `path`, settled.
pub fn open(cx: &mut TestAppContext, path: &Path) -> (Entity<TextureView>, VisualTestContext) {
    let window = cx.add_window(|_, _| TextureView::default());
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    let view = window.root(&mut vcx).expect("texture view");
    let path = path.to_owned();
    view.update(&mut vcx, |v, cx| v.show(Some(path), cx));
    vcx.run_until_parked();
    (view, vcx)
}

/// Clicks the element drawn with `id` and lets the work it starts finish.
pub fn click(cx: &mut VisualTestContext, id: &'static str) {
    let b = cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} drawn"));
    cx.simulate_click(b.center(), Modifiers::none());
    cx.run_until_parked();
}
