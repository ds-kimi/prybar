mod prep;

use crate::params::ImportArgs;
use crate::reply::{blocking, failure};
use crate::server::Prybar;
use prybar_service::import::{self, ImportReport, ImportedModel};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use serde_json::{json, Value};

/// A folder can hold many models; the files are on disk anyway.
const SHOWN: usize = 50;

#[tool_router(router = import_router, vis = "pub(crate)")]
impl Prybar {
    #[tool(
        description = "Turn a model made or edited in Blender (`.glb`, `.gltf`, or `.blend` when Blender is installed) into an editable studiomdl project: QC, SMD (reference, LODs, physics, one per sequence), VTA flexes and `materials/` VMT + VTF. With `compile` and `game`, studiomdl builds the MDL too. Pass `like` (the MDL you exported from, or your QC) to keep what glTF cannot hold. Writes into `out`, plus the game folder when compiling (replacing a loose model of the same `modelname`). SMD, VTA and VTF files in `out` are written again each time. A QC in `out` edited by hand stops that model, and an edited VMT stays, unless `overwrite` with `confirm`. Returns counts and the first 50 results, each with `qc`, `modelname`, `warnings`, `fixes`, `notes`, `limits`, `materials` (`status`: written; kept = the game or your edit has it, so the file's version is not used; missing) and `compile` (`status`, `code`, `errors`, `warnings`, `mdl`, `log` path, `missing` files). A failed compile is not in `failures`: check `compile_failed` and `compile.status`.",
        annotations(
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn import_model(&self, Parameters(a): Parameters<ImportArgs>) -> CallToolResult {
        let opts = match prep::options(&a) {
            Ok(o) => o,
            Err(e) => return failure(&e),
        };
        let inputs = a.inputs;
        blocking(move || import::import(&inputs, &opts, &|_| {}).map(summary)).await
    }
}

fn uncompiled(m: &ImportedModel) -> bool {
    m.compile.as_ref().is_some_and(|c| c.item.code != 0)
}

fn summary(mut r: ImportReport) -> Value {
    let broken = r.models.iter().filter(|m| uncompiled(m)).count();
    let counts = [r.models.len(), r.failures.len(), r.warnings.len()];
    let truncated = counts.iter().any(|&n| n > SHOWN);
    // Failed compiles first so truncation never hides what needs fixing.
    r.models.sort_by_key(|m| !uncompiled(m));
    json!({
        "imported": counts[0],
        "failed": counts[1],
        "warned": counts[2],
        "compile_failed": broken,
        "truncated": truncated,
        "models": &r.models[..counts[0].min(SHOWN)],
        "failures": &r.failures[..counts[1].min(SHOWN)],
        "warnings": &r.warnings[..counts[2].min(SHOWN)],
    })
}
