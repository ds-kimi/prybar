use gpui::{div, prelude::*, px, AnyElement, Rgba};
use prybar_service::deps::{Dep, DepOrigin, DepsReport, Kind};

use super::super::super::super::widgets::Tipped as _;
use crate::theme::prybar::Tokens;

/// Rows drawn at most; the counts above still cover every file.
const MAX_ROWS: usize = 300;

/// Missing files first so a long list never hides what needs a look.
pub fn view(d: &DepsReport, t: Tokens) -> AnyElement {
    let mut files: Vec<&Dep> = d.files.iter().collect();
    files.sort_by_key(|f| f.origin != DepOrigin::Missing);
    let more = files.len().saturating_sub(MAX_ROWS);
    let rows = files.into_iter().take(MAX_ROWS).enumerate();
    let count = format!("{} files, {} missing", d.files.len(), d.missing.len());
    let scroll = div().id("pb-deps-rows").max_h(px(260.)).overflow_y_scroll();
    div()
        .debug_selector(|| "pb-deps-list".into())
        .flex()
        .flex_col()
        .gap_1()
        .child(div().text_color(t.muted).child(count))
        .child(
            scroll
                .flex()
                .flex_col()
                .children(rows.map(|(i, f)| row(i, f, t))),
        )
        .when(more > 0, |el| {
            el.child(div().text_color(t.muted).child(format!("and {more} more")))
        })
        .into_any_element()
}

fn row(ix: usize, dep: &Dep, t: Tokens) -> AnyElement {
    let (word, color) = origin(dep.origin, t);
    let tip = match &dep.found_in {
        Some(p) => format!("Found in {p}"),
        None if dep.tried.is_empty() => "Not found in any search root".into(),
        None => format!("Not found; tried {}", dep.tried.join(", ")),
    };
    let cell =
        |w: f32, c: Rgba, text: &'static str| div().w(px(w)).flex_none().text_color(c).child(text);
    div()
        .id(("pb-dep", ix))
        .flex()
        .gap_3()
        .px_1()
        .rounded_md()
        .hover(move |s| s.bg(t.hover))
        .tip(tip, t)
        .child(cell(72., color, word))
        .child(cell(72., t.muted, kind(dep.kind)))
        .child(div().flex_1().min_w_0().truncate().child(dep.path.clone()))
        .into_any_element()
}

fn origin(o: DepOrigin, t: Tokens) -> (&'static str, Rgba) {
    match o {
        DepOrigin::Missing => ("Missing", t.danger),
        DepOrigin::Loose => ("Folder", t.success),
        DepOrigin::Package => ("Package", t.success),
        DepOrigin::Override => ("Override", t.success),
        DepOrigin::GameFolder => ("Game", t.muted),
        DepOrigin::GameVpk => ("Game VPK", t.muted),
        DepOrigin::NotAFile => ("Script", t.muted),
    }
}

fn kind(k: Kind) -> &'static str {
    match k {
        Kind::Model | Kind::IncludedModel => "Model",
        Kind::Companion => "Companion",
        Kind::Material => "Material",
        Kind::Texture => "Texture",
        Kind::Sound | Kind::SoundScript => "Sound",
    }
}
