//! Extracting the work folder, once per model, then the edits that
//! waited for it.

use std::path::PathBuf;
use std::sync::Arc;

use gpui::{AppContext as _, Context};
use prybar_service::skin::{self, ExtractOptions, Manifest};
use prybar_service::ServiceError;

use crate::textures::view::TextureView;
use crate::textures::TextureSet;

type Extracted = Result<(Manifest, PathBuf), ServiceError>;

impl TextureView {
    /// Extracts the textures of `set` into `dir` off the UI thread.
    pub(super) fn extract(&mut self, set: Arc<TextureSet>, dir: PathBuf, cx: &mut Context<Self>) {
        self.skins.busy = Some("Extracting textures");
        let job = cx.background_spawn(async move {
            let model = set.path.to_string_lossy().into_owned();
            let o = ExtractOptions::default();
            skin::extract_for(&set.ir, &set.sources, &model, &dir, &o)?;
            Ok((skin::work_manifest(&dir)?, dir))
        });
        self.skins.keep(cx.spawn(async move |this, cx| {
            let done = job.await;
            let _ = this.update(cx, |v, cx| v.extracted(done, cx));
        }));
        cx.notify();
    }

    fn extracted(&mut self, done: Extracted, cx: &mut Context<Self>) {
        self.skins.busy = None;
        let waiting = std::mem::take(&mut self.skins.waiting);
        match done {
            Ok((man, dir)) => {
                self.attach(dir, man, false, cx);
                waiting.into_iter().for_each(|then| then(self, cx));
            }
            Err(e) => self.skins.note = Some((e.to_string(), true)),
        }
        cx.notify();
    }
}
