// limits: allow fns -- the builders only these two tests use
use std::path::Path;

use prybar_service::import::{MaterialsReport, Status};
use prybar_vtf::Vtf;
use serde_json::{json, Value};

use super::support::run;

/// A `.gltf` with one triangle per material, its images next to it.
fn gltf(materials: &Value, images: &Value) -> Vec<u8> {
    let count = |v: &Value| v.as_array().unwrap().len();
    let prim = |m| json!({ "attributes": { "POSITION": 0 }, "material": m });
    let prims: Vec<Value> = (0..count(materials)).map(prim).collect();
    let textures = (0..count(images)).map(|i| json!({ "source": i, "sampler": 0 }));
    let file = json!({
        "asset": { "version": "2.0" }, "nodes": [{ "name": "cube", "mesh": 0 }],
        "meshes": [{ "primitives": prims }], "materials": materials, "images": images,
        "textures": textures.collect::<Vec<_>>(), "samplers": [{ "wrapS": 33071 }],
        "buffers": [{ "uri": "mesh.bin", "byteLength": 36 }],
        "bufferViews": [{ "buffer": 0, "byteLength": 36 }],
        "accessors": [{ "bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3" }],
    });
    file.to_string().into_bytes()
}

/// `mesh.bin`, a JPEG and an oddly sized PNG in a folder of their own.
fn folder() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let corners = [0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    let bytes: Vec<u8> = corners.iter().flat_map(|x| x.to_le_bytes()).collect();
    std::fs::write(dir.path().join("mesh.bin"), bytes).unwrap();
    std::fs::create_dir(dir.path().join("my maps")).unwrap();
    let red = image::RgbImage::from_pixel(8, 8, image::Rgb([200, 40, 40]));
    red.save(dir.path().join("my maps/red.jpg")).unwrap();
    let green = image::RgbaImage::from_pixel(30, 16, image::Rgba([0, 200, 0, 255]));
    green.save(dir.path().join("green.png")).unwrap();
    dir
}

fn textured(name: &str, texture: usize) -> Value {
    json!({ "name": name, "pbrMetallicRoughness": { "baseColorTexture": { "index": texture } } })
}

fn vtf(root: &Path, report: &MaterialsReport, i: usize) -> (u32, u32, [u8; 4], u32) {
    let file = &report.textures[i].file;
    assert!(file.starts_with(root));
    let vtf = Vtf::parse(std::fs::read(file).unwrap()).unwrap();
    let image = vtf.decode(0).unwrap();
    let first = image.rgba[..4].try_into().unwrap();
    (image.width, image.height, first, vtf.header.flags)
}

fn near(got: [u8; 4], want: [u8; 4]) {
    let ok = got.iter().zip(want).all(|(a, b)| a.abs_diff(b) <= 8);
    assert!(ok, "{got:?} vs {want:?}");
}

#[test]
fn files_of_another_tool_are_converted() {
    let dir = folder();
    let color = json!({ "name": "Plain Color", "alphaMode": "BLEND",
        "pbrMetallicRoughness": { "baseColorFactor": [0.5, 0.0, 1.0, 0.5] } });
    let materials = json!([textured("Red Paint", 0), textured("green", 1), color]);
    let images = json!([{ "uri": "my%20maps/red.jpg" }, { "uri": "green.png" }]);
    let (import, report) = run(&gltf(&materials, &images), dir.path(), false);
    assert_eq!(import.ir.material_dirs, ["models/my_model/"]);
    assert_eq!(report.warnings, [""; 0]);
    assert_eq!(report.fixes.len(), 1, "{:?}", report.fixes);
    assert!(report.fixes[0].contains("30x16 to 32x16"));
    let names: Vec<_> = report.textures.iter().map(|t| t.vtf.as_str()).collect();
    assert_eq!(names[0], "materials/models/my_model/red_paint.vtf");
    let red = vtf(dir.path(), &report, 0);
    near(red.2, [200, 40, 40, 255]);
    assert_eq!(
        (red.0, red.1, red.3 & 0xC),
        (8, 8, 0x4),
        "clamped across only"
    );
    near(vtf(dir.path(), &report, 1).2, [0, 200, 0, 255]);
    // Half of linear light is 188 in sRGB; alpha is stored as it is.
    near(vtf(dir.path(), &report, 2).2, [188, 0, 255, 128]);
    let vmt = dir.path().join("out").join(&report.materials[2].vmt);
    assert!(std::fs::read_to_string(vmt)
        .unwrap()
        .contains("\"$translucent\" \"1\""));
}

/// Images that are gone, broken, in another format or out of reach give
/// a checker and the reason; a normal map is left out.
#[test]
fn unreadable_images_never_stop_the_import() {
    let dir = folder();
    let uris = [
        "gone.png",
        "mesh.bin",
        "../../etc/hosts",
        "http://x/a.png",
        "data:,x",
    ];
    let images: Vec<Value> = uris.iter().map(|u| json!({ "uri": u })).collect();
    let mut materials: Vec<Value> = (0..7).map(|i| textured(&format!("m{i}"), i)).collect();
    materials[0]["normalTexture"] = json!({ "index": 0 });
    let (_, report) = run(&gltf(&materials.into(), &images.into()), dir.path(), false);
    assert!(report.materials.iter().all(|m| m.status == Status::Written));
    assert_eq!(report.warnings.len(), 7, "{:#?}", report.warnings);
    let checker = vtf(dir.path(), &report, 0);
    assert_eq!((checker.0, checker.1, checker.3 & 1), (2, 2, 1));
    let vmt = std::fs::read_to_string(dir.path().join("out").join(&report.materials[0].vmt));
    assert!(!vmt.unwrap().contains("$bumpmap"));
}
