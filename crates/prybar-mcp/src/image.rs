use crate::reply::{failure, reply};
use base64::Engine;
use prybar_service::{Result, ServiceError};
use rmcp::model::{CallToolResult, ContentBlock};
use serde_json::Value;

/// Runs `work` off the async executor, like `reply::blocking`; the PNG it
/// may return beside its answer goes back as image content.
pub async fn pictured<F>(work: F) -> CallToolResult
where
    F: FnOnce() -> Result<(Value, Option<Vec<u8>>)> + Send + 'static,
{
    match tokio::task::spawn_blocking(work).await {
        Ok(Ok((value, png))) => with_image(value, png),
        Ok(Err(e)) => failure(&e),
        Err(e) => failure(&ServiceError::Tool(format!("tool task failed: {e}"))),
    }
}

fn with_image(value: Value, png: Option<Vec<u8>>) -> CallToolResult {
    let mut result = reply(Ok(value));
    if let Some(png) = png {
        let data = base64::engine::general_purpose::STANDARD.encode(png);
        result.content.push(ContentBlock::image(data, "image/png"));
    }
    result
}
