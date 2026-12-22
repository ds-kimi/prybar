use prybar_import::{Look, Origin};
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
    if (!to.overwrite || lost) && kept(&mut out, look, textures)? {
        return Ok(out);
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

/// Uses the game's material when there is one. A copy of a material the
/// game has becomes a copy of its VMT, which holds more than glTF does.
fn kept(out: &mut WrittenMaterial, look: &Look, textures: &mut Textures<'_>) -> Result<bool> {
    let (ir, to) = (&textures.import.ir, textures.to);
    if let (_, Some((vmt, found))) = find_vmt(ir, &out.name, to.sources) {
        // Without the record every name of an export would look new.
        if look.recorded.is_none() && textures.import.origin != Origin::Named {
            textures.warn(format!(
                "Material {} is already in the game ({}), which is used instead of the one in \
                 the file: rename it, or overwrite, to use yours",
                out.name, found.location
            ));
        }
        (out.status, out.vmt) = (Status::Kept, vmt);
        out.location = Some(found.location);
        return Ok(true);
    }
    let original = look.copy_of.as_deref();
    let found = original.and_then(|name| find_vmt(ir, name, to.sources).1);
    let file = safe_join(to.out, &out.vmt);
    let (Some((_, found)), Some(file)) = (found, file) else {
        return Ok(false);
    };
    write_file(&file, &found.bytes)?;
    out.status = Status::Written;
    out.location = Some(found.location);
    Ok(true)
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
        normal: None,
    };
    let base = textures.get(base, known.base.as_deref().unwrap_or(path))?;
    let Some(bump) = look.bump else {
        return Ok([base, None]);
    };
    let bump = Paint {
        map: Some(bump),
        color: [1.0; 4],
        normal: Some(look.bump_strength),
    };
    let wanted = known.bump.unwrap_or_else(|| format!("{path}_normal"));
    Ok([base, textures.get(bump, &wanted)?])
}
