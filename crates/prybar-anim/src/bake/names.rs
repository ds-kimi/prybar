use std::collections::BTreeMap;

use prybar_mdl::ir::Bone;

use crate::spec::hint;
use crate::Error;

/// Whose axes, or who holds a bone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Space {
    Model,
    Parent,
    Bone(usize),
}

/// Finds bones by the names a spec uses.
pub struct Names<'a> {
    pub bones: &'a [Bone],
    short: &'a BTreeMap<String, String>,
}

impl<'a> Names<'a> {
    /// Refuses short names for bones that are not there, used or not.
    pub fn new(bones: &'a [Bone], short: &'a BTreeMap<String, String>) -> Result<Self, Error> {
        let names = Names { bones, short };
        for (short, bone) in short {
            names.find(&format!("names.{short}"), bone, false)?;
        }
        Ok(names)
    }

    pub fn bone(&self, at: &str, name: &str) -> Result<usize, Error> {
        match self.short.get(name) {
            Some(bone) => self.find(at, bone, false),
            None => self.find(at, name, true),
        }
    }

    pub fn space(&self, at: &str, name: &str) -> Result<Space, Error> {
        match name {
            "model" => Ok(Space::Model),
            "parent" => Ok(Space::Parent),
            _ => self.bone(at, name).map(Space::Bone),
        }
    }

    fn find(&self, at: &str, name: &str, or_short: bool) -> Result<usize, Error> {
        let same = |b: &Bone| b.name == name;
        let like = |b: &Bone| b.name.eq_ignore_ascii_case(name);
        let found = self.bones.iter().position(same);
        found
            .or_else(|| self.bones.iter().position(like))
            .ok_or_else(|| {
                let short = self.short.keys().filter(|_| or_short).map(String::as_str);
                let known = short.chain(self.bones.iter().map(|b| b.name.as_str()));
                Error::spec(
                    at,
                    format!("the model has no bone {name:?}.{}", hint(name, known)),
                )
            })
    }
}
