use crate::qc::statement::Statement;
use crate::qc::token::Token;

/// The name of a `$sequence` and the animations or files it plays: the
/// first word after it, and any other that is an SMD or stands with it.
pub fn plays(s: &Statement) -> Option<(&str, Vec<&Token>)> {
    let name = s.words.first()?;
    let mut rest = s.words[1..].iter().filter(|w| !w.is("{") && !w.is("}"));
    let first = rest.next()?;
    // Options are bare words, whose own values may be quoted: only before
    // the first is a quoted name another animation of a blend. A bare name
    // there would be missed.
    let mut names = true;
    let also = rest.filter(|w| {
        let file = w.text.to_lowercase().ends_with(".smd");
        names &= file || w.quoted && w.beside(first);
        file || names
    });
    Some((&name.text, std::iter::once(first).chain(also).collect()))
}
