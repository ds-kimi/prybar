use super::{render, RenderOptions, Rendered, RenderedFile};
use crate::{Result, ServiceError};
use std::path::{Path, PathBuf};

/// [`render`], written to `out` (parent folders are created).
pub fn render_to(arg: &str, o: &RenderOptions, out: &Path) -> Result<RenderedFile> {
    written(render(arg, o)?, o, out)
}

/// Writes the picture to `out`, and the GIF where the options say.
pub fn written(r: Rendered, o: &RenderOptions, out: &Path) -> Result<RenderedFile> {
    save_png(out, &r.png)?;
    let gif = o.motion.gif.clone().zip(r.gif);
    if let Some((file, bytes)) = &gif {
        save_png(file, bytes)?;
    }
    Ok(RenderedFile {
        file: out.to_owned(),
        bytes: r.png.len() as u64,
        gif: gif.map(|g| g.0),
        report: r.report,
    })
}

/// Writes `png` to `out`, creating parent folders.
pub fn save_png(out: &Path, png: &[u8]) -> Result<()> {
    if let Some(dir) = out.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| ServiceError::io(dir, e))?;
    }
    std::fs::write(out, png).map_err(|e| ServiceError::io(out, e))
}

/// Game folders from the user's config, searched after the model's tree.
pub fn games() -> Vec<PathBuf> {
    crate::tools::config_get()
        .map(|c| c.games.into_iter().map(|g| g.game_dir).collect())
        .unwrap_or_default()
}
