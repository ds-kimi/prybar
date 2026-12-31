use super::{GenerateOptions, Generated, GeneratedClip};
use crate::{Result, ServiceError};
use prybar_anim::Bvh;
use serde_json::json;
use std::path::Path;

/// Nothing is replaced unless asked: a spec may have been worked on.
pub fn free(o: &GenerateOptions, out: &Generated) -> Result<()> {
    let files = |c: &'_ GeneratedClip| {
        let all = [Some(&c.bvh), Some(&c.spec), c.picture.as_ref()];
        all.into_iter().flatten().find(|p| p.exists()).cloned()
    };
    match out.clips.iter().find_map(files).filter(|_| !o.overwrite) {
        Some(file) => Err(ServiceError::Usage(format!(
            "{} exists: use another folder, name or seed, or overwrite it",
            file.display()
        ))),
        None => std::fs::create_dir_all(&o.out).map_err(|e| ServiceError::io(&o.out, e)),
    }
}

/// The clip, once it can be read, and a spec that uses it.
pub fn write(clip: &GeneratedClip, name: &str, bvh: &[u8]) -> Result<()> {
    Bvh::parse(bvh).map_err(|e| ServiceError::Tool(format!("the generated clip: {e}")))?;
    let file = clip.bvh.file_name().unwrap_or_default().to_string_lossy();
    let spec = json!({ "v": 1, "name": name, "base": { "bvh": file }, "end": "stay" });
    let put =
        |to: &Path, data: &[u8]| std::fs::write(to, data).map_err(|e| ServiceError::io(to, e));
    put(&clip.bvh, bvh)?;
    put(&clip.spec, format!("{spec:#}\n").as_bytes())
}
