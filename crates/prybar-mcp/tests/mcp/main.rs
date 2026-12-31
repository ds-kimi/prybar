//! The MCP server driven the way an agent drives it: an rmcp client over
//! an in-memory pipe for every tool, plus the real binary over stdio.

mod animate;
mod client;
mod config;
mod external;
mod guides;
mod import;
mod model;
mod package;
mod scene;
mod skin;
mod stdio;
mod update;
mod workshop;

#[path = "../../../prybar-mdl/tests/anim/fixture/mod.rs"]
mod anim_fixture;
#[path = "../../../prybar-mdl/tests/common/mod.rs"]
mod mdl_common;
#[path = "../../../prybar-vtf/tests/support/mod.rs"]
mod vtf_support;
