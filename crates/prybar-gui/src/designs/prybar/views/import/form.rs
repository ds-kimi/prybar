//! What to import, where to, for which game, and Import or Cancel.

use gpui::{div, prelude::*, AnyElement, Context};

use super::super::super::widgets::{self, Kind, Tipped as _};
use super::super::compile::games;
use super::super::export::toggle;
use super::options;
use super::pick::{path, Browse};
use crate::app::{Forms, Root};
use crate::state::AppState;
use crate::theme::prybar::Tokens;

const INPUT: [Browse; 2] = [
    (
        "pb-imp-file",
        "Choose…",
        "Pick a .glb, .gltf or .blend file",
        false,
    ),
    (
        "pb-imp-folder",
        "Folder…",
        "Pick a folder: every .glb, .gltf and .blend in it is imported",
        true,
    ),
];
const OUT: [Browse; 1] = [(
    "pb-imp-out-pick",
    "Choose…",
    "Pick where the project folders go",
    true,
)];
const COMPILE_TIP: &str =
    "Run the game's studiomdl on the project and show the model in 3D; off only writes the project";

pub fn view(s: &AppState, f: &Forms, t: Tokens, cx: &Context<Root>) -> AnyElement {
    let i = &f.import;
    let input = ("pb-imp-input", "File or folder");
    let compile = toggle(
        "pb-imp-compile",
        "Compile into the game",
        s.import.compile,
        COMPILE_TIP,
        |s| s.import.compile = !s.import.compile,
        t,
        cx,
    );
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(path(input, &i.input, &INPUT, t, cx))
        .child(path(("pb-imp-out", "Output folder"), &i.out, &OUT, t, cx))
        .child(widgets::section("Game", t))
        .child(games(s, t, cx))
        .child(compile)
        .child(options::view(s, f, t, cx))
        .child(div().flex().child(action(s, f, t, cx)))
        .into_any_element()
}

/// Import needs something to read, and a game when it compiles.
fn action(s: &AppState, f: &Forms, t: Tokens, cx: &Context<Root>) -> AnyElement {
    if s.batch.import.running {
        let tip = "Stop Blender and studiomdl; files not started yet are skipped";
        return widgets::button("pb-imp-cancel", "Cancel", Kind::Secondary, true, t)
            .debug_selector(|| "pb-imp-cancel".into())
            .tip(tip, t)
            .on_click(cx.listener(|this, _, _, cx| this.state.update(cx, |s, _| s.cancel_import())))
            .into_any_element();
    }
    let game = !s.import.compile || !s.tools.games.is_empty();
    let ready = game && f.import.ready(cx);
    widgets::button("pb-imp-run", "Import", Kind::Primary, ready, t)
        .debug_selector(|| "pb-imp-run".into())
        .tip("Write a QC project per model to the output folder", t)
        .when(ready, |el| {
            el.on_click(cx.listener(|this, _, _, cx| {
                let req = this.forms.import.request(cx);
                this.state.update(cx, |s, cx| s.run_import(req, cx))
            }))
        })
        .into_any_element()
}
