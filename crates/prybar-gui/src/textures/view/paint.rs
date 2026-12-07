//! Layout: material list (or, for a lone texture, the encode panel) on
//! the left; on the right the controls, the preview and the facts.

use gpui::{div, prelude::*, Context, Div, Window};

use super::{canvas, facts, input, side, TextureView};
use crate::textures::editor;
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
        let right = div().flex_1().min_w_0().flex().flex_col().gap_2();
        let right = right
            .child(controls(self, &t, cx))
            .child(preview)
            .child(details(self, &t))
            .children(self.editor.as_ref().map(|ed| editor::actions(ed, &t, cx)));
        let left = match &self.editor {
            Some(ed) => editor::panel(ed, &t, cx).into_any_element(),
            None => side::list(self, &t, cx).into_any_element(),
        };
        div().size_full().flex().gap_4().child(left).child(right)
    }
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
