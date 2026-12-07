//! The encode panel on the left of a lone texture: format, version,
//! mipmaps, normal map, resize, and the flags, each chip with its
//! tooltip. Every change encodes again.

use gpui::{div, prelude::*, AnyElement, Context, Div};

use super::flags::{Choice, FLAGS, FORMATS, VERSIONS};
use super::{Editor, Options};
use crate::textures::view::{chip, TextureView};
use crate::theme::prybar::Tokens;

type Flip = fn(&mut Options);

pub fn panel(ed: &Editor, t: &Tokens, cx: &mut Context<TextureView>) -> impl IntoElement {
    let o = ed.options.clone();
    let formats = row(&FORMATS, |v| o.format == v, |o, v| o.format = v, t, cx);
    let versions = row(&VERSIONS, |v| o.minor == v, |o, v| o.minor = v, t, cx);
    let flags = row(&FLAGS, |b| o.flags & b != 0, |o, b| o.flags ^= b, t, cx);
    div()
        .id("pb-tex-panel")
        .debug_selector(|| "pb-tex-panel".into())
        .w_64()
        .flex_none()
        .flex()
        .flex_col()
        .gap_3()
        .overflow_y_scroll()
        .child(group("Format", formats, t))
        .child(group("Version", versions, t))
        .child(group("Mipmaps and maps", switches(ed, t, cx), t))
        .child(group("Flags", flags, t))
}

/// Mipmaps and normal map always; resize only when the size needs it.
fn switches(ed: &Editor, t: &Tokens, cx: &mut Context<TextureView>) -> Vec<AnyElement> {
    let o = &ed.options;
    let npot = ed
        .source
        .as_ref()
        .is_some_and(|s| !(s.image.width.is_power_of_two() && s.image.height.is_power_of_two()));
    let all: [(&str, &str, bool, bool, Flip); 3] = [
        ("pb-tex-ed-mips", "Mipmaps", o.mips, true, |o| {
            o.mips = !o.mips
        }),
        ("pb-tex-ed-normal", "Normal map", o.normal, true, |o| {
            o.normal = !o.normal
        }),
        (
            "pb-tex-ed-resize",
            "Resize to power of two",
            o.resize,
            npot || o.resize,
            |o| o.resize = !o.resize,
        ),
    ];
    let shown = all.into_iter().filter(|s| s.3);
    shown
        .map(|(id, label, on, _, flip)| {
            let act = move |v: &mut TextureView, cx: &mut Context<TextureView>| v.change(flip, cx);
            chip(id, label, on, t, cx, act).into_any_element()
        })
        .collect()
}

/// One chip per choice; a click sets (or, for flags, flips) it.
fn row<T: Copy + 'static>(
    all: &'static [Choice<T>],
    on: impl Fn(T) -> bool,
    set: fn(&mut Options, T),
    t: &Tokens,
    cx: &mut Context<TextureView>,
) -> Vec<AnyElement> {
    let chips = all.iter().map(|c| {
        let value = c.value;
        let act = move |v: &mut TextureView, cx: &mut Context<TextureView>| {
            v.change(|o| set(o, value), cx)
        };
        chip(c.id, c.label, on(value), t, cx, act).into_any_element()
    });
    chips.collect()
}

/// A small heading over a wrapping row of chips.
fn group(title: &'static str, chips: Vec<AnyElement>, t: &Tokens) -> Div {
    let label = div().text_xs().text_color(t.muted).child(title);
    let row = div().flex().flex_wrap().gap_1().children(chips);
    div().flex().flex_col().gap_1().child(label).child(row)
}
