use serde_json::json;

use super::{png, Materials};
use crate::buffer::{Builder, MAX_BIN, MAX_IMAGES};

const LINEAR: u32 = 9729;
const NEAREST: u32 = 9728;
const LINEAR_MIPMAP_LINEAR: u32 = 9987;
const REPEAT: u32 = 10497;
const CLAMP: u32 = 33071;
// `TEXTUREFLAGS_*` of a VTF.
const POINT_SAMPLE: u32 = 0x1;
const CLAMP_S: u32 = 0x4;
const CLAMP_T: u32 = 0x8;

impl Materials<'_> {
    /// The glTF texture for VTF `path`, decoded and embedded once.
    /// `None` (with a note) when it is missing, broken or past the size cap.
    pub(super) fn texture(&mut self, path: &str, normal: bool, buf: &mut Builder) -> Option<usize> {
        let key = (path.to_owned(), normal);
        if let Some(&t) = self.cache.get(&key) {
            return t;
        }
        let file = format!("materials/{path}.vtf");
        // Images also count against the whole buffer's cap.
        let left = MAX_BIN.saturating_sub(buf.bin.len());
        let budget = MAX_IMAGES.saturating_sub(self.image_bytes).min(left);
        let png = png::load(&mut *self.src, (path, normal), budget);
        let tex = match png {
            Ok((png, flags)) => Some(self.add(&png, flags, buf)),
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
        self.cache.insert(key, tex);
        tex
    }

    /// The shared pink and black checker texture.
    pub(super) fn checker(&mut self, buf: &mut Builder) -> usize {
        if let Some(t) = self.checker {
            return t;
        }
        let t = self.add(png::checker(), POINT_SAMPLE, buf);
        self.checker = Some(t);
        t
    }

    /// `flags` are the VTF's.
    fn add(&mut self, png: &[u8], flags: u32, buf: &mut Builder) -> usize {
        self.image_bytes += png.len();
        let view = buf.view(png, None);
        self.images
            .push(json!({ "bufferView": view, "mimeType": "image/png" }));
        let sampler = self.sampler(flags & (POINT_SAMPLE | CLAMP_S | CLAMP_T));
        self.textures
            .push(json!({ "source": self.images.len() - 1, "sampler": sampler }));
        self.textures.len() - 1
    }

    /// Repeats and blends, as Source does unless the texture says not to.
    /// The checker does not blend, so its four squares stay sharp.
    fn sampler(&mut self, flags: u32) -> usize {
        if let Some(&s) = self.sampler.get(&flags) {
            return s;
        }
        let (mag, min) = match flags & POINT_SAMPLE {
            0 => (LINEAR, LINEAR_MIPMAP_LINEAR),
            _ => (NEAREST, NEAREST),
        };
        let wrap = |clamp: u32| if flags & clamp == 0 { REPEAT } else { CLAMP };
        self.samplers.push(json!({
            "magFilter": mag,
            "minFilter": min,
            "wrapS": wrap(CLAMP_S),
            "wrapT": wrap(CLAMP_T),
        }));
        self.sampler.insert(flags, self.samplers.len() - 1);
        self.samplers.len() - 1
    }
}
