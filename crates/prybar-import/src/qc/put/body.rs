use prybar_export::smd::mesh_smd;
use prybar_mdl::ir::{BodyPart, ModelIr};

use super::left::Used;
use super::only::only;
use super::Put;
use crate::qc::path::stem;
use crate::qc::refs::{Ref, What};

/// The reference or LOD mesh `one` asks for.
pub fn put(ir: &ModelIr, (one, refs): (&Ref, &[Ref]), used: &mut Used) -> Put {
    let (at, lod) = match &one.what {
        What::Lod { of, level } => (reference(ir, of, refs), *level),
        _ => (choice(ir, one, refs), 0),
    };
    let Some((part, model)) = at else {
        return Put::Keep;
    };
    used.models.insert((part, model));
    let from = &ir.body_parts[part].models[model];
    match from.lods.get(lod) {
        Some(_) => Put::Text(mesh_smd(ir, from, lod)),
        None => Put::Keep,
    }
}

/// The choice the QC calls `of` where it replaces it by a LOD, or gives
/// it shapes.
pub fn reference(ir: &ModelIr, of: &str, refs: &[Ref]) -> Option<(usize, usize)> {
    let is = |r: &&Ref| r.is_body() && stem(&r.said) == of;
    choice(ir, refs.iter().find(is)?, refs)
}

/// The part of that name and in it the choice named like the file, else
/// the one at the same place. A file named like a choice of any part
/// will do too: groups get renamed. So will the only one.
fn choice(ir: &ModelIr, one: &Ref, refs: &[Ref]) -> Option<(usize, usize)> {
    let What::Body {
        part,
        choice,
        choices,
    } = &one.what
    else {
        return None;
    };
    let file = stem(&one.said);
    let named = |p: usize| called(&ir.body_parts[p], &file);
    let mut parts = ir.body_parts.iter();
    let own = parts.position(|p| p.name.eq_ignore_ascii_case(part));
    if let Some(p) = own {
        let models = &ir.body_parts[p].models;
        // Not one that the QC has another file for.
        let taken = |name: &str| {
            refs.iter()
                .any(|r| r.is_body() && stem(&r.said) == stem(name))
        };
        let free = |c: usize| !models[c].lods.is_empty() && !taken(&models[c].name);
        let place = Some(*choice).filter(|&c| models.len() == *choices && free(c));
        if let Some(m) = named(p).or(place) {
            return Some((p, m));
        }
    }
    let parts = 0..ir.body_parts.len();
    let any = parts.clone().find_map(|p| Some((p, named(p)?)));
    any.or_else(|| only(ir, refs))
}

fn called(part: &BodyPart, file: &str) -> Option<usize> {
    let mut models = part.models.iter();
    models.position(|m| !m.lods.is_empty() && stem(&m.name) == file)
}
