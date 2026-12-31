use crate::guard;
use crate::params::OtherArgs;
use prybar_service::model::{Beside, SpecInput};
use prybar_service::{Result, ServiceError};

type Json = serde_json::Map<String, serde_json::Value>;

/// Bones written in the call.
pub fn bones(b: Option<&Json>) -> Result<Option<SpecInput>> {
    written("bones", b)
}

/// The second model of a picture.
pub fn other(o: &OtherArgs) -> Result<Beside> {
    Ok(Beside {
        model: guard::model_arg("other.model", &o.model)?,
        spec: written("other.spec", o.spec.as_ref())?,
    })
}

fn written(name: &str, json: Option<&Json>) -> Result<Option<SpecInput>> {
    let text = json.map(serde_json::to_vec).transpose();
    let text = text.map_err(|e| ServiceError::Tool(e.to_string()))?;
    Ok(text.map(|json| SpecInput::Text(name.into(), json)))
}
