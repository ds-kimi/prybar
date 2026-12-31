//! End-to-end runs of the `prybar` binary against synthetic fixtures.

mod agent;
mod animate;
mod batch;
mod fixture;
mod images;
mod import;
mod model;
mod package;
mod packed;
mod scene;
mod stdout;
mod tools;
mod update;
mod workshop;

#[path = "../../../prybar-mdl/tests/common/mod.rs"]
mod mdl_common;
#[path = "../../../prybar-vtf/tests/support/mod.rs"]
mod vtf_support;
