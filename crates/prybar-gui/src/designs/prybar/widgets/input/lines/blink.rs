//! The caret's blink. A timer, not an animation: those draw the whole
//! window again at every frame for as long as a field has the focus.

use std::time::Duration;

use gpui::Context;

use super::super::TextInput;

const BRIGHT: Duration = Duration::from_millis(600);
const DIM: Duration = Duration::from_millis(400);

impl TextInput {
    /// Called on each draw: starts with the focus and ends with it.
    pub(in super::super) fn keep_blinking(&mut self, focused: bool, cx: &mut Context<Self>) {
        if !focused || cx.reduce_motion() {
            (self.blink, self.lit) = (None, true);
        } else if self.blink.is_none() {
            self.blink = Some(cx.spawn(async move |this, cx| loop {
                let lit = this.read_with(cx, |i, _| i.lit);
                let Ok(lit) = lit else { return };
                let time = if lit { BRIGHT } else { DIM };
                cx.background_executor().timer(time).await;
                let _ = this.update(cx, |i, cx| {
                    i.lit = !i.lit;
                    cx.notify()
                });
            }));
        }
    }

    #[cfg(test)]
    pub fn caret_lit(&self) -> bool {
        self.lit
    }
}
