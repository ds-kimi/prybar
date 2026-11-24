use serde_json::json;

use super::{png, Materials};
use crate::buffer::{Builder, MAX_BIN, MAX_IMAGES};

const LINEAR: u32 = 9729;
const NEAREST: u32 = 9728;
const LINEAR_MIPMAP_LINEAR: u32 = 9987;

impl Materials<'_> {
    /// The glTF texture for VTF `path`, decoded and embedded once.
    /// `None` (with a note) when it is missing, broken or past the size cap.
    pub(super) fn texture(&mut self, path: &str, normal: bool, buf: &mut Builder) -> Option<usize> {
        let key = (path.to_owned(), normal);
        if let Some((_, t)) = self.cache.iter().find(|(k, _)| *k == key) {
            return *t;
        }
        let file = format!("materials/{path}.vtf");
        // Images also count against the whole buffer's cap.
        let left = MAX_BIN.saturating_sub(buf.bin.len());
        let budget = MAX_IMAGES.saturating_sub(self.image_bytes).min(left);
        let png = png::load(&mut *self.src, (path, normal), budget);
        let tex = match png {
            Ok(png) => Some(self.add(&png, false, buf)),
            Err(why) => {
                let fallback = if normal {
                    "left out"
                } else {
                    "drawn as a checker"
                };
                self.notes
                    .push(format!("Texture {file}: {why}; {fallback}"));
                None
            }
        };
        self.cache.push((key, tex));
        tex
    }

    /// The shared pink and black checker texture.
    pub(super) fn checker(&mut self, buf: &mut Builder) -> usize {
        if let Some(t) = self.checker {
            return t;
        }
        let t = self.add(png::checker(), true, buf);
        self.checker = Some(t);
        t
    }

    fn add(&mut self, png: &[u8], nearest: bool, buf: &mut Builder) -> usize {
        self.image_bytes += png.len();
        let view = buf.view(png, None);
        self.images
            .push(json!({ "bufferView": view, "mimeType": "image/png" }));
        let sampler = self.sampler(nearest);
        self.textures
            .push(json!({ "source": self.images.len() - 1, "sampler": sampler }));
        self.textures.len() - 1
    }

    /// Repeat wrapping, as Source tiles every texture. The checker uses
    /// nearest filtering so its four squares stay sharp.
    fn sampler(&mut self, nearest: bool) -> usize {
        let slot = usize::from(nearest);
        if let Some(s) = self.sampler[slot] {
            return s;
        }
        let (mag, min) = if nearest {
            (NEAREST, NEAREST)
        } else {
            (LINEAR, LINEAR_MIPMAP_LINEAR)
        };
        self.samplers.push(json!({
            "magFilter": mag,
            "minFilter": min,
            "wrapS": 10497,
            "wrapT": 10497,
        }));
        self.sampler[slot] = Some(self.samplers.len() - 1);
        self.samplers.len() - 1
    }
}
