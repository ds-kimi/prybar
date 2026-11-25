use super::walk::Walk;
use super::{Dep, DepOrigin, Kind};
use crate::texture::{normalize, Sources};
use prybar_mdl::ir::Event;

/// Old-style event numbers that play the sound named in their options:
/// `SCRIPT_EVENT_SOUND`, `SCRIPT_EVENT_SOUND_VOICE`, `CL_EVENT_SOUND`.
const SOUND_EVENTS: [i32; 3] = [1004, 1008, 5004];

/// Named events (MDL 49 `$sequence` events by name) that play a sound.
const SOUND_NAMES: [&str; 4] = [
    "AE_CL_PLAYSOUND",
    "AE_SV_PLAYSOUND",
    "AE_CL_PLAYSOUND_ATTACHMENT",
    "AE_CL_PLAYSOUND_POSITION",
];

/// Sounds the model's sequences play: a wave path becomes a `sound/`
/// file looked up like any other; a sound script name is listed as such.
pub(super) fn sounds(walk: &mut Walk, sources: &Sources, ir: &prybar_mdl::ModelIr, by: &str) {
    for e in ir.sequences.iter().flat_map(|s| &s.events) {
        let Some(name) = sound_name(e) else {
            continue;
        };
        let Some(file) = file_path(&name) else {
            let mut dep = Dep::at(Kind::SoundScript, &name, None, Some(by));
            dep.origin = DepOrigin::NotAFile;
            walk.add(dep);
            continue;
        };
        let at = sources.locate(&file);
        walk.add(Dep::at(Kind::Sound, &file, at, Some(by)));
    }
}

/// The sound an event plays: the first word of its options.
fn sound_name(e: &Event) -> Option<String> {
    let named = SOUND_NAMES.iter().any(|n| e.name.eq_ignore_ascii_case(n));
    if !named && !SOUND_EVENTS.contains(&e.event) {
        return None;
    }
    // Script names match regardless of case in the engine; one spelling
    // per script keeps the list free of duplicates.
    let name = e.options.split_whitespace().next()?;
    Some(name.to_ascii_lowercase())
}

/// `sound/...` for a wave path. Leading characters such as `*`, `#`,
/// `)` or `^` are mixing hints of the sound system, not part of the
/// file name.
fn file_path(name: &str) -> Option<String> {
    let clean = name.trim_start_matches([
        '*', '#', '@', '>', '<', '^', ')', '}', '$', '!', '?', '&', '(',
    ]);
    let lower = clean.to_ascii_lowercase();
    let wave = [".wav", ".mp3", ".ogg"].iter().any(|x| lower.ends_with(x));
    let path = normalize(clean);
    let path = path.strip_prefix("sound/").unwrap_or(&path).to_owned();
    (wave && !path.is_empty()).then(|| format!("sound/{path}"))
}
