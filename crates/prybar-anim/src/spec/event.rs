use serde::Deserialize;

/// Something the game does at one time: exactly one of `sound`, `name`
/// and `id`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub t: f64,
    /// A sound script name, or a file below `sound/`.
    pub sound: Option<String>,
    /// `muzzle_flash`, `eject_brass`, or an `AE_...` name of the engine.
    pub name: Option<String>,
    /// Any event by number.
    pub id: Option<i32>,
    /// What `name` or `id` takes.
    pub options: Option<String>,
}

/// `CL_EVENT_SOUND` and the like of the engine's `cl_animevent.h`.
const SOUND: i32 = 5004;
const NAMED: [(&str, i32, &str); 2] = [("muzzle_flash", 5001, "1"), ("eject_brass", 6001, "1")];

impl Event {
    /// The number, the engine's name and the options a sequence stores.
    /// `None` when nothing or more than one thing is asked for.
    pub(crate) fn stored(&self) -> Option<(i32, String, String)> {
        let options = || self.options.clone().unwrap_or_default();
        match (&self.sound, &self.name, self.id) {
            (Some(sound), None, None) if self.options.is_none() => {
                Some((SOUND, String::new(), sound.clone()))
            }
            (None, None, Some(id)) => Some((id, String::new(), options())),
            (None, Some(name), None) => match NAMED.iter().find(|n| n.0 == name) {
                Some((_, id, usual)) => {
                    let options = self.options.clone().unwrap_or_else(|| (*usual).into());
                    Some((*id, String::new(), options))
                }
                None => name
                    .starts_with("AE_")
                    .then(|| (0, name.clone(), options())),
            },
            _ => None,
        }
    }
}
