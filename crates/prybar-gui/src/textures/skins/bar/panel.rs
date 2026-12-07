//! The Build panel: replace or variant mode, Build to…, then Pack….

use gpui::{div, prelude::*, AnyElement, Context, Div};
use prybar_service::skin::ApplyMode;

use crate::designs::{button, Kind, Tipped as _};
use crate::textures::skins::{tip, BuildForm};
use crate::textures::view::{chip, TextureView};
use crate::theme::prybar::Tokens;

/// Mode, Build to…, Pack… once built, and what the mode means.
pub fn build_panel(v: &TextureView, t: &Tokens, cx: &mut Context<TextureView>) -> Option<Div> {
    let form = v.skins.build.as_ref()?;
    let (modes, why) = modes(form, t, cx);
    let free = v.skins.busy.is_none();
    let packable = form.out.is_some() && free;
    let go = button("pb-skin-build-to", "Build to…", Kind::Primary, free, *t)
        .debug_selector(|| "pb-skin-build-to".into())
        .tip(tip("pb-skin-build-to"), *t)
        .when(free, |el| {
            el.on_click(cx.listener(|v, _, _, cx| v.build_to(cx)))
        });
    let pack = button("pb-skin-pack", "Pack…", Kind::Secondary, packable, *t)
        .debug_selector(|| "pb-skin-pack".into())
        .tip(tip("pb-skin-pack"), *t)
        .when(packable, |el| {
            el.on_click(cx.listener(|v, _, _, cx| v.pack_built(cx)))
        });
    let row = div().flex().flex_wrap().items_center().gap_2();
    let text = div().text_xs().text_color(t.muted).child(why);
    let panel = div().debug_selector(|| "pb-skin-build-panel".into());
    let panel = panel.p_2().rounded_lg().border_1().border_color(t.border);
    let row = row.children(modes).child(go).child(pack);
    Some(panel.flex().flex_col().gap_2().child(row).child(text))
}

/// The two mode chips and what the chosen mode means.
fn modes(
    form: &BuildForm,
    t: &Tokens,
    cx: &mut Context<TextureView>,
) -> ([AnyElement; 2], &'static str) {
    let replace = form.mode == ApplyMode::Replace;
    let why = match replace {
        true => "Same paths as the game: the folder overrides the stock textures as an addon.",
        false => "New _custom names beside the originals, used through sub-materials or a QC skin family.",
    };
    let a = chip(
        "pb-skin-mode-replace",
        "Replace originals",
        replace,
        t,
        cx,
        |v, _| set_mode(v, ApplyMode::Replace),
    );
    let b = chip(
        "pb-skin-mode-variant",
        "Variant",
        !replace,
        t,
        cx,
        |v, _| set_mode(v, ApplyMode::Variant),
    );
    ([a.into_any_element(), b.into_any_element()], why)
}

fn set_mode(v: &mut TextureView, mode: ApplyMode) {
    if let Some(f) = v.skins.build.as_mut() {
        f.mode = mode;
    }
}

impl TextureView {
    /// Opens or closes the Build panel.
    pub fn toggle_build(&mut self, cx: &mut Context<Self>) {
        self.skins.build = match self.skins.build.take() {
            Some(_) => None,
            None => Some(BuildForm::default()),
        };
        cx.notify();
    }
}
