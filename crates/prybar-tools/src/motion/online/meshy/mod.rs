mod job;

use std::time::Duration;

use super::wait::{wait, Patience};
use super::web::Web;
use super::{lost, Key};
use crate::motion::{Ask, Made, Provider};
use crate::ToolError;

const SITE: &str = "meshy.ai";
/// The only one: the other makes FBX files, and may not be used in the EU,
/// the UK and South Korea.
const MODE: &str = "swift";

/// Text to Motion of Meshy, API v2.
#[derive(Debug, Clone)]
pub struct Meshy {
    pub(super) web: Web,
    pub(super) patience: Patience,
}

impl Meshy {
    pub fn new(key: Key) -> Self {
        Meshy {
            web: Web {
                base: "https://api.meshy.ai".into(),
                files: &["assets.meshy.ai"],
                key,
                auth: Key::bearer,
            },
            patience: Patience {
                every: Duration::from_secs(5),
                most: Duration::from_secs(1200),
            },
        }
    }
}

impl Provider for Meshy {
    fn make(&self, ask: &Ask, tell: &dyn Fn(&str)) -> Result<Made, ToolError> {
        let job = self.order(ask)?;
        let tell = |m: &str| tell(&format!("{SITE} {job}: {m}"));
        let url = wait(self.patience, &tell, || self.look(&job));
        let bvh = url.and_then(|url| self.web.clip(&url, self.patience.every, &tell));
        Ok(Made {
            bvh: bvh.map_err(|why| lost(SITE, &job, &why))?,
            model: format!("meshy {MODE}"),
            unknown_words: Vec::new(),
        })
    }
}
