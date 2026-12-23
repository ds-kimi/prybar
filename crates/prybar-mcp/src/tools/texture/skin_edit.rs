//! One work PNG changed without an image editor: replaced or reverted.

use super::guard::confirmed;
use crate::guard;
use crate::params::EditSkinFileArgs;
use crate::reply::{blocking, failure};
use crate::server::Prybar;
use prybar_service::skin::{self, EditReport, SkinOptions};
use prybar_service::{Result, ServiceError};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};

#[tool_router(router = skin_edit_router, vis = "pub(crate)")]
impl Prybar {
    #[tool(
        description = "Change one PNG of a skin work folder without an image editor. `action: replace` writes `image` (absolute path; png, tga, jpg, bmp or vtf, converted to PNG) in place of `file`; `action: revert` writes the extracted original again (found in the model's tree or the configured games), undoing every edit to that file. `file` is a work file as listed by extract_skins (`skin0/body.png`). Needs `confirm: true` because the file's current pixels are lost. Returns the file, its VTF target, size and `original` (true when it now matches the extract). Next: skin_status, then apply_skins.",
        annotations(
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn edit_skin_file(&self, Parameters(a): Parameters<EditSkinFileArgs>) -> CallToolResult {
        match prepare(a) {
            Ok(work) => blocking(work).await,
            Err(e) => failure(&e),
        }
    }
}

type Work = Box<dyn FnOnce() -> Result<EditReport> + Send>;

fn prepare(a: EditSkinFileArgs) -> Result<Work> {
    confirmed("edit_skin_file", true, a.confirm)?;
    let dir = guard::absolute("dir", &a.dir)?;
    let file = a.file;
    match (a.action.as_str(), a.image) {
        ("replace", Some(img)) => {
            let img = guard::absolute("image", &img)?;
            Ok(Box::new(move || skin::replace(&dir, &file, &img)))
        }
        ("replace", None) => Err(ServiceError::Usage(
            "image: replace needs the picture to use".into(),
        )),
        ("revert", _) => Ok(Box::new(move || {
            skin::revert(&dir, &file, &SkinOptions::default())
        })),
        (o, _) => Err(ServiceError::Usage(format!(
            "action: `{o}` is not valid, use replace or revert"
        ))),
    }
}
