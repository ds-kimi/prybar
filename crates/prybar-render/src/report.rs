use prybar_mdl::ir::ModelIr;
use prybar_scene::mesh::{Bounds, Scene};
use serde::Serialize;

use crate::film::{Moment, Trail};
use crate::marker::Marker;
use crate::overlay::Spot;
use crate::surface::Surfaces;
use crate::view::{Angle, Axis};
use crate::{Options, MAX_GRID, MAX_SIZE, MIN_SIZE};

/// What a render drew and what it could not find, for people and agents.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Report {
    pub width: u32,
    pub height: u32,
    /// Triangles of the picked body groups and LOD.
    pub triangles: usize,
    pub views: Vec<View>,
    /// The positions asked for, in model space.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub markers: Vec<Marker>,
    /// The paths asked for.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub trails: Vec<Trail>,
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
    /// `+x`, `top`, `3d`... when views were asked for by name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<&'static str>,
    /// Units across the view; in perspective, at the depth of `center`.
    pub span: f32,
    /// The model-space point in the middle of the view.
    pub center: [f32; 3],
    /// Exact views only: model units along the bottom edge and up the
    /// left one. A spot a third of the way across is a third of the way
    /// from `from` to `to`, at any scale the image is shown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub across: Option<Axis>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub up: Option<Axis>,
    /// Where each marker is in this view, by its `id`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub spots: Vec<Spot>,
    /// What a cell of a film shows, and when.
    #[serde(flatten)]
    pub moment: Option<Moment>,
}

impl View {
    /// Puts the view at `(x, y)` of the sheet.
    pub(crate) fn place(&mut self, x: u32, y: u32) {
        (self.x, self.y) = (x, y);
        for s in &mut self.spots {
            (s.x, s.y) = (s.x + x as f32, s.y + y as f32);
        }
    }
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
    let cells = crate::sheet::cells(o);
    if o.size / crate::sheet::columns(cells) < MIN_SIZE {
        return Err(format!(
            "Size {} is too small for {cells} views: each needs {MIN_SIZE} pixels",
            o.size
        ));
    }
    views(o)
}

/// The options that go with exact views and markers.
fn views(o: &Options) -> Result<(), String> {
    if o.views.len() > MAX_GRID as usize {
        return Err(format!("Views must be 1 to {MAX_GRID}"));
    }
    if o.grid > 1 && !o.views.is_empty() {
        return Err(
            "Grid turns the camera around the model; leave it out when naming views".into(),
        );
    }
    if o.span.is_some_and(|s| !(1e-3..=1e6).contains(&s)) {
        return Err("Span must be 0.001 to 1000000 units".into());
    }
    if o.slice.is_some_and(|s| s.is_nan() || s.abs() > 1e7) {
        return Err("Slice must be a finite number of units".into());
    }
    if o.ruler && o.views.iter().all(|a| *a == Angle::Free) {
        return Err(
            "Ruler needs an exact view (+x, -x, +y, -y, top, bottom): perspective has no single scale".into(),
        );
    }
    Ok(())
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
