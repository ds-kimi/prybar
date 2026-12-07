//! Edits from the panel and the side toggle.

use gpui::Context;

use super::{Options, Side};
use crate::textures::view::TextureView;

impl TextureView {
    /// Applies a settings change and encodes again.
    pub fn change(&mut self, f: impl FnOnce(&mut Options), cx: &mut Context<Self>) {
        if let Some(ed) = self.editor.as_mut() {
            f(&mut ed.options);
            ed.saved = None;
            self.encode(cx);
        }
    }

    /// Shows the source or the encoded side at the same mip when it has it.
    pub fn set_side(&mut self, side: Side, cx: &mut Context<Self>) {
        if let Some(ed) = self.editor.as_mut() {
            ed.side = side;
        }
        self.set_mip(self.mip, cx);
    }
}
