use crate::{Result, ServiceError};

const MOST: usize = 40;

/// A given name becomes a file and a sequence.
pub fn check(name: Option<&str>) -> Result<()> {
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '_';
    match name {
        Some(n) if n.is_empty() || n.len() > MOST || !n.chars().all(plain) => {
            let why = format!("name: expected 1 to {MOST} of a-z, 0-9 and _");
            Err(ServiceError::Usage(why))
        }
        _ => Ok(()),
    }
}

/// The words of a prompt as a name, without those that say nothing.
pub fn of(prompt: &str) -> String {
    let words = prompt
        .split(|c: char| !c.is_ascii_alphanumeric())
        .map(str::to_ascii_lowercase)
        .filter(|w| !w.is_empty() && !["a", "an", "the", "person", "with"].contains(&&**w));
    let mut out = String::new();
    for w in words {
        if out.len() + w.len() + 1 > MOST {
            break;
        }
        if !out.is_empty() {
            out.push('_');
        }
        out += &w;
    }
    match out.is_empty() {
        true => "motion".into(),
        false => out,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_prompt_is_a_name() {
        let name = super::of("A person waves, with the RIGHT hand!");
        assert_eq!(name, "waves_right_hand");
        assert_eq!(super::of("élan / ../.."), "lan");
        assert_eq!(super::of("../.."), "motion");
        super::check(Some(&super::of(&"many words ".repeat(30)))).unwrap();
        assert!(super::check(Some("../x")).is_err());
    }
}
