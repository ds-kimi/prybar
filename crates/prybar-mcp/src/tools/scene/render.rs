use super::job::{job, Job};
use crate::params::RenderArgs;
use crate::reply::{failure, reply};
use crate::server::Prybar;
use base64::Engine;
use prybar_service::model;
use prybar_service::ServiceError;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock};
use rmcp::{tool, tool_router};
use serde_json::json;

#[tool_router(router = render_router, vis = "pub(crate)")]
impl Prybar {
    #[tool(
        description = "Render one model to a PNG without a GPU or window (CPU renderer, same meshes, body groups, skins and textures as export_model). Missing materials or textures are drawn as the Source pink/black checker and listed in `report.missing` with the reason in `report.notes`, so you can see and read what is absent. Camera is auto-framed; `yaw` 0 is the front of an HL2 character. Pose with `sequence` and `frame` (a sequence the model lacks is looked for in its `$includemodel` files, where a player model keeps its animations, unless `with_includes` is false), pick `bodygroups` (`part=choice`), `skin` and `lod`, or set `grid` for a contact sheet of several angles. To see where things are, `show` marks attachments, origin, bones or hitboxes, `marks` your own points, `views` gives exact views without perspective, `ruler` a numbered unit grid on them, `focus` and `span` zoom in, `slice` cuts away what is in front to see inside, `plain` shows the shape of dark parts: `{\"show\": [\"attachments\", \"origin\"], \"ruler\": true}` is a good first look. A cross is a visible point, a hollow square one hidden behind the model; `report.markers` has the exact positions and `report.views[].across`/`up` the units along the edges, right at any scale the image is shown (measure_model takes them as probes). Pass `with` (the `out` of apply_skins) to preview built textures before packing: render before and after to compare. With `inline: true` the PNG also comes back as image content. Returns `file`, `bytes` and the `report` (size, triangles, views, bounds, materials with status, missing, notes).",
        annotations(
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn render_model(&self, Parameters(a): Parameters<RenderArgs>) -> CallToolResult {
        let inline = a.inline;
        let job = match job(&a) {
            Ok(j) => j,
            Err(e) => return failure(&e),
        };
        let done = tokio::task::spawn_blocking(move || run(job)).await;
        match done {
            Ok(Ok((value, png))) => with_image(value, inline.then_some(png)),
            Ok(Err(e)) => failure(&e),
            Err(e) => failure(&ServiceError::Tool(format!("tool task failed: {e}"))),
        }
    }
}

fn run(j: Job) -> prybar_service::Result<(serde_json::Value, Vec<u8>)> {
    let r = model::render(&j.model, &j.opts)?;
    let mut value = json!({ "bytes": r.png.len(), "report": r.report });
    if let Some(out) = &j.out {
        model::save_png(out, &r.png)?;
        value["file"] = json!(out);
    }
    Ok((value, r.png))
}

fn with_image(value: serde_json::Value, png: Option<Vec<u8>>) -> CallToolResult {
    let mut result = reply(Ok(value));
    if let Some(png) = png {
        let data = base64::engine::general_purpose::STANDARD.encode(png);
        result.content.push(ContentBlock::image(data, "image/png"));
    }
    result
}
