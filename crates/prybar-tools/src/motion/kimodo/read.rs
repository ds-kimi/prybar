use std::path::Path;

use super::skeleton::JOINTS;
use crate::ToolError;

/// What `kmd-generate` writes: metres, and turns as x y z w.
#[derive(Debug, Clone, PartialEq)]
pub struct Motion {
    pub root: Vec<[f32; 3]>,
    /// All joints of a frame, frame after frame.
    pub turns: Vec<[f32; 4]>,
}

/// Reads the two files in `dir`, which must hold exactly `frames` frames of
/// the SOMA skeleton.
pub fn read(dir: &Path, frames: usize) -> Result<Motion, ToolError> {
    let root = numbers(&dir.join("root_positions.f32"), frames)?;
    let turns = numbers(&dir.join("local_rotations_xyzw.f32"), frames * JOINTS.len())?;
    Ok(Motion { root, turns })
}

/// `count` rows of `N` finite numbers. The size is looked at before
/// anything is read.
fn numbers<const N: usize>(path: &Path, count: usize) -> Result<Vec<[f32; N]>, ToolError> {
    let fail = |e| ToolError::io(path, e);
    let size = std::fs::metadata(path).map_err(fail)?.len();
    if size != (count * N * 4) as u64 {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let why = format!(
            "{name} has another size than {count} rows: only the SOMA models of Kimodo fit"
        );
        return Err(ToolError::Motion(why));
    }
    let bytes = std::fs::read(path).map_err(fail)?;
    let mut all = bytes.as_chunks::<4>().0.iter().map(|b| {
        let v = f32::from_le_bytes(*b);
        v.is_finite().then_some(v)
    });
    let mut row = || -> Option<[f32; N]> {
        let mut out = [0.0; N];
        for v in &mut out {
            *v = all.next()??;
        }
        Some(out)
    };
    let rows: Option<Vec<_>> = (0..count).map(|_| row()).collect();
    rows.ok_or_else(|| ToolError::Motion("the clip has numbers that are none".into()))
}
