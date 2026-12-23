use super::Folder;
use crate::qc::refs::Ref;
use crate::read::Files;
use crate::report::some;

const WHY: &str = "stay as the files next to the QC: the QC changes them as it compiles (root \
     motion, frames, subtract...), and the file shows the result. For edited ones, take those \
     options out of the QC and import again";

/// Keeps the file the QC makes an animation from; `text`, what came out
/// of it, only stands in for a missing one.
pub fn keep(
    (one, text): (&Ref, String),
    (out, files): (&mut Folder, &mut dyn Files),
    made: &mut Vec<String>,
    warnings: &mut Vec<String>,
) {
    let mut missing = Vec::new();
    out.keep(one, files, &mut missing);
    if missing.is_empty() {
        made.push(one.said.clone());
        return;
    }
    let what = format!("{}: {:?} is not next to the QC", one.at, one.said);
    warnings.push(format!(
        "{what}: the finished animation was written, take out the options that change it (root \
         motion, frames, subtract...)"
    ));
    out.write(one, text, warnings);
}

/// Names the kept ones once.
pub fn tell(made: &[String], warnings: &mut Vec<String>) {
    if !made.is_empty() {
        let (count, shown) = (made.len(), some(made));
        warnings.push(format!("{count} animations ({shown}) {WHY}"));
    }
}
