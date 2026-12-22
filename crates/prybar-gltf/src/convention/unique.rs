use std::collections::HashMap;

/// Names made unique the way Source compares them: without case.
#[derive(Debug, Default)]
pub struct Names {
    /// Name taken -> next number to try for it.
    taken: HashMap<String, usize>,
}

impl Names {
    /// Keeps `name` for whoever holds it already.
    pub fn reserve(&mut self, name: &str) {
        self.taken.entry(name.to_lowercase()).or_insert(2);
    }

    /// `raw`, or `fallback` when it is empty, with a number added when
    /// the name is taken.
    pub fn unique(&mut self, raw: &str, fallback: &str) -> String {
        let base = if raw.is_empty() { fallback } else { raw };
        let key = base.to_lowercase();
        let Some(mut n) = self.taken.get(&key).copied() else {
            self.taken.insert(key, 2);
            return base.to_owned();
        };
        // The next number is remembered: a file of equal names would
        // otherwise be counted from 2 each time.
        loop {
            let name = format!("{base}_{n}");
            n += 1;
            if !self.taken.contains_key(&name.to_lowercase()) {
                self.taken.insert(name.to_lowercase(), 2);
                self.taken.insert(key, n);
                return name;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_names_are_numbered_without_case() {
        let mut names = Names::default();
        let all = ["Arm", "arm_2", "arm", "ARM", ""].map(|n| names.unique(n, "bone"));
        assert_eq!(all, ["Arm", "arm_2", "arm_3", "ARM_4", "bone"]);
    }
}
