use std::sync::atomic::AtomicBool;

use crate::guard;
use crate::params::DownloadArgs;
use crate::reply::{blocking, failure};
use crate::server::Prybar;
use prybar_service::{tools, workshop};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};

#[tool_router(router = download_router, vis = "pub(crate)")]
impl Prybar {
    #[tool(
        description = "Download Steam Workshop items or whole collections (nested ones included) into a folder: each item is extracted from its GMA (legacy LZMA items too) into a new `<title>_<id>` folder, never over existing files. Steam fetches several items at once while finished ones are extracted. Up-to-date local copies are reused unless `force`. Needs a `workshop` build, Steam running and the game owned. Returns per-item `status` (ok, failed, not_found, cancelled), `path`, `files`, `case_collisions` and `error`, plus `collections` found. Large collections can take minutes.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            open_world_hint = true
        )
    )]
    async fn workshop_download(&self, Parameters(a): Parameters<DownloadArgs>) -> CallToolResult {
        let out = match guard::absolute("out", &a.out) {
            Ok(out) => out,
            Err(e) => return failure(&e),
        };
        blocking(move || {
            let app = tools::workshop_app_id(&a.game)?;
            let never = AtomicBool::new(false);
            let mut quiet = |_: &workshop::DownloadProgress| {};
            workshop::workshop_download(
                app, &a.items, &out, a.keep_gma, a.force, &mut quiet, &never,
            )
        })
        .await
    }
}
