use crate::WorkshopError;

/// Steam makes a new item before its content is sent. When the sending
/// fails the item stays, empty, so the error has to name it: a plain
/// retry would make a second one.
pub fn name_it(e: WorkshopError, created: Option<u64>) -> WorkshopError {
    match (e, created) {
        (WorkshopError::Steam(why), Some(id)) => WorkshopError::Steam(format!(
            "{why}; the new item {id} exists but is empty, publish again with item_id {id}"
        )),
        (e, _) => e,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_first_upload_names_the_new_item() {
        let failed = || WorkshopError::Steam("limit exceeded".into());
        let e = name_it(failed(), Some(42)).to_string();
        assert!(e.contains("limit exceeded") && e.contains("item_id 42"));
        assert_eq!(name_it(failed(), None).to_string(), failed().to_string());
    }
}
