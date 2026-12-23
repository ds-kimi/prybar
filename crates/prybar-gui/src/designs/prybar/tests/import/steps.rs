//! Files, typing and waiting for the Import screen tests.

use std::path::{Path, PathBuf};

use gpui::{Entity, VisualTestContext};

pub(super) use super::super::export::steps::click;
use crate::app::Root;
use crate::designs::input::TextInput;

/// A small rigged model as prybar exports it.
pub(super) fn glb(dir: &Path) -> PathBuf {
    let ir = prybar_testkit::models::rig();
    let glb = prybar_gltf::export(&ir, &Default::default()).glb();
    let file = dir.join("rig.glb");
    std::fs::write(&file, glb.expect("exported")).expect("written");
    file
}

/// Empty files called `names`, beside a model the fake import takes for
/// the compiled one. The folder stays: the 3D view reads it later.
pub(super) fn folder(cx: &mut VisualTestContext, names: &[&str]) -> PathBuf {
    cx.executor().allow_parking();
    let dir = tempfile::tempdir().expect("tempdir").keep();
    let model = crate::sample::write(&dir).expect("sample written").model;
    let models = model.parent().expect("models folder").to_owned();
    for name in names {
        std::fs::write(models.join(name), b"").expect("written");
    }
    models
}

/// Drops `file` on the window.
pub(super) fn open(cx: &mut VisualTestContext, file: PathBuf) {
    let root = cx.update(|w, _| w.root::<Root>()).flatten().expect("root");
    root.update(cx, |r, cx| r.open_paths(vec![file], cx));
    cx.run_until_parked();
}

/// Sets a field as typing would.
pub(super) fn type_in(cx: &mut VisualTestContext, input: &Entity<TextInput>, text: &str) {
    input.update(cx, |i, cx| i.set_text(text, cx));
    cx.run_until_parked();
}
