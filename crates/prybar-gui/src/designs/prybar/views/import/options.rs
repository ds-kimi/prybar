//! The options most imports do without, folded away until asked for.

use gpui::{div, prelude::*, AnyElement, Context};

use super::super::super::widgets::{self, Tipped as _};
use super::super::export::toggle;
use super::pick::{path, Browse};
use crate::app::{Forms, Root};
use crate::state::AppState;
use crate::theme::prybar::Tokens;

type Flip = fn(&mut AppState);
type Get = fn(&AppState) -> bool;

/// Id, label, tooltip, whether it is on, and what a click changes.
const ROWS: [(&str, &str, &str, Get, Flip); 6] = [
    (
        "pb-imp-over",
        "Overwrite my edits and game materials",
        "Write the QC and VMT files again even when you changed them, and materials the game already has",
        |s| s.import.overwrite,
        |s| s.import.overwrite = !s.import.overwrite,
    ),
    (
        "pb-imp-nomat",
        "Leave out materials",
        "Write no VMT or VTF files, only the model",
        |s| s.import.no_materials,
        |s| s.import.no_materials = !s.import.no_materials,
    ),
    (
        "pb-imp-inches",
        "The file is in Source units (inches)",
        "Do not convert from meters; files exported by prybar say it themselves",
        |s| s.import.source_units,
        |s| s.import.source_units = !s.import.source_units,
    ),
    (
        "pb-imp-zup",
        "The file has Z up",
        "For files that break the glTF rule of Y up; Blender's exporter follows it",
        |s| s.import.z_up,
        |s| s.import.z_up = !s.import.z_up,
    ),
    (
        "pb-imp-sub",
        "Include subfolders",
        "For a folder, also import the files in folders inside it",
        |s| !s.import.shallow,
        |s| s.import.shallow = !s.import.shallow,
    ),
    (
        "pb-imp-tree",
        "Keep the folder tree",
        "For a folder, mirror its folders in the output; off puts each model in <output>/<file name>/",
        |s| !s.import.flat,
        |s| s.import.flat = !s.import.flat,
    ),
];

pub fn view(s: &AppState, f: &Forms, t: Tokens, cx: &Context<Root>) -> AnyElement {
    // A bad field keeps Import off, so it must not be folded away.
    let open = s.import.more || f.import.folded_error(cx);
    let more = toggle(
        "pb-imp-more",
        "More options",
        open,
        "Original model, model name, scale, frame rate, overwrite, materials, units and folders",
        |s| s.import.more = !s.import.more,
        t,
        cx,
    );
    let switches = ROWS
        .into_iter()
        .map(|(id, label, tip, on, flip)| toggle(id, label, on(s), tip, flip, t, cx));
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(more)
        .when(open, |el| {
            el.child(fields(f, t, cx))
                .child(div().flex().flex_col().children(switches))
        })
        .into_any_element()
}

const LIKE: [Browse; 1] = [(
    "pb-imp-like-pick",
    "Choose…",
    "Pick the .mdl this file came from, to keep what glTF cannot hold (hitboxes, jiggle bones, \
     included animations), or a .qc to keep as it is",
    false,
)];

const NAME_TIP: &str =
    "Path below models/ in the game; empty keeps the name in the file, else the file's own";
const SCALE_TIP: &str = "Multiplies the size of the model; empty is 1";
const FPS_TIP: &str = "Used when neither the file nor the original model says; empty is 30";

fn fields(f: &Forms, t: Tokens, cx: &Context<Root>) -> impl IntoElement {
    let i = &f.import;
    let cells = [
        ("pb-imp-name", "Model name", &i.name, NAME_TIP),
        ("pb-imp-scale", "Extra scale", &i.scale, SCALE_TIP),
        ("pb-imp-fps", "Frames per second", &i.fps, FPS_TIP),
    ];
    let cells = cells.map(|(id, label, input, tip)| {
        let cell = div().id(id).debug_selector(move || id.into());
        let cell = cell.flex_1().min_w_0().tip(tip, t);
        cell.child(widgets::field(label, input, t))
    });
    let like = ("pb-imp-like", "Original model or QC");
    let like = path(like, &i.like, &LIKE, t, cx);
    let row = div().flex().gap_2().children(cells);
    div().flex().flex_col().gap_3().child(like).child(row)
}
