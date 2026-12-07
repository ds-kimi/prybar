//! Save as VTF, Save flags and Export PNG: a save dialog, then the write
//! off the UI thread through the same service calls as the CLI.

use std::path::{Path, PathBuf};

use gpui::Context;
use prybar_service::texture::{edit_vtf_flags, export_image, write_file};

use crate::textures::view::TextureView;

type Write = Box<dyn FnOnce(PathBuf) -> Result<String, String> + Send>;

impl TextureView {
    /// The encoded file, byte for byte what the compressed side shows.
    pub fn save_vtf(&mut self, cx: &mut Context<Self>) {
        let Some(out) = self.editor.as_ref().and_then(|e| e.output()).cloned() else {
            return;
        };
        let size = super::size(out.bytes.len() as u64);
        self.ask(
            "vtf",
            cx,
            Box::new(move |path| {
                write_file(&path, &out.bytes).map_err(|e| e.to_string())?;
                Ok(format!("Saved {} ({size})", path.display()))
            }),
        );
    }

    /// Only the flags change; pixels and every other byte are copied, so
    /// this works on animated and cubemap files too.
    pub fn save_flags(&mut self, cx: &mut Context<Self>) {
        let Some(ed) = self
            .editor
            .as_ref()
            .filter(|e| e.source.as_ref().is_some_and(|s| s.vtf.is_some()))
        else {
            return;
        };
        let (from, edit) = (ed.path.clone(), ed.options.flag_edit());
        self.ask(
            "vtf",
            cx,
            Box::new(move |path| {
                let r = edit_vtf_flags(&from, &edit, Some(&path)).map_err(|e| e.to_string())?;
                let names = r.after_names.join(", ");
                Ok(format!("Saved flags to {}: {names}", path.display()))
            }),
        );
    }

    /// The side on screen at full size, as PNG.
    pub fn export_png(&mut self, cx: &mut Context<Self>) {
        let Some(pic) = self.editor.as_ref().and_then(|e| e.picture()) else {
            return;
        };
        self.ask(
            "png",
            cx,
            Box::new(move |path| {
                export_image(pic.decode(0)?, &path).map_err(|e| e.to_string())?;
                Ok(format!("Exported {}", path.display()))
            }),
        );
    }

    /// Asks where to write (next to the opened file by default), writes,
    /// and says how it went under the preview. A cancel changes nothing.
    fn ask(&mut self, ext: &str, cx: &mut Context<Self>, write: Write) {
        let Some(ed) = &self.editor else { return };
        let dir = ed.path.parent().unwrap_or(Path::new(".")).to_owned();
        let name = ed.path.with_extension(ext);
        let name = name.file_name().map(|n| n.to_string_lossy().into_owned());
        let answer = cx.prompt_for_new_path(&dir, name.as_deref());
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = answer.await else {
                return;
            };
            let done = cx
                .background_executor()
                .spawn(async move { write(path) })
                .await;
            let _ = this.update(cx, |v, cx| {
                if let Some(ed) = v.editor.as_mut() {
                    ed.saved = Some(done.map_or_else(|e| (e, true), |t| (t, false)));
                }
                cx.notify()
            });
        })
        .detach();
    }
}
