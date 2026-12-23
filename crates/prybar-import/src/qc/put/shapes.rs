use prybar_export::qc::ident;
use prybar_export::vta::{vta_of, Frame};
use prybar_mdl::ir::{Flex, ModelIr, SubModel};

use super::body::reference;
use super::left::Used;
use super::{summed::summed, Put};
use crate::flex::flexed;
use crate::qc::refs::{Frames, Ref, What};
use crate::MAX_FLEXES;

const LIDS: &str = "also holds eyelids, which glTF cannot: shape keys changed in the file are not \
     in it. Give the compiled model to --like instead of the QC to keep both";

/// The shapes `one` asks for, each at the frame the QC gives it.
pub fn put(
    ir: &ModelIr,
    (one, refs): (&Ref, &[Ref]),
    used: &mut Used,
    warnings: &mut Vec<String>,
) -> Put {
    let What::Shapes { of, frames, lids } = &one.what else {
        return Put::Keep;
    };
    let at = reference(ir, of, refs);
    let model = at.map(|(part, model)| &ir.body_parts[part].models[model]);
    let Some(model) = model.filter(|m| flexed(m)) else {
        return Put::Keep;
    };
    used.flexes
        .extend(frames.values().flatten().map(|n| key(n)));
    if *lids {
        used.lids = true;
        warnings.push(format!("{}: {:?} {LIDS}", one.at, one.said));
        return Put::Keep;
    }
    let shapes = numbered(ir, model, frames);
    let still = |(name, flexes): &&(String, Vec<Flex>)| {
        !name.is_empty() && flexes.iter().all(|f| f.deltas.is_empty())
    };
    let missing = shapes.iter().filter(still);
    warnings.extend(missing.map(|(name, _)| format!("{}: no shape key {name:?}", one.at)));
    Put::Text(text(ir, model, &shapes))
}

/// Flex names as the QC and the export spell them.
pub fn key(name: &str) -> String {
    ident(name).to_lowercase()
}

/// The name and the flexes, one per mesh, of frames 1, 2 and so on; those
/// the QC does not use are empty.
fn numbered(ir: &ModelIr, model: &SubModel, frames: &Frames) -> Vec<(String, Vec<Flex>)> {
    let last = frames.keys().last().map_or(0, |l| *l.min(&MAX_FLEXES));
    let mut out = vec![Default::default(); last];
    for (at, names) in frames.iter().filter(|f| (1..=last).contains(f.0)) {
        let keys: Vec<String> = names.iter().map(|n| key(n)).collect();
        out[*at - 1] = (names.join("+"), summed(ir, model, &keys));
    }
    out
}

fn text(ir: &ModelIr, model: &SubModel, shapes: &[(String, Vec<Flex>)]) -> String {
    let bases = model.meshes.iter().map(|m| m.vertex_offset);
    let bases: Vec<usize> = bases.map(|b| usize::try_from(b).unwrap_or(0)).collect();
    let mut frames = Vec::new();
    for (label, flexes) in shapes {
        frames.push(Frame {
            label: label.clone(),
            parts: bases.iter().copied().zip(flexes).collect(),
        });
    }
    vta_of(ir, model, &frames)
}
