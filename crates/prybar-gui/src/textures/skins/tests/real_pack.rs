//! The end of the real-model run: Build… and Pack… through their
//! dialogs, as a person finishes a reskin in the app.

use std::path::Path;

use super::{click, Open};

/// Builds the edited work folder into `out/built` and packs it into
/// `out/skin.gma`.
pub fn build_and_pack(o: &mut Open, out: &Path) {
    let built = out.join("built");
    let _ = std::fs::remove_dir_all(&built);
    click(&mut o.cx, "pb-skin-build");
    let to = built.clone();
    click(&mut o.cx, "pb-skin-build-to");
    o.cx.simulate_path_prompt_response(move |_| Some(vec![to]));
    o.cx.run_until_parked();
    let note = o.view.read_with(&o.cx, |v, _| v.skins.note.clone());
    assert!(matches!(&note, Some((_, false))), "build: {note:?}");
    let gma = out.join("skin.gma");
    let _ = std::fs::remove_file(&gma);
    let g = gma.clone();
    click(&mut o.cx, "pb-skin-pack");
    o.cx.simulate_new_path_selection(move |_| Some(g));
    o.cx.run_until_parked();
    let note = o.view.read_with(&o.cx, |v, _| v.skins.note.clone());
    assert!(gma.is_file(), "packed: {note:?}");
    eprintln!("built and packed: {note:?}");
}
