use super::places::Place;
use super::search::{Found, Part};
use super::{FindReport, Hit, Origin};
use std::collections::BTreeMap;

/// Merges what each place gave, sorted by path, then in the order of
/// `places`. Hits are built after the cut: a wide query matches hundreds
/// of thousands of files.
pub fn collect(places: &[Place], parts: Vec<Part>, limit: usize) -> FindReport {
    let mut searched: BTreeMap<Origin, usize> = Origin::ALL.map(|o| (o, 0)).into();
    let (mut found, mut skipped) = (Vec::new(), Vec::new());
    for (i, (place, part)) in places.iter().zip(parts).enumerate() {
        *searched.entry(place.origin).or_default() += usize::from(!part.failed);
        found.extend(
            part.found
                .into_iter()
                .map(|f| (f.path.to_lowercase(), i, f)),
        );
        skipped.extend(part.skipped);
    }
    found.sort_by(|a, b| (&a.0, a.1, &a.2.path).cmp(&(&b.0, b.1, &b.2.path)));
    let total = found.len();
    let kept = found.into_iter().take(limit);
    FindReport {
        game: String::new(),
        query: String::new(),
        total,
        truncated: total > limit,
        hits: kept.map(|(_, i, f)| hit(&places[i], f)).collect(),
        searched,
        skipped,
    }
}

fn hit(place: &Place, found: Found) -> Hit {
    let container = place.container.to_string_lossy().into_owned();
    let reference = match place.trees {
        Some(_) => place
            .container
            .join(&found.path)
            .to_string_lossy()
            .into_owned(),
        None => format!("{container}:{}", found.path),
    };
    Hit {
        // `join` keeps the `/` of the inner path; Windows shows one kind.
        reference: match (std::path::MAIN_SEPARATOR, &place.trees) {
            ('\\', Some(_)) => reference.replace('/', "\\"),
            _ => reference,
        },
        path: found.path,
        size: found.size,
        origin: place.origin,
        container,
        addon: place.addon.clone(),
    }
}
