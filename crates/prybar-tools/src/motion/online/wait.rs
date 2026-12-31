use std::time::{Duration, Instant};

/// How one look at a job went.
pub enum Look<T> {
    Busy,
    /// No proper answer: look again. That costs nothing, unlike ordering,
    /// which is never done twice.
    Missed(String),
    Failed(String),
    Done(T),
}

#[derive(Debug, Clone, Copy)]
pub struct Patience {
    pub every: Duration,
    pub most: Duration,
}

/// Looks until the job is done, failed, or has taken too long.
pub fn wait<T>(
    p: Patience,
    tell: &dyn Fn(&str),
    mut look: impl FnMut() -> Look<T>,
) -> Result<T, String> {
    let start = Instant::now();
    loop {
        let missed = match look() {
            Look::Done(v) => return Ok(v),
            Look::Failed(why) => return Err(why),
            Look::Missed(why) => Some(why),
            Look::Busy => None,
        };
        let past = start.elapsed().as_secs();
        if start.elapsed() >= p.most {
            return Err(missed.unwrap_or_else(|| format!("not done after {past} s")));
        }
        let why = missed.map_or(String::new(), |why| format!(", {why}"));
        tell(&format!("waiting, {past} s{why}"));
        std::thread::sleep(p.every);
    }
}

/// Says nothing about what was asked, so it may be asked again; for an order
/// it does not say either whether it was taken.
pub fn passing(status: u16) -> bool {
    matches!(status, 408 | 429 | 500..)
}
