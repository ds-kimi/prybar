//! One slot of the grid: thumbnail, material name and badges; a picture
//! dropped on it replaces its texture.

use gpui::{div, img, prelude::*, px, AnyElement, Context, Div, ExternalPaths};
use prybar_service::skin::{AlphaRole, Level};

use crate::designs::Tipped as _;
use crate::textures::skins::tip;
use crate::textures::view::TextureView;
use crate::theme::prybar::Tokens;

pub fn tile(v: &TextureView, m: usize, t: &Tokens, cx: &mut Context<TextureView>) -> AnyElement {
    let (on, hover, rust) = (m == v.selected, t.hover, t.rust);
    let edge = if on {
        t.rust
    } else {
        gpui::transparent_black().into()
    };
    div()
        .id(("pb-skin-slot", m))
        .debug_selector(move || format!("pb-skin-slot-{m}"))
        .tip(tip("pb-skin-slot"), *t)
        .w(px(76.))
        .p_1()
        .rounded_md()
        .relative()
        .cursor_pointer()
        .border_1()
        .border_color(edge)
        .hover(move |s| s.bg(hover))
        .drag_over::<ExternalPaths>(move |s, _, _, _| s.border_color(rust))
        .on_drop(cx.listener(move |v, paths: &ExternalPaths, _, cx| {
            cx.stop_propagation();
            if let Some(p) = paths.paths().first() {
                v.replace_with(m, p.clone(), cx);
            }
        }))
        .on_click(cx.listener(move |v, _, _, cx| v.select(m, cx)))
        .child(face(v, m, on, t))
        .into_any_element()
}

/// Thumbnail (the live edit once there is one), short name, badges.
fn face(v: &TextureView, m: usize, on: bool, t: &Tokens) -> Div {
    let s = &v.skins;
    let name = (v.set.as_ref())
        .and_then(|set| set.skins.materials.get(m))
        .map_or("", |x| &x.name);
    let short = name.rsplit(['/', '\\']).next().unwrap_or(name).to_owned();
    let thumb = (s.live.get(&m).map(|l| l.1.clone())).or_else(|| s.thumbs.get(&m).cloned());
    let pic = match thumb {
        Some(i) => img(i).size(px(64.)).rounded_sm().into_any_element(),
        None => div()
            .size(px(64.))
            .rounded_sm()
            .bg(t.hover)
            .into_any_element(),
    };
    let label = div()
        .text_xs()
        .truncate()
        .text_color(if on { t.text } else { t.muted });
    let marks = div().absolute().top_1().right_1().flex().gap_0p5();
    div()
        .flex()
        .flex_col()
        .gap_0p5()
        .child(pic)
        .child(label.child(short))
        .child(marks.children(badges(v, m, t)))
}

/// "Edited" once the work PNG differs from the extract; "Error" or
/// "Alpha" when its status has a problem: words, not colour alone.
fn badges(v: &TextureView, m: usize, t: &Tokens) -> Vec<Div> {
    let file = v.set.as_ref().and_then(|set| v.skins.file_of(set, m));
    let Some((file, st)) = file.and_then(|f| Some((f, v.skins.changed.get(&f.file)?))) else {
        return Vec::new();
    };
    let badge = |text: &'static str, bg| {
        let b = div()
            .px_1()
            .rounded_sm()
            .text_xs()
            .bg(bg)
            .text_color(t.on_primary);
        let id = format!("pb-skin-badge-{}", text.to_lowercase());
        b.debug_selector(move || id.clone()).child(text)
    };
    let error = st.problems.iter().any(|p| p.level == Level::Error);
    let alpha = file.alpha_role != AlphaRole::None
        && st.problems.iter().any(|p| p.message.contains("alpha"));
    let mut out = vec![badge("Edited", t.rust)];
    out.extend(error.then(|| badge("Error", t.danger)));
    out.extend((alpha && !error).then(|| badge("Alpha", t.danger)));
    out
}
