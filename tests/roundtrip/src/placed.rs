//! Whether everything still is where it was: a turned model has the same
//! counts as the original.

use crate::metrics::Metrics;

/// Drift in inches that text SMDs (6 decimals) and studiomdl's own matrix
/// math explain on a deep skeleton. Blender's trip alone moves a bone by
/// up to 0.0115 (vortigaunt), so the limit is above that.
const TOLERANCE: f32 = 0.02;

pub fn diff(out: &mut Vec<String>, a: &Metrics, b: &Metrics) {
    let names = |m: &Metrics| -> Vec<String> { m.points.iter().map(|p| p.0.clone()).collect() };
    let (old, new) = (names(a), names(b));
    if old != new {
        // Pairing the rest would compare one hitbox with another.
        let gone = old.iter().find(|n| !new.contains(n));
        out.push(format!(
            "boxes and points: {} -> {} ({gone:?} gone)",
            old.len(),
            new.len()
        ));
        return;
    }
    for ((what, x), (_, y)) in a.points.iter().zip(&b.points) {
        // An empty box in the original: studiomdl made its own for it.
        let made = ["$bbox", "$cbox"].contains(&what.as_str()) && x.iter().all(|v| *v == 0.0);
        if !made && !near(x, y) {
            out.push(format!("{what}: {x:?} -> {y:?}"));
        }
    }
    // Different bone lists are already reported; positions would only repeat it.
    let moved = |(x, y): (&[f32; 3], &[f32; 3])| !near(x, y);
    let first = a.bind.iter().zip(&b.bind).position(moved);
    if let Some(i) = first.filter(|_| a.bones == b.bones) {
        let (x, y) = (a.bind[i], b.bind[i]);
        out.push(format!("bind pose: {} at {x:?} -> {y:?}", a.bones[i]));
    }
}

/// Asked as "near" so a NaN from a broken matrix counts as moved.
fn near(a: &[f32], b: &[f32]) -> bool {
    a.iter().zip(b).all(|(p, q)| (p - q).abs() <= TOLERANCE)
}
