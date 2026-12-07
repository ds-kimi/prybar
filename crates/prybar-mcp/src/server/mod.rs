use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::model::{Implementation, ServerCapabilities, ServerConfig};
use rmcp::{tool_handler, ServerHandler};

/// Stateless: every tool reads its inputs from disk, so one instance can
/// serve concurrent calls.
#[derive(Debug, Clone)]
pub struct Prybar {
    tool_router: ToolRouter<Self>,
}

impl Prybar {
    pub fn new() -> Self {
        Self {
            tool_router: Self::model_router()
                + Self::export_router()
                + Self::render_router()
                + Self::deps_router()
                + Self::texture_router()
                + Self::skin_router()
                + Self::package_router()
                + Self::external_router()
                + Self::config_router()
                + Self::update_router()
                + Self::workshop_router()
                + Self::check_router(),
        }
    }
}

impl Default for Prybar {
    fn default() -> Self {
        Self::new()
    }
}

const INSTRUCTIONS: &str = "Source engine modding tools. Decompile MDL models (versions 4 to 53) to QC/SMD/VTA/VRD, export them to glTF (.glb) with textures, skeleton, animations and morph targets, render a model to a PNG without a GPU (render_model, optionally returned inline so you can look at it), list every file a model needs and where it was found (model_deps) and bundle them into a folder, GMA or VPK (bundle_model), list/unpack/pack VPK and GMA packages, list/unpack APK and HFS, compile with studiomdl, view with hlmv, publish to the Steam Workshop (list, search and inspect your items, check previews and BBCode descriptions), decode VTF textures to PNG and encode images to VTF (encode_texture, texture_info), reskin a model (list_skins, extract_skins, edit the PNGs, skin_status, apply_skins, then render_model or model_deps with `with` set to the built folder), read or change the desktop app's analytics choice. Every path must be absolute. A model inside a package is written `<absolute package path>:<inner path>`, e.g. `C:/game/pak01_dir.vpk:models/props/crate.mdl`. Results are JSON; failures carry `error`, `kind` and the CLI exit `code`. Write tools that publish or change settings need `confirm: true`: ask the user first. Configure games with games_list (detect=true) or config_set before compile_model or view_model. If prybar itself looks broken (wrong output, crash, internal error code 1), ask the user whether to open an issue on ds-kimi/prybar; file it with `gh issue create` only after a second explicit yes on the exact redacted text, never with game files.";

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Prybar {
    /// Written by hand so the instructions can carry the update notice from
    /// the cached check; `initialize` never waits on the network.
    fn get_info(&self) -> ServerConfig {
        let mut text = INSTRUCTIONS.to_string();
        if let Some(line) = crate::tools::update_notice() {
            text = format!("{text} {line}");
        }
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("prybar", env!("CARGO_PKG_VERSION")))
            .with_instructions(text)
    }
}
