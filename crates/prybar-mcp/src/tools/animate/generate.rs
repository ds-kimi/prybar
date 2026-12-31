use super::run::value;
use crate::guard;
use crate::image::pictured;
use crate::params::GenerateArgs;
use crate::reply::failure;
use crate::server::Prybar;
use prybar_service::model::{generate, GenerateOptions, MotionProvider};
use prybar_service::Result;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use serde_json::Value;

#[tool_router(router = generate_router, vis = "pub(crate)")]
impl Prybar {
    #[tool(
        description = "Make body motions from a text prompt, on this machine: nothing is sent anywhere, unless `provider` names a service (`uthana`, `meshy`), which costs the user money and needs `confirm: true` after they saw the price. For models with two legs only. Writes for each seed `<name>_s<seed>.bvh` and `.json`, a spec with the clip as its `base`, to `out`. With `model` each is put on it and gets `checks` and a strip as PNG (`picture`); `clips` has the fewest findings first, and the picture of the first is returned. Few findings do not mean that it shows what was asked for: look at all pictures, pick one, or reword and try other seeds. `unknown_words` are words the motion model does not know. A clip has no fingers and knows no objects: add `hand`, `reach`, `follow` and `chain` to the spec, then call animate_model with it in `spec_files`. When the motion model is not set up the error says so: ask the user to run `prybar animate setup`; this tool never installs anything.",
        annotations(
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn generate_motion(&self, Parameters(a): Parameters<GenerateArgs>) -> CallToolResult {
        match options(a) {
            Ok(o) => pictured(move || run(&o)).await,
            Err(e) => failure(&e),
        }
    }
}

fn options(a: GenerateArgs) -> Result<GenerateOptions> {
    let provider = a.provider.as_deref().unwrap_or("local").parse()?;
    // For a service the offer tells of both, so one yes covers what was seen.
    if matches!(provider, MotionProvider::Local | MotionProvider::Kimodo) {
        guard::confirmed("overwrite", a.overwrite, a.confirm)?;
    }
    let model = a.model.as_deref().map(|m| guard::model_arg("model", m));
    Ok(GenerateOptions {
        out: guard::absolute("out", &a.out)?,
        like: model.transpose()?,
        prompt: a.prompt,
        seconds: a.seconds,
        seed: a.seed,
        seeds: a.seeds,
        provider,
        yes: a.confirm,
        path: a.path,
        name: a.name,
        overwrite: a.overwrite,
    })
}

fn run(o: &GenerateOptions) -> Result<(Value, Option<Vec<u8>>)> {
    let made = generate(o, &|_| {})?;
    let best = made.clips.first().and_then(|c| c.picture.as_ref());
    // It was just written; without it the answer still names the file.
    let png = best.and_then(|p| std::fs::read(p).ok());
    Ok((value(&made)?, png))
}
