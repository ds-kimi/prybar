use std::collections::{BTreeMap, HashMap};

use super::{Choice, Part};

/// The body parts found so far, with where each name sits.
#[derive(Default)]
pub struct Parts {
    pub list: Vec<Part>,
    parts: HashMap<String, usize>,
    choices: HashMap<(usize, String), usize>,
}

impl Parts {
    /// The choice of that name, added on first sight.
    pub fn choice(&mut self, part: String, choice: String) -> &mut Choice {
        let list = &mut self.list;
        let pi = *self.parts.entry(part).or_insert_with_key(|name| {
            let (name, choices) = (name.clone(), Vec::new());
            list.push(Part { name, choices });
            list.len() - 1
        });
        let choices = &mut self.list[pi].choices;
        let ci = *self.choices.entry((pi, choice)).or_insert_with_key(|key| {
            choices.push(Choice {
                name: key.1.clone(),
                levels: BTreeMap::new(),
                at: None,
            });
            choices.len() - 1
        });
        &mut choices[ci]
    }
}
