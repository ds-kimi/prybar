use super::fixtures::{extracted, ir};
use crate::skin::work::extract_with;
use crate::skin::{status, ExtractOptions, MANIFEST};

/// Blender names materials after their picture: `a.png` next to `a`
/// must not write its UV template over the one of `a`.
#[test]
fn a_material_named_like_a_picture_has_its_own_template() {
    let tmp = tempfile::tempdir().unwrap();
    let (sources, g1) = super::tree::tree(tmp.path());
    let vmt = "VertexLitGeneric { $basetexture models/t/a_n }";
    std::fs::write(g1.join("materials/models/t/a.png.vmt"), vmt).unwrap();
    let mut ir = ir();
    ir.materials[1].name = "a.png".into();
    let dir = tmp.path().join("work");
    let o = ExtractOptions::default();
    let r = extract_with(&ir, &sources, "m.mdl", &dir, &o).unwrap();
    let files = r.files.iter().filter(|f| f.uses[0].material != "b_alt");
    let mut made: Vec<_> = files.map(|f| f.uv_template.clone().unwrap()).collect();
    assert_eq!(made.len(), 2);
    made.dedup();
    assert_eq!(made.len(), 2, "{made:?}");
}

/// Notepad and Windows PowerShell save UTF-8 with a byte order mark.
#[test]
fn a_manifest_with_a_byte_order_mark_is_read() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = extracted(tmp.path(), &ExtractOptions::default());
    let man = std::fs::read_to_string(dir.join(MANIFEST)).unwrap();
    std::fs::write(dir.join(MANIFEST), format!("\u{feff}{man}")).unwrap();
    assert_eq!(status(&dir).unwrap().unchanged, 3);
}
