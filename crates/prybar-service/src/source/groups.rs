use super::Origin;
use std::collections::HashSet;

/// Whether `data` is a GoldSrc sequence group (`<model>01.mdl`): frames
/// of the model next to it, not a model.
pub fn is_group(data: &[u8]) -> bool {
    data.starts_with(b"IDSQ")
}

/// `stems` without the sequence groups of the models among them: those
/// are read with their model, and alone each would be a failed one. The
/// name is not enough, `crate01` next to `crate` is mostly a model.
pub fn without_groups(origin: Origin, stems: Vec<String>) -> Vec<String> {
    let known: HashSet<String> = stems.iter().map(|s| s.to_lowercase()).collect();
    let numbered = |s: &str| {
        let cut = s.len().checked_sub(2)?;
        let (model, number) = (s.get(..cut)?, s.get(cut..)?);
        let digits = number.bytes().all(|b| b.is_ascii_digit());
        (digits && known.contains(&model.to_lowercase())).then_some(())
    };
    let group = |s: &str| {
        let data = numbered(s).and_then(|()| origin.get(s, ".mdl").ok().flatten());
        data.is_some_and(|d| is_group(&d))
    };
    stems.into_iter().filter(|s| !group(s)).collect()
}
