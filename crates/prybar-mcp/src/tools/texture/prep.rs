//! Argument checks for the texture and skin tools.

use crate::params::EncodeTextureArgs;
use prybar_service::texture::{EncodeSettings, FlagEdit, FormatChoice};
use prybar_service::{Result, ServiceError};

/// Overwriting something an agent did not make is the user's call.
pub(super) fn confirmed(what: &str, wanted: bool, confirm: bool) -> Result<()> {
    match wanted && !confirm {
        true => Err(ServiceError::Usage(format!(
            "{what} needs `confirm: true`; ask the user first"
        ))),
        false => Ok(()),
    }
}

fn format(name: &str) -> Result<FormatChoice> {
    Ok(match name {
        "auto" => FormatChoice::Auto,
        "lossless" => FormatChoice::Lossless,
        "dxt1" => FormatChoice::Dxt1,
        "dxt5" => FormatChoice::Dxt5,
        "bgr888" => FormatChoice::Bgr888,
        "bgra8888" => FormatChoice::Bgra8888,
        o => {
            let want = "auto, lossless, dxt1, dxt5, bgr888 or bgra8888";
            return Err(ServiceError::Usage(format!(
                "format: `{o}` is not valid, use {want}"
            )));
        }
    })
}

pub(super) fn settings(a: &EncodeTextureArgs) -> Result<EncodeSettings> {
    let resize_pot = match a.resize.as_deref() {
        None => false,
        Some("pot") => true,
        Some(o) => return Err(ServiceError::Usage(format!("resize: `{o}` is not `pot`"))),
    };
    Ok(EncodeSettings {
        format: a.format.as_deref().map(format).transpose()?,
        version: a.version,
        mips: a.mips,
        normal: a.normal.then_some(true),
        flags: FlagEdit {
            set: a.flags_set.clone(),
            clear: a.flags_clear.clone(),
        },
        resize_pot,
    })
}
