// limits: allow fns -- one type, and each step of naming a material is clearer apart
use std::collections::HashMap;

use prybar_gltf::convention::{Names, Record};

use super::clean;
use crate::body::Plain;
use crate::read::{Material, TextureRef};

/// Looks compared before a material of a repeated name is a new one.
const MAX_LOOKS: usize = 64;

/// A model material, and the glTF material it was made from.
#[derive(Debug, Clone)]
pub struct Made {
    pub name: String,
    pub source: Option<usize>,
    /// The name of the material it is a copy of.
    pub copy_of: Option<String>,
}

/// The model's materials, each made on first use.
pub struct Table<'a> {
    list: &'a [Material],
    record: Option<&'a Record>,
    /// Undoes the numbers Blender adds to material names.
    plain: Plain<'a>,
    /// Names in use, so an invented one is not a real one.
    names: Names,
    of_index: HashMap<Option<usize>, usize>,
    /// By the lower case name they asked for: materials of one name that
    /// look different are numbered.
    of_name: HashMap<String, Vec<usize>>,
    pub made: Vec<Made>,
}

impl<'a> Table<'a> {
    pub fn new(list: &'a [Material], record: Option<&'a Record>) -> Self {
        let recorded = record.into_iter().flat_map(|r| r.materials.keys());
        let real = list.iter().map(|m| m.name.as_str());
        let plain = Plain::new(real.clone(), recorded.cloned().collect());
        let mut names = Names::default();
        // As written, shortened and cleaned: the model holds the last.
        for name in real {
            let short = plain.name(name);
            for name in [name, short, &clean(short)] {
                names.reserve(name);
            }
        }
        Table {
            list,
            record,
            plain,
            names,
            of_index: HashMap::new(),
            of_name: HashMap::new(),
            made: Vec::new(),
        }
    }

    /// The model material for glTF material `index`.
    pub fn get(&mut self, index: Option<usize>) -> usize {
        if let Some(&at) = self.of_index.get(&index) {
            return at;
        }
        let source = index.filter(|&i| i < self.list.len());
        let mut name = source.map_or(String::new(), |i| self.name(&self.list[i].name));
        if name.is_empty() {
            let invented = index.map_or("no_material".into(), |i| format!("material_{i}"));
            name = self.names.unique(&invented, "material");
        }
        let at = self.named(name, source);
        self.of_index.insert(index, at);
        at
    }

    /// A second material that looks like `at`, under another name.
    pub fn copy(&mut self, at: usize) -> usize {
        let Made { name, source, .. } = self.made[at].clone();
        // Not a plain number: the game may well have a `metal_2`.
        let copy = self.names.unique(&format!("{name}_skin_copy"), "material");
        let at = self.add(copy, source);
        self.made[at].copy_of = Some(name);
        at
    }
}

impl Table<'_> {
    /// The texture of model material `at` that places its UVs: the color,
    /// or the normal map when there is no other.
    pub fn placing(&self, at: usize) -> Option<&TextureRef> {
        let source = self.list.get(self.made[at].source?)?;
        let color = source.pbr_metallic_roughness.base_color_texture.as_ref();
        color.or(source.normal_texture.as_ref())
    }

    /// The material `name` that looks like `source`, new if need be.
    fn named(&mut self, name: String, source: Option<usize>) -> usize {
        let same = self.of_name.entry(name.to_lowercase()).or_default();
        let look = |i: Option<usize>| i.map(|i| &self.list[i]);
        // Written twice, as exporters that split meshes do. A few looks
        // of one name are real; comparing with thousands would not end.
        let twin = same.iter().take(MAX_LOOKS);
        let mut twin = twin.filter(|&&at| look(self.made[at].source) == look(source));
        match twin.next() {
            Some(&at) => at,
            None => {
                let next = self.made.len();
                let first = same.is_empty();
                same.push(next);
                let name = match first {
                    true => name,
                    false => self.names.unique(&name, "material"),
                };
                self.add(name, source)
            }
        }
    }

    fn add(&mut self, name: String, source: Option<usize>) -> usize {
        let at = self.made.len();
        self.made.push(Made {
            name,
            source,
            copy_of: None,
        });
        at
    }

    /// A name the export recorded is the game's and stays as it is.
    fn name(&self, raw: &str) -> String {
        let plain = self.plain.name(raw);
        let ours = self.record.is_some_and(|r| r.materials.contains_key(plain));
        if ours {
            plain.to_owned()
        } else {
            clean(plain)
        }
    }
}
