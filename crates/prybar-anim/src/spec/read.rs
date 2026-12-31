use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

use super::{check, near::explain, Base, End, Spec, VERSION};
use crate::{Error, MAX_BYTES};

/// The file as it is, its lists still unread so an error in one can say
/// which entry it is about.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    v: u32,
    name: String,
    seconds: Option<f64>,
    fps: Option<f64>,
    #[serde(default, rename = "loop")]
    looping: bool,
    base: Option<Value>,
    #[serde(default)]
    names: BTreeMap<String, String>,
    #[serde(default)]
    follow: Vec<Value>,
    #[serde(default)]
    keys: Vec<Value>,
    #[serde(default)]
    end: End,
    events: Option<Vec<Value>>,
    activity: Option<String>,
    fade_in: Option<f64>,
    fade_out: Option<f64>,
}

impl Spec {
    /// Reads and checks a spec. Whether the model has what it names is
    /// only known when it is baked.
    pub fn parse(json: &[u8]) -> Result<Spec, Error> {
        if json.len() > MAX_BYTES {
            return Err(Error::Limit("The spec is over 16 MiB".into()));
        }
        let broken = |e| Error::spec("spec", explain(&e));
        let file: File = serde_json::from_slice(json).map_err(broken)?;
        let version = || format!("version {} is not known, only {VERSION}", file.v);
        if file.v != VERSION {
            return Err(Error::spec("v", version()));
        }
        check::counts(file.keys.len(), file.follow.len(), file.names.len())?;
        let base: Option<Base> = file.base.map(|b| one("base", b)).transpose()?;
        let spec = Spec {
            name: file.name,
            seconds: file.seconds,
            fps: file.fps,
            looping: file.looping,
            base,
            names: file.names,
            follow: list("follow", file.follow)?,
            keys: list("keys", file.keys)?,
            end: file.end,
            events: file.events.map(|e| list("events", e)).transpose()?,
            activity: file.activity,
            fade_in: file.fade_in,
            fade_out: file.fade_out,
        };
        spec.check()?;
        Ok(spec)
    }
}

fn list<T: DeserializeOwned>(what: &str, all: Vec<Value>) -> Result<Vec<T>, Error> {
    let each = all.into_iter().enumerate();
    each.map(|(i, v)| one(&format!("{what}[{i}]"), v)).collect()
}

fn one<T: DeserializeOwned>(at: &str, value: Value) -> Result<T, Error> {
    serde_json::from_value(value).map_err(|e| Error::spec(at, explain(&e)))
}
