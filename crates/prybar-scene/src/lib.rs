//! CPU model scene built from a parsed [`ModelIr`](prybar_mdl::ir::ModelIr):
//! the picked body groups, skin and LOD as flat buffers, bone matrices
//! for any frame of a sequence, skinning and flex deltas. The GUI
//! viewport, the glTF writer and the renderer all read it, so the three
//! never disagree on what a model looks like. Coordinates stay in Source
//! model space (Z up, inches); each consumer converts on its own side.

pub mod flex;
pub mod mesh;
pub mod pose;
