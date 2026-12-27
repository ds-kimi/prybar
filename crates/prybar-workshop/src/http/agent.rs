use std::time::Duration;

/// An https address never leads to a plain http one: a redirect could
/// otherwise send the request to a machine on the local network.
pub fn agent(url: &str) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .http_status_as_error(false)
        .https_only(url.starts_with("https://"))
        .user_agent(concat!(
            "Mozilla/5.0 (compatible; prybar/",
            env!("CARGO_PKG_VERSION"),
            ")"
        ))
        .build()
        .into()
}

#[cfg(test)]
mod tests {
    use super::agent;

    /// ureq checks every hop the same way, so asking for the http
    /// address directly stands for a redirect to it.
    #[test]
    fn https_never_continues_on_http() {
        let hop = |start: &str| agent(start).get("http://127.0.0.1:1/").call();
        let refused = |r| matches!(r, Err(ureq::Error::RequireHttpsOnly(_)));
        assert!(refused(hop("https://cdn.invalid/a.jpg")));
        assert!(!refused(hop("http://127.0.0.1:1/")));
    }
}
