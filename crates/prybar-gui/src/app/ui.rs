//! Window-level toggles: command palette, theme variant, keyboard focus.

use gpui::{Context, Div, Entity, InteractiveElement as _, Stateful, Window};

use super::root::Root;
use crate::actions::{
    BuildSkin, EditTexture, FocusNext, FocusPrev, ReplaceTexture, RevertTexture, ToggleCompressed,
    TogglePalette, ToggleTheme, ToggleUv,
};
use crate::designs::modal::{Closed, Modal};
use crate::textures::view::TextureView;

impl Root {
    pub(super) fn ui_actions(el: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        el.on_action(cx.listener(|this, _: &TogglePalette, _, cx| {
            this.state.update(cx, |s, cx| {
                s.palette = !s.palette;
                cx.notify();
            })
        }))
        .on_action(cx.listener(|this, _: &ToggleTheme, _, cx| {
            this.state.update(cx, |s, cx| s.toggle_theme(cx))
        }))
        .on_action(cx.listener(|_, _: &FocusNext, window, cx| window.focus_next(cx)))
        .on_action(cx.listener(|_, _: &FocusPrev, window, cx| window.focus_prev(cx)))
    }

    /// Shows a popup over everything and moves focus into it; when it
    /// closes, focus comes back to the window.
    pub fn show_modal(
        &mut self,
        modal: Entity<Modal>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let sub = cx.subscribe_in(&modal, window, |this, _, _: &Closed, window, cx| {
            this.modal = None;
            this.focus.focus(window, cx);
            cx.notify()
        });
        modal.read(cx).focus_handle().clone().focus(window, cx);
        self.modal = Some((modal, sub));
        cx.notify();
    }
}

type Skin = fn(&mut TextureView, &mut gpui::Context<TextureView>);

impl Root {
    /// The Textures screen's slot commands, from its keys or the palette;
    /// they do nothing until a model's textures are shown.
    pub(super) fn skin_actions(el: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let on = |act: Skin| {
            move |this: &mut Root, cx: &mut Context<Root>| {
                this.forms.textures.update(cx, |v, cx| {
                    if v.set.is_some() && v.editor.is_none() {
                        act(v, cx);
                        cx.notify();
                    }
                })
            }
        };
        let (a, b, c) = (
            on(|v, cx| v.edit_externally(cx)),
            on(|v, cx| v.replace_pick(cx)),
            on(|v, cx| v.revert(cx)),
        );
        let (d, e, f) = (
            on(|v, cx| v.toggle_build(cx)),
            on(|v, cx| (v.skins.uv = !v.skins.uv, v.refresh(cx)).1),
            on(|v, cx| (v.skins.compressed = !v.skins.compressed, v.refresh(cx)).1),
        );
        el.on_action(cx.listener(move |r, _: &EditTexture, _, cx| a(r, cx)))
            .on_action(cx.listener(move |r, _: &ReplaceTexture, _, cx| b(r, cx)))
            .on_action(cx.listener(move |r, _: &RevertTexture, _, cx| c(r, cx)))
            .on_action(cx.listener(move |r, _: &BuildSkin, _, cx| d(r, cx)))
            .on_action(cx.listener(move |r, _: &ToggleUv, _, cx| e(r, cx)))
            .on_action(cx.listener(move |r, _: &ToggleCompressed, _, cx| f(r, cx)))
    }
}
