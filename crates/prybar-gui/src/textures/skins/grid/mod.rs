//! The left column with a model open: one tab per skin family over the
//! family's material slots as thumbnails, with badges for edited slots
//! and for edits that touch an alpha channel the material uses.

mod tile;

use gpui::{div, prelude::*, AnyElement, Context};

use super::tip;
use crate::designs::Tipped as _;
use crate::textures::view::TextureView;
use crate::theme::prybar::Tokens;

/// Family tabs, then the slot grid of the family shown.
pub fn grid(v: &TextureView, t: &Tokens, cx: &mut Context<TextureView>) -> AnyElement {
    let Some(set) = v.set.as_ref() else {
        return div().into_any_element();
    };
    let tiles: Vec<_> = (set.skins.family_materials(v.skins.family).into_iter())
        .map(|m| tile::tile(v, m, t, cx))
        .collect();
    let tabs = div().flex().flex_wrap().gap_1().children(tabs(v, t, cx));
    let tiles = div().flex().flex_wrap().gap_2().children(tiles);
    div()
        .id("pb-skin-grid")
        .debug_selector(|| "pb-skin-grid".into())
        .w_64()
        .flex_none()
        .flex()
        .flex_col()
        .gap_2()
        .overflow_y_scroll()
        .child(tabs)
        .child(tiles)
        .into_any_element()
}

/// "Skin 0", "Skin 1"…: numbered from 0 as `--skin` and the MCP tools
/// count them.
fn tabs(v: &TextureView, t: &Tokens, cx: &mut Context<TextureView>) -> Vec<AnyElement> {
    let families = v.set.as_ref().map_or(1, |s| s.skins.families.len().max(1));
    let tab = |f: usize, cx: &mut Context<TextureView>| {
        let (on, hover, active) = (f == v.skins.family, t.hover, t.active);
        div()
            .id(("pb-skin-tab", f))
            .debug_selector(move || format!("pb-skin-tab-{f}"))
            .tip(tip("pb-skin-tab"), *t)
            .px_2()
            .py_0p5()
            .rounded_md()
            .text_xs()
            .border_1()
            .border_color(if on { t.rust } else { t.border })
            .text_color(if on { t.text } else { t.muted })
            .hover(move |s| s.bg(hover))
            .active(move |s| s.bg(active))
            .on_click(cx.listener(move |v, _, _, cx| v.set_family(f, cx)))
            .child(format!("Skin {f}"))
            .into_any_element()
    };
    (0..families).map(|f| tab(f, cx)).collect()
}
