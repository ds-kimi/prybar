use super::ExportFormat;
use crate::{Result, ServiceError};
use prybar_gltf::Document;
use std::path::{Path, PathBuf};

/// Writes `doc` as `<dir>/<name>.glb` or `.gltf` + `.bin`; returns the
/// main file and the bytes written. The `.bin` goes first so a failed
/// write never leaves a `.gltf` pointing at nothing. `name` comes from the model path,
/// so it goes through `safe_join` like every decompiled file name.
pub fn write(
    doc: &Document,
    dir: &Path,
    name: &str,
    format: ExportFormat,
) -> Result<(PathBuf, u64)> {
    std::fs::create_dir_all(dir).map_err(|e| ServiceError::io(dir, e))?;
    let join = |ext: &str| {
        prybar_io::safe_join(dir, &format!("{name}.{ext}"))
            .ok_or_else(|| ServiceError::invalid(name, "unsafe model name"))
    };
    let put = |path: &Path, bytes: &[u8]| {
        std::fs::write(path, bytes).map_err(|e| ServiceError::io(path, e))
    };
    match format {
        ExportFormat::Glb => {
            let path = join("glb")?;
            let bytes = doc.glb().map_err(|e| ServiceError::invalid(name, e))?;
            put(&path, &bytes)?;
            Ok((path, bytes.len() as u64))
        }
        ExportFormat::Gltf => {
            let (path, bin) = (join("gltf")?, join("bin")?);
            let text = doc.gltf(&format!("{name}.bin"));
            put(&bin, &doc.bin)?;
            put(&path, text.as_bytes())?;
            Ok((path, (text.len() + doc.bin.len()) as u64))
        }
    }
}
