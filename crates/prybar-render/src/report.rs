use prybar_mdl::ir::ModelIr;
use prybar_scene::mesh::{Bounds, Pick, Scene};
use serde::Serialize;

use crate::surface::Surfaces;
use crate::{Options, MAX_GRID, MAX_SIZE, MIN_SIZE};

/// What a render drew and what it could not find, for people and agents.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Report {
    pub width: u32,
    pub height: u32,
    /// Triangles of the picked body groups and LOD.
    pub triangles: usize,
    pub views: Vec<View>,
    /// Box around the drawn (posed) vertices, Source units, Z up.
    pub bounds_min: [f32; 3],
    pub bounds_max: [f32; 3],
    pub body: Vec<usize>,
    pub skin: usize,
    pub lod: usize,
    /// Name of the sequence asked for.
    pub sequence: Option<String>,
    /// The frame drawn, clamped to the sequence; `None` in bind pose.
    pub frame: Option<f32>,
    /// Every material the drawn triangles use, by model material index.
    pub materials: Vec<MaterialReport>,
    /// Names of the materials drawn as the pink and black checker.
    pub missing: Vec<String>,
    /// Why each of them is missing, and anything else worth knowing.
    pub notes: Vec<String>,
}

/// One camera angle, and where its cell sits in the image.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct View {
    /// Degrees in (-180, 180].
    pub yaw: f32,
    pub pitch: f32,
    pub x: u32,
    pub y: u32,
    pub size: u32,
    /// Triangles that covered at least one pixel of this view.
    pub drawn: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MaterialReport {
    pub index: usize,
    pub name: String,
    pub status: MaterialStatus,
    /// `$basetexture`, as `materials/<path>.vtf`, when the VMT names one.
    pub texture: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MaterialStatus {
    Found,
    /// The VMT itself was not found.
    MissingMaterial,
    /// The VMT names no `$basetexture`.
    NoBaseTexture,
    /// The VMT was found but its base texture was not, or did not decode.
    MissingTexture,
}

/// Rejects options no render can honor, with a sentence for the user.
pub fn check(o: &Options) -> Result<(), String> {
    if !(MIN_SIZE..=MAX_SIZE).contains(&o.size) {
        return Err(format!("Size must be {MIN_SIZE} to {MAX_SIZE} pixels"));
    }
    if !(1..=MAX_GRID).contains(&o.grid) {
        return Err(format!("Grid must be 1 to {MAX_GRID} views"));
    }
    if ![o.yaw, o.pitch, o.frame].iter().all(|v| v.is_finite()) {
        return Err("Yaw, pitch and frame must be finite numbers".into());
    }
    if o.size / crate::sheet::columns(o.grid) < MIN_SIZE {
        return Err(format!(
            "Size {} is too small for {} views: each needs {MIN_SIZE} pixels",
            o.size, o.grid
        ));
    }
    Ok(())
}

/// Rejects a skin, LOD or body group choice the model does not have,
/// rather than drawing a fallback the caller did not ask for.
pub fn pick(ir: &ModelIr, p: &Pick) -> Result<(), String> {
    let skins = ir.skins.len().max(1);
    if p.skin >= skins {
        return Err(format!(
            "Skin {} does not exist; the model has {skins}",
            p.skin
        ));
    }
    let lods = prybar_scene::mesh::lods(ir);
    if p.lod >= lods {
        return Err(format!(
            "LOD {} does not exist; the model has {lods}",
            p.lod
        ));
    }
    bodies(ir, &p.body)
}

impl Report {
    /// Everything but the image size and views, which the sheet fills in.
    pub fn new(
        ir: &ModelIr,
        (scene, vertices): (&Scene, &[f32]),
        o: &Options,
        s: Surfaces,
    ) -> Self {
        let (b, seq) = (
            Bounds::of(vertices),
            o.sequence.and_then(|i| ir.sequences.get(i)),
        );
        let missing = s
            .materials
            .iter()
            .filter(|m| m.status != MaterialStatus::Found);
        let body = (0..ir.body_parts.len()).map(|i| o.pick.body.get(i).copied().unwrap_or(0));
        Self {
            triangles: scene.triangles(),
            bounds_min: b.min,
            bounds_max: b.max,
            body: body.collect(),
            skin: o.pick.skin,
            lod: o.pick.lod,
            sequence: seq.map(|s| s.name.clone()),
            missing: missing.map(|m| m.name.clone()).collect(),
            materials: s.materials,
            notes: s.notes,
            ..Self::default()
        }
    }
}

/// Each body group choice names a sub-model of its part.
fn bodies(ir: &ModelIr, body: &[usize]) -> Result<(), String> {
    if body.len() > ir.body_parts.len() {
        let n = ir.body_parts.len();
        return Err(format!(
            "{} body group choices given; the model has {n} body parts",
            body.len()
        ));
    }
    for (i, (&c, part)) in body.iter().zip(&ir.body_parts).enumerate() {
        let n = part.models.len().max(1);
        if c >= n {
            return Err(format!(
                "Body part {i} ({}) has {n} choices; {c} does not exist",
                part.name
            ));
        }
    }
    Ok(())
}
