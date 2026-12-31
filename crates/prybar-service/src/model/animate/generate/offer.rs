use super::provider::{MESHY, UTHANA};
use super::{GenerateOptions, Provider};
use crate::{Result, ServiceError};
use prybar_tools::motion::Key;

/// Refuses to send anything before there is a yes, and says what a yes is
/// to.
pub fn agreed(o: &GenerateOptions, (seconds, clips): (f64, u32)) -> Result<()> {
    let (site, key, price, terms) = match o.provider {
        Provider::Uthana => (
            "uthana.com",
            UTHANA,
            format!("about {:.2} USD", 0.10 * seconds * f64::from(clips)),
            "https://uthana.com/terms (they may train on prompts and results)",
        ),
        Provider::Meshy => (
            "meshy.ai",
            MESHY,
            format!("{} credits, and a paid plan", 3 * clips),
            "https://www.meshy.ai/terms-of-use",
        ),
        _ => return Ok(()),
    };
    if o.yes {
        return Ok(());
    }
    let mut also = String::new();
    if o.overwrite {
        also += " Files of the same names here are replaced.";
    }
    if Key::from_env(key).is_err() {
        also += &format!(" {key} is not set yet: the user puts their own API key there.");
    }
    Err(ServiceError::Usage(format!(
        "nothing was sent yet. {site} would get the prompt and the length, not the model, its name or a path: {clips} clip(s) of {seconds} s, {price} (prices of 2026-12-31).{also} Terms: {terms}. Ask the user; `--yes` (MCP `confirm: true`) sends it"
    )))
}
