//! Which materials are eyes, read from VMT files.

use prybar_gltf::{Iris, Textures};
use prybar_mdl::ir::{Material, ModelIr};
use prybar_service::texture::{GltfTextures, Sources};

/// The iris of a material whose VMT is `text`.
fn iris(text: &str) -> Option<Iris> {
    let tmp = tempfile::tempdir().unwrap();
    let write = |name: &str, text: &str| {
        let file = tmp.path().join("materials/m").join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    };
    write("eye.vmt", text);
    write("shared.vmt", "Eyes { $basetexture m/white $iris m/shared }");
    let mdl = tmp.path().join("models/m/a.mdl");
    std::fs::create_dir_all(mdl.parent().unwrap()).unwrap();
    std::fs::write(&mdl, b"").unwrap();
    let ir = ModelIr {
        materials: vec![Material {
            name: "eye".into(),
            flags: 0,
        }],
        material_dirs: vec!["m\\".into()],
        ..ModelIr::default()
    };
    let sources = Sources::for_model(&mdl.to_string_lossy(), &[]);
    let mut src = GltfTextures { sources: &sources };
    src.material(&ir, 0).unwrap().iris
}

#[test]
fn only_eye_shaders_have_an_iris() {
    let some = |path: &str, refract| {
        Some(Iris {
            path: path.into(),
            refract,
        })
    };
    assert_eq!(iris("\"eyes\" { $iris M\\Pupil }"), some("m/pupil", false));
    assert_eq!(iris("Eyes_dx8 { $iris m/a }"), some("m/a", false));
    assert_eq!(iris("EyeRefract { $iris m/a }"), some("m/a", true));
    assert_eq!(iris("VertexLitGeneric { $iris m/a }"), None);
    assert_eq!(iris("EyeGlint { $iris m/a }"), None);
    assert_eq!(iris("Eyes { $basetexture m/a }"), None);
}

#[test]
fn a_patched_eye_has_the_shader_of_what_it_patches() {
    let patch = "patch { include materials/m/shared.vmt replace { $iris m/red } }";
    let red = iris(patch).unwrap();
    assert_eq!((red.path.as_str(), red.refract), ("m/red", false));
}
