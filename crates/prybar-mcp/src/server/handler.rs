//! The MCP handler: server info and instructions, tools from the router,
//! and the agent guides as resources.

use super::{guides, Prybar};
use rmcp::model::{
    Implementation, ListResourcesResult, PaginatedRequestParams, ReadResourceRequestParams,
    ReadResourceResponse, ServerCapabilities, ServerConfig,
};
use rmcp::service::RequestContext;
use rmcp::{tool_handler, ErrorData, RoleServer, ServerHandler};

const INSTRUCTIONS: &str = "Source engine modding tools. Decompile MDL models (versions 4 to 53) to QC/SMD/VTA/VRD, export them to glTF (.glb) with textures, skeleton, animations and morph targets, turn a glTF or .blend edited in Blender back into a studiomdl project and compile it (import_model), render a model to a PNG without a GPU (render_model, optionally returned inline so you can look at it; with `show`, `marks`, `ruler`, `views` and `focus` it marks attachments, bones, the origin or your own points on exact, numbered views), give positions as numbers and find muzzles and other round openings (measure_model), make or change an animation of anything with bones (describe_rig, then animate_model with a written spec, which returns a strip of pictures and checks; generate_motion makes body motions from a text prompt to start from), list every file a model needs and where it was found (model_deps) and bundle them into a folder, GMA or VPK (bundle_model), list/unpack/pack VPK and GMA packages, list/unpack APK and HFS, find a file by name in everything a configured game loads (find_files: use it first when you do not know which package holds a model or texture), compile with studiomdl, view with hlmv, publish to the Steam Workshop (list, search and inspect your items, check previews and BBCode descriptions), download Workshop items and collections into a folder (workshop_download), decode VTF textures to PNG and encode images to VTF (encode_texture, texture_info), reskin a model (list_skins, extract_skins, edit the PNGs or edit_skin_file, skin_status, apply_skins, then render_model or model_deps with `with` set to the built folder), read or change the desktop app's analytics choice. For Blender work, combine with a Blender MCP server if the client has one: export_model to GLB, import it in Blender through that server, and after edits export GLB and call import_model; read `prybar://guides/blender` first, also when there is no such server. Guides are resources: read `prybar://guides/skins` before any reskin or texture change, `prybar://guides/animate` before you make an animation, `prybar://guides/usecases` for recipes, `prybar://guides/errors` when a call fails (also `textures`, `troubleshooting`, `parity`, `reporting-bugs`). Every path must be absolute. A model inside a package is written `<absolute package path>:<inner path>`, e.g. `C:/game/pak01_dir.vpk:models/props/crate.mdl`. Results are JSON; failures carry `error`, `kind` and the CLI exit `code`. Publishing, changing privacy settings, motions from an online service and every `overwrite` or `force` need `confirm: true`: ask the user first. Configure games with games_list (detect=true) or config_set before compile_model or view_model. If prybar itself looks broken (wrong output, crash, internal error code 1), ask the user whether to open an issue on ds-kimi/prybar; file it with `gh issue create` only after a second explicit yes on the exact redacted text, never with game files.";

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Prybar {
    /// Written by hand so the instructions can carry the update notice from
    /// the cached check; `initialize` never waits on the network.
    fn get_info(&self) -> ServerConfig {
        let mut text = INSTRUCTIONS.to_string();
        if let Some(line) = crate::tools::update_notice() {
            text = format!("{text} {line}");
        }
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .build(),
        )
        .with_server_info(Implementation::new("prybar", env!("CARGO_PKG_VERSION")))
        .with_instructions(text)
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        Ok(ListResourcesResult::with_all_items(guides::list()))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        guides::read(&request.uri)
            .map(Into::into)
            .ok_or_else(|| ErrorData::resource_not_found(request.uri, None))
    }
}
