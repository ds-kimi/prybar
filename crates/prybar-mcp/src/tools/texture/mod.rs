//! Textures and skins: encode images to VTF, read VTF headers, list,
//! extract, check and build skin textures.

mod prep;
mod skin;
mod skin_edit;
mod skin_prep;

use crate::guard;
use crate::params::{EncodeTextureArgs, TextureInfoArgs};
use crate::reply::{blocking, failure};
use crate::server::Prybar;
use prybar_service::texture;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use serde_json::{json, Value};
use std::path::Path;

#[tool_router(router = texture_router, vis = "pub(crate)")]
impl Prybar {
    #[tool(
        description = "Encode an image (png, tga, jpg, bmp) into a VTF texture, or change the flags of a VTF (input `.vtf`: pixels kept byte for byte). Pass `like` (the original VTF) when replacing a game texture so version, format, flags and mip count match it; sizes must be powers of two (higher resolution than the original is fine) or set `resize: pot`. Do not change alpha where the material uses it as a mask (see list_skins `alpha_role`). Returns size, format, version, flag names, mips and `notes` (for example alpha dropped by DXT1). Next: texture_info to check, render_model with `with` to look at it. Writing over an existing `out` needs `overwrite` and `confirm`.",
        annotations(
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn encode_texture(&self, Parameters(a): Parameters<EncodeTextureArgs>) -> CallToolResult {
        match encode(a) {
            Ok(work) => blocking(work).await,
            Err(e) => failure(&e),
        }
    }

    #[tool(
        description = "Read a VTF file's header without decoding it: width, height, format (DXT1, DXT5, BGRA8888...), version, flags (number and names), mip count, frames, faces, depth and file size. Animated, cubemap and volume files (frames, faces or depth above 1) can only be re-flagged by encode_texture, never re-encoded. To see the pixels use decode_texture.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn texture_info(&self, Parameters(a): Parameters<TextureInfoArgs>) -> CallToolResult {
        match guard::absolute("file", &a.file) {
            Ok(f) => blocking(move || texture::texture_info(&f)).await,
            Err(e) => failure(&e),
        }
    }
}

type Work = Box<dyn FnOnce() -> prybar_service::Result<Value> + Send>;

fn encode(a: EncodeTextureArgs) -> prybar_service::Result<Work> {
    let (input, out) = (
        guard::absolute("input", &a.input)?,
        guard::absolute("out", &a.out)?,
    );
    let like = guard::optional_absolute("like", a.like.as_deref())?;
    let s = prep::settings(&a)?;
    let vtf = input
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("vtf"));
    // Refused options first, or the user is asked to confirm for nothing.
    if vtf {
        s.flags_only(like.is_some())?;
    }
    guard::confirmed("overwrite", a.overwrite, a.confirm)?;
    Ok(Box::new(move || {
        run(&input, &out, like.as_deref(), &s, (vtf, a.overwrite))
    }))
}

fn run(
    input: &Path,
    out: &Path,
    like: Option<&Path>,
    s: &texture::EncodeSettings,
    (flags_only, overwrite): (bool, bool),
) -> prybar_service::Result<Value> {
    if flags_only {
        if out.exists() && !overwrite {
            let msg = format!(
                "{} exists; pass overwrite and confirm to replace it",
                out.display()
            );
            return Err(prybar_service::ServiceError::Usage(msg));
        }
        let r = texture::edit_vtf_flags(input, &s.flags, Some(out))?;
        return Ok(json!(r));
    }
    Ok(json!(texture::encode_file(input, out, like, s, overwrite)?))
}
