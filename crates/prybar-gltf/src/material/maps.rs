use prybar_mdl::ir::ModelIr;

use super::{MaterialInfo, Materials};
use crate::buffer::{Builder, MAX_BIN, MAX_IMAGES};
use crate::convention::MaterialPaths;

/// Ends the recorded texture path of an eye with its iris painted in.
const PAINTED: &str = "_with_iris";

impl Materials<'_> {
    /// The glTF textures of a material, its paths kept for the record.
    pub fn maps(
        &mut self,
        (ir, m, name): (&ModelIr, usize, &str),
        i: &MaterialInfo,
        buf: &mut Builder,
    ) -> (usize, Option<usize>) {
        let eye = i.iris.as_ref();
        let eye = eye.and_then(|iris| self.eye((ir, m, name), (i, iris), buf));
        // A painted eye has a path of its own: an import must not write it
        // over the plain white that the game's eye shader reads.
        let own = |base: String| if eye.is_some() { base + PAINTED } else { base };
        let paths = MaterialPaths {
            base: i.base.clone().map(own),
            bump: i.bump.clone(),
        };
        // Also without paths: an import tells a real name from a numbered
        // copy by it.
        self.paths.insert(name.to_owned(), paths);
        let base = i.base.as_ref().filter(|_| eye.is_none());
        let base = eye.or_else(|| self.texture(base?, false, buf));
        let normal = i.bump.as_ref();
        let normal = normal.and_then(|p| self.texture(p, true, buf));
        (base.unwrap_or_else(|| self.checker(buf)), normal)
    }

    /// Bytes the next image may take. Images also count against the whole
    /// buffer's cap.
    pub(super) fn budget(&self, buf: &Builder) -> usize {
        let left = MAX_BIN.saturating_sub(buf.bin.len());
        MAX_IMAGES.saturating_sub(self.image_bytes).min(left)
    }
}
