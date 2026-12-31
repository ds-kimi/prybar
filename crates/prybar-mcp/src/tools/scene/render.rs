use super::job::{job, Job};
use crate::image::pictured;
use crate::params::RenderArgs;
use crate::reply::failure;
use crate::server::Prybar;
use prybar_service::model;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use serde_json::json;

#[tool_router(router = render_router, vis = "pub(crate)")]
impl Prybar {
    #[tool(
        description = "Render one model to a PNG without a GPU or window (CPU renderer, same meshes, body groups, skins and textures as export_model). Missing materials or textures are drawn as the Source pink/black checker and listed in `report.missing` with the reason in `report.notes`, so you can see and read what is absent. Camera is auto-framed; `yaw` 0 is the front of an HL2 character. Pose with `sequence` and `frame` (a sequence the model lacks is looked for in its `$includemodel` files, where a player model keeps its animations, unless `with_includes` is false), pick `bodygroups` (`part=choice`), `skin` and `lod`, or set `grid` for a contact sheet of several angles. To see where things are, `show` marks attachments, origin, bones or hitboxes, `marks` your own points, `views` gives exact views without perspective, `ruler` a numbered unit grid on them, `focus` and `span` zoom in, `slice` cuts away what is in front to see inside, `plain` shows the shape of dark parts: `{\"show\": [\"attachments\", \"origin\"], \"ruler\": true}` is a good first look. A cross is a visible point, a hollow square one hidden behind the model; `report.markers` has the exact positions and `report.views[].across`/`up` the units along the edges, right at any scale the image is shown (measure_model takes them as probes). To see a `sequence` move, `strip: 12` shows 12 moments in one picture, `trails` the path of a bone, `compare` another sequence above it, `gif` writes an animated file for people. Pass `with` (the `out` of apply_skins) to preview built textures before packing: render before and after to compare. With `inline: true` the PNG also comes back as image content. Returns `file`, `bytes` and the `report` (size, triangles, views, bounds, materials with status, missing, notes).",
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
        pictured(move || run(job).map(|(value, png)| (value, inline.then_some(png)))).await
    }
}

fn run(j: Job) -> prybar_service::Result<(serde_json::Value, Vec<u8>)> {
    let r = model::render(&j.model, &j.opts)?;
    let mut value = json!({ "bytes": r.png.len(), "report": r.report });
    if let Some(out) = &j.out {
        model::save_png(out, &r.png)?;
        value["file"] = json!(out);
    }
    if let Some((file, bytes)) = j.opts.motion.gif.as_ref().zip(r.gif) {
        model::save_png(file, &bytes)?;
        value["gif"] = json!(file);
    }
    Ok((value, r.png))
}
