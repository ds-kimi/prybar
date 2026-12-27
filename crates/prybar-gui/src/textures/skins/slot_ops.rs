//! Replace and Revert on the selected slot: the service's `skin replace`
//! and `skin revert`, then the change lands like an editor's save.

use std::path::PathBuf;

use gpui::{AppContext as _, Context, PathPromptOptions};
use prybar_service::skin::{self, EditReport, SkinOptions};

use crate::textures::view::TextureView;

type Edit = Box<dyn FnOnce(PathBuf, String) -> prybar_service::Result<EditReport> + Send>;

impl TextureView {
    /// Asks for a picture, then replaces the selected slot's texture.
    pub fn replace_pick(&mut self, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Replace".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = answer.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let _ = this.update(cx, |v, cx| v.replace_with(v.selected, path, cx));
        })
        .detach();
    }

    /// Writes `image` (PNG, TGA, JPEG, BMP or VTF) as material
    /// `material`'s work PNG; also what dropping a picture on a slot does.
    pub fn replace_with(&mut self, material: usize, image: PathBuf, cx: &mut Context<Self>) {
        if material != self.selected {
            self.select(material, cx);
        }
        self.edit_slot(
            Box::new(move |dir, file| skin::replace(&dir, &file, &image)),
            cx,
        );
    }

    /// Puts the extracted original back.
    pub fn revert(&mut self, cx: &mut Context<Self>) {
        self.edit_slot(
            Box::new(|dir, file| skin::revert(&dir, &file, &SkinOptions::default())),
            cx,
        );
    }

    /// Runs `edit` on the work file of the slot selected now, whatever is
    /// selected once the folder is extracted, off the UI thread, then
    /// loads the result at once instead of waiting for the poll.
    fn edit_slot(&mut self, edit: Edit, cx: &mut Context<Self>) {
        let slot = self.selected;
        self.with_work(
            Box::new(move |v, cx| {
                let (Some(set), Some(w)) = (v.set.clone(), v.skins.work.as_ref()) else {
                    return;
                };
                let Some(file) = v.skins.file_of(&set, slot).map(|t| t.file.clone()) else {
                    v.skins.note =
                        Some(("This material has no base texture to change".into(), true));
                    return cx.notify();
                };
                let (dir, rel) = (w.dir.clone(), file.clone());
                let job = cx.background_spawn(async move { edit(dir, file) });
                v.skins.keep(cx.spawn(async move |this, cx| {
                    let done = job.await;
                    let _ = this.update(cx, |v, cx| {
                        let files = if done.is_ok() { vec![rel] } else { Vec::new() };
                        v.skins.note = Some(match done {
                            Ok(r) if r.original => ("Back to the original".into(), false),
                            Ok(r) => (format!("Replaced, {}x{}", r.width, r.height), false),
                            Err(e) => (e.to_string(), true),
                        });
                        v.reload(files, false, cx);
                    });
                }));
            }),
            cx,
        );
    }
}
