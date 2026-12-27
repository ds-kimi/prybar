mod extract;
mod find;
mod plan;
mod swap;

pub use plan::{install_plan, Plan};

use crate::{Kind, UpdateError, Verified};

/// What an install did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Applied {
    /// Files replaced; the new version runs from the next start.
    Installed(String),
    /// Nothing replaced; show this command or link to the user.
    Manual(String),
}

/// Installs a verified archive following `plan`. Only a `Verified` value is
/// accepted, so an unchecked download can never be installed.
pub fn apply(verified: &Verified, kind: Kind, plan: &Plan) -> Result<Applied, UpdateError> {
    let target = match plan {
        Plan::Manual(hint) => return Ok(Applied::Manual(hint.clone())),
        Plan::Binary(p) | Plan::Bundle(p) => p,
    };
    // Unpack next to the target so the final step is a same-volume rename.
    let parent = target
        .parent()
        .ok_or_else(|| UpdateError::NotInstallable("no parent dir".into()))?;
    let stage = tempfile::Builder::new()
        .prefix(".prybar-update")
        .tempdir_in(parent)?;
    extract::extract(&verified.archive, stage.path())?;
    let new = find::find(stage.path(), kind.file_name())?;
    match plan {
        Plan::Bundle(app) => find::swap_dir(&new, app)?,
        _ => swap::replace_binary(&new, target)?,
    }
    Ok(Applied::Installed(verified.release.version.to_string()))
}
