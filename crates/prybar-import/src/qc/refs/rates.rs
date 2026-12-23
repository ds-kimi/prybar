use std::collections::HashMap;

use super::plays::plays;
use crate::qc::statement::Statement;

/// What studiomdl plays an animation at when the QC does not say.
const RATE: f32 = 30.0;

/// Frames per second of each `$sequence`, by lower case name: its own
/// `fps`, else that of the animation it plays.
pub fn rates(all: &[Statement]) -> HashMap<String, f32> {
    let animations = named(all, "$animation");
    let own = |s: &Statement| {
        let mut pairs = s.words.windows(2);
        let rate = pairs.find(|w| w[0].is("fps"))?[1].text.parse().ok()?;
        Some(rate).filter(|r: &f32| r.is_finite() && *r > 0.0)
    };
    let mut out = HashMap::new();
    for (name, s) in named(all, "$sequence") {
        let first = plays(s).and_then(|(_, p)| Some(p.first()?.text.to_lowercase()));
        let played = first.and_then(|f| animations.get(&f));
        let rate = own(s).or_else(|| own(played?)).unwrap_or(RATE);
        out.insert(name, rate);
    }
    out
}

/// The statements of `command`, by the lower case name they give.
pub fn named<'a>(all: &'a [Statement], command: &str) -> HashMap<String, &'a Statement> {
    let mine = all.iter().filter(|s| s.command == command);
    let named = mine.filter_map(|s| Some((s.words.first()?.text.to_lowercase(), s)));
    named.collect()
}
