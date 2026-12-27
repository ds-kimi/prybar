//! `texture` and `skin`: the image side of the tool.

mod settings;
mod skin;

pub use skin::skin;

use super::{png_out, pretty};
use crate::cli::TextureArgs;
use crate::output::Output;
use prybar_service::texture;
use prybar_service::{Result, ServiceError};
use std::path::Path;

fn is_vtf(p: &Path) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case("vtf"))
}

/// The output extension picks the direction, so the same command reads
/// the same way in a script as in a human's shell.
pub fn texture(a: &TextureArgs, out: &Output) -> Result<u8> {
    let input = Path::new(&a.input);
    if a.info {
        out.emit(&texture::texture_info(input)?, pretty);
        return Ok(0);
    }
    let dest = a.out.as_deref().unwrap_or(input);
    if !is_vtf(dest) {
        png_out(dest)?;
    }
    match (&a.material, is_vtf(dest)) {
        (Some(m), false) => out.emit(
            &texture::export_material(&a.input, m, a.level, dest)?,
            pretty,
        ),
        (None, false) => out.emit(&texture::export_file(input, a.level, dest)?, pretty),
        (None, true) => to_vtf(a, input, dest, out)?,
        (Some(_), true) => {
            return Err(ServiceError::Usage(
                "--material decodes to a .png; encode the PNG afterwards".into(),
            ))
        }
    }
    Ok(0)
}

fn to_vtf(a: &TextureArgs, input: &Path, dest: &Path, out: &Output) -> Result<()> {
    let s = settings::settings(a)?;
    // Refused options first: asking for --overwrite only to refuse again
    // would cost a second try.
    if is_vtf(input) {
        s.flags_only(a.like.is_some())?;
    }
    if dest.exists() && !a.overwrite {
        let msg = format!("{} exists; pass --overwrite to replace it", dest.display());
        return Err(ServiceError::Usage(msg));
    }
    if is_vtf(input) {
        let edit = s.flags.clone();
        out.emit(&texture::edit_vtf_flags(input, &edit, Some(dest))?, pretty);
    } else {
        let r = texture::encode_file(input, dest, a.like.as_deref(), &s, a.overwrite)?;
        out.emit(&r, pretty);
    }
    Ok(())
}
