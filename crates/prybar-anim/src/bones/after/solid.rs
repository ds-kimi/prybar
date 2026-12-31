use glam::{DVec3, Vec3};
use prybar_mdl::ir::{ConvexPiece, ModelIr, Physics};

use super::{ragdoll, Extent};
use crate::bones::put::bounds;

/// How far a collision part may stick out of what it stands for.
const SLACK: f64 = 1.0;

/// Gives the new bones, from `first` on, the convex parts of the collision
/// that lie in what they move. Only of a model that collides as one: a
/// ragdoll says itself what goes with what.
pub fn split(ir: &mut ModelIr, first: usize, new: &[Extent], warnings: &mut Vec<String>) {
    let Some(phy) = ir.physics.take() else {
        return;
    };
    if phy.solids.len() != 1 || ir.version == 2531 {
        let what = "The collision stays on the old bones: it has several solids already";
        warnings.push(what.into());
        ir.physics = Some(phy);
        return;
    }
    let old = carrier(ir, &phy);
    let mut parts: Vec<Vec<ConvexPiece>> = vec![Vec::new(); new.len() + 1];
    for piece in &phy.solids[0].pieces {
        let own = holder(piece, new).map_or(0, |i| i + 1);
        parts[own].push(piece.clone());
    }
    told(ir, (old, first), (&parts, new), warnings);
    let bones = std::iter::once(old).chain(first..);
    let used: Vec<_> = bones.zip(parts).filter(|p| !p.1.is_empty()).collect();
    ir.physics = Some(match used.iter().any(|u| u.0 >= first) {
        true => ragdoll::solids(ir, phy, used),
        false => phy,
    });
}

fn told(
    ir: &ModelIr,
    (old, first): (usize, usize),
    (parts, new): (&[Vec<ConvexPiece>], &[Extent]),
    warnings: &mut Vec<String>,
) {
    let each = parts[1..].iter().zip(new).zip(&ir.bones[first..]);
    let without = each.filter(|((p, e), _)| p.is_empty() && e.vertices > 0);
    let without: Vec<&str> = without.map(|(_, b)| b.name.as_str()).collect();
    if !without.is_empty() {
        warnings.push(format!(
            "The collision stays on {}: no convex part of it lies in what {} moves, so that is \
             not solid where it goes",
            ir.bones[old].name,
            without.join(", ")
        ));
    }
    let count = parts.iter().filter(|p| !p.is_empty()).count();
    if count > 1 {
        warnings.push(format!(
            "The collision has {count} solids now: right for a prop_dynamic or an entity of your \
             own, a prop_physics takes it for a ragdoll"
        ));
    }
}

/// The new bone whose box holds `piece`, the smallest of several.
fn holder(piece: &ConvexPiece, new: &[Extent]) -> Option<usize> {
    let points = piece.triangles.iter().flatten();
    let points = points.map(|p| Vec3::from_array(*p).as_dvec3());
    let (min, max) = bounds(points);
    let size = |e: &Extent| (e.max - e.min + DVec3::ONE).element_product();
    let holds = |e: &Extent| {
        let slack = DVec3::splat(SLACK);
        min.cmpge(e.min - slack).all() && max.cmple(e.max + slack).all()
    };
    let some = new
        .iter()
        .enumerate()
        .filter(|(_, e)| min.is_finite() && holds(e));
    some.min_by(|a, b| size(a.1).total_cmp(&size(b.1)))
        .map(|e| e.0)
}

/// The bone of a model that collides as one, as the exporter finds it.
fn carrier(ir: &ModelIr, phy: &Physics) -> usize {
    let name = phy
        .blocks
        .iter()
        .find(|b| b.name == "solid")
        .and_then(|b| b.get("name"));
    let named = |n: &str| ir.bones.iter().position(|b| b.name.eq_ignore_ascii_case(n));
    let piece = phy.solids.first().and_then(|s| s.pieces.first());
    let marked = piece.and_then(|p| usize::try_from(p.bone).ok());
    let marked = marked.filter(|&b| b < ir.bones.len());
    name.and_then(named).or(marked).unwrap_or(0)
}
