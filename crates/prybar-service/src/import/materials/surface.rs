use prybar_import::Look;
use prybar_io::safe_join;

use super::textures::{Paint, Textures};
use super::{picture, vmt, Status, WrittenMaterial};
use crate::texture::{find_vmt, normalize, write_file};
use crate::Result;

/// Writes material `name`, or tells why there is no need to.
pub fn write(name: &str, look: &Look, textures: &mut Textures<'_>) -> Result<WrittenMaterial> {
    let (ir, to) = (&textures.import.ir, textures.to);
    let folder = ir.material_dirs.first().map_or("", String::as_str);
    let path = normalize(&format!("{folder}/{name}"));
    let mut out = WrittenMaterial::missing(name, &path);
    let lost = picture::lost(&textures.import.images, look);
    if !to.overwrite || lost {
        if let (_, Some((vmt, found))) = find_vmt(ir, name, to.sources) {
            (out.status, out.vmt) = (Status::Kept, vmt);
            out.location = Some(found.location);
            return Ok(out);
        }
    }
    if lost {
        // Written, the checker would hide the real one in the game.
        textures.warn(format!(
            "Material {name} was missing when the model was exported and still is: not written"
        ));
        return Ok(out);
    }
    match safe_join(to.out, &out.vmt) {
        Some(file) => {
            let text = vmt::text(look, paint(look, &path, textures)?)?;
            write_file(&file, text.as_bytes())?;
            out.status = Status::Written;
        }
        None => textures.warn(format!("Material {name:?} has a name no file can have")),
    }
    Ok(out)
}

impl WrittenMaterial {
    fn missing(name: &str, path: &str) -> Self {
        WrittenMaterial {
            name: name.to_owned(),
            status: Status::Missing,
            vmt: format!("materials/{path}.vmt"),
            location: None,
        }
    }
}

/// The base texture and the normal map, by the paths they had when the
/// model was exported, else named after the material at `path`.
fn paint(look: &Look, path: &str, textures: &mut Textures<'_>) -> Result<[Option<String>; 2]> {
    let known = look.recorded.clone().unwrap_or_default();
    let base = Paint {
        map: look.base,
        color: look.color,
        normal: false,
    };
    let base = textures.get(base, known.base.as_deref().unwrap_or(path))?;
    let Some(bump) = look.bump else {
        return Ok([base, None]);
    };
    let bump = Paint {
        map: Some(bump),
        color: [1.0; 4],
        normal: true,
    };
    let wanted = known.bump.unwrap_or_else(|| format!("{path}_normal"));
    Ok([base, textures.get(bump, &wanted)?])
}
