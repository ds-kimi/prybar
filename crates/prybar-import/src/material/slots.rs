// limits: allow fns -- one type; its fields are private to these steps
use std::collections::{HashMap, HashSet};

use prybar_gltf::convention::Record;

use super::families::families;
use super::maps;
use super::table::{Made, Table};
use crate::read::{Gltf, Primitive, TextureRef};
use crate::report::ImportReport;

const EDITED: &str = "A mesh has a material that none of its skins has, as after a change in \
     Blender: it is used for skin 0, the other skins are unchanged";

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
        let slot = match self.known.get(&key) {
            Some(&slot) => slot,
            None => self.add(key, report),
        };
        self.of_primitive.insert(at, slot);
        slot
    }

    fn add(&mut self, key: Vec<usize>, report: &mut ImportReport) -> usize {
        let mut worn = key.clone();
        maps::placed_apart(&self.table, &worn, report);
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
    /// The color texture of `slot` in skin 0, which the UVs follow.
    pub fn color(&self, slot: usize) -> Option<&TextureRef> {
        self.table.color(self.slots.get(slot)?[0])
    }

    /// How many slots there are.
    pub fn count(&self) -> usize {
        self.slots.len()
    }

    /// Leaves out the last skins while they need more than `max`
    /// materials, and tells how many the rest needs.
    pub fn trim(&mut self, max: usize, report: &mut ImportReport) -> usize {
        let mut used: HashSet<usize> = self.first.clone();
        let mut kept = 1;
        for f in 1..self.families.len() {
            let more: HashSet<usize> = self.slots.iter().map(|s| s[f]).collect();
            if used.union(&more).count() > max {
                break;
            }
            used.extend(more);
            kept = f + 1;
        }
        let all = self.families.len();
        if kept < all {
            self.families.truncate(kept);
            report.skins.truncate(kept);
            report.warn(format!(
                "Only the first {kept} of {all} skins were kept: a model has at most {max} \
                 materials, those of every skin together"
            ));
        }
        used.len()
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
