use gpui::TestAppContext;

use super::changes::{png, work_png};
use super::{click, open};

/// Build… writes the edited texture under `materials/`, then Pack…
/// makes a GMA of it; both through their dialogs.
#[gpui::test]
fn build_then_pack(cx: &mut TestAppContext) {
    let mut o = open(cx);
    click(&mut o.cx, "pb-skin-edit");
    png(&work_png(&o), [1, 2, 250], 64);
    click(&mut o.cx, "pb-skin-build");
    assert!(o.cx.debug_bounds("pb-skin-build-panel").is_some());
    let out = o.home.with_file_name("built");
    let to = out.clone();
    click(&mut o.cx, "pb-skin-build-to");
    o.cx.simulate_path_prompt_response(move |_| Some(vec![to]));
    o.cx.run_until_parked();
    let note = o.view.read_with(&o.cx, |v, _| v.skins.note.clone());
    assert!(
        matches!(&note, Some((n, false)) if n.starts_with("Built 1")),
        "{note:?}"
    );
    assert!(out.join("materials/models/test/box.vtf").is_file());
    let gma = o.home.with_file_name("skin.gma");
    let g = gma.clone();
    click(&mut o.cx, "pb-skin-pack");
    o.cx.simulate_new_path_selection(move |_| Some(g));
    o.cx.run_until_parked();
    let note = o.view.read_with(&o.cx, |v, _| v.skins.note.clone());
    assert!(gma.is_file(), "packed: {note:?}");
}
