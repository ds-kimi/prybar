use std::collections::HashMap;

use super::plays::plays;
use crate::qc::statement::Statement;

/// What studiomdl plays an animation at when the QC does not say.
const RATE: f32 = 30.0;

/// Frames per second of each `$sequence`, by lower case name, and of each
/// `$animation`, as a file may call its clips that. The `fps` of a sequence
/// is stored in the first animation it plays, so the last one counts for
/// every sequence that plays it.
pub fn rates(all: &[Statement]) -> HashMap<String, f32> {
    let each = named(all, "$animation").into_iter();
    let mut out: HashMap<_, _> = each
        .map(|(name, s)| (name, own(s).unwrap_or(RATE)))
        .collect();
    let first = |s: &Statement| plays(s).and_then(|(_, p)| Some(p.first()?.text.to_lowercase()));
    for s in all.iter().filter(|s| s.command == "$sequence") {
        let played = first(s).and_then(|f| out.get_mut(&f));
        if let Some((rate, new)) = played.zip(own(s)) {
            *rate = new;
        }
    }
    let rate = |s: &Statement| {
        let played = first(s).and_then(|f| out.get(&f)).copied();
        played.or_else(|| own(s)).unwrap_or(RATE)
    };
    let sequences = named(all, "$sequence").into_iter();
    let sequences: Vec<_> = sequences.map(|(name, s)| (name, rate(s))).collect();
    out.extend(sequences);
    out
}

fn own(s: &Statement) -> Option<f32> {
    let mut pairs = s.words.windows(2);
    let rate = pairs.find(|w| w[0].is("fps"))?[1].text.parse().ok()?;
    Some(rate).filter(|r: &f32| r.is_finite() && *r > 0.0)
}

/// The statements of `command`, by the lower case name they give.
pub fn named<'a>(all: &'a [Statement], command: &str) -> HashMap<String, &'a Statement> {
    let mine = all.iter().filter(|s| s.command == command);
    let named = mine.filter_map(|s| Some((s.words.first()?.text.to_lowercase(), s)));
    named.collect()
}
