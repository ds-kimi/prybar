use crate::Error;

/// Refuses more animations than a sequence can name: it does so by a 16
/// bit number.
pub fn room(theirs: usize, file: usize) -> Result<(), Error> {
    match i16::try_from(theirs.saturating_add(file)) {
        Ok(_) => Ok(()),
        Err(_) => Err(Error::Limit(format!(
            "The --like model has {theirs} animations, more than a model can hold"
        ))),
    }
}

/// Sequence names are the same in any case.
pub fn lower(name: &str) -> String {
    name.to_ascii_lowercase()
}
