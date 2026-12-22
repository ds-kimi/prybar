use std::collections::HashMap;
use std::rc::Rc;

use base64::Engine;

use super::percent::decode;
use super::Gltf;
use crate::Error;

/// What our own export stops at.
pub const MAX_BYTES: usize = 1 << 30;

/// Other files a `.gltf` names (its `.bin`, its images). The caller owns
/// file access and must keep `path` inside the folder of the `.gltf`.
pub trait Files {
    /// The bytes of `path`, `/`-separated and relative, or why not.
    fn read(&mut self, path: &str) -> Result<Vec<u8>, String>;
}

/// For a `.glb` or a self-contained `.gltf`.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoFiles;

impl Files for NoFiles {
    fn read(&mut self, _path: &str) -> Result<Vec<u8>, String> {
        Err("other files are not available here".into())
    }
}

/// Every buffer's bytes; the first one without a URI is the GLB's. A URI
/// named twice is read once, and all of them together are capped: the
/// text alone says nothing about how much it pulls in.
pub fn buffers(
    gltf: &Gltf,
    bin: Option<&[u8]>,
    files: &mut dyn Files,
) -> Result<Vec<Rc<[u8]>>, Error> {
    let (mut out, mut total) = (Vec::new(), 0usize);
    let mut seen: HashMap<&str, Rc<[u8]>> = HashMap::new();
    for (i, buffer) in gltf.buffers.iter().enumerate() {
        out.push(match (&buffer.uri, bin) {
            (Some(uri), _) => match seen.get(uri.as_str()) {
                Some(known) => known.clone(),
                None => {
                    let data: Rc<[u8]> = load(uri, files)?.into();
                    total = total.saturating_add(data.len());
                    seen.insert(uri, data.clone());
                    data
                }
            },
            (None, Some(bin)) if i == 0 => bin.into(),
            _ => return Err(Error::Invalid(format!("Buffer {i} has no data"))),
        });
        if total > MAX_BYTES {
            let most = MAX_BYTES >> 20;
            return Err(Error::Limit(format!(
                "The file's buffers are over {most} MiB"
            )));
        }
    }
    Ok(out)
}

/// A `data:` URI decoded, or a relative path asked from `files`.
pub fn load(uri: &str, files: &mut dyn Files) -> Result<Vec<u8>, Error> {
    if let Some(data) = uri.strip_prefix("data:") {
        let text = data.split_once(";base64,").map(|(_, t)| t);
        let text = text.ok_or_else(|| Error::invalid("An embedded file is not base64"))?;
        return base64::engine::general_purpose::STANDARD
            .decode(text)
            .map_err(|e| Error::Invalid(format!("An embedded file is damaged: {e}")));
    }
    let path = decode(uri).ok_or_else(|| Error::Invalid(format!("Bad file name {uri:?}")))?;
    // `http:`, `file:` and Windows drives: only files next to the glTF.
    if path.contains(':') || path.starts_with(['/', '\\']) {
        let why = format!("The file points to {path:?}, only files next to it are read");
        return Err(Error::Invalid(why));
    }
    let read = files.read(&path);
    read.map_err(|e| Error::Invalid(format!("Cannot read {path}, which the file needs: {e}")))
}
