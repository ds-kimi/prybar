use crate::guard;
use crate::params::{DescribeArgs, What};
use crate::reply::blocking;
use crate::server::Prybar;
use prybar_service::{model, Result, ServiceError};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use serde_json::{json, Value};

/// A body can have hundreds of sequences.
const SHOWN: usize = 60;

#[tool_router(router = rig_router, vis = "pub(crate)")]
impl Prybar {
    #[tool(
        description = "What a model has to animate; writes nothing. Start here before animate_model. `what: \"rig\"` (default) lists `bones` (place, axes, likely role), `limbs` (arms and legs that `reach` can bend), `follow` (loose parts that go together: put them in the spec's `follow`, or a gun moves without its slide), `moves` (hinges and slides with their range) and `sequences` with length, activity and events (60 at most, narrow them with `filter`; `sequences_total` counts all). `what: \"format\"` gives the format of a spec, with an example of every block. `what: \"beats\"` reads a `sequence` back as a table: which part moves when and how far, who holds what, pauses, events; read two or three real ones before writing a new one, they show the timing that looks right. `what: \"checks\"` looks for jumps, loop gaps, sliding feet and lost grips in one `sequence` or in all.",
        annotations(read_only_hint = true, idempotent_hint = true, open_world_hint = false)
    )]
    async fn describe_rig(&self, Parameters(a): Parameters<DescribeArgs>) -> CallToolResult {
        blocking(move || describe(&a)).await
    }
}

fn describe(a: &DescribeArgs) -> Result<Value> {
    let encoding = |e: serde_json::Error| ServiceError::Tool(format!("encoding the result: {e}"));
    if a.what == What::Format {
        return serde_json::from_str(model::ANIMATE_SCHEMA).map_err(encoding);
    }
    let needs = |what: &str| ServiceError::Usage(format!("{what}: needed for this `what`"));
    let mdl = a.model.as_deref().ok_or_else(|| needs("model"))?;
    let mdl = guard::model_arg("model", mdl)?;
    let sequence = a.sequence.as_deref();
    let told = match a.what {
        What::Beats => {
            let sequence = sequence.ok_or_else(|| needs("sequence"))?;
            serde_json::to_value(model::beats(&mdl, Some(sequence), &[])?)
        }
        What::Checks => serde_json::to_value(model::checked(&mdl, sequence)?),
        _ => {
            let stand = (sequence, a.frame.unwrap_or(0.0));
            serde_json::to_value(model::rig(&mdl, stand, !a.with_includes)?)
        }
    };
    Ok(shortened(
        told.map_err(encoding)?,
        a.filter.as_deref().unwrap_or(""),
    ))
}

/// `told` with no more than [`SHOWN`] sequences, those with `word` in their
/// name or activity.
fn shortened(mut told: Value, word: &str) -> Value {
    let word = word.to_lowercase();
    let Some(all) = told.get_mut("sequences").and_then(Value::as_array_mut) else {
        return told;
    };
    let total = all.len();
    let has = |v: &Value| v.as_str().is_some_and(|s| s.to_lowercase().contains(&word));
    // Found ones have `sequence` where the listed ones have `name`.
    all.retain(|s| ["name", "sequence", "activity"].iter().any(|k| has(&s[*k])));
    let truncated = all.len() > SHOWN;
    all.truncate(SHOWN);
    told["sequences_total"] = json!(total);
    told["truncated"] = json!(truncated);
    told
}
