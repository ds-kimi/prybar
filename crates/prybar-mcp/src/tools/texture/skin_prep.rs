//! Options of the skin tools from their arguments.

use crate::guard::confirmed;
use crate::params::{ApplySkinsArgs, ExtractSkinsArgs};
use prybar_service::skin::{ApplyMode, ApplyOptions, ExtractOptions, SkinOptions};
use prybar_service::{Result, ServiceError};

pub(super) fn extract(a: &ExtractSkinsArgs) -> Result<ExtractOptions> {
    confirmed("overwrite", a.overwrite, a.confirm)?;
    Ok(ExtractOptions {
        all_maps: a.all_maps,
        overwrite: a.overwrite,
        source: SkinOptions::default(),
    })
}

pub(super) fn apply(a: &ApplySkinsArgs) -> Result<ApplyOptions> {
    confirmed("force", a.force, a.confirm)?;
    let mode = match a.mode.as_deref().unwrap_or("replace") {
        "replace" => ApplyMode::Replace,
        "variant" => ApplyMode::Variant,
        o => {
            let msg = format!("mode: `{o}` is not valid, use replace or variant");
            return Err(ServiceError::Usage(msg));
        }
    };
    Ok(ApplyOptions {
        mode,
        suffix: a.suffix.clone(),
        force: a.force,
    })
}
