use super::{Frames, Ref, What};
use crate::qc::load::Statement;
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
            let names = next(1).map(|n| names(&n.text, word.is("flexpair")));
            let frame = frame(&s.words[i..]);
            if let (Some(What::Shapes { frames, .. }), Some(names), Some(at)) =
                (out.last_mut().map(|r| &mut r.what), names, frame)
            {
                frames.insert(at, names);
            }
        } else if word.is("eyelid") {
            let mine = |r: &&mut Ref| next(2).is_some_and(|w| w.text.eq_ignore_ascii_case(&r.said));
            if let Some(What::Shapes { lids, .. }) = out.iter_mut().find(mine).map(|r| &mut r.what)
            {
                *lids = true;
            }
        }
    }
    out
}

/// studiomdl makes `<name>R` and `<name>L` of a pair.
fn names(name: &str, pair: bool) -> Vec<String> {
    match pair {
        true => vec![format!("{name}R"), format!("{name}L")],
        false => vec![name.into()],
    }
}

/// The number after the next `frame`, within this one line.
fn frame(words: &[Token]) -> Option<usize> {
    let mut line = words.iter().take_while(|w| w.line == words[0].line);
    let at = line.clone().position(|w| w.is("frame"))?;
    line.nth(at + 1)?.text.parse().ok()
}
