use std::collections::HashMap;

use super::rates::named;
use super::{Ref, What};
use crate::qc::load::Statement;
use crate::qc::token::Token;

/// Who plays an animation first: `false` for a sequence that has only
/// that one, which shows it better than a blend; and its name.
type Players = HashMap<String, Vec<(bool, String)>>;

/// The files of `$animation` and `$sequence`.
pub fn refs(all: &[Statement]) -> Vec<Ref> {
    let animations = named(all, "$animation");
    let mut players = Players::new();
    let mut out = Vec::new();
    let sequences = all.iter().filter(|s| s.command == "$sequence");
    for (s, (name, plays)) in sequences.filter_map(|s| Some((s, plays(s)?))) {
        let blend = plays.len() > 1;
        for (i, word) in plays.into_iter().enumerate() {
            let known = word.text.to_lowercase();
            let shown = (i == 0).then(|| name.to_owned());
            if !animations.contains_key(&known) {
                out.push(motion(shown.into_iter().collect(), s, word));
            } else if let Some(name) = shown {
                players.entry(known).or_default().push((blend, name));
            }
        }
    }
    out.extend(files(all, players));
    out
}

/// The files of `$animation`.
fn files(all: &[Statement], mut players: Players) -> Vec<Ref> {
    let mut out = Vec::new();
    for s in all.iter().filter(|s| s.command == "$animation") {
        if let [name, file, ..] = &s.words[..] {
            let list = players.remove(&name.text.to_lowercase());
            let mut list = list.unwrap_or_default();
            list.sort_by_key(|(blend, _)| *blend);
            let of = std::iter::once(name.text.clone());
            let of = of.chain(list.into_iter().map(|p| p.1));
            out.push(motion(of.collect(), s, file));
        }
    }
    out
}

fn motion(of: Vec<String>, s: &Statement, file: &Token) -> Ref {
    let layer = s.words.iter().any(|w| w.is("delta") || w.is("predelta"));
    Ref::new(What::Motion { of, layer }, (s, file), "smd")
}

/// The name of a `$sequence` and the animations or files it plays: the
/// first word after it, and any other that is an SMD or stands with it.
pub fn plays(s: &Statement) -> Option<(&str, Vec<&Token>)> {
    let name = s.words.first()?;
    let mut rest = s.words[1..].iter().filter(|w| !w.is("{") && !w.is("}"));
    let first = rest.next()?;
    // Options are bare words; a grid of animations is quoted or on lines
    // of its own, and only a bare name there would be missed.
    let also =
        |w: &&Token| w.text.to_lowercase().ends_with(".smd") || w.quoted && w.line == first.line;
    let also = rest.filter(also);
    Some((&name.text, std::iter::once(first).chain(also).collect()))
}
