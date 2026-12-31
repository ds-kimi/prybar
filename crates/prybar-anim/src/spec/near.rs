use crate::MAX_NAME;

/// ` Did you mean "x"?` for the known word closest to `wrong`, or the
/// words themselves when none is close and they are few.
pub fn hint<'a>(wrong: &str, known: impl IntoIterator<Item = &'a str>) -> String {
    let known: Vec<&str> = known.into_iter().collect();
    let low = wrong.to_ascii_lowercase();
    let far = |k: &&str| strsim::damerau_levenshtein(&low, &k.to_ascii_lowercase());
    let fits = |k: &&&str| k.len() <= MAX_NAME && wrong.len() <= MAX_NAME;
    let best = known.iter().filter(fits).min_by_key(|k| far(k));
    match best {
        Some(k) if far(k) <= (wrong.chars().count() / 2).max(1) => format!(" Did you mean {k:?}?"),
        _ if known.is_empty() || known.len() > 12 => String::new(),
        _ => format!(" There are: {}.", known.join(", ")),
    }
}

/// serde's message, which lists the fields there are, with the nearest.
pub fn explain(e: &serde_json::Error) -> String {
    let text = e.to_string();
    let words: Vec<&str> = text.split('`').skip(1).step_by(2).collect();
    match words.split_first() {
        Some((wrong, known)) if text.starts_with("unknown ") => {
            let hint = hint(wrong, known.iter().copied());
            let hint = if hint.starts_with(" Did") { &hint } else { "" };
            format!("{text}.{hint}")
        }
        _ => text,
    }
}
