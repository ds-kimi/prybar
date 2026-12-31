use serde_json::{json, Value};

use super::{Uthana, MODEL, SITE};
use crate::motion::online::wait::Look;
use crate::motion::online::{id, passing, refused, turned_down, unsure};
use crate::motion::Ask;
use crate::ToolError;

const ORDER: &str = "mutation($prompt: String!, $model: String!, $length: Float) { create_text_to_motion_job(prompt: $prompt, model: $model, length: $length) { job { id status } } }";
const LOOK: &str = "query($id: String!) { job(job_id: $id) { id status result } }";

impl Uthana {
    pub(super) fn order(&self, ask: &Ask) -> Result<String, ToolError> {
        let v = json!({ "prompt": ask.prompt, "model": MODEL, "length": ask.seconds });
        let body = json!({ "query": ORDER, "variables": v });
        let answer = self.web.ask("/graphql", Some(&body));
        let (status, v) = answer.map_err(|e| unsure(SITE, &e))?;
        // Errors come with status 200 too.
        if let Some(why) = self.said(&v) {
            return Err(turned_down(SITE, status, &why));
        }
        match id(&v["data"]["create_text_to_motion_job"]["job"]["id"]) {
            Some(id) if status < 300 => Ok(id.to_owned()),
            _ if status < 300 => Err(unsure(SITE, "it gave no id")),
            _ => Err(turned_down(SITE, status, "it gave no reason")),
        }
    }

    pub(super) fn look(&self, job: &str) -> Look<String> {
        let body = json!({ "query": LOOK, "variables": { "id": job } });
        let (status, v) = match self.web.ask("/graphql", Some(&body)) {
            Ok(answer) => answer,
            Err(why) => return Look::Missed(why),
        };
        let (state, result) = (&v["data"]["job"]["status"], &v["data"]["job"]["result"]);
        match (state.as_str(), id(&result["result"]["id"])) {
            (Some("FINISHED"), Some(motion)) => Look::Done(motion.to_owned()),
            (Some("FINISHED"), None) => Look::Failed("it is done but names no clip".into()),
            (Some("FAILED"), _) => {
                let why = result["exc"].as_str().unwrap_or("it gave no reason");
                Look::Failed(self.web.key.hide(why))
            }
            (Some(_), _) => Look::Busy,
            (None, _) => {
                let why = refused(status, &self.said(&v).unwrap_or_default());
                match status == 200 || passing(status) {
                    true => Look::Missed(why),
                    false => Look::Failed(why),
                }
            }
        }
    }

    fn said(&self, v: &Value) -> Option<String> {
        let why = v["errors"][0]["message"].as_str()?;
        Some(self.web.key.hide(why))
    }
}
