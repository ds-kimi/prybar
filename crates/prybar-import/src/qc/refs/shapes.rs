use super::{Frames, Ref, What};
use crate::qc::path::with_ending;
use crate::qc::statement::Statement;
use crate::qc::token::Token;

/// The VTA files of a `$model` whose reference has the stem `of`.
pub fn shapes(s: &Statement, of: &str) -> Vec<Ref> {
    let mut out: Vec<Ref> = Vec::new();
    for (i, word) in s.words.iter().enumerate() {
        let next = |n: usize| s.words.get(i + n);
        if word.is("flexfile") {
            let what = What::Shapes {
                of: of.into(),
                frames: Frames::new(),
                lids: false,
            };
            out.extend(next(1).map(|file| Ref::new(what, (s, file), "vta")));
        } else if word.is("flex") || word.is("flexpair") {
            let names = next(1).map(|n| match word.is("flexpair") {
                // studiomdl makes `<name>R` and `<name>L` of a pair.
                true => vec![format!("{}R", n.text), format!("{}L", n.text)],
                false => vec![n.text.clone()],
            });
            let frame = frame(&s.words[i..]);
            if let (Some(What::Shapes { frames, .. }), Some(names), Some(at)) =
                (out.last_mut().map(|r| &mut r.what), names, frame)
            {
                frames.insert(at, names);
            }
        }
    }
    lids(s, &mut out);
    out
}

/// Marks the files that eyelid lines use.
fn lids(s: &Statement, out: &mut [Ref]) {
    // Valve's own QCs have these before the flexfile.
    let named = s.words.windows(3).filter(|w| w[0].is("eyelid"));
    let named: Vec<_> = named.map(|w| file(&w[2].text)).collect();
    for one in out {
        let mine = named.contains(&file(&one.said));
        if let What::Shapes { lids, .. } = &mut one.what {
            *lids = mine;
        }
    }
}

fn file(said: &str) -> String {
    with_ending(said.replace('\\', "/"), "vta").to_lowercase()
}

/// The number after the next `frame`, within this one line.
fn frame(words: &[Token]) -> Option<usize> {
    let mut line = words.iter().take_while(|w| w.beside(&words[0]));
    let at = line.clone().position(|w| w.is("frame"))?;
    line.nth(at + 1)?.text.parse().ok()
}
