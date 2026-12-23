use crate::guard;
use crate::params::ExportArgs;
use crate::reply::{blocking, failure};
use crate::server::Prybar;
use prybar_service::model::{self, ExportOptions, ExportReport};
use prybar_service::ServiceError;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use serde_json::{json, Value};

const MAX_INPUTS: usize = 64;
const SHOWN: usize = 50;

#[tool_router(router = export_router, vis = "pub(crate)")]
impl Prybar {
    #[tool(
        description = "Export models to glTF 2.0 for Blender, three.js or Windows 3D Viewer: meshes, skeleton and skin weights, body groups (nodes named `<body part>/<choice>`, default choice has extras.visible), embedded textures (VMT/VTF to PNG; missing ones are a pink/black checker and listed in `notes`), skins as KHR_materials_variants, sequences as animations (delta sequences only with `all_sequences`; sequences of `$includemodel` files such as a player model's m_anm/f_anm/z_anm are merged in, bones matched by name, unless `with_includes` is false), flexes as morph targets, attachments as empty nodes `attachment:<name>`, and with `physics` the collision model as a mesh named `collision`. `with` (the `out` of apply_skins) puts built textures first. Writes `<out>/<model path>/<name>.glb` (or `.gltf` + `.bin`); existing files are overwritten. Inputs work as in decompile_model (file, folder, wildcard, `<package>:<path>`); one bad model does not stop the others. Returns counts, the first 50 results with `file`, `bytes`, `included` and `notes`, failures and warnings.",
        annotations(
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn export_model(&self, Parameters(a): Parameters<ExportArgs>) -> CallToolResult {
        let opts = match options(&a) {
            Ok(o) => o,
            Err(e) => return failure(&e),
        };
        let inputs = a.inputs;
        blocking(move || model::export(&inputs, &opts, &|_| {}).map(summary)).await
    }
}

fn options(a: &ExportArgs) -> prybar_service::Result<ExportOptions> {
    if a.inputs.is_empty() || a.inputs.len() > MAX_INPUTS {
        return Err(ServiceError::Usage(format!(
            "inputs: expected 1 to {MAX_INPUTS} items"
        )));
    }
    for (i, input) in a.inputs.iter().enumerate() {
        guard::model_arg(&format!("inputs[{i}]"), input)?;
    }
    let (format, units) = a.format_and_units()?;
    Ok(ExportOptions {
        with: guard::optional_absolute("with", a.with.as_deref())?,
        out: guard::absolute("out", &a.out)?,
        recursive: a.recursive,
        flat: a.flat,
        format,
        gltf: model::GltfOptions {
            units,
            lods: a.lods,
            no_animations: !a.animations,
            all_sequences: a.all_sequences,
            physics: a.physics,
            ..Default::default()
        },
        no_includes: !a.with_includes,
        cancel: None,
    })
}

fn summary(r: ExportReport) -> Value {
    let counts = [r.models.len(), r.failures.len(), r.warnings.len()];
    let truncated = counts.iter().any(|&n| n > SHOWN);
    json!({
        "exported": r.models.len(),
        "failed": r.failures.len(),
        "warned": r.warnings.len(),
        "truncated": truncated,
        "models": &r.models[..r.models.len().min(SHOWN)],
        "failures": &r.failures[..r.failures.len().min(SHOWN)],
        "warnings": &r.warnings[..r.warnings.len().min(SHOWN)],
    })
}
