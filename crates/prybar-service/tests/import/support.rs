// limits: allow fns -- one model and what reads it back
use std::path::Path;

use prybar_gltf::{Alpha, MaterialInfo, Textures};
use prybar_import::{import, Import, Options};
use prybar_mdl::ir::{Material, ModelIr};
use prybar_service::import::{write_materials, Folder, Marks, MaterialsReport, Target};
use prybar_service::texture::Sources;
use prybar_vtf::{EncodeOptions, Image, OutFormat};

/// Textures of the two-skin rig: a gradient per path, lossless.
pub struct Painted;

/// A picture that differs per `path`. Its colors lie on one line, as DXT
/// keeps four of a line per block and can hold nothing else exactly.
pub fn picture(path: &str) -> Image {
    let seed = path.bytes().map(usize::from).sum::<usize>();
    let pixel = |i: usize| {
        let v = i % 16 + i / 16;
        [v * 6 + 30, 220 - v * 6, seed % 200, 255].map(|c| c as u8)
    };
    Image {
        width: 16,
        height: 16,
        rgba: (0..256).flat_map(pixel).collect(),
    }
}

impl Textures for Painted {
    fn material(&mut self, ir: &ModelIr, index: usize) -> Result<MaterialInfo, String> {
        let name = &ir.materials[index].name;
        Ok(MaterialInfo {
            base: Some(format!("models/shared/{name}_d")),
            bump: (name == "skin").then(|| "models/shared/skin_n".into()),
            alpha: match name.as_str() {
                "metal" => Alpha::Mask(0.25),
                _ => Alpha::Opaque,
            },
            double_sided: name == "metal",
            ..MaterialInfo::default()
        })
    }

    fn vtf(&mut self, path: &str) -> Result<Vec<u8>, String> {
        let options = EncodeOptions::new(OutFormat::Bgra8888);
        prybar_vtf::encode(&picture(path), &options).map_err(|e| e.to_string())
    }
}

/// The shared rig with a second skin that changes only the first slot.
pub fn skinned() -> ModelIr {
    let mut ir = prybar_testkit::models::rig();
    ir.materials.push(Material {
        name: "Gold.v2".into(),
        flags: 0,
    });
    ir.skins = vec![vec![0, 1], vec![2, 1]];
    ir.material_dirs = vec!["models/test/".into()];
    ir
}

/// Imports `data` with the files of `dir`, and writes its materials to
/// `dir/out` for a game at `dir/game`.
pub fn run(data: &[u8], dir: &Path, overwrite: bool) -> (Import, MaterialsReport) {
    let opts = Options {
        stem: "My Model".into(),
        ..Options::default()
    };
    let import = import(data, &mut Folder(dir.into()), &opts).unwrap();
    let target = Target {
        out: &dir.join("out"),
        sources: &Sources::games(&[dir.join("game")]),
        overwrite,
        marks: &Marks::default(),
    };
    let report = write_materials(&import, &target).unwrap();
    (import, report)
}
