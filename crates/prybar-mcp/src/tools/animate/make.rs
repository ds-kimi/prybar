use super::prep::prepared;
use super::run::run;
use crate::image::pictured;
use crate::params::AnimateArgs;
use crate::reply::failure;
use crate::server::Prybar;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};

#[tool_router(router = animate_router, vis = "pub(crate)")]
impl Prybar {
    #[tool(
        description = "Make animations for a model from written specs: any model with bones, from a weapon reload to a door, a body or a rope. Tested recipes and traps: resource `prybar://guides/animate`. How to work: 1. describe_rig for bone names, axes and `follow`, and with `what: \"beats\"` for how the model's own sequences are timed; `what: \"format\"` for the spec. If what should move has no bone, add it with `bones` (describe_rig with `what: \"pieces\"` shows what there is). 2. Write a spec and call this without `out`: nothing is written, you get the picture (12 moments, one camera, time and events in each cell) and `problems`: every warning (such as a hand that cannot reach) and check (jumps, lost grips, sliding feet) as a line, empty when there is none. Read it before the picture, which rarely shows them. 3. Look at the picture and fix the spec; for a close-up set `preview`, e.g. `{\"strip\": 8, \"views\": [\"+x\"], \"focus\": \"<bone>\", \"span\": 20, \"plain\": true}`, `{\"trails\": [\"<bone>\"]}` for a path, `{\"views\": [\"eye\"]}` for a view model as the player sees it, `{\"strip\": 8, \"compare\": \"<sequence>\"}` beside an existing one. Repeat until the picture shows what was asked; a check may be meant (a door may leave the picture), then say so. 4. Call again with `out` for the studiomdl project (QC, SMD; with `lua`, an example that plays it in Garry's Mod), and `compile` with `game` for the MDL. Give all new sequences of a model in one call: a second project in the same `out` without them is refused. A rope in the hands or a weapon in the fist is a second model: `other` draws it in the same picture. Returns `problems`, `sequences` (`replaced`, `seconds`, `frames`, `warnings`, `checks`, `qc_lines`), `picture.report` (or `picture.error` when the model has nothing to draw), `notes`, and with `out` `project` (`qc`, `compile` with `status` and `errors`: a failed compile is not an error of the call). Errors name the place in the spec, e.g. `specs[0]: keys[2].bone: ...`.",
        annotations(
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn animate_model(&self, Parameters(a): Parameters<AnimateArgs>) -> CallToolResult {
        match prepared(&a) {
            Ok(work) => pictured(move || run(&work)).await,
            Err(e) => failure(&e),
        }
    }
}
