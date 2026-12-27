use std::path::Path;
use std::time::{Duration, SystemTime};

/// Some disks keep times to two seconds only.
const COARSE: Duration = Duration::from_secs(2);

/// `outputs` with the `.phy` of each model, which studiomdl writes without
/// a word. One from before `since` is of an earlier compile.
pub fn with_collision(mut outputs: Vec<String>, since: SystemTime) -> Vec<String> {
    let fresh = |file: &str| {
        let time = std::fs::metadata(Path::new(file)).and_then(|m| m.modified());
        // An error is a file from after `since`.
        let age = |t| since.duration_since(t).unwrap_or_default();
        time.is_ok_and(|t| age(t) <= COARSE)
    };
    let models = outputs.iter().filter_map(|o| {
        let stem = o.strip_suffix(".mdl")?;
        Some(format!("{stem}.phy"))
    });
    let found: Vec<String> = models.filter(|p| fresh(p)).collect();
    outputs.extend(found);
    outputs
}
