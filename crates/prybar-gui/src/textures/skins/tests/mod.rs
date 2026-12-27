//! The skins grid driven as a person uses it: clicks, dialogs answered,
//! a PNG changed on disk by "another app" while the screen is open.

mod build;
pub mod changes;
mod edit;
mod grid;
mod queue;
mod real;
mod real_pack;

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
    _dir: Option<tempfile::TempDir>,
}

/// The sample model (two skin families, one material) on the Textures
/// screen with the 3D view docked, both settled.
pub fn open(cx: &mut TestAppContext) -> Open {
    let dir = tempfile::tempdir().unwrap();
    let sample = crate::sample::write(dir.path()).unwrap();
    let mut o = open_model(cx, sample.model, dir.path().join("skins"));
    o._dir = Some(dir);
    o
}

/// `model` on the Textures screen with the 3D view docked, work folders
/// under `home`.
pub fn open_model(cx: &mut TestAppContext, model: PathBuf, home: PathBuf) -> Open {
    // The docked 3D view renders on its own thread.
    cx.executor().allow_parking();
    let dock = cx.new(|_| Viewport::default());
    let d = dock.clone();
    let window = cx.add_window(move |_, cx| TextureView::docked(d, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    let view = window.root(&mut vcx).unwrap();
    let (m, h) = (model.clone(), home.clone());
    view.update(&mut vcx, |v, cx| {
        v.skins.home = Some(h);
        v.show(Some(m), cx)
    });
    dock.update(&mut vcx, |d, cx| d.show(Some(model.into()), cx));
    vcx.run_until_parked();
    #[rustfmt::skip]
    return Open { view, dock, cx: vcx, home, _dir: None };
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
