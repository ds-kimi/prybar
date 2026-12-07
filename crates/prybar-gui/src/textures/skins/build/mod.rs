//! Build…: the edited PNGs into VTF and VMT files in an addon-layout
//! folder (`skin apply`), then the offer to pack it (`pack`).

mod pack;

use std::path::{Path, PathBuf};

use gpui::{AppContext as _, Context, PathPromptOptions};
use prybar_service::skin::{self, ApplyMode, ApplyOptions};

use crate::textures::view::TextureView;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BuildForm {
    pub mode: ApplyMode,
    /// The folder last built into; Pack… packs it.
    pub out: Option<PathBuf>,
}

impl TextureView {
    /// Asks for the output folder, then builds into it off the UI thread.
    pub fn build_to(&mut self, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Build here".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = answer.await else {
                return;
            };
            let Some(out) = paths.into_iter().next() else {
                return;
            };
            let _ = this.update(cx, |v, cx| v.build_into(out, cx));
        })
        .detach();
    }

    /// `skin apply` of the work folder into `out` in the panel's mode.
    pub fn build_into(&mut self, out: PathBuf, cx: &mut Context<Self>) {
        let (Some(w), Some(form)) = (self.skins.work.as_ref(), self.skins.build.as_ref()) else {
            self.skins.note = Some(("Nothing to build: edit a texture first".into(), true));
            return cx.notify();
        };
        let (dir, mode) = (w.dir.clone(), form.mode);
        self.skins.busy = Some("Building");
        let job = cx.background_spawn(async move { applied(&dir, out, mode) });
        self.skins.task = Some(cx.spawn(async move |this, cx| {
            let (note, out) = job.await;
            let _ = this.update(cx, |v, cx| {
                (v.skins.busy, v.skins.note) = (None, Some(note));
                if let (Some(f), Some(out)) = (v.skins.build.as_mut(), out) {
                    f.out = Some(out);
                }
                cx.notify()
            });
        }));
        cx.notify();
    }
}

/// `skin apply` and the line saying how it went; the folder is kept
/// for Pack… when something was built.
fn applied(dir: &Path, out: PathBuf, mode: ApplyMode) -> ((String, bool), Option<PathBuf>) {
    let o = ApplyOptions {
        mode,
        ..Default::default()
    };
    let r = match skin::apply(dir, &out, &o) {
        Ok(r) => r,
        Err(e) => return ((e.to_string(), true), None),
    };
    let text = format!("Built {} files into {}", r.built.len(), out.display());
    let left: Vec<_> = (r.skipped.iter())
        .map(|s| format!("{}: {}", s.file, s.reason))
        .collect();
    match left.is_empty() {
        true => ((text, false), Some(out)),
        false => (
            (format!("{text}; left out {}", left.join("; ")), true),
            Some(out),
        ),
    }
}
