//! Background work: finding the textures, then decoding the one shown.

use std::path::PathBuf;

use gpui::{AppContext as _, Context, Task};

use super::{Shown, Status, TextureView};
use crate::textures::pixels::{self, Channels};
use crate::textures::TextureSet;

/// Decoding work for the picture on screen, run off the UI thread.
pub type Work = Box<dyn FnOnce() -> Result<Shown, String> + Send>;

/// Parses the model for its material names, then looks every texture up.
pub fn start(path: PathBuf, cx: &mut Context<TextureView>) -> Task<()> {
    let job = cx.background_spawn(async move {
        let ir = prybar_service::model::open(&path.to_string_lossy()).map_err(|e| e.to_string())?;
        Ok::<_, String>(crate::textures::load(&path.into(), std::sync::Arc::new(ir)))
    });
    cx.spawn(async move |this, cx| {
        let set = job.await;
        let _ = this.update(cx, |v, cx| {
            match set {
                Ok(set) => {
                    (v.set, v.status) = (Some(set), Status::Ready);
                    v.skins_loaded(cx);
                }
                Err(e) => v.status = Status::Failed(e),
            }
            v.select(0, cx)
        });
    })
}

impl TextureView {
    /// Decodes the picture at the chosen mip and channels; the old image
    /// stays until the new one lands so switching never flashes.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        let (mip, ch) = (self.mip, self.channels);
        if self.editor.is_some() {
            self.problem = None;
        }
        let work = match &self.editor {
            Some(ed) => ed.work(mip, ch),
            None => self.slot_work(mip, ch),
        };
        let Some(work) = work else {
            // A decode still running is of another picture.
            self.decode = None;
            self.drops.extend(self.shown.take().map(|s| s.image));
            return cx.notify();
        };
        let job = cx.background_spawn(async move { work() });
        self.decode = Some(cx.spawn(async move |this, cx| {
            let shown = job.await;
            let _ = this.update(cx, |v, cx| {
                // A failure must not leave the picture before it on screen.
                let old =
                    std::mem::replace(&mut v.shown, shown.map_err(|e| v.problem = Some(e)).ok());
                v.drops.extend(old.map(|s| s.image));
                cx.notify()
            });
        }));
        cx.notify();
    }

    /// The selected material's base texture, or nothing when it has none.
    fn slot_work(&mut self, mip: u8, ch: Channels) -> Option<Work> {
        let set = self.set.clone()?;
        let slot = set.slots.get(self.selected);
        self.problem = slot.and_then(|s| s.error.clone());
        if let Some(work) = crate::textures::skins::decode_work(self, mip, ch) {
            return Some(work);
        }
        let base = slot
            .filter(|s| s.info.is_some())
            .and_then(|s| s.report.base_texture.clone())?;
        Some(Box::new(move || decode(&set, &base, mip, ch)))
    }
}

fn decode(set: &TextureSet, base: &str, mip: u8, ch: Channels) -> Result<Shown, String> {
    let tex =
        prybar_service::texture::texture(&set.sources, base, mip).map_err(|e| e.to_string())?;
    pixels::shown(tex.image, ch)
}
