use prybar_service::{Result, ServiceError};

/// Overwriting something an agent did not make is the user's call.
pub fn confirmed(what: &str, wanted: bool, confirm: bool) -> Result<()> {
    match wanted && !confirm {
        true => Err(ServiceError::Usage(format!(
            "{what} needs `confirm: true`; ask the user first"
        ))),
        false => Ok(()),
    }
}
