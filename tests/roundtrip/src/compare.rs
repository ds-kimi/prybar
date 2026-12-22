use crate::metrics::Metrics;

/// studiomdl welds duplicate vertices and splits seams differently from
/// the shipped compiler build, so counts drift a little on real models.
const VERTEX_TOLERANCE: f64 = 0.02;

/// Bind-pose drift in inches that text SMDs (6 decimals) and studiomdl's
/// own matrix math explain on a deep skeleton.
const BIND_TOLERANCE: f32 = 0.01;

/// Every way `rebuilt` differs from `original`; empty means a pass.
pub fn diff(original: &Metrics, rebuilt: &Metrics) -> Vec<String> {
    let seqs = |m: &Metrics| -> Vec<String> {
        m.sequences
            .iter()
            .map(|s| format!("{}:{}", s.0, s.1))
            .collect()
    };
    let mut out = Vec::new();
    list(&mut out, "bones", &original.bones, &rebuilt.bones);
    if !close(original.vertices, rebuilt.vertices) {
        out.push(format!(
            "vertices: {} -> {}",
            original.vertices, rebuilt.vertices
        ));
    }
    list(&mut out, "sequences", &seqs(original), &seqs(rebuilt));
    if original.flexes != rebuilt.flexes {
        out.push(format!("flexes: {} -> {}", original.flexes, rebuilt.flexes));
    }
    list(
        &mut out,
        "materials",
        &original.materials,
        &rebuilt.materials,
    );
    shape(&mut out, original, rebuilt);
    out
}

/// Body groups, LODs, skins, attachments, collision and bind pose.
fn shape(out: &mut Vec<String>, a: &Metrics, b: &Metrics) {
    list(out, "body parts", &a.body_parts, &b.body_parts);
    let same_lods = a.lod_triangles.len() == b.lod_triangles.len();
    let mut lods = a.lod_triangles.iter().zip(&b.lod_triangles);
    if !same_lods || !lods.all(|(&x, &y)| close(x, y)) {
        out.push(format!(
            "triangles per LOD: {:?} -> {:?}",
            a.lod_triangles, b.lod_triangles
        ));
    }
    list(out, "skins", &a.skins, &b.skins);
    list(out, "attachments", &a.attachments, &b.attachments);
    if a.solids != b.solids {
        out.push(format!("collision solids: {} -> {}", a.solids, b.solids));
    }
    // Asked as "near" so a NaN from a broken matrix counts as moved.
    let near = |(p, q): (&f32, &f32)| (p - q).abs() <= BIND_TOLERANCE;
    let moved = |(x, y): (&[f32; 3], &[f32; 3])| !x.iter().zip(y).all(near);
    // Different bone lists are already reported; positions would only repeat it.
    if a.bones == b.bones {
        if let Some(i) = a.bind.iter().zip(&b.bind).position(moved) {
            out.push(format!(
                "bind pose: {} at {:?} -> {:?}",
                a.bones[i], a.bind[i], b.bind[i]
            ));
        }
    }
}

fn close(a: usize, b: usize) -> bool {
    let (a, b) = (a as f64, b as f64);
    (a - b).abs() <= a.max(b) * VERTEX_TOLERANCE
}

/// Names the first differing pair, so a report line points at the
/// culprit instead of dumping both lists.
fn list<T: PartialEq + std::fmt::Debug>(out: &mut Vec<String>, what: &str, a: &[T], b: &[T]) {
    if a == b {
        return;
    }
    let at = a.iter().zip(b).position(|(x, y)| x != y);
    let gap = match at {
        Some(i) => format!("#{i} {:?} vs {:?}", a[i], b[i]),
        None => "one list is a prefix of the other".to_owned(),
    };
    out.push(format!("{what}: {} -> {} ({gap})", a.len(), b.len()));
}
