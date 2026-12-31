mod guides;
mod handler;

use rmcp::handler::server::router::tool::ToolRouter;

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
                + Self::import_router()
                + Self::render_router()
                + Self::measure_router()
                + Self::rig_router()
                + Self::animate_router()
                + Self::generate_router()
                + Self::deps_router()
                + Self::texture_router()
                + Self::skin_router()
                + Self::skin_edit_router()
                + Self::package_router()
                + Self::external_router()
                + Self::config_router()
                + Self::update_router()
                + Self::workshop_router()
                + Self::download_router()
                + Self::check_router(),
        }
    }
}

impl Default for Prybar {
    fn default() -> Self {
        Self::new()
    }
}
