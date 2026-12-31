use super::SpecInput;
use crate::{Result, ServiceError};
use prybar_anim::{Bvh, Spec, MAX_BYTES};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Reads the motion file `spec` names, if it does.
pub fn attach(spec: &mut Spec, input: &SpecInput) -> Result<()> {
    let Some(base) = spec.base.as_mut() else {
        return Ok(());
    };
    if let Some(name) = &base.bvh {
        let path = beside(name, input)?;
        let clip = Bvh::parse(&bounded(&path)?);
        let clip = clip.map_err(|e| ServiceError::invalid(path.display().to_string(), e))?;
        base.clip = Some(Arc::new(clip));
    }
    Ok(())
}

/// A relative path counts from the folder of the spec. Whoever writes a spec
/// may not be who runs it, so it reaches no other file and no other machine.
fn beside(name: &str, input: &SpecInput) -> Result<PathBuf> {
    let fail = |why: &str| ServiceError::invalid(input.label(), format!("base.bvh: {why}"));
    let path = Path::new(name);
    let kind = path.extension().unwrap_or_default();
    if !kind.eq_ignore_ascii_case("bvh") {
        return Err(fail("is not the path of a .bvh file"));
    }
    if !prybar_io::is_local(path) {
        return Err(fail("only files on this computer are read"));
    }
    match input {
        _ if path.is_absolute() => Ok(path.to_owned()),
        SpecInput::File(spec) => Ok(spec.with_file_name("").join(path)),
        SpecInput::Text(..) => Err(fail("must be an absolute path when the spec is no file")),
    }
}

/// A file, read no further than a spec or a motion may be long.
pub fn bounded(path: &Path) -> Result<Vec<u8>> {
    let fail = |e: std::io::Error| match e.kind() {
        std::io::ErrorKind::NotFound => ServiceError::NotFound(path.display().to_string()),
        _ => ServiceError::io(path, e),
    };
    let file = std::fs::File::open(path).map_err(fail)?;
    let mut out = Vec::new();
    let mut some = file.take(MAX_BYTES as u64 + 1);
    some.read_to_end(&mut out).map_err(fail)?;
    Ok(out)
}
