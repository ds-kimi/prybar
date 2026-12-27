use std::path::Path;

use super::LogLine;

/// Lines starting like this are diagnostics; studiomdl has no other
/// structured channel.
const ERROR: &str = "ERROR";
const WARNING: &str = "WARNING";

/// Splits a studiomdl log into (errors, warnings). Matching is on the
/// line start, case-insensitive: studiomdl writes `ERROR:`, `Error:` and
/// `WARNING:`, while words like "errors" mid-line are plain verbose text.
pub fn parse_log(log: &str) -> (Vec<LogLine>, Vec<LogLine>) {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    for (i, raw) in log.lines().enumerate() {
        let text = raw.trim();
        let entry = || LogLine {
            line: i + 1,
            text: text.to_string(),
        };
        if starts_with(text, ERROR) {
            errors.push(entry());
        } else if starts_with(text, WARNING) {
            warnings.push(entry());
        }
    }
    (errors, warnings)
}

fn starts_with(text: &str, word: &str) -> bool {
    text.get(..word.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(word))
        && text
            .get(word.len()..)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with([':', ' ', '!']))
}

/// Files studiomdl says it wrote (`writing <path>:`, and `Generating
/// optimized mesh "<path>":` for the `.vtx`, in verbose mode), so a
/// caller can point at the compiled model.
pub fn written_files(log: &str) -> Vec<String> {
    const EXTS: [&str; 6] = [".mdl", ".vvd", ".vtx", ".phy", ".ani", ".cvvd"];
    let path = |l: &str| {
        let l = l.trim();
        let after = |word: &str| {
            let head = l.get(..word.len())?;
            head.eq_ignore_ascii_case(word).then(|| &l[word.len()..])
        };
        let rest = after("writing ").or_else(|| after("generating optimized mesh "))?;
        let path = rest.trim().trim_end_matches(':').trim().trim_matches('"');
        let lower = path.to_ascii_lowercase();
        let ours = EXTS.iter().any(|e| lower.ends_with(e));
        ours.then(|| path.to_owned())
    };
    log.lines().filter_map(path).collect()
}

/// [`written_files`] as paths that can be opened. studiomdl names the
/// `.ani` from the game folder, and prints the folder in the code page of
/// the PC, so its accents are lost: `game_dir` is put in both.
pub fn outputs(log: &str, game_dir: &Path) -> Vec<String> {
    let game = || std::path::absolute(game_dir).unwrap_or_else(|_| game_dir.to_path_buf());
    let whole = |path: String| {
        let inner = match path.split_once("\\models/") {
            Some((dir, inner)) if dir.contains(char::REPLACEMENT_CHARACTER) => Some(inner),
            _ => path.strip_prefix("models/"),
        };
        match inner {
            Some(inner) => game().join("models").join(inner).display().to_string(),
            None => path,
        }
    };
    written_files(log).into_iter().map(whole).collect()
}
