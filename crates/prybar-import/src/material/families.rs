use std::collections::BTreeSet;

use prybar_gltf::convention::{variant_name, MAX_VARIANTS};

use crate::mesh::solid;
use crate::read::Gltf;
use crate::report::ImportReport;
use crate::tree::Tree;

const OWN_FIRST: &str = "The first material variant is not the one shown in the file: what is \
     shown became skin 0, and the variants start at skin 1";
const MIXED: &str = "The meshes do not all show the same skin. Each skin was read as the file \
     lists it, so a mesh that was given a material of another skin does not keep it: change the \
     skin itself, or use a new material";

/// Which look each skin family is, in order: a variant of the file, or
/// `None` for the materials the meshes carry themselves.
///
/// Our own variants are the families, whichever one was shown when the
/// file was saved. In another file skin 0 must be what the author sees,
/// so the meshes' own look comes first unless the first variant is it.
pub fn families((gltf, tree): (&Gltf, &Tree), report: &mut ImportReport) -> Vec<Option<usize>> {
    let list = &gltf.extensions.variants.variants;
    if list.is_empty() {
        return vec![None];
    }
    let ours = list[0].name == variant_name(0);
    let shown = shown((gltf, tree), list.len().min(MAX_VARIANTS), ours);
    let first = usize::from(!ours && !shown.contains(&0));
    if ours && shown.is_empty() {
        report.warn(MIXED);
    }
    let count = list.len().min(MAX_VARIANTS - first);
    if count < list.len() {
        report.warn(format!(
            "The file has {} material variants: the first {count} were kept, as Source \
             allows {MAX_VARIANTS} skins",
            list.len()
        ));
    }
    if first == 1 {
        report.warn(OWN_FIRST);
    }
    let own = std::iter::repeat_n(None, first);
    let out: Vec<_> = own.chain((0..count).map(Some)).collect();
    let name = |f: &Option<usize>| f.map_or("shown in the file".into(), |v| list[v].name.clone());
    report.skins = out.iter().map(name).collect();
    out
}

/// The variants, out of the first `count`, that the file shows on every
/// mesh. In `ours` a material no variant of its mesh has says nothing: it
/// is an edit, and [`super::Slots`] deals with it.
fn shown((gltf, tree): (&Gltf, &Tree), count: usize, ours: bool) -> Vec<usize> {
    let mut left: Vec<usize> = (0..count).collect();
    // What the import leaves out has no say.
    let nodes = tree.order[..tree.shown].iter();
    let meshes: BTreeSet<usize> = nodes.filter_map(|&n| gltf.nodes[n].mesh).collect();
    let meshes = meshes.iter().filter_map(|&m| gltf.meshes.get(m));
    for prim in meshes.flat_map(|m| &m.primitives).filter(|p| solid(p)) {
        let worn = prim.extensions.variants.worn();
        let edit = ours && !worn.values().any(|m| *m == prim.material);
        if !edit {
            left.retain(|v| worn.get(v).is_none_or(|m| *m == prim.material));
        }
    }
    left
}
