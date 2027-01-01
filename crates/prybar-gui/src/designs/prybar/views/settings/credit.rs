//! Settings › License: the credit that commercial use needs, said in the app
//! because many people never open the README or the LICENSE file.

use gpui::{div, prelude::*};

use super::super::super::widgets;
use crate::theme::prybar::Tokens;

const REMINDER: &str = "Selling or earning money with what you make here? Credit Prybar with a visible link to https://github.com/ds-kimi/prybar";

pub fn section(t: Tokens) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(widgets::section("License", t))
        .child(div().text_xs().text_color(t.muted).child(REMINDER))
}
