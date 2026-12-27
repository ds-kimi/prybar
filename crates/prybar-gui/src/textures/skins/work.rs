//! The work folder: found again when the model opens, extracted the
//! first time a slot is edited, and the PNG handed to the default app.

use gpui::{Context, Task};
use prybar_service::skin;

use super::opener::launch;
use super::{default_dir, levels, Skins};
use crate::textures::view::TextureView;

const NO_HOME: &str = "No folder for the work files: the config folder is unknown";

/// Runs once the work folder exists.
pub type Then = Box<dyn FnOnce(&mut TextureView, &mut Context<TextureView>)>;

impl Skins {
    /// Holds a task until it is done, or another model is shown.
    pub(super) fn keep(&mut self, task: Task<()>) {
        self.tasks.retain(|t| !t.is_ready());
        self.tasks.push(task);
    }
}

impl TextureView {
    /// Called when a model's textures arrive: stock thumbnails, and an
    /// earlier work folder of this model is picked up with its edits.
    pub fn skins_loaded(&mut self, cx: &mut Context<Self>) {
        let Some(set) = self.set.clone() else { return };
        self.skins.thumbs = (set.gpu.iter().enumerate())
            .filter_map(|(i, l)| Some((i, levels::thumb(l)?)))
            .collect();
        let Some(dir) = default_dir(self.skins.home.as_deref(), &set.path) else {
            return;
        };
        let model = set.path.to_string_lossy().into_owned();
        match skin::work_manifest(&dir) {
            Ok(man) if man.model == model => self.attach(dir, man, true, cx),
            _ => {}
        }
    }

    /// Runs `then` with the work folder, extracting it first (off the UI
    /// thread) when this model has none yet.
    pub fn with_work(&mut self, then: Then, cx: &mut Context<Self>) {
        if self.skins.work.is_some() {
            return then(self, cx);
        }
        let Some(set) = self.set.clone() else { return };
        let Some(dir) = default_dir(self.skins.home.as_deref(), &set.path) else {
            self.skins.note = Some((NO_HOME.into(), true));
            return cx.notify();
        };
        self.skins.waiting.push(then);
        if self.skins.waiting.len() > 1 {
            return;
        }
        self.extract(set, dir, cx);
    }

    /// Opens the selected slot's PNG in the app the system uses for
    /// PNGs; every save there shows here within half a second.
    pub fn edit_externally(&mut self, cx: &mut Context<Self>) {
        let slot = self.selected;
        self.with_work(
            Box::new(move |v, cx| {
                let (Some(set), Some(w)) = (v.set.clone(), v.skins.work.as_ref()) else {
                    return;
                };
                let note = match v.skins.file_of(&set, slot) {
                    None => ("This material has no base texture to edit".into(), true),
                    Some(t) => match launch(&w.dir.join(&t.file)) {
                        Ok(()) => (format!("Opened {}; saves show here live", t.file), false),
                        Err(e) => (format!("Could not open {}: {e}", t.file), true),
                    },
                };
                v.skins.note = Some(note);
                cx.notify()
            }),
            cx,
        );
    }
}
