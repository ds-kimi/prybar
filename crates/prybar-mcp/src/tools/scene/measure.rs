use crate::guard;
use crate::params::MeasureArgs;
use crate::reply::{blocking, failure};
use crate::server::Prybar;
use prybar_service::model::{self, MeasureOptions};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};

#[tool_router(router = measure_router, vis = "pub(crate)")]
impl Prybar {
    #[tool(
        description = "Positions of one model as exact numbers, in model units (Z up) and relative to the bone; writes nothing. `show` lists attachments, origin, bones, hitboxes, hull, eye or illum. `openings` finds round openings such as a muzzle: center, radius, depth; they are candidates, so confirm on a picture. `probes` says what surface is at a spot of an exact view, in the units of its ruler. `points` checks positions you have in mind: nearest surface, offset from the attachment of the same name, and a ready `$attachment` QC line. To place an attachment: 1. measure_model with `show: [\"attachments\"]` and `openings` set to the side the barrel points to; 2. render_model with `marks: [\"muzzle=x,y,z\"]`, `focus: \"muzzle\"`, a small `span`, `ruler: true`, `inline: true` to see the point from +x, -y, top and 3d; 3. correct it, then measure_model with `points` for the QC line.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn measure_model(&self, Parameters(a): Parameters<MeasureArgs>) -> CallToolResult {
        let model = match guard::model_arg("model", &a.model) {
            Ok(m) => m,
            Err(e) => return failure(&e),
        };
        let opts = MeasureOptions {
            show: a.show,
            points: a.points,
            probes: a.probes,
            openings: a.openings,
            focus: a.focus,
            bodygroups: a.bodygroups,
            lod: a.lod.unwrap_or(0),
            sequence: a.sequence,
            frame: a.frame.unwrap_or(0.0),
            no_includes: !a.with_includes,
        };
        blocking(move || model::measure(&model, &opts)).await
    }
}
