use crate::{Result, ServiceError};
use prybar_tools::motion;
use prybar_update::{download_pinned, Pinned};
use serde::Serialize;
use std::path::PathBuf;

/// What making motions from text needs, and whether it is there.
#[derive(Debug, Clone, Serialize)]
pub struct MotionSetup {
    pub ready: bool,
    pub model_file: PathBuf,
    pub model_installed: bool,
    /// What a download would fetch.
    pub source: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
    pub license: &'static str,
    pub credit: &'static str,
    /// The helper, when it was found.
    pub program: Option<PathBuf>,
    /// What to do, in order.
    pub next: Vec<String>,
}

pub fn motion_ready() -> Result<MotionSetup> {
    let tool = |e: prybar_tools::ToolError| ServiceError::Tool(e.to_string());
    let installed = motion::installed().map_err(tool)?;
    let program = motion::program();
    let mut next = Vec::new();
    if !installed {
        let size = motion::BYTES / 1_000_000;
        next.push(format!(
            "download the model ({size} MB): `prybar animate setup --yes`"
        ));
    }
    if program.is_none() {
        let name = motion::PROGRAM;
        next.push(format!(
            "build {name} (tools/motion/README.md in the prybar repository), then put it beside prybar or set PRYBAR_MOTION to it"
        ));
    }
    Ok(MotionSetup {
        ready: next.is_empty(),
        model_file: motion::model().map_err(tool)?,
        model_installed: installed,
        source: motion::URL,
        bytes: motion::BYTES,
        sha256: motion::SHA256,
        license: "Apache-2.0",
        credit: "SprongMotion by Seger Endendijk (segerend.nl)",
        program,
        next,
    })
}

/// Downloads the model file when it is not there, with its licence. Only
/// after a clear yes of the user.
pub fn motion_setup(progress: &mut dyn FnMut(u64, Option<u64>)) -> Result<MotionSetup> {
    let now = motion_ready()?;
    if now.model_installed {
        return Ok(now);
    }
    if motion::named() {
        let why = "PRYBAR_MOTION_MODEL names a file that is not there: correct or unset it";
        return Err(ServiceError::Usage(why.into()));
    }
    let file = Pinned {
        url: motion::URL,
        bytes: motion::BYTES,
        sha256: motion::SHA256,
    };
    let to = &now.model_file;
    download_pinned(&file, to, progress).map_err(|e| ServiceError::Tool(e.to_string()))?;
    for (name, text) in [("LICENSE", motion::LICENSE), ("NOTICE", motion::NOTICE)] {
        let path = to.with_file_name(name);
        std::fs::write(&path, text).map_err(|e| ServiceError::io(&path, e))?;
    }
    motion_ready()
}

/// The helper and the model file, or what is missing.
pub fn needed() -> Result<motion::Local> {
    let now = motion_ready()?;
    let model = now.model_file;
    match now.program.filter(|_| now.model_installed) {
        Some(program) => Ok(motion::Local { program, model }),
        None => Err(ServiceError::NotFound(format!(
            "the motion model is not set up (`prybar animate setup` tells more): {}",
            now.next.join("; ")
        ))),
    }
}
