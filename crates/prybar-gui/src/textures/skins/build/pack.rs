//! Pack…: the built folder into a `.gma` or `.vpk`.

use std::path::{Path, PathBuf};

use gpui::Context;
use prybar_service::ops::{self, PackRequest};

use crate::textures::view::TextureView;

impl TextureView {
    /// Packs the built folder into a `.gma` or `.vpk` named in a save
    /// dialog (the extension picks the format).
    pub fn pack_built(&mut self, cx: &mut Context<Self>) {
        let Some(out) = self.skins.build.as_ref().and_then(|f| f.out.clone()) else {
            return;
        };
        let dir = out
            .parent()
            .map(PathBuf::from)
            .unwrap_or_else(|| out.clone());
        let name = out
            .file_name()
            .map(|n| format!("{}.gma", n.to_string_lossy()));
        let answer = cx.prompt_for_new_path(&dir, name.as_deref());
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(target))) = answer.await else {
                return;
            };
            let done = cx
                .background_executor()
                .spawn(async move { pack(&out, &target) })
                .await;
            let _ = this.update(cx, |v, cx| {
                v.skins.note = Some(done);
                cx.notify()
            });
        })
        .detach();
    }
}

/// Packs `src` into `target`; a `.gma` gets the `addon.json` gmad needs
/// when the folder has none (a VPK would pack it as content).
fn pack(src: &Path, target: &Path) -> (String, bool) {
    let gma = target
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("gma"));
    let added = match gma {
        true => match addon_json(src) {
            Ok(added) => added,
            Err(e) => return (e, true),
        },
        false => false,
    };
    #[rustfmt::skip]
    let req = PackRequest { src: src.to_owned(), out: target.to_owned(), vpk_version: 2, chunk_size: None };
    let extra = if added { " (addon.json added)" } else { "" };
    match ops::pack(&req) {
        Ok(r) => (
            format!("Packed {} files into {}{extra}", r.files, r.out.display()),
            false,
        ),
        Err(e) => (e.to_string(), true),
    }
}

/// Writes a minimal `addon.json` (folder name as title) when missing;
/// `true` when it wrote one.
fn addon_json(src: &Path) -> Result<bool, String> {
    let json = src.join("addon.json");
    if json.exists() {
        return Ok(false);
    }
    let title = src
        .file_name()
        .map_or("skin".into(), |n| n.to_string_lossy().into_owned());
    let title = title.replace('\\', "\\\\").replace('"', "\\\"");
    let text = format!(r#"{{"title": "{title}", "type": "model", "tags": [], "ignore": []}}"#);
    std::fs::write(&json, text).map_err(|e| format!("{}: {e}", json.display()))?;
    Ok(true)
}
