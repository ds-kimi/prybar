//! Argument checks for the deps tools.

use crate::guard;
use crate::params::BundleArgs;
use prybar_service::deps::{self, BundleRequest, DepsOptions};
use prybar_service::ServiceError;

const MAX_INPUTS: usize = 64;

pub(super) fn inputs(items: &[String]) -> prybar_service::Result<Vec<String>> {
    if items.is_empty() || items.len() > MAX_INPUTS {
        return Err(ServiceError::Usage(format!(
            "inputs: expected 1 to {MAX_INPUTS} items"
        )));
    }
    let check = |(i, v): (usize, &String)| guard::model_arg(&format!("inputs[{i}]"), v);
    items.iter().enumerate().map(check).collect()
}

pub(super) fn options(
    game: &Option<String>,
    recursive: bool,
    with: Option<&str>,
) -> prybar_service::Result<DepsOptions> {
    let mut o = match game {
        Some(g) => deps::options_for_game(g, recursive)?,
        None => DepsOptions {
            with: None,
            recursive,
            game_dirs: None,
        },
    };
    o.with = guard::optional_absolute("with", with)?;
    Ok(o)
}

pub(super) fn request(a: &BundleArgs) -> prybar_service::Result<BundleRequest> {
    if a.overwrite && !a.confirm {
        return Err(ServiceError::Usage(
            "overwrite needs `confirm: true`; ask the user first".into(),
        ));
    }
    Ok(BundleRequest {
        models: inputs(&a.inputs)?,
        out: guard::absolute("out", &a.out)?,
        deps: options(&a.game, a.recursive, a.with.as_deref())?,
        skip_game: a.skip_game,
        overwrite: a.overwrite,
    })
}
