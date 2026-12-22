use std::collections::{HashMap, HashSet};

/// Undoes Blender's numbering of names: `body/a.001` is `body/a` when
/// nothing else could be. While the plain name is in use, or several
/// numbered ones share it, the number tells real copies apart.
pub struct Plain<'a> {
    taken: HashSet<&'a str>,
    /// How many names shorten to each plain one.
    copies: HashMap<&'a str, usize>,
    /// Names the export wrote, never touched.
    recorded: HashSet<String>,
}

impl<'a> Plain<'a> {
    pub fn new(names: impl Iterator<Item = &'a str>, recorded: HashSet<String>) -> Self {
        let taken: HashSet<&str> = names.collect();
        let mut copies = HashMap::new();
        for base in taken.iter().filter_map(|n| numbered(n)) {
            *copies.entry(base).or_default() += 1;
        }
        Plain {
            taken,
            copies,
            recorded,
        }
    }

    pub fn name<'n>(&self, name: &'n str) -> &'n str {
        let free = |b: &&str| !self.taken.contains(b) && self.copies.get(b) == Some(&1);
        let base = numbered(name).filter(|_| !self.recorded.contains(name));
        base.filter(free).unwrap_or(name)
    }
}

/// `name` without a `.001`, when it ends in one.
pub fn numbered(name: &str) -> Option<&str> {
    let (base, digits) = name.rsplit_once('.')?;
    let number = digits.len() == 3 && digits.bytes().all(|b| b.is_ascii_digit());
    (number && !base.is_empty()).then_some(base)
}
