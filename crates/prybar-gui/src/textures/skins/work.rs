//! The work folder: found again when the model opens, extracted the
//! first time a slot is edited, and the PNG handed to the default app.

use std::path::Path;

use gpui::{AppContext as _, Context};
use prybar_service::skin::{self, ExtractOptions};

use super::{default_dir, levels};
use crate::textures::view::TextureView;

const NO_HOME: &str = "No folder for the work files: the config folder is unknown";

/// Runs once the work folder exists.
pub type Then = Box<dyn FnOnce(&mut TextureView, &mut Context<TextureView>)>;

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
        self.skins.busy = Some("Extracting textures");
        let job = cx.background_spawn(async move {
            let model = set.path.to_string_lossy().into_owned();
            let o = ExtractOptions::default();
            skin::extract_for(&set.ir, &set.sources, &model, &dir, &o)?;
            Ok::<_, prybar_service::ServiceError>((skin::work_manifest(&dir)?, dir))
        });
        self.skins.task = Some(cx.spawn(async move |this, cx| {
            let done = job.await;
            let _ = this.update(cx, |v, cx| {
                v.skins.busy = None;
                match done {
                    Ok((man, dir)) => (v.attach(dir, man, false, cx), then(v, cx)).1,
                    Err(e) => (v.skins.note = Some((e.to_string(), true)), cx.notify()).1,
                }
            });
        }));
        cx.notify();
    }

    /// Opens the selected slot's PNG in the app the system uses for
    /// PNGs; every save there shows here within half a second.
    pub fn edit_externally(&mut self, cx: &mut Context<Self>) {
        self.with_work(
            Box::new(|v, cx| {
                let (Some(set), Some(w)) = (v.set.clone(), v.skins.work.as_ref()) else {
                    return;
                };
                let note = match v.skins.file_of(&set, v.selected) {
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

/// The system's default app for the file. Tests never start one.
fn launch(path: &Path) -> std::io::Result<()> {
    if cfg!(test) {
        return path
            .is_file()
            .then_some(())
            .ok_or(std::io::ErrorKind::NotFound.into());
    }
    let mut cmd = if cfg!(target_os = "macos") {
        std::process::Command::new("open")
    } else if cfg!(windows) {
        let mut c = std::process::Command::new("cmd");
        c.args(["/C", "start", ""]);
        c
    } else {
        std::process::Command::new("xdg-open")
    };
    cmd.arg(path).spawn().map(drop)
}
