use super::{GenerateOptions, Generated, GeneratedClip};
use crate::{Result, ServiceError};
use prybar_anim::Bvh;
use serde_json::json;
use std::path::{Path, PathBuf};

/// Nothing is replaced unless asked: a spec may have been worked on.
pub fn free(o: &GenerateOptions, out: &Generated) -> Result<()> {
    let files = |c: &'_ GeneratedClip| {
        let all = [c.bvh.clone(), c.spec.clone(), strip(c)];
        all.into_iter().find(|p| p.exists())
    };
    match out.clips.iter().find_map(files).filter(|_| !o.overwrite) {
        Some(file) => Err(ServiceError::Usage(format!(
            "{} exists: use another folder, name or seed, or overwrite it",
            file.display()
        ))),
        None => std::fs::create_dir_all(&o.out).map_err(|e| ServiceError::io(&o.out, e)),
    }
}

/// Where a strip of the clip is, now or from an earlier call.
fn strip(c: &GeneratedClip) -> PathBuf {
    c.bvh.with_extension("png")
}

/// The clip, and a spec that uses it. One that cannot be read is written
/// too: it may have cost money.
pub fn write(clip: &GeneratedClip, name: &str, bvh: &[u8]) -> Result<()> {
    let file = clip.bvh.file_name().unwrap_or_default().to_string_lossy();
    let spec = json!({ "v": 1, "name": name, "base": { "bvh": file }, "end": "stay" });
    let put =
        |to: &Path, data: &[u8]| std::fs::write(to, data).map_err(|e| ServiceError::io(to, e));
    // One of the clip replaced would show another motion.
    match std::fs::remove_file(strip(clip)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            return Err(ServiceError::io(&strip(clip), e));
        }
        _ => {}
    }
    put(&clip.bvh, bvh)?;
    let read = Bvh::parse(bvh);
    read.map_err(|e| ServiceError::Tool(format!("{}: {e}", clip.bvh.display())))?;
    put(&clip.spec, format!("{spec:#}\n").as_bytes())
}
