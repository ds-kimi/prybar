use super::shapes::shapes;
use super::{Ref, What};
use crate::qc::path::stem;
use crate::qc::statement::Statement;
use crate::qc::token::Token;

/// The files of `$body`, `$model`, `$bodygroup` and `$lod`.
pub fn refs(all: &[Statement]) -> Vec<Ref> {
    let mut out = Vec::new();
    let mut level = 0;
    for s in all {
        match s.command.as_str() {
            "$body" | "$model" => {
                let [part, file, ..] = &s.words[..] else {
                    continue;
                };
                let what = body(part, 0, 1);
                out.push(Ref::new(what, (s, file), "smd"));
                out.extend(shapes(s, &stem(&file.text)));
            }
            "$bodygroup" => group(s, &mut out),
            "$lod" | "$shadowlod" => {
                level += 1;
                lods(s, level, &mut out);
            }
            _ => {}
        }
    }
    out
}

fn body(part: &Token, choice: usize, choices: usize) -> What {
    What::Body {
        part: part.text.clone(),
        choice,
        choices,
    }
}

fn group(s: &Statement, out: &mut Vec<Ref>) {
    let Some(part) = s.words.first() else {
        return;
    };
    let is_choice = |i: &usize| s.words[*i].is("studio") || s.words[*i].is("blank");
    let choices: Vec<usize> = (1..s.words.len()).filter(is_choice).collect();
    for (n, &i) in choices.iter().enumerate() {
        let file = s.words.get(i + 1).filter(|_| s.words[i].is("studio"));
        let what = body(part, n, choices.len());
        out.extend(file.map(|file| Ref::new(what, (s, file), "smd")));
    }
}

fn lods(s: &Statement, level: usize, out: &mut Vec<Ref>) {
    for three in s.words.windows(3).filter(|w| w[0].is("replacemodel")) {
        let of = stem(&three[1].text);
        out.push(Ref::new(What::Lod { of, level }, (s, &three[2]), "smd"));
    }
}
