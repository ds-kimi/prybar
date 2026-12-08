//! The live edit on a real model, run by hand with a game installed:
//! `PRYBAR_SKIN_MODEL` (model argument, e.g. a `pak_dir.vpk:models/x.mdl`)
//! and `PRYBAR_EVIDENCE` (folder for before/after pictures, local only);
//! `PRYBAR_SKIN_SLOT` names the material to edit (default: the largest
//! texture). The PNG is changed from this test, as a script or editor
//! would, while the screen is open; the docked 3D view's frames are
//! saved, then Build… and Pack… write `built/` and `skin.gma` there.
//! Run it in a debug build: element ids are compiled out of release.

use std::path::Path;
use std::time::{Duration, Instant};

use gpui::{TestAppContext, VisualTestContext};

use super::changes::work_png;
use super::{click, wait};
use crate::viewport::view::Viewport;

#[gpui::test]
#[ignore = "needs a local game; see the module docs"]
fn live_edit_on_a_real_model(cx: &mut TestAppContext) {
    let var = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k}"));
    let (model, out) = (
        var("PRYBAR_SKIN_MODEL"),
        std::path::PathBuf::from(var("PRYBAR_EVIDENCE")),
    );
    let _ = std::fs::remove_dir_all(out.join("home"));
    let mut o = super::open_model(cx, model.into(), out.join("home"));
    settle(&mut o.cx, &o.dock, None);
    save(&o.dock, &o.cx, &out.join("before_3d.png"));
    o.view.update(&mut o.cx, |v, cx| v.select(biggest(v), cx));
    click(&mut o.cx, "pb-skin-edit");
    let file = work_png(&o);
    let mut img = image::open(&file).unwrap().into_rgba8();
    // Red and blue cut to a third: visible on white paint too, where a
    // channel swap would change nothing.
    img.pixels_mut()
        .for_each(|p| [0, 2].iter().for_each(|&c| p.0[c] /= 3));
    let start = Instant::now();
    img.save(&file).unwrap();
    let old = o.dock.read_with(&o.cx, |d, _| d.frame());
    wait(&mut o.cx, 1000);
    let ms = o.view.read_with(&o.cx, |v, _| v.skins.last_update_ms);
    settle(&mut o.cx, &o.dock, old);
    eprintln!(
        "on screen after {:?}; UI thread {ms:.2} ms",
        start.elapsed()
    );
    save(&o.dock, &o.cx, &out.join("after_3d.png"));
    assert!(o.dock.read_with(&o.cx, |d, _| d
        .live
        .contains(&o.view.read_with(&o.cx, |v, _| v.selected))));
    super::real_pack::build_and_pack(&mut o, &out);
}

/// Repaints until the 3D view shows a frame other than `old`.
fn settle(
    cx: &mut VisualTestContext,
    dock: &gpui::Entity<Viewport>,
    old: Option<std::sync::Arc<gpui::RenderImage>>,
) {
    for _ in 0..200 {
        cx.update(|w, _| w.refresh());
        cx.run_until_parked();
        std::thread::sleep(Duration::from_millis(25));
        let now = dock.read_with(cx, |d, _| d.frame());
        let ready = dock.read_with(cx, |d, _| d.textures.is_some());
        if ready && now.is_some() && now.as_ref().map(|n| n.id) != old.as_ref().map(|o| o.id) {
            return;
        }
    }
    panic!("no new frame");
}

fn save(dock: &gpui::Entity<Viewport>, cx: &VisualTestContext, to: &Path) {
    let frame = dock.read_with(cx, |d, _| d.frame()).expect("frame");
    let size = frame.size(0);
    let mut rgba = frame.as_bytes(0).unwrap().to_vec();
    rgba.as_chunks_mut::<4>()
        .0
        .iter_mut()
        .for_each(|p| p.swap(0, 2));
    let (w, h) = (size.width.0 as u32, size.height.0 as u32);
    std::fs::create_dir_all(to.parent().unwrap()).unwrap();
    image::RgbaImage::from_raw(w, h, rgba)
        .unwrap()
        .save(to)
        .unwrap();
}

/// The slot named by `PRYBAR_SKIN_SLOT`, else the one with the largest
/// texture: the body of a vehicle, so the change is easy to see.
fn biggest(v: &crate::textures::view::TextureView) -> usize {
    let set = v.set.clone().unwrap();
    let named = std::env::var("PRYBAR_SKIN_SLOT").ok();
    if let Some(i) = named.and_then(|n| set.slots.iter().position(|s| s.report.name == n)) {
        return i;
    }
    let area = |i: &usize| {
        set.slots[*i]
            .info
            .as_ref()
            .map_or(0, |f| f.width * f.height)
    };
    (0..set.slots.len()).max_by_key(area).unwrap()
}
