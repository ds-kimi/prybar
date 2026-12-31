use serde_json::{json, Value};

use super::{Meshy, MODE, SITE};
use crate::motion::online::wait::Look;
use crate::motion::online::{id, passing, refused, turned_down, unsure};
use crate::motion::Ask;
use crate::ToolError;

impl Meshy {
    pub(super) fn order(&self, ask: &Ask) -> Result<String, ToolError> {
        let body = json!({ "prompt": ask.prompt, "duration": ask.seconds, "mode": MODE });
        let answer = self.web.ask("/openapi/v2/text-to-motion", Some(&body));
        let (status, v) = answer.map_err(|e| unsure(SITE, &e))?;
        match id(&v["id"]) {
            Some(id) if status < 300 => Ok(id.to_owned()),
            _ if status < 300 => Err(unsure(SITE, "it gave no id")),
            _ => Err(turned_down(SITE, status, &self.said(&v))),
        }
    }

    pub(super) fn look(&self, job: &str) -> Look<String> {
        let (status, v) = match self.web.ask(&format!("/openapi/v2/tasks/{job}"), None) {
            Ok(answer) => answer,
            Err(why) => return Look::Missed(why),
        };
        let out = &v["output"];
        match v["status"].as_str() {
            _ if passing(status) => Look::Missed(refused(status, &self.said(&v))),
            _ if status != 200 => Look::Failed(refused(status, &self.said(&v))),
            Some("SUCCEEDED") if out["motion_format"] == "bvh" => {
                Look::Done(out["motion_url"].as_str().unwrap_or("").to_owned())
            }
            Some("SUCCEEDED") => Look::Failed("the clip is no BVH file".into()),
            Some("FAILED" | "CANCELED") => Look::Failed(self.said(&v["task_error"])),
            _ => Look::Busy,
        }
    }

    fn said(&self, v: &Value) -> String {
        self.web
            .key
            .hide(v["message"].as_str().unwrap_or("it gave no reason"))
    }
}
