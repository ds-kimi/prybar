use std::path::{Path, PathBuf};

use prybar_import::Files;
use prybar_io::safe_join;

/// More than any buffer or image a model needs.
const MAX_BYTES: u64 = 1 << 30;

/// The folder of a `.gltf`, which may read the files in it and below.
#[derive(Debug, Clone)]
pub struct Folder(pub PathBuf);

impl Files for Folder {
    fn read(&mut self, path: &str) -> Result<Vec<u8>, String> {
        let file = safe_join(&self.0, path).ok_or("it is outside the folder of the glTF")?;
        read(&file)
    }
}

/// The bytes of `file`, or why they cannot be read.
pub fn read(file: &Path) -> Result<Vec<u8>, String> {
    let meta = std::fs::metadata(file).map_err(|e| e.to_string())?;
    // Reading a device or a pipe might never end.
    if !meta.is_file() {
        return Err("it is not a file".into());
    }
    if meta.len() > MAX_BYTES {
        return Err(format!("it is over {} MiB", MAX_BYTES >> 20));
    }
    std::fs::read(file).map_err(|e| e.to_string())
}
