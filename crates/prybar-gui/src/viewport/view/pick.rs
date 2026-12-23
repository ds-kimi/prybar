use std::sync::Arc;

use gpui::Context;

use super::{load, Viewport};
use crate::viewport::mesh::Pick;
use crate::viewport::render::Cmd;

impl Viewport {
    /// Shows another body group, skin or LOD of the open model.
    pub fn repick(&mut self, pick: Pick, cx: &mut Context<Self>) {
        if pick == self.pick {
            return;
        }
        self.pick = pick.clone();
        if let Some(ir) = self.ir.clone() {
            self.rebuild = Some(load::rebuild(ir, pick, cx));
        }
        cx.notify();
    }
}

impl Viewport {
    /// Draws material `slot` with new mip levels (largest first) from a
    /// live texture edit; only that slot is uploaded again.
    pub fn set_slot(
        &mut self,
        slot: usize,
        levels: Arc<Vec<prybar_vtf::Image>>,
        cx: &mut Context<Self>,
    ) {
        if let Some(w) = &self.worker {
            w.send(Cmd::Slot(slot, levels));
        }
        if !self.live.contains(&slot) {
            self.live.push(slot);
        }
        self.last = None;
        cx.notify();
    }
}

impl Viewport {
    /// The model shown is `path` as opened; a docked view may still be on
    /// another, and one just imported to the same path is another too.
    pub fn path_is(&self, path: Option<&std::path::Path>) -> bool {
        self.subject == path.map(|p| p.to_owned().into())
    }
}

#[cfg(test)]
impl Viewport {
    /// The newest frame, for tests that save what the view shows.
    pub fn frame(&self) -> Option<Arc<gpui::RenderImage>> {
        self.image.clone()
    }
}
