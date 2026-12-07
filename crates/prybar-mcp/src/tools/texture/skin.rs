use super::skin_prep as prep;
use crate::guard;
use crate::params::{ApplySkinsArgs, ExtractSkinsArgs, ListSkinsArgs, SkinStatusArgs};
use crate::reply::{blocking, failure};
use crate::server::Prybar;
use prybar_service::skin::{self, SkinOptions};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};

#[tool_router(router = skin_router, vis = "pub(crate)")]
impl Prybar {
    #[tool(
        description = "Look at a model's skins before changing them (guide: resource `prybar://guides/skins`). `families[n]` is skin n (skin 0 is the default, \"the second skin\" is 1): for each material slot, the material index it draws; only the slots in `used_slots` are drawn, the other columns are unused. Per material: and per material its VMT and where it was found, every texture it names with size, format, version, flags and mips, which body groups and meshes use it, and `alpha_role` (`none`: alpha is free, `transparency`, `alphatest`, `envmap_mask`, `phong_mask`, `selfillum_mask`, `unknown`: do not paint over the alpha channel unless that is the point). A material's `families` says which skins draw it. Reads only. Next: render_model with `skin` for a before image, then extract_skins.",
        annotations(read_only_hint = true, idempotent_hint = true, open_world_hint = false)
    )]
    async fn list_skins(&self, Parameters(a): Parameters<ListSkinsArgs>) -> CallToolResult {
        match guard::model_arg("model", &a.model) {
            Ok(m) => blocking(move || skin::report(&m, &SkinOptions::default())).await,
            Err(e) => failure(&e),
        }
    }

    #[tool(
        description = "Write a model's textures as PNG into a work folder: `skin<n>/<Material>.png` per skin family (the result lists each family's `files` to edit), with a `<name>_uv.png` wireframe template per material at the same size (transparent: paint on a layer above it, then delete the layer) and `skin.json` that remembers each file's VMT, VTF target and original format, flags and hash. Edit the PNGs of the requested family in place with any editor or script (same file name, keep the size or a higher power of two, keep the alpha channel; never edit `_uv.png`), then call skin_status and apply_skins. A texture shared by several skins is written once. Cubemap, animated and volume textures are not extracted. `all_maps` adds bump maps and masks. Existing PNGs in `out` are kept unless `overwrite` and `confirm`.",
        annotations(
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn extract_skins(&self, Parameters(a): Parameters<ExtractSkinsArgs>) -> CallToolResult {
        let run = prep::extract(&a).and_then(|o| Ok((o, guard::absolute("out", &a.out)?)));
        let model = guard::model_arg("model", &a.model);
        match (run, model) {
            (Ok((o, out)), Ok(m)) => blocking(move || skin::extract(&m, &out, &o)).await,
            (Err(e), _) | (_, Err(e)) => failure(&e),
        }
    }

    #[tool(
        description = "Which PNGs of a work folder changed since extract_skins, with `problems` per file: errors (size not a power of two, unreadable) block building that file, warnings (aspect ratio changed, alpha changed where `alpha_role` is not `none`) do not. `ok` is false when apply_skins would skip a changed file. `missing` lists work files that were deleted. Reads only. Next: apply_skins.",
        annotations(read_only_hint = true, idempotent_hint = true, open_world_hint = false)
    )]
    async fn skin_status(&self, Parameters(a): Parameters<SkinStatusArgs>) -> CallToolResult {
        match guard::absolute("dir", &a.dir) {
            Ok(d) => blocking(move || skin::status(&d)).await,
            Err(e) => failure(&e),
        }
    }

    #[tool(
        description = "Build the changed PNGs of a work folder into VTF (encoded like the original: version, format, flags, mips) and VMT files under `<out>/materials/...`. Mode `replace` keeps the original paths so the folder overrides the stock files when mounted as an addon; `variant` writes `<material>_<suffix>` files, leaves originals alone and returns `qc` lines (`$texturegroup`) plus `how_to_use`. Files that fail are listed in `skipped`; nothing is written when a target exists that this tool did not make, unless `force` and `confirm`. Never writes into a package. Next: render_model or model_deps with `with` set to `out`, then bundle_model or pack_package.",
        annotations(
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn apply_skins(&self, Parameters(a): Parameters<ApplySkinsArgs>) -> CallToolResult {
        let run = prep::apply(&a).and_then(|o| {
            Ok((
                o,
                guard::absolute("dir", &a.dir)?,
                guard::absolute("out", &a.out)?,
            ))
        });
        match run {
            Ok((o, dir, out)) => blocking(move || skin::apply(&dir, &out, &o)).await,
            Err(e) => failure(&e),
        }
    }
}
