use super::{MaterialInfo, Materials};
use crate::buffer::Builder;
use crate::convention::MaterialPaths;

impl Materials<'_> {
    /// The glTF textures of a material, its paths kept for the record.
    pub fn maps(
        &mut self,
        name: &str,
        i: &MaterialInfo,
        buf: &mut Builder,
    ) -> (usize, Option<usize>) {
        let paths = MaterialPaths {
            base: i.base.clone(),
            bump: i.bump.clone(),
        };
        // Also without paths: an import tells a real name from a numbered
        // copy by it.
        self.paths.insert(name.to_owned(), paths);
        let base = i.base.as_ref();
        let base = base.and_then(|p| self.texture(p, false, buf));
        let normal = i.bump.as_ref();
        let normal = normal.and_then(|p| self.texture(p, true, buf));
        (base.unwrap_or_else(|| self.checker(buf)), normal)
    }
}
