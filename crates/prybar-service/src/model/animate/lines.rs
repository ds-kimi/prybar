use crate::model::model_files;
use crate::{Result, ServiceError};
use prybar_mdl::ModelIr;
use std::path::Path;

/// The QC that will be written for `ir`.
pub fn qc(ir: &ModelIr) -> String {
    let files = model_files(ir, false);
    let qc = files.iter().find(|f| f.0.to_lowercase().ends_with(".qc"));
    qc.map_or_else(String::new, |q| String::from_utf8_lossy(&q.1).into_owned())
}

/// The block of sequence `name` in `qc`, after that of its animation, which
/// its second line names.
pub fn of(qc: &str, name: &str) -> Vec<String> {
    let block = |kind: &str, name: &str| -> Vec<String> {
        let named = |l: &&str| l.starts_with(kind) && quoted(l) == Some(name);
        let from = qc.lines().skip_while(|l| !named(l));
        let end = from.clone().find(|l| *l == "}");
        let all = from.take_while(|l| *l != "}").chain(end);
        all.map(str::to_owned).collect()
    };
    let sequence = block("$sequence ", name);
    let plays = sequence.get(1).and_then(|l| quoted(l));
    let mut out = plays.map_or(Vec::new(), |a| block("$animation ", a));
    out.extend(sequence);
    out
}

fn quoted(line: &str) -> Option<&str> {
    line.split('"').nth(1)
}

/// An error when the project in `dir` has a sequence `ir` lacks: one made
/// before from the same model, which would be gone without a word.
pub fn keeps(dir: &Path, ir: &ModelIr) -> Result<()> {
    let has = |name: &str| {
        ir.sequences
            .iter()
            .any(|s| s.name.eq_ignore_ascii_case(name))
    };
    for path in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = path.path();
        let is_qc = path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("qc"));
        let old = std::fs::read(&path).ok().filter(|_| is_qc);
        let old = old.unwrap_or_default();
        let old = String::from_utf8_lossy(&old);
        let sequences = old.lines().filter(|l| l.starts_with("$sequence "));
        if let Some(gone) = sequences.filter_map(quoted).find(|n| !has(n)) {
            return Err(ServiceError::Usage(format!(
                "{} has the sequence {gone:?}, which would be lost: give its spec again with \
                 the new one, use another output folder, or overwrite",
                path.display()
            )));
        }
    }
    Ok(())
}
