use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

use super::{check, near::explain, Base, End, Spec, VERSION};
use crate::{
    Error, MAX_BYTES, MAX_CHAINS, MAX_EVENTS, MAX_FOLLOWS, MAX_HANDS, MAX_KEYS, MAX_REACHES,
};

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
    reach: Vec<Value>,
    #[serde(default)]
    hand: Vec<Value>,
    #[serde(default)]
    chain: Vec<Value>,
    #[serde(default)]
    end: End,
    events: Option<Vec<Value>>,
    activity: Option<String>,
    fade_in: Option<f64>,
    fade_out: Option<f64>,
    #[serde(default)]
    weights: BTreeMap<String, f64>,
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
        let spec = file.spec()?;
        spec.check()?;
        Ok(spec)
    }
}

impl File {
    fn spec(self) -> Result<Spec, Error> {
        let base: Option<Base> = self.base.map(|b| one("base", b)).transpose()?;
        Ok(Spec {
            name: self.name,
            seconds: self.seconds,
            fps: self.fps,
            looping: self.looping,
            base,
            names: self.names,
            follow: list(("follow", MAX_FOLLOWS), self.follow)?,
            keys: list(("keys", MAX_KEYS), self.keys)?,
            reach: list(("reach", MAX_REACHES), self.reach)?,
            hand: list(("hand", MAX_HANDS), self.hand)?,
            chain: list(("chain", MAX_CHAINS), self.chain)?,
            end: self.end,
            events: self
                .events
                .map(|e| list(("events", MAX_EVENTS), e))
                .transpose()?,
            activity: self.activity,
            fade_in: self.fade_in,
            fade_out: self.fade_out,
            weights: self.weights,
        })
    }
}

fn list<T: DeserializeOwned>(
    (what, most): (&str, usize),
    all: Vec<Value>,
) -> Result<Vec<T>, Error> {
    check::counts(&[(all.len(), most, what)])?;
    let each = all.into_iter().enumerate();
    each.map(|(i, v)| one(&format!("{what}[{i}]"), v)).collect()
}

fn one<T: DeserializeOwned>(at: &str, value: Value) -> Result<T, Error> {
    serde_json::from_value(value).map_err(|e| Error::spec(at, explain(&e)))
}
