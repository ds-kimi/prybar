use crate::ToolError;

/// What a refusal means for the user. `said` is the service's own reason.
pub fn refused(status: u16, said: &str) -> String {
    let what = match status {
        401 => "the key was refused",
        402 => "no credit, or a plan without this",
        403 => "not allowed: the prompt or the key",
        429 => "too many at once, or too fast",
        _ => return format!("HTTP {status}: {said}"),
    };
    format!("{what} (HTTP {status}): {said}")
}

/// A job that was ordered may be paid: say where it is.
pub fn lost(site: &str, job: &str, why: &str) -> ToolError {
    ToolError::Ordered(format!(
        "{why}. It was ordered as {job} and may be paid: look at {site} before you ask again"
    ))
}

/// No answer to an order says nothing about whether it was taken.
pub fn unsure(site: &str, why: &str) -> ToolError {
    ToolError::Ordered(format!(
        "no answer to the order ({why}). It may have been taken: look at {site} before you ask again"
    ))
}

/// An order that got an answer, but no job.
pub fn turned_down(site: &str, status: u16, said: &str) -> ToolError {
    let why = refused(status, said);
    match status {
        // From something in between, or after it was written down.
        408 | 500.. => unsure(site, &why),
        _ => ToolError::Motion(why),
    }
}
