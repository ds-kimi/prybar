//! The glTF panel: switches, Export or Cancel, and the item list.

use gpui::{div, prelude::*, AnyElement, Context};

use super::super::super::widgets::{self, Kind, Tipped as _};
use super::{run_button, toggle};
use crate::app::Root;
use crate::state::AppState;
use crate::theme::prybar::Tokens;

type Flip = fn(&mut AppState);
type Get = fn(&AppState) -> bool;

/// Id, label, tooltip, whether it is on, and what a click changes.
const ROWS: [(&str, &str, &str, Get, Flip); 6] = [
    (
        "pb-exp-text",
        "Text glTF (.gltf + .bin)",
        "Write a JSON .gltf with a .bin next to it instead of one binary .glb",
        |s| s.export.text,
        |s| s.export.text = !s.export.text,
    ),
    (
        "pb-exp-inches",
        "Keep Source units (inches)",
        "Leave the model in inches, for bringing it back into Source; off converts to meters",
        |s| s.export.source_units,
        |s| s.export.source_units = !s.export.source_units,
    ),
    (
        "pb-exp-lods",
        "Include every LOD",
        "Write all levels of detail as sibling nodes, not only the full-detail one",
        |s| s.export.lods,
        |s| s.export.lods = !s.export.lods,
    ),
    (
        "pb-exp-physics",
        "Include the collision model",
        "Write it as a mesh named collision, to edit it in Blender; it covers the model in viewers",
        |s| s.export.physics,
        |s| s.export.physics = !s.export.physics,
    ),
    (
        "pb-exp-noanim",
        "Leave out animations",
        "Skip the sequences: a smaller file with the model in its bind pose",
        |s| s.export.no_animations,
        |s| s.export.no_animations = !s.export.no_animations,
    ),
    (
        "pb-exp-noinc",
        "Leave out included animations",
        "Skip the sequences of $includemodel files, where player models keep most of theirs",
        |s| s.export.no_includes,
        |s| s.export.no_includes = !s.export.no_includes,
    ),
];

pub fn view(s: &AppState, t: Tokens, cx: &Context<Root>) -> AnyElement {
    let switches = ROWS
        .into_iter()
        .map(|(id, label, tip, on, flip)| toggle(id, label, on(s), tip, flip, t, cx));
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(widgets::section("glTF", t))
        .children(switches)
        .child(div().flex().child(action(s, t, cx)))
        .child(super::super::batch::view("pb-exp", &s.batch.export, t, cx))
        .into_any_element()
}

/// Export, or Cancel while a run is going.
fn action(s: &AppState, t: Tokens, cx: &Context<Root>) -> AnyElement {
    if s.batch.export.running {
        return widgets::button("pb-exp-cancel", "Cancel", Kind::Secondary, true, t)
            .debug_selector(|| "pb-exp-cancel".into())
            .tip(
                "Skip the models not started yet; the ones being written finish",
                t,
            )
            .on_click(cx.listener(|this, _, _, cx| this.state.update(cx, |s, _| s.cancel_batch())))
            .into_any_element();
    }
    let ready = s.input_arg().is_some();
    run_button("pb-exp-run", "Export glTF", ready, t)
        .tip("Write one glTF file per model to the output folder", t)
        .when(ready, |el| {
            el.on_click(cx.listener(|this, _, _, cx| {
                let out = this.forms.export_out.read(cx).text().trim().into();
                this.state.update(cx, |s, cx| s.export_selected(out, cx))
            }))
        })
        .into_any_element()
}
