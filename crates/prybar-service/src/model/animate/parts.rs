use super::boned::open_with;
use super::SpecInput;
use crate::model::render::{games, pick, still, Rendered};
use crate::model::{RenderOptions, BACKDROP};
use crate::texture::Sources;
use crate::{Result, ServiceError};
use prybar_anim::bones::{pieces, Added, Piece};
use serde::Serialize;

/// Pieces told; the biggest come first.
const TOLD: usize = 200;
/// Pieces numbered on the picture, which more would bury.
const NUMBERED: usize = 40;

/// What the mesh of a model is made of, for whoever gives it bones.
#[derive(Debug, Clone, Serialize)]
pub struct Parts {
    pub pieces: Vec<Piece>,
    /// Those not told as well.
    pub pieces_total: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bones: Option<Added>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

/// The connected pieces of the model `arg`, and a picture with their
/// numbers. With `bones` they are added and shown instead, at rest. The
/// picture alone fails when there is nothing to draw.
pub fn parts(
    arg: &str,
    bones: Option<&SpecInput>,
    o: &RenderOptions,
) -> Result<(Parts, Result<Rendered>)> {
    Sources::check_override(o.with.as_deref())?;
    let (ir, bones) = open_with(arg, bones)?;
    let (pieces, pieces_total) = pieces(&ir, TOLD);
    let mut o = o.clone();
    match bones {
        Some(_) => o.show.push("bones".into()),
        None => {
            let body = pick::pick(&ir, &o.bodygroups, o.skin, o.lod)?.body;
            o.marks.extend(marks(&pieces, &body));
        }
    }
    let sources = Sources::for_model(arg, &games()).with_override(o.with.as_deref());
    let picture = still(arg, &ir, (&clear(o), None), &sources);
    let told = Parts {
        pieces,
        pieces_total,
        bones,
        notes: ir.notes,
    };
    match picture {
        Err(e) if !matches!(e, ServiceError::Invalid { .. }) => Err(e),
        picture => Ok((told, picture)),
    }
}

/// From several sides, on a ground the marks can be read on.
fn clear(mut o: RenderOptions) -> RenderOptions {
    o.background = o.background.or(Some(BACKDROP));
    if o.views.is_empty() {
        o.views.push("quad".into());
    }
    o
}

/// The number of each piece in its middle. Only of what is drawn: the other
/// choices of a body part are not.
fn marks(pieces: &[Piece], body: &[usize]) -> Vec<String> {
    let drawn = pieces.iter().filter(|p| body[p.place.0] == p.place.1);
    let mark = |p: &Piece| {
        let [x, y, z] = [0, 1, 2].map(|i| (p.min[i] + p.max[i]) / 2.0);
        format!("{}={x},{y},{z}", p.id)
    };
    drawn.take(NUMBERED).map(mark).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two choices of one part, the second bigger: it has number 1.
    #[test]
    fn only_the_choice_that_is_drawn_gets_numbers() {
        let mut ir = prybar_testkit::models::rig();
        let small = ir.body_parts[0].models[0].clone();
        let mut big = small.clone();
        for mesh in &mut big.lods[0].meshes {
            mesh.triangles.extend(mesh.triangles.clone());
        }
        ir.body_parts[0].models = vec![small, big];
        let (all, _) = pieces(&ir, TOLD);
        assert_eq!(all.len(), 2);
        assert_eq!(marks(&all, &[0]), ["2=2,0,10"]);
        assert_eq!(marks(&all, &[1]), ["1=2,0,10"]);
    }
}
