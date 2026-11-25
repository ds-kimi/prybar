#[path = "../../../../prybar-mdl/tests/common/mod.rs"]
mod mdl;

use prybar_mdl::ir::ModelIr;

/// The parser tests' synthetic v49 model with its VVD and VTX loaded.
pub fn sample() -> ModelIr {
    let mut ir = prybar_mdl::parse(&mdl::build()).unwrap();
    let vvd = prybar_mdl::parse_vvd(&mdl::geometry::vvd()).unwrap();
    let vtx = prybar_mdl::parse_vtx(&mdl::geometry::vtx()).unwrap();
    prybar_mdl::load_geometry(&mut ir, &vvd, &vtx).unwrap();
    ir
}
