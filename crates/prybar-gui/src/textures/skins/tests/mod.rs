//! The skins grid driven as a person uses it: clicks, dialogs answered,
//! a PNG changed on disk by "another app" while the screen is open.

mod build;
mod changes;
mod edit;
mod grid;

use std::path::PathBuf;
use std::time::Duration;

use gpui::{AppContext as _, Entity, Modifiers, TestAppContext, VisualTestContext};

use crate::textures::view::TextureView;
use crate::viewport::view::Viewport;

pub struct Open {
    pub view: Entity<TextureView>,
    pub dock: Entity<Viewport>,
    pub cx: VisualTestContext,
    /// Where the work folder goes.
    pub home: PathBuf,
    _dir: tempfile::TempDir,
}

/// The sample model (two skin families, one material) on the Textures
/// screen with the 3D view docked, both settled.
pub fn open(cx: &mut TestAppContext) -> Open {
    // The docked 3D view renders on its own thread.
    cx.executor().allow_parking();
    let dir = tempfile::tempdir().unwrap();
    let sample = crate::sample::write(dir.path()).unwrap();
    let home = dir.path().join("skins");
    let dock = cx.new(|_| Viewport::default());
    let d = dock.clone();
    let window = cx.add_window(move |_, cx| TextureView::docked(d, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    let view = window.root(&mut vcx).unwrap();
    let (m, h) = (sample.model.clone(), home.clone());
    view.update(&mut vcx, |v, cx| {
        v.skins.home = Some(h);
        v.show(Some(m.clone()), cx)
    });
    dock.update(&mut vcx, |d, cx| d.show(Some(sample.model), cx));
    vcx.run_until_parked();
    Open {
        view,
        dock,
        cx: vcx,
        home,
        _dir: dir,
    }
}

/// Clicks the element drawn with `id` and lets the work it starts finish.
pub fn click(cx: &mut VisualTestContext, id: &'static str) {
    let b = cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} drawn"));
    cx.simulate_click(b.center(), Modifiers::none());
    cx.run_until_parked();
}

/// Lets the poll timer run for `ms` milliseconds, a tick at a time.
pub fn wait(cx: &mut VisualTestContext, ms: u64) {
    for _ in 0..ms / 250 {
        cx.executor().advance_clock(Duration::from_millis(250));
        cx.run_until_parked();
    }
}

/// The work PNG of the sample's only material.
pub fn work_png(o: &Open) -> PathBuf {
    o.view.read_with(&o.cx, |v, _| {
        let set = v.set.clone().unwrap();
        let w = v.skins.work.as_ref().expect("work folder");
        w.dir
            .join(&v.skins.file_of(&set, 0).expect("work file").file)
    })
}
