use std::time::Duration;

use serde_json::Value;

use super::place::{got, moved};
use super::wait::{wait, Look, Patience};
use super::Key;

const PATIENCE: Duration = Duration::from_secs(60);
const MAX_ANSWER: u64 = 1 << 20;
const MAX_HOPS: usize = 3;
const FETCHES: u32 = 20;

/// One service: where it is, and the key that goes there and nowhere else.
#[derive(Debug, Clone)]
pub struct Web {
    /// `https://host`, fixed in the program.
    pub base: String,
    /// Hosts that clips may come from, besides.
    pub files: &'static [&'static str],
    pub key: Key,
    /// The header made of the key.
    pub auth: fn(&Key) -> String,
}

impl Web {
    /// Asks `path`, with a body by POST: the status and what it said.
    pub fn ask(&self, path: &str, body: Option<&Value>) -> Result<(u16, Value), String> {
        let (url, agent, auth) = (
            format!("{}{path}", self.base),
            self.agent(),
            (self.auth)(&self.key),
        );
        let answer = match body {
            Some(body) => agent
                .post(&url)
                .header("Authorization", &auth)
                .header("Content-Type", "application/json")
                .send(body.to_string()),
            None => agent.get(&url).header("Authorization", &auth).call(),
        };
        let mut answer = answer.map_err(|e| self.key.hide(&e.to_string()))?;
        let read = answer.body_mut().with_config().limit(MAX_ANSWER);
        let read = read.read_to_vec();
        let read = read.map_err(|e| self.key.hide(&e.to_string()))?;
        // Some errors are pages for people; the status says enough.
        let said = serde_json::from_slice(&read).unwrap_or_default();
        Ok((answer.status().as_u16(), said))
    }

    /// Fetches a clip, more than once if need be: it is paid.
    pub fn clip(&self, url: &str, every: Duration, tell: &dyn Fn(&str)) -> Result<Vec<u8>, String> {
        let most = every * FETCHES;
        wait(Patience { every, most }, tell, || {
            self.file(url).unwrap_or_else(Look::Failed)
        })
    }

    /// One try. The key only goes to the service itself.
    fn file(&self, url: &str) -> Result<Look<Vec<u8>>, String> {
        let mut url = url.to_owned();
        for _ in 0..=MAX_HOPS {
            let mut ask = self.agent().get(&url);
            if self.allowed(&url)? {
                ask = ask.header("Authorization", (self.auth)(&self.key));
            }
            // Not its own words: they may hold the address, which is a pass.
            let Ok(answer) = ask.call() else {
                return Ok(Look::Missed("the clip could not be fetched".into()));
            };
            if let Some(next) = moved(&url, &answer) {
                url = next;
                continue;
            }
            return got(answer);
        }
        Err("the clip is sent on from place to place".into())
    }

    /// Follows nothing by itself, or the key could go along.
    fn agent(&self) -> ureq::Agent {
        ureq::Agent::config_builder()
            .timeout_global(Some(PATIENCE))
            .http_status_as_error(false)
            .max_redirects(0)
            .max_redirects_will_error(false)
            .https_only(self.base.starts_with("https://"))
            .user_agent("prybar")
            .build()
            .into()
    }
}
