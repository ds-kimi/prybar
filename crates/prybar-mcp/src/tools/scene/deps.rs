use super::prep::{inputs, options, request};
use crate::params::{BundleArgs, DepsArgs};
use crate::reply::{blocking, failure};
use crate::server::Prybar;
use prybar_service::deps;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};

#[tool_router(router = deps_router, vis = "pub(crate)")]
impl Prybar {
    #[tool(
        description = "List every file a model needs in game and where each was found. Walks the companions (.vvd, .vtx, .phy, .ani), every material under each $cdmaterials folder, VMT include/patch chains and all texture parameters, $includemodel files (recursively) and sounds played by animation events (sound script names are listed as kind `sound_script`, origin `not_a_file`). Each file has `kind`, game `path`, `origin` (`loose`, `package`, `game_folder`, `game_vpk`, `missing`, `not_a_file`), `found_in` and `required_by`. `missing` lists the paths no root holds; `searched` lists every folder and package tried. Inputs work as in decompile_model; one unreadable model goes to `failures`. With `with` (e.g. the `out` of apply_skins) files in that folder are found first and listed with origin `override`. Reads only.",
        annotations(read_only_hint = true, idempotent_hint = true, open_world_hint = false)
    )]
    async fn model_deps(&self, Parameters(a): Parameters<DepsArgs>) -> CallToolResult {
        let prepared = inputs(&a.inputs)
            .and_then(|i| Ok((i, options(&a.game, a.recursive, a.with.as_deref())?)));
        match prepared {
            Ok((inputs, opts)) => blocking(move || deps::deps(&inputs, &opts)).await,
            Err(e) => failure(&e),
        }
    }

    #[tool(
        description = "Copy a model and exactly the files model_deps finds into a folder in game layout, or pack them into a `.gma` (generated addon.json, gmod whitelist applied: rejected files are listed in `skipped`) or a `.vpk`, chosen by the extension of `out`. Returns `files` written, `skipped` with reasons, `missing` (files the models need that nobody holds: the bundle lacks them, tell the user) and `failures`. An existing `out` is refused unless `overwrite` and `confirm` are both true; a folder is merged into, never cleared.",
        annotations(
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn bundle_model(&self, Parameters(a): Parameters<BundleArgs>) -> CallToolResult {
        match request(&a) {
            Ok(req) => blocking(move || deps::bundle(&req)).await,
            Err(e) => failure(&e),
        }
    }
}
