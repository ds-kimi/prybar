//! A path field with the buttons that fill it from a dialog.

use gpui::{div, prelude::*, AnyElement, Context, Entity};

use super::super::super::widgets::{self, Kind, Tipped as _};
use crate::app::Root;
use crate::designs::input::TextInput;
use crate::theme::prybar::Tokens;

/// Id, label and tooltip of a button, and whether it picks a folder.
pub type Browse = (&'static str, &'static str, &'static str, bool);

pub fn path(
    (id, label): (&'static str, &'static str),
    input: &Entity<TextInput>,
    buttons: &[Browse],
    t: Tokens,
    cx: &Context<Root>,
) -> AnyElement {
    let field = widgets::field(label, input, t)
        .flex_1()
        .min_w_0()
        .debug_selector(move || id.into());
    let buttons = buttons.iter().map(|b| browse(*b, input.clone(), t, cx));
    div()
        .flex()
        .items_end()
        .gap_2()
        .child(field)
        .children(buttons)
        .into_any_element()
}

fn browse(
    (id, label, tip, folder): Browse,
    input: Entity<TextInput>,
    t: Tokens,
    cx: &Context<Root>,
) -> AnyElement {
    widgets::button(id, label, Kind::Secondary, true, t)
        .debug_selector(move || id.into())
        .tip(tip, t)
        .on_click(cx.listener(move |this, _, _, cx| this.pick_into(input.clone(), folder, cx)))
        .into_any_element()
}
