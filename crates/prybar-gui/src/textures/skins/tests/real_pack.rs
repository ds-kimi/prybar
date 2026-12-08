//! Steps of the real-model run: the outside edit, then Build… and
//! Pack… through their dialogs, as a person finishes a reskin.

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

/// Red and blue cut to a third, saved in place: visible on white paint
/// too, where a channel swap would change nothing.
pub fn tint(file: &Path) {
    let mut img = image::open(file).unwrap().into_rgba8();
    img.pixels_mut()
        .for_each(|p| [0, 2].iter().for_each(|&c| p.0[c] /= 3));
    img.save(file).unwrap();
}
