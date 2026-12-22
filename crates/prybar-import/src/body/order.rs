use std::collections::HashMap;

use prybar_gltf::convention::Record;

use super::Part;

/// Puts body parts and choices back in model order: the recorded one,
/// else the choice index of the extras; anything unknown goes last, in
/// file order. Blender writes objects in its own order.
pub fn restore(parts: &mut [Part], record: Option<&Record>) {
    let recorded = record.map_or(&[][..], |r| &r.body_parts);
    let names = recorded.iter().map(|p| p.name.as_str());
    let place: HashMap<&str, usize> = names.zip(0..).collect();
    parts.sort_by_key(|p| place.get(p.name.as_str()).copied().unwrap_or(usize::MAX));
    for part in parts {
        let known = place.get(part.name.as_str()).and_then(|&i| recorded.get(i));
        let extras = known.is_none();
        let names = known.into_iter().flat_map(|p| &p.choices);
        let place: HashMap<&str, u64> = names.map(String::as_str).zip(0..).collect();
        part.choices.sort_by_key(|c| {
            let place = place.get(c.name.as_str()).copied();
            // A copied object keeps the index of the original in its extras.
            place.or(c.at.filter(|_| extras)).unwrap_or(u64::MAX)
        });
    }
}
