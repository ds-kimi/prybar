use crate::qc::statement::Statement;
use crate::qc::token::Token;

/// The name of a `$sequence` and the animations or files it plays: the
/// first word after it, and any other that is an SMD or stands with it.
pub fn plays(s: &Statement) -> Option<(&str, Vec<&Token>)> {
    let name = s.words.first()?;
    let mut rest = s.words[1..].iter().filter(|w| !w.is("{") && !w.is("}"));
    let first = rest.next()?;
    // Options are bare words; a grid of animations is quoted or on lines
    // of its own, and only a bare name there would be missed.
    let also = |w: &&Token| w.text.to_lowercase().ends_with(".smd") || w.quoted && w.beside(first);
    let also = rest.filter(also);
    Some((&name.text, std::iter::once(first).chain(also).collect()))
}
