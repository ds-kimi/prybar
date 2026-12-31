use ureq::http::{Response, Uri};
use ureq::Body;

use super::web::Web;

impl Web {
    /// Whether `url` is the service itself; an error when it is a stranger.
    pub fn allowed(&self, url: &str) -> Result<bool, String> {
        let uri: Uri = url.parse().map_err(|_| "the clip has no proper address")?;
        let whole = format!(
            "{}://{}",
            uri.scheme_str().unwrap_or(""),
            uri.authority().map_or("", |a| a.as_str())
        );
        if whole == self.base {
            return Ok(true);
        }
        let known = self.files.iter().any(|h| whole == format!("https://{h}"));
        let host = uri.host().unwrap_or("nowhere");
        known.then_some(false).ok_or_else(|| {
            self.key.hide(&format!(
                "the clip is at {host}, which is not a place of this service: not fetched"
            ))
        })
    }
}

/// Where an answer sends on to.
pub fn moved(answer: &Response<Body>) -> Option<String> {
    let to = answer.headers().get("location")?.to_str().ok()?;
    answer.status().is_redirection().then(|| to.to_owned())
}
