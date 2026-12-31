//! NVIDIA Kimodo through kimodo.cpp, which the user built.

mod bvh;
mod read;
mod skeleton;
#[cfg(test)]
mod tests;

use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use super::clip::why;
use super::{Ask, Made, Provider};
use crate::config::KimodoFiles;
use crate::{process, ToolError};

/// Without a graphics card a clip takes minutes, and the weights are read
/// anew for each.
const LIMIT: Duration = Duration::from_secs(3600);
const FPS: f64 = 30.0;
const STEPS: &str = "50";
const GUIDE: &str = "https://github.com/ds-kimi/prybar/blob/main/docs/motion-models.md";

#[derive(Debug, Clone)]
pub struct Kimodo(KimodoFiles);

impl Kimodo {
    /// What `[motion.kimodo]` in the config names. All must be there.
    pub fn new() -> Result<Self, ToolError> {
        let config = crate::config::load_default()?;
        let Some(k) = config.motion.and_then(|m| m.kimodo) else {
            return Err(ToolError::NotSetUp(format!(
                "kimodo is not set up: build it and name `program`, `model` and `text` under [motion.kimodo] in the config file, see {GUIDE}"
            )));
        };
        for (what, path) in [
            ("program", &k.program),
            ("model", &k.model),
            ("text", &k.text),
        ] {
            if !path.is_absolute() || !path.exists() {
                let path = path.display();
                let why = format!("motion.kimodo.{what}: {path} is not there, or no full path");
                return Err(ToolError::NotSetUp(why));
            }
        }
        Ok(Kimodo(k))
    }
}

impl Provider for Kimodo {
    fn make(&self, ask: &Ask, tell: &dyn Fn(&str)) -> Result<Made, ToolError> {
        tell("kimodo runs; without a graphics card this takes minutes");
        let dir = tempfile::tempdir().map_err(|e| ToolError::io(&std::env::temp_dir(), e))?;
        let prompt = dir.path().join("prompt.txt");
        std::fs::write(&prompt, ask.prompt).map_err(|e| ToolError::io(&prompt, e))?;
        let frames = (ask.seconds * FPS).round() as usize;
        let mut cmd = Command::new(&self.0.program);
        cmd.arg(&self.0.model).arg(&self.0.text).arg("prompt.txt");
        cmd.args([&frames.to_string(), STEPS, &ask.seed.to_string(), "out"]);
        cmd.current_dir(dir.path());
        let log = dir.path().join("log");
        let (ok, said) = process::run(&mut cmd, &log, LIMIT, &AtomicBool::new(false))?;
        if !ok {
            return Err(ToolError::Motion(why(&String::from_utf8_lossy(&said))));
        }
        let motion = read::read(&dir.path().join("out"), frames)?;
        let model = self.0.model.file_stem().unwrap_or_default();
        Ok(Made {
            bvh: bvh::write(&motion).into_bytes(),
            model: model.to_string_lossy().into_owned(),
            unknown_words: Vec::new(),
        })
    }
}
