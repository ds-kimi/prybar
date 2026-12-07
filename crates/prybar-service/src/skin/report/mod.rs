//! Skin families x material slots, and per material its VMT, every
//! texture it names and what the alpha channel of each one means.

mod alpha;
mod users;
mod vtf_info;

pub(crate) use alpha::is_base;
pub(crate) use users::families;
pub use vtf_info::VtfFacts;

use super::SkinOptions;
use crate::deps::params;
use crate::texture::{chain_with_paths, find_vmt, Place, Sources};
use crate::Result;
use prybar_mdl::ModelIr;
use serde::{Deserialize, Serialize};

/// What the alpha channel of a texture is used for, read from the VMT.
/// Only `none` is safe to paint over; the others change how the model
/// looks (holes, shine, glow) when the alpha changes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlphaRole {
    None,
    Transparency,
    Alphatest,
    EnvmapMask,
    PhongMask,
    SelfillumMask,
    /// The VMT is missing, broken, or uses the alpha in a way not listed.
    #[default]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SkinReport {
    /// The model argument.
    pub model: String,
    /// `families[f][slot]` is the material index family `f` draws in
    /// that slot.
    pub families: Vec<Vec<usize>>,
    /// Slots some mesh draws; the rest of a row is never seen.
    pub used_slots: Vec<usize>,
    pub materials: Vec<SkinMaterial>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SkinMaterial {
    /// Index in the model's material table (`SetSubMaterial` index).
    pub index: usize,
    /// Name as stored in the model, relative to `$cdmaterials`.
    pub name: String,
    /// `materials/...vmt` found first; `None` when missing.
    pub vmt: Option<String>,
    pub found_in: Option<String>,
    pub place: Option<Place>,
    /// Paths tried when the VMT is missing.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tried: Vec<String>,
    /// Skin families that draw it.
    pub families: Vec<usize>,
    /// Alpha role of the base texture.
    pub alpha_role: AlphaRole,
    pub textures: Vec<SkinTexture>,
    /// Meshes that draw it in some family.
    pub users: Vec<User>,
    /// The VMT and the ones it includes, outermost first.
    #[serde(skip)]
    pub chain: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SkinTexture {
    /// The VMT parameter naming it (`$basetexture`, `$bumpmap`, ...).
    pub param: String,
    /// `materials/...vtf`.
    pub path: String,
    pub found_in: Option<String>,
    pub place: Option<Place>,
    /// Header facts; `None` when missing or unreadable (see `error`).
    pub vtf: Option<VtfFacts>,
    pub alpha_role: AlphaRole,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// One mesh drawing a material: body group, its choice, mesh, slot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct User {
    pub bodygroup: String,
    pub choice: String,
    pub mesh: usize,
    pub slot: usize,
}

/// The skin report of `arg` (a `.mdl` or `<package>:<inner path>`).
pub fn report(arg: &str, o: &SkinOptions) -> Result<SkinReport> {
    let (ir, sources) = super::open(arg, o)?;
    Ok(build(&ir, &sources, arg))
}

/// The report for a parsed model searched in `sources`.
pub(crate) fn build(ir: &ModelIr, sources: &Sources, model: &str) -> SkinReport {
    let families = families(ir);
    let used_slots = users::used_slots(ir, &families);
    let draws = |f: usize, i: usize| used_slots.iter().any(|&s| families[f].get(s) == Some(&i));
    let mut users = users::users(ir, &families);
    let mut notes = Vec::new();
    let materials = (ir.materials.iter().enumerate())
        .map(|(i, m)| {
            let mut sm = material(ir, sources, (i, &m.name), &mut notes);
            sm.families = (0..families.len()).filter(|&f| draws(f, i)).collect();
            sm.users = std::mem::take(users.get_mut(i).unwrap_or(&mut Vec::new()));
            sm
        })
        .collect();
    #[rustfmt::skip]
    return SkinReport { model: model.to_owned(), families, used_slots, materials, notes };
}

fn material(
    ir: &ModelIr,
    sources: &Sources,
    at: (usize, &str),
    notes: &mut Vec<String>,
) -> SkinMaterial {
    let (index, name) = at;
    #[rustfmt::skip]
    let mut m = SkinMaterial { index, name: name.to_owned(), ..Default::default() };
    let (tried, found) = find_vmt(ir, name, sources);
    let Some((path, f)) = found else {
        let why = format!("Material {name} not found (tried {})", tried.join(", "));
        (m.tried, _) = (tried, notes.push(why));
        return m;
    };
    let text = String::from_utf8_lossy(&f.bytes).into_owned();
    let (chain, _, broken) = chain_with_paths(text, sources);
    if let Some(b) = &broken {
        notes.push(format!("{path}: patch chain broken ({b:?})"));
    }
    m.textures = (params::named(&chain).into_iter())
        .map(|(p, n)| vtf_info::texture(sources, &chain, p, &n))
        .collect();
    let base = m.textures.first().filter(|t| alpha::is_base(&t.param));
    m.alpha_role = base
        .filter(|_| broken.is_none())
        .map_or(AlphaRole::Unknown, |t| t.alpha_role);
    (m.vmt, m.found_in, m.place, m.chain) = (Some(path), Some(f.location), Some(f.place), chain);
    m
}

impl SkinReport {
    /// The materials one family draws in the used slots, each once, in
    /// slot order.
    pub fn family_materials(&self, family: usize) -> Vec<usize> {
        let mut out: Vec<usize> = Vec::new();
        let row = self.families.get(family).map_or(&[][..], Vec::as_slice);
        for &m in self.used_slots.iter().filter_map(|&s| row.get(s)) {
            if m < self.materials.len() && !out.contains(&m) {
                out.push(m);
            }
        }
        out
    }
}
