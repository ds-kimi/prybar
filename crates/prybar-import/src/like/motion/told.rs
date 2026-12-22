use crate::report::ImportReport;

/// The names behind each line of the report.
#[derive(Default)]
pub struct Told {
    pub kept: Vec<String>,
    pub changed: Vec<String>,
    pub lost: Vec<String>,
    pub empty: Vec<String>,
}

pub fn tell(told: &Told, report: &mut ImportReport) {
    let line = |names: &[String], what: &str| {
        let shown = names[..names.len().min(5)].join(", ");
        let more = if names.len() > 5 { ", ..." } else { "" };
        (!names.is_empty()).then(|| format!("{} sequences {what} ({shown}{more})", names.len()))
    };
    let kept = "are not in the file and stay as the --like model has them";
    let changed = "changed in the file and use its frames";
    report.notes.extend(line(&told.kept, kept));
    report.notes.extend(line(&told.changed, changed));
    let lost = "changed and lost their blend or root motion, which glTF cannot hold";
    let empty = "of the --like model have no frames: its .ani file is missing";
    let both = [line(&told.lost, lost), line(&told.empty, empty)];
    both.into_iter().flatten().for_each(|w| report.warn(w));
}
