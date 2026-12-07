//! Layout: skins grid, material list or encode panel on the left; on
//! the right the controls, the preview (and the docked 3D view), the
//! facts and the actions.

use gpui::{div, prelude::*, AnyElement, Context, Div, Window};

use super::{canvas, facts, input, side, TextureView};
use crate::textures::{editor, skins};
use crate::theme::prybar::{tokens, Light, Tokens};

impl Render for TextureView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx.try_global::<Light>().is_some_and(|l| l.0));
        let focus = self.focus.get_or_insert_with(|| cx.focus_handle()).clone();
        let surface = canvas::surface(self, cx.entity());
        let preview = input::attach(div(), cx)
            .track_focus(&focus)
            .debug_selector(|| "pb-tex-preview".into())
            .relative()
            .flex_1()
            .min_h_48()
            .rounded_lg()
            .border_1()
            .border_color(t.border)
            .bg(t.surface)
            .overflow_hidden()
            .child(surface.absolute().size_full())
            .children(side::message(self, &t));
        let (left, right) = columns(self, preview, &t, cx);
        div()
            .key_context("Textures")
            .size_full()
            .flex()
            .gap_4()
            .child(left)
            .child(right)
    }
}

/// Left: the skins grid, the encode panel or the material list. Right:
/// controls, the 2D preview with the 3D view beside it (or under it when
/// narrow) once a model is open, the facts and the actions.
fn columns(
    v: &TextureView,
    preview: Div,
    t: &Tokens,
    cx: &mut Context<TextureView>,
) -> (AnyElement, Div) {
    let model = v.editor.is_none() && v.set.is_some();
    let dock = skins::dock(v).filter(|_| model);
    let preview = preview.when(dock.is_some(), |p| p.min_w(gpui::px(280.)));
    let row = div().flex_1().min_h_0().flex().flex_wrap().gap_2();
    let row = row.child(preview).children(dock);
    let right = div().flex_1().min_w_0().flex().flex_col().gap_2();
    let right = right
        .child(controls(v, t, cx))
        .child(row)
        .child(details(v, t))
        .children(v.editor.as_ref().map(|ed| editor::actions(ed, t, cx)))
        .children(model.then(|| skins::actions(v, t, cx)))
        .children(skins::build_panel(v, t, cx).filter(|_| model));
    let left = match (&v.editor, model) {
        (Some(ed), _) => editor::panel(ed, t, cx).into_any_element(),
        (None, true) => skins::grid(v, t, cx),
        (None, false) => side::list(v, t, cx).into_any_element(),
    };
    (left, right)
}

type Act = fn(&mut TextureView, &mut Context<TextureView>);

/// Channel, mip and fit chips, in screen order; the mip label sits
/// between the two mip chips.
const CHIPS: [(&str, &str, Act); 7] = [
    ("pb-tex-ch-r", "R", |v, cx| {
        (v.channels.toggle(0), v.refresh(cx)).1
    }),
    ("pb-tex-ch-g", "G", |v, cx| {
        (v.channels.toggle(1), v.refresh(cx)).1
    }),
    ("pb-tex-ch-b", "B", |v, cx| {
        (v.channels.toggle(2), v.refresh(cx)).1
    }),
    ("pb-tex-ch-a", "A", |v, cx| {
        (v.channels.toggle(3), v.refresh(cx)).1
    }),
    ("pb-tex-mip-prev", "−", |v, cx| {
        v.set_mip(v.mip.saturating_sub(1), cx)
    }),
    ("pb-tex-mip-next", "+", |v, cx| {
        v.set_mip(v.mip.saturating_add(1), cx)
    }),
    ("pb-tex-fit", "Fit", |v, _| v.pan = Default::default()),
];

fn controls(v: &TextureView, t: &Tokens, cx: &mut Context<TextureView>) -> Div {
    let [r, g, b, a] = v.channels.0;
    let on = [r, g, b, a, false, false, v.pan.scale.is_none()];
    let sides = v.editor.as_ref().map(|ed| editor::sides(ed, t, cx).mr_2());
    let mut chips = CHIPS
        .iter()
        .zip(on)
        .map(|(&(id, label, act), on)| side::chip(id, label, on, t, cx, act));
    let label = format!("Mip {} of {}", v.mip, v.mip_count() - 1);
    let label = div().px_1().text_xs().text_color(t.muted).child(label);
    let row = div()
        .flex()
        .flex_wrap()
        .gap_1()
        .items_center()
        .children(sides);
    let row = row.children(chips.by_ref().take(4)).child(div().w_2());
    row.children(chips.by_ref().take(1))
        .child(label)
        .children(chips)
}

/// Size, format and source of the shown texture, or where it was looked for.
fn details(v: &TextureView, t: &Tokens) -> Div {
    let slot = v.set.as_ref().and_then(|s| s.slots.get(v.selected));
    let lines = match (&v.editor, slot, slot.and_then(|s| s.info.as_ref())) {
        (Some(ed), _, _) => editor::facts(ed),
        (None, _, Some(i)) => facts::found(i, v).into_iter().map(|l| (l, false)).collect(),
        (None, Some(s), None) => facts::missing(s, v)
            .into_iter()
            .map(|l| (l, false))
            .collect(),
        (None, None, None) => Vec::new(),
    };
    // Bounded width so long source paths end in an ellipsis instead of running off the window.
    let col = div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_0p5()
        .text_xs()
        .text_color(t.muted);
    let problem = v.problem.clone().map(|p| (p.into(), true));
    col.children(problem.into_iter().chain(lines).map(|(l, bad)| {
        let line = div().truncate().child(l);
        line.when(bad, |el| el.text_color(t.danger))
    }))
}
