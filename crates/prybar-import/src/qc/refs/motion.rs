use std::collections::HashMap;

use super::plays::plays;
use super::rates::named;
use super::{Ref, What};
use crate::qc::statement::Statement;
use crate::qc::token::Token;

/// Who plays an animation first: `false` for a sequence that has only
/// that one, which shows it better than a blend; its name; and whether
/// it changes the animation.
type Players = HashMap<String, Vec<(bool, String, bool)>>;

/// Options that make another animation out of the file: root motion taken
/// out, frames cut, poses moved.
const CHANGES: [&str; 32] = [
    "lx",
    "ly",
    "lz",
    "lxr",
    "lyr",
    "lzr",
    "lm",
    "lq",
    "walkframe",
    "walkalign",
    "walkalignto",
    "align",
    "alignto",
    "alignbone",
    "alignboneto",
    "rotateto",
    "match",
    "matchblend",
    "subtract",
    "presubtract",
    "counterrotate",
    "counterrotateto",
    "derivative",
    "frame",
    "frames",
    "numframes",
    "origin",
    "rotate",
    "angles",
    "scale",
    "noanimation",
    "cmdlist",
];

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
                out.push(motion(shown.into_iter().collect(), (s, changed(s)), word));
            } else if let Some(name) = shown {
                players
                    .entry(known)
                    .or_default()
                    .push((blend, name, changed(s)));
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
            list.sort_by_key(|p| p.0);
            let made = changed(s) || list.iter().any(|p| p.2);
            let of = std::iter::once(name.text.clone());
            let of = of.chain(list.into_iter().map(|p| p.1));
            out.push(motion(of.collect(), (s, made), file));
        }
    }
    out
}

fn motion(of: Vec<String>, (s, made): (&Statement, bool), file: &Token) -> Ref {
    let layer = s.words.iter().any(|w| w.is("delta") || w.is("predelta"));
    Ref::new(What::Motion { of, layer, made }, (s, file), "smd")
}

/// Whether `s`, after its name and file, has one of [`CHANGES`].
fn changed(s: &Statement) -> bool {
    let mut options = s.words.iter().skip(2);
    options.any(|w| CHANGES.iter().any(|c| w.is(c)))
}
