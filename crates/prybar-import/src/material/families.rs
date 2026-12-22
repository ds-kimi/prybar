use prybar_gltf::convention::{variant_name, MAX_VARIANTS};

use crate::read::Gltf;
use crate::report::ImportReport;

/// Which look each skin family is, in order: a variant of the file, or
/// `None` for the materials the meshes carry themselves.
///
/// Our own variants are the families, whichever one was shown when the
/// file was saved. In another file skin 0 must be what the author sees,
/// so the meshes' own look comes first unless the first variant is it.
pub fn families(gltf: &Gltf, report: &mut ImportReport) -> Vec<Option<usize>> {
    let list = &gltf.extensions.variants.variants;
    if list.is_empty() {
        return vec![None];
    }
    let ours = list[0].name == variant_name(0);
    let first = usize::from(!ours && !shown_first(gltf));
    let count = list.len().min(MAX_VARIANTS - first);
    if count < list.len() {
        report.warn(format!(
            "The file has {} material variants: the first {count} were kept, as Source \
             allows {MAX_VARIANTS} skins",
            list.len()
        ));
    }
    if first == 1 {
        report.warn(
            "No material variant is first and shown as the file was saved, so skin 0 is what \
             the file shows and its variants start at skin 1",
        );
    }
    let own = std::iter::repeat_n(None, first);
    let out: Vec<_> = own.chain((0..count).map(Some)).collect();
    let name = |f: &Option<usize>| f.map_or("shown in the file".into(), |v| list[v].name.clone());
    report.skins = out.iter().map(name).collect();
    out
}

/// Whether the first variant is what every mesh shows.
fn shown_first(gltf: &Gltf) -> bool {
    let mut prims = gltf.meshes.iter().flat_map(|m| &m.primitives);
    prims.all(|p| {
        let maps = p.extensions.variants.mappings.iter();
        let mut first = maps.filter(|m| m.variants.contains(&0));
        first.all(|m| m.material == p.material)
    })
}
