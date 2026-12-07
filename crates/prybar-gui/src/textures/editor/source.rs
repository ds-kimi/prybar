//! Opening a lone texture: a VTF keeps its mips and header, an image
//! file is read once as RGBA.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{AppContext as _, Context, Task};
use prybar_service::texture::load_image;
use prybar_vtf::{Image, Vtf};

use super::Options;
use crate::textures::view::{Status, TextureView};

/// What the editor opens: VTF, and what image editors save.
const KINDS: [&str; 6] = ["vtf", "png", "tga", "jpg", "jpeg", "bmp"];

/// The opened file, decoded once.
pub struct Source {
    /// Full size, straight RGBA: what gets encoded.
    pub image: Image,
    /// Set for a VTF: its header and every mip, shown as they are.
    pub vtf: Option<Vtf>,
    /// Size on disk, to compare with the encoded result.
    pub bytes: u64,
    /// Upper-case extension, as people name the format.
    pub kind: String,
}

/// True for a file the editor opens rather than the model screens.
pub fn is_texture(path: &Path) -> bool {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    KINDS.iter().any(|k| ext.eq_ignore_ascii_case(k))
}

/// Reads enough to refuse a broken file at open, as models are, and
/// says what it is: "512×512 DXT5".
pub fn probe(path: &Path) -> Result<String, String> {
    let s = open(path)?;
    let format = s.vtf.as_ref().map_or(s.kind.as_str(), |v| v.format_name());
    Ok(format!("{}×{} {format}", s.image.width, s.image.height))
}

/// Decodes off the UI thread, then shows the source and starts the
/// first encode with the file's own settings.
pub fn start(path: PathBuf, cx: &mut Context<TextureView>) -> Task<()> {
    let job = cx.background_spawn(async move { open(&path) });
    cx.spawn(async move |this, cx| {
        let src = job.await;
        let _ = this.update(cx, |v, cx| {
            let Some(ed) = v.editor.as_mut() else { return };
            match src {
                Ok(s) => {
                    ed.options = Options::for_source(&s);
                    ed.source = Some(Arc::new(s));
                    v.status = Status::Ready;
                }
                Err(e) => v.status = Status::Failed(e),
            }
            v.refresh(cx);
            v.encode(cx);
        });
    })
}

fn open(path: &Path) -> Result<Source, String> {
    let shown = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
    let meta = std::fs::metadata(path).map_err(|e| shown(&e))?;
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let vtf = match ext.eq_ignore_ascii_case("vtf") {
        true => {
            let bytes = std::fs::read(path).map_err(|e| shown(&e))?;
            Some(Vtf::parse(bytes).map_err(|e| shown(&e))?)
        }
        false => None,
    };
    let image = match &vtf {
        Some(v) => v.decode(0).map_err(|e| shown(&e))?,
        None => load_image(path).map_err(|e| e.to_string())?,
    };
    #[rustfmt::skip]
    return Ok(Source { image, vtf, bytes: meta.len(), kind: ext.to_ascii_uppercase() });
}
