//! CPU model scene built from a parsed [`ModelIr`](prybar_mdl::ir::ModelIr):
//! the picked body groups, skin and LOD as flat buffers, bone matrices
//! for any frame of a sequence, skinning and flex deltas. The GUI
//! viewport reads it, and the glTF writer and renderer are built on it,
//! so the three never disagree on what a model looks like. Coordinates stay in Source
//! model space (Z up, inches); each consumer converts on its own side.

pub mod eye;
pub mod flex;
pub mod include;
pub mod material;
pub mod mesh;
pub mod pose;
