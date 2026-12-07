use crate::cli::{FormatChoiceArg, TextureArgs};
use prybar_service::texture::{EncodeSettings, FlagEdit, FormatChoice};
use prybar_service::{Result, ServiceError};

pub fn settings(a: &TextureArgs) -> Result<EncodeSettings> {
    let resize_pot = match a.resize.as_deref() {
        None => false,
        Some("pot") => true,
        Some(o) => return Err(ServiceError::Usage(format!("--resize: `{o}` is not `pot`"))),
    };
    Ok(EncodeSettings {
        format: a.format.map(choice),
        version: a.version,
        mips: if a.no_mips { Some(1) } else { a.mips },
        normal: a.normal.then_some(true),
        flags: FlagEdit {
            set: a.flag.clone(),
            clear: a.clear_flag.clone(),
        },
        resize_pot,
    })
}

fn choice(f: FormatChoiceArg) -> FormatChoice {
    match f {
        FormatChoiceArg::Auto => FormatChoice::Auto,
        FormatChoiceArg::Lossless => FormatChoice::Lossless,
        FormatChoiceArg::Dxt1 => FormatChoice::Dxt1,
        FormatChoiceArg::Dxt5 => FormatChoice::Dxt5,
        FormatChoiceArg::Bgr888 => FormatChoice::Bgr888,
        FormatChoiceArg::Bgra8888 => FormatChoice::Bgra8888,
    }
}
