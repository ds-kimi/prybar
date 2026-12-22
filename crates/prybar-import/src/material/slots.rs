// limits: allow fns -- one type; its fields are private to these steps
use std::collections::{HashMap, HashSet};

use prybar_gltf::convention::Record;

use super::families::families;
use super::table::{Made, Table};
use crate::read::{Gltf, Primitive};
use crate::report::ImportReport;

/// Skin slots: meshes that wear the same material in every family share
/// one. Source finds a slot by its material in family 0, so no two slots
/// may share that one.
pub struct Slots<'a> {
    table: Table<'a>,
    families: Vec<Option<usize>>,
    /// Slot of each primitive read, by mesh and place in it.
    of_primitive: HashMap<(usize, usize), usize>,
    /// Slot of each set of materials.
    known: HashMap<Vec<usize>, usize>,
    /// Material per family, for each slot.
    slots: Vec<Vec<usize>>,
    /// Materials some slot wears in family 0.
    first: HashSet<usize>,
}

impl<'a> Slots<'a> {
    pub fn new(gltf: &'a Gltf, record: Option<&'a Record>, report: &mut ImportReport) -> Self {
        Slots {
            table: Table::new(&gltf.materials, record),
            families: families(gltf, report),
            of_primitive: HashMap::new(),
            known: HashMap::new(),
            slots: Vec::new(),
            first: HashSet::new(),
        }
    }

    /// Materials made so far.
    pub fn materials(&self) -> usize {
        self.table.made.len()
    }

    /// The slot of `prim`, which is primitive `at.1` of mesh `at.0`.
    pub fn of(&mut self, prim: &Primitive, at: (usize, usize), report: &mut ImportReport) -> usize {
        if let Some(&slot) = self.of_primitive.get(&at) {
            return slot;
        }
        let worn = prim.extensions.variants.worn();
        let table = &mut self.table;
        let look = |f: &Option<usize>| f.and_then(|v| worn.get(&v).copied().flatten());
        let looks = self.families.iter();
        let key: Vec<usize> = looks
            .map(|f| table.get(look(f).or(prim.material)))
            .collect();
        let slot = match self.known.get(&key) {
            Some(&slot) => slot,
            None => self.add(key, report),
        };
        self.of_primitive.insert(at, slot);
        slot
    }

    fn add(&mut self, key: Vec<usize>, report: &mut ImportReport) -> usize {
        let mut worn = key.clone();
        if !self.first.insert(worn[0]) {
            let copy = self.table.copy(worn[0]);
            let name = |m: usize| &self.table.made[m].name;
            report.fixes.push(format!(
                "Material {} changes with the skin on one mesh and not the same way on another: \
                 the second uses a copy, {}",
                name(worn[0]),
                name(copy)
            ));
            self.first.insert(copy);
            worn[0] = copy;
        }
        self.slots.push(worn);
        self.known.insert(key, self.slots.len() - 1);
        self.slots.len() - 1
    }
}

impl Slots<'_> {
    /// The materials, those of family 0 first and in slot order as
    /// studiomdl leaves them, and the material of each slot per family.
    pub fn finish(self) -> (Vec<Made>, Vec<Vec<u16>>) {
        let made = self.table.made;
        let others = (0..made.len()).filter(|m| !self.first.contains(m));
        let order: Vec<usize> = self.slots.iter().map(|s| s[0]).chain(others).collect();
        let mut place = vec![0u16; made.len()];
        for (at, &m) in order.iter().enumerate() {
            // The material limit was checked: every index fits.
            place[m] = u16::try_from(at).unwrap_or(0);
        }
        let family = |f| self.slots.iter().map(|s| place[s[f]]).collect();
        let skins = (0..self.families.len()).map(family).collect();
        (order.iter().map(|&m| made[m].clone()).collect(), skins)
    }
}
