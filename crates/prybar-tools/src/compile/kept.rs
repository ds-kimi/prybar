use std::path::{Path, PathBuf};
use std::process::ExitStatus;

use super::log::outputs;
use super::{parse_log, CompileReport, LogLine};

/// Same cap as the buffered compile: the log kept for the report.
const MAX_LOG: usize = 4 << 20;

/// What a streamed compile said so far. Errors, warnings and written
/// files are taken from each line as it arrives, so one past the end of
/// the kept log still counts.
#[derive(Default)]
pub struct Kept {
    game_dir: PathBuf,
    lines: usize,
    log: String,
    errors: Vec<LogLine>,
    warnings: Vec<LogLine>,
    outputs: Vec<String>,
}

impl Kept {
    /// Nothing yet, of a compile into `game_dir`.
    pub fn new(game_dir: &Path) -> Self {
        Kept {
            game_dir: game_dir.to_path_buf(),
            ..Default::default()
        }
    }

    pub fn add(&mut self, line: &str) {
        self.lines += 1;
        let n = self.lines;
        let at = |v: Vec<LogLine>| v.into_iter().map(move |l| LogLine { line: n, ..l });
        let (errors, warnings) = parse_log(line);
        self.errors.extend(at(errors));
        self.warnings.extend(at(warnings));
        self.outputs.extend(outputs(line, &self.game_dir));
        if self.log.len() + line.len() < MAX_LOG {
            self.log.push_str(line);
            self.log.push('\n');
        }
    }

    pub fn report(self, status: ExitStatus) -> CompileReport {
        CompileReport {
            success: status.success() && self.errors.is_empty(),
            exit_code: status.code(),
            errors: self.errors,
            warnings: self.warnings,
            outputs: self.outputs,
            log: self.log,
        }
    }
}
