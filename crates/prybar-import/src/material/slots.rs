// limits: allow fns -- one type; its fields are private to these steps
use std::collections::{HashMap, HashSet};

use prybar_gltf::convention::Record;

use super::families::families;
use super::table::{Made, Table};
use super::{maps, trim};
use crate::read::{Gltf, Primitive, TextureRef};
use crate::report::ImportReport;
use crate::tree::Tree;

const EDITED: &str = "A mesh has a material that none of its skins has, as after a change in \
     Blender: it is used for skin 0, the other skins are unchanged";

/// Skin slots: meshes that wear the same material in every family share
/// one. Source finds a slot by its material in family 0, so in the end
/// no two may share that one.
pub struct Slots<'a> {
    table: Table<'a>,
    families: Vec<Option<usize>>,
    /// Slot of each primitive read, by mesh and place in it.
    of_primitive: HashMap<(usize, usize), usize>,
    /// Slot of each set of materials.
    known: HashMap<Vec<usize>, usize>,
    /// Material per family, for each slot.
    slots: Vec<Vec<usize>>,
}

impl<'a> Slots<'a> {
    pub fn new(
        (gltf, tree): (&'a Gltf, &Tree),
        record: Option<&'a Record>,
        report: &mut ImportReport,
    ) -> Self {
        Slots {
            table: Table::new(&gltf.materials, record),
            families: families((gltf, tree), report),
            of_primitive: HashMap::new(),
            known: HashMap::new(),
            slots: Vec::new(),
        }
    }

    /// The slot of `prim`, which is primitive `at.1` of mesh `at.0`.
    pub fn of(&mut self, prim: &Primitive, at: (usize, usize), report: &mut ImportReport) -> usize {
        if let Some(&slot) = self.of_primitive.get(&at) {
            return slot;
        }
        let worn = prim.extensions.variants.worn();
        let own = prim.material;
        let look = |f: &Option<usize>| f.and_then(|v| worn.get(&v).copied().flatten());
        let mut looks: Vec<_> = self.families.iter().map(|f| look(f).or(own)).collect();
        // Blender leaves the variants as they were when a mesh is given
        // another material: one that no variant knows is such an edit.
        if own.is_some() && looks[0] != own && !worn.values().any(|m| *m == own) {
            looks[0] = own;
            report.warn(EDITED);
        }
        let table = &mut self.table;
        let key: Vec<usize> = looks.into_iter().map(|m| table.get(m)).collect();
        let next = self.slots.len();
        let slot = *self.known.entry(key.clone()).or_insert(next);
        if slot == next {
            maps::placed_apart(&self.table, &key, report);
            self.slots.push(key);
        }
        self.of_primitive.insert(at, slot);
        slot
    }
}

impl Slots<'_> {
    /// The texture that places the UVs of `slot`, which follow skin 0.
    pub fn placing(&self, slot: usize) -> Option<&TextureRef> {
        self.table.placing(self.slots.get(slot)?[0])
    }

    /// How many slots there are.
    pub fn count(&self) -> usize {
        self.slots.len()
    }

    /// Ends the slots once every mesh is read: leaves out the last skins
    /// while they need more than `max` materials, then gives slots that
    /// share their skin 0 material a copy each. Tells how many materials
    /// there are, and what became of each slot given out before.
    pub fn settle(&mut self, max: usize, report: &mut ImportReport) -> (usize, Vec<usize>) {
        let (kept, used) = trim::fitting(&self.slots, self.families.len(), max);
        let all = self.families.len();
        if kept < all {
            self.families.truncate(kept);
            report.skins.truncate(kept);
            report.warn(format!(
                "Only the first {kept} of {all} skins were kept: a model has at most {max} \
                 materials, those of every skin together"
            ));
        }
        let mut known: HashMap<Vec<usize>, usize> = HashMap::new();
        let mut first = HashSet::new();
        let mut place = Vec::new();
        for mut worn in std::mem::take(&mut self.slots) {
            worn.truncate(kept);
            let next = self.slots.len();
            let slot = *known.entry(worn.clone()).or_insert(next);
            place.push(slot);
            if slot == next {
                if !first.insert(worn[0]) {
                    worn[0] = self.copy(worn[0], report);
                }
                self.slots.push(worn);
            }
        }
        (used, place)
    }

    /// A copy of a material that one mesh changes with the skin and
    /// another does not change the same way.
    fn copy(&mut self, material: usize, report: &mut ImportReport) -> usize {
        let copy = self.table.copy(material);
        let name = |m: usize| &self.table.made[m].name;
        report.fixes.push(format!(
            "Material {} changes with the skin on one mesh and not the same way on another: \
             the second uses a copy, {}",
            name(material),
            name(copy)
        ));
        copy
    }

    /// The materials, those of family 0 first and in slot order as
    /// studiomdl leaves them, and the material of each slot per family.
    pub fn finish(self) -> (Vec<Made>, Vec<Vec<u16>>) {
        let made = self.table.made;
        let mut order: Vec<usize> = self.slots.iter().map(|s| s[0]).collect();
        let mut place: HashMap<usize, u16> = HashMap::new();
        let mut skins = Vec::new();
        for f in 0..self.families.len() {
            let family = self.slots.iter().map(|s| {
                // The material limit was checked: every index fits.
                let next = place.len() as u16;
                *place.entry(s[f]).or_insert_with(|| {
                    if f > 0 {
                        order.push(s[f]);
                    }
                    next
                })
            });
            skins.push(family.collect());
        }
        (order.iter().map(|&m| made[m].clone()).collect(), skins)
    }
}
