use ureq::http::{Response, Uri};
use ureq::Body;

use super::wait::{passing, Look};
use super::web::Web;

const MAX_CLIP: u64 = 16 << 20;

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

/// Where an answer from `url` sends on to.
pub fn moved(url: &str, answer: &Response<Body>) -> Option<String> {
    let to = answer.headers().get("location")?.to_str().ok()?;
    answer.status().is_redirection().then(|| join(url, to))
}

/// The address `to` as `url` means it.
pub fn join(url: &str, to: &str) -> String {
    let path = url.find("://").map_or(0, |i| i + 3);
    let host = url[path..]
        .find(['/', '?', '#'])
        .map_or(url.len(), |i| path + i);
    let bare = &url[..url.find(['?', '#']).unwrap_or(url.len())];
    if to
        .split(['/', '?', '#'])
        .next()
        .is_some_and(|s| s.ends_with(':'))
    {
        to.to_owned()
    } else if to.starts_with("//") {
        format!("{}{to}", &url[..path.saturating_sub(2)])
    } else if to.starts_with('/') {
        format!("{}{to}", &url[..host])
    } else {
        let folder = bare.rfind('/').filter(|i| *i >= host).unwrap_or(host);
        format!("{}/{to}", &url[..folder])
    }
}

/// The clip in an answer.
pub fn got(mut answer: Response<Body>) -> Result<Look<Vec<u8>>, String> {
    let status = answer.status().as_u16();
    let why = format!("the clip could not be fetched: HTTP {status}");
    if status != 200 {
        return if passing(status) {
            Ok(Look::Missed(why))
        } else {
            Err(why)
        };
    }
    let read = answer
        .body_mut()
        .with_config()
        .limit(MAX_CLIP)
        .read_to_vec();
    let broken = |_| Look::Missed("the clip broke off or is too long".into());
    Ok(read.map_or_else(broken, Look::Done))
}
