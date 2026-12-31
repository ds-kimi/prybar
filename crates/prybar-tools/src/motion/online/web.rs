use std::time::Duration;

use serde_json::Value;

use super::place::moved;
use super::Key;

const PATIENCE: Duration = Duration::from_secs(60);
const MAX_ANSWER: u64 = 1 << 20;
const MAX_CLIP: u64 = 16 << 20;
const MAX_HOPS: usize = 3;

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

    /// Fetches a clip. The key only goes to the service itself.
    pub fn file(&self, url: &str) -> Result<Vec<u8>, String> {
        let mut url = url.to_owned();
        for _ in 0..=MAX_HOPS {
            let own = self.allowed(&url)?;
            let mut ask = self.agent().get(&url);
            if own {
                ask = ask.header("Authorization", (self.auth)(&self.key));
            }
            // Not its own words: they may hold the address, which is a pass.
            let mut answer = ask.call().map_err(|_| "the clip could not be fetched")?;
            let status = answer.status().as_u16();
            if let Some(next) = moved(&answer) {
                url = if next.starts_with('/') {
                    format!("{}{next}", self.base)
                } else {
                    next
                };
                continue;
            }
            if status != 200 {
                return Err(format!("the clip could not be fetched: HTTP {status}"));
            }
            let read = answer.body_mut().with_config().limit(MAX_CLIP);
            return read
                .read_to_vec()
                .map_err(|_| "the clip broke off or is too long".into());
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
