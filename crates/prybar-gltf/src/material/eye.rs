use prybar_mdl::ir::ModelIr;
use prybar_scene::eye::{faces, paint, Picture};

use super::texture::{CLAMP_S, CLAMP_T};
use super::{png, Iris, MaterialInfo, Materials, Textures};
use crate::buffer::Builder;

/// Largest side of a texture an iris is painted from or into. Bigger ones
/// have a smaller mipmap, which is more than the screen shows of an eye.
const MAX_SIDE: u32 = 2048;
const AHEAD: &str = "Eyes look straight ahead: glTF has no eye shader, so the iris is painted \
                     into the texture, without its reflections";

impl Materials<'_> {
    /// The base color of an eye, its iris painted in. `None` (with a
    /// note) when it cannot be: the eye is drawn with its base alone.
    pub(super) fn eye(
        &mut self,
        (ir, m, name): (&ModelIr, usize, &str),
        (info, iris): (&MaterialInfo, &Iris),
        buf: &mut Builder,
    ) -> Option<usize> {
        let budget = self.budget(buf);
        let made = match budget {
            0 => Err(png::CAPPED.to_owned()),
            _ => painted((ir, m), (info, iris), &mut *self.src),
        };
        let made = made.and_then(|(png, flags)| match png.len() <= budget {
            true => Ok((png, flags)),
            false => Err(png::CAPPED.to_owned()),
        });
        match made {
            Ok((png, flags)) => {
                self.notes.push(AHEAD.to_owned());
                Some(self.add(&png, flags, buf))
            }
            Err(why) => {
                let note = format!("Material {name}: {why}; the eye is drawn without its iris");
                self.notes.push(note);
                None
            }
        }
    }
}

/// The PNG of the eye, and the VTF flags it is sampled with.
fn painted(
    (ir, m): (&ModelIr, usize),
    (info, iris): (&MaterialInfo, &Iris),
    src: &mut dyn Textures,
) -> Result<(Vec<u8>, u32), String> {
    let faces = faces(ir, m);
    if faces.is_empty() {
        return Err("no eyeball of the model has it".into());
    }
    let (over, _) = picture(src, &iris.path)?;
    // Without a texture of its own the base is the iris standing in.
    let base = info.base.as_ref().filter(|b| **b != iris.path);
    let (under, flags) = match base {
        _ if iris.refract => (over.clone(), 0),
        Some(path) => picture(src, path)?,
        None => (white().ok_or("no white")?, 0),
    };
    let flags = flags & (CLAMP_S | CLAMP_T);
    let clamp = [flags & CLAMP_S != 0, flags & CLAMP_T != 0];
    let eye = paint((&under, clamp), (&over, iris.refract), &faces);
    let (w, h) = eye.size();
    Ok((png::encode(w, h, eye.rgba())?, flags))
}

/// The largest mipmap of VTF `path` within [`MAX_SIDE`], and its flags.
fn picture(src: &mut dyn Textures, path: &str) -> Result<(Picture, u32), String> {
    let named = |why: String| format!("texture materials/{path}.vtf: {why}");
    let vtf = prybar_vtf::Vtf::parse(src.vtf(path).map_err(named)?);
    let vtf = vtf.map_err(|e| named(e.to_string()))?;
    let side = |level: u8| (vtf.header.width.max(vtf.header.height)) >> level;
    let level = (0..vtf.header.mips.clamp(1, 32)).find(|&l| side(l) <= MAX_SIDE);
    let level = level.ok_or_else(|| named("too large, with no smaller mipmap".into()))?;
    let image = vtf.decode(level).map_err(|e| named(e.to_string()))?;
    let picture = Picture::new(image.width, image.height, image.rgba);
    let picture = picture.ok_or_else(|| named("decoded to the wrong size".into()))?;
    Ok((picture, vtf.header.flags))
}

fn white() -> Option<Picture> {
    Picture::new(1, 1, vec![255; 4])
}
