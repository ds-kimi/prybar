use std::collections::HashSet;

use crate::read::Gltf;

/// The name a node had before Blender numbered it: `body/a.001` is
/// `body/a` unless a node still has that name, in which case the number
/// tells two choices apart. A recorded name is never touched.
pub fn plain<'a>(name: &'a str, taken: &HashSet<&str>, recorded: &HashSet<String>) -> &'a str {
    let Some((base, digits)) = name.rsplit_once('.') else {
        return name;
    };
    let numbered = digits.len() == 3 && digits.bytes().all(|b| b.is_ascii_digit());
    if numbered && !base.is_empty() && !taken.contains(base) && !recorded.contains(name) {
        base
    } else {
        name
    }
}

pub fn taken(gltf: &Gltf) -> HashSet<&str> {
    gltf.nodes.iter().map(|n| n.name.as_str()).collect()
}
