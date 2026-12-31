mod job;

use std::time::Duration;

use super::wait::{wait, Patience};
use super::web::Web;
use super::{lost, Key};
use crate::motion::{Ask, Made, Provider};
use crate::ToolError;

const SITE: &str = "uthana.com";
const MODEL: &str = "text-to-motion-3.0";
/// Their own figure, "Tar": the clip comes in its size.
const BODY: &str = "cXi2eAP19XwQ";

/// Text to Motion 3.0 of Uthana.
#[derive(Debug, Clone)]
pub struct Uthana {
    pub(super) web: Web,
    pub(super) patience: Patience,
}

impl Uthana {
    pub fn new(key: Key) -> Self {
        Uthana {
            web: Web {
                base: "https://uthana.com".into(),
                files: &[],
                key,
                auth: Key::basic,
            },
            // They say that a job may take half an hour when they are busy.
            patience: Patience {
                every: Duration::from_secs(5),
                most: Duration::from_secs(1920),
            },
        }
    }
}

impl Provider for Uthana {
    fn make(&self, ask: &Ask, tell: &dyn Fn(&str)) -> Result<Made, ToolError> {
        let job = self.order(ask)?;
        let tell = |m: &str| tell(&format!("{SITE} {job}: {m}"));
        let motion = wait(self.patience, &tell, || self.look(&job));
        let bvh = motion.and_then(|m| {
            let path = format!("/motion/file/motion_viewer/{BODY}/{m}/bvh/motion.bvh?fps=30");
            let url = format!("{}{path}", self.web.base);
            self.web.clip(&url, self.patience.every, &tell)
        });
        Ok(Made {
            bvh: bvh.map_err(|why| lost(SITE, &job, &why))?,
            model: format!("uthana {MODEL}"),
            unknown_words: Vec::new(),
        })
    }
}
