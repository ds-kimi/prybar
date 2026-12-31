use prybar_service::model::SpecInput;
use prybar_service::{Result, ServiceError};

/// Bones written in the call.
pub fn bones(b: Option<&serde_json::Map<String, serde_json::Value>>) -> Result<Option<SpecInput>> {
    let text = b.map(serde_json::to_vec).transpose();
    let text = text.map_err(|e| ServiceError::Tool(e.to_string()))?;
    Ok(text.map(|json| SpecInput::Text("bones".into(), json)))
}
