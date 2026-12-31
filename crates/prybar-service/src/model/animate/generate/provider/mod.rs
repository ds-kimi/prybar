mod offer;
mod slip;

pub use offer::agreed;
pub use slip::order;

use crate::{Result, ServiceError};
use prybar_tools::motion::{Key, Kimodo, Meshy, Provider as Maker, Uthana};
use serde::Serialize;

/// Where the keys of the user are; never an argument or a file of ours.
pub const UTHANA: &str = "UTHANA_API_KEY";
pub const MESHY: &str = "MESHY_API_KEY";

/// Who makes the clips.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    /// SprongMotion, on this machine.
    #[default]
    Local,
    /// A kimodo.cpp the user built, on this machine.
    Kimodo,
    /// A service, for the user's own key and money.
    Uthana,
    Meshy,
}

/// What a provider can do.
pub struct Facts {
    pub least: f64,
    pub most: f64,
    pub step: Option<f64>,
    pub usual: f64,
    pub letters: usize,
    /// How many clips when nobody says.
    pub clips: u32,
}

impl std::str::FromStr for Provider {
    type Err = ServiceError;

    fn from_str(s: &str) -> Result<Self> {
        match s {
            "local" => Ok(Self::Local),
            "kimodo" => Ok(Self::Kimodo),
            "uthana" => Ok(Self::Uthana),
            "meshy" => Ok(Self::Meshy),
            _ => Err(ServiceError::Usage(
                "provider: expected local, kimodo, uthana or meshy".into(),
            )),
        }
    }
}

impl Provider {
    pub fn facts(self) -> Facts {
        let (least, usual, step, letters, clips) = match self {
            Self::Local => (0.5, 3.0, None, 1000, 4),
            Self::Kimodo => (1.0, 3.0, None, 1000, 1),
            Self::Uthana => (4.0, 4.0, None, 1000, 1),
            Self::Meshy => (2.0, 3.0, Some(0.5), 400, 1),
        };
        Facts {
            least,
            most: 10.0,
            step,
            usual,
            letters,
            clips,
        }
    }

    /// Ready to be asked, or what is missing. Asks nobody yet.
    pub fn open(self) -> Result<Box<dyn Maker>> {
        let key = |name| Key::from_env(name).map_err(crate::tools::tool_error);
        Ok(match self {
            Self::Local => Box::new(super::setup::needed()?),
            Self::Kimodo => Box::new(Kimodo::new().map_err(crate::tools::tool_error)?),
            Self::Uthana => Box::new(Uthana::new(key(UTHANA)?)),
            Self::Meshy => Box::new(Meshy::new(key(MESHY)?)),
        })
    }
}
