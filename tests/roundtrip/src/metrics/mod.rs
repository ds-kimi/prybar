mod body;
mod flex;
mod points;
mod rig;

use prybar_mdl::ModelIr;
use serde::Serialize;

/// What a decompile must preserve for studiomdl to rebuild the same
/// model. Positions and weights are left to the SMD tests: studiomdl
/// re-welds and re-sorts vertices, so only counts survive a rebuild.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Metrics {
    pub bones: Vec<String>,
    pub vertices: usize,
    /// `(name, frames of the first animation)` per sequence.
    pub sequences: Vec<(String, usize)>,
    /// Flex descs that a shape, a rule or an eyelid uses.
    pub flexes: usize,
    pub materials: Vec<String>,
    /// Paths of the `$includemodel` files.
    pub includes: Vec<String>,
    /// `(name, choices)` per body part.
    pub body_parts: Vec<(String, usize)>,
    /// Triangles over every choice, per LOD.
    pub lod_triangles: Vec<usize>,
    /// Per used material slot, its material in every skin family.
    pub skins: Vec<Vec<String>>,
    /// `(name, bone)` in file order.
    pub attachments: Vec<(String, String)>,
    /// Convex pieces of each collision solid.
    pub solids: Vec<usize>,
    /// Model-space position of every bone in the bind pose.
    pub bind: Vec<[f32; 3]>,
    /// Named places and boxes, which studiomdl turns or not.
    pub points: Vec<(String, Vec<f32>)>,
}

impl Metrics {
    pub fn of(ir: &ModelIr) -> Self {
        let vertices = ir
            .body_parts
            .iter()
            .flat_map(|b| &b.models)
            .map(body::referenced)
            .sum();
        let materials = body::used_materials(ir);
        let solids = ir.physics.iter().flat_map(|p| &p.solids);
        Self {
            bones: ir
                .bones
                .iter()
                .map(|b| b.name.to_ascii_lowercase())
                .collect(),
            vertices,
            sequences: rig::sequences(ir),
            flexes: flex::flexes(ir),
            materials,
            includes: points::includes(ir),
            body_parts: body::parts(ir),
            lod_triangles: body::lod_triangles(ir),
            skins: rig::skins(ir),
            attachments: rig::attachments(ir),
            solids: solids.map(|s| s.pieces.len()).collect(),
            bind: rig::bind(ir),
            points: points::points(ir),
        }
    }
}
