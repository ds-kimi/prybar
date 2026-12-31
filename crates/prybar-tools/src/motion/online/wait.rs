use std::time::{Duration, Instant};

/// Answers that may fail in a row before it is given up. Asking how a job
/// goes costs nothing, unlike ordering it, which is never done twice.
const MISSES: usize = 5;

/// How one look at a job went.
pub enum Look<T> {
    Busy,
    /// No proper answer.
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
    let mut missed = 0;
    while start.elapsed() < p.most {
        std::thread::sleep(p.every);
        match look() {
            Look::Done(v) => return Ok(v),
            Look::Failed(why) => return Err(why),
            Look::Missed(why) if missed + 1 >= MISSES => return Err(why),
            Look::Missed(_) => missed += 1,
            Look::Busy => {
                missed = 0;
                tell(&format!("waiting, {} s", start.elapsed().as_secs()));
            }
        }
    }
    Err(format!("not done after {} s", p.most.as_secs()))
}
