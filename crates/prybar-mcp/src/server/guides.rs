//! The agent docs served as MCP resources, so an agent that only has the
//! server (no repo checkout) can still read the tutorials. Compiled in, so
//! the text always matches the binary's tools.

use prybar_service::model::ANIMATE_SCHEMA;
use rmcp::model::{ReadResourceResult, Resource, ResourceContents};

const SCHEME: &str = "prybar://guides/";
/// The format of an animation spec, as JSON.
const SPEC: &str = "prybar://animate/schema";

/// `(name, description, text)`; the URI is `prybar://guides/<name>`.
const GUIDES: [(&str, &str, &str); 9] = [
    ("skins", "Tutorial: reskin a model (list_skins, extract_skins, edit, skin_status, apply_skins, render before and after, ship) and the mistakes to avoid. Read first for any texture or skin change.", include_str!("../../../../docs/agents/skins.md")),
    ("animate", "Tutorial: make an animation (reload, swing, door, wave, rope, tail): the loop from the rig to a finished sequence, what makes motion look right, traps, and a tested spec per kind. Read first for any animation work.", include_str!("../../../../plugins/prybar/skills/prybar/animate.md")),
    ("blender", "Tutorial: edit a model in Blender and put it back in the game, or bring in a new one, with a Blender MCP server, a shell or by hand: exact Blender Python for import and export, object names (body groups, LODs, collision, attachments), limits. Read first for any Blender, glTF or .blend work.", include_str!("../../../../docs/agents/blender.md")),
    ("textures", "VTF formats (DXT1, DXT5, BGRA8888), sizes, normal maps, flags, and encode_texture with `like`.", include_str!("../../../../docs/agents/textures.md")),
    ("usecases", "Recipes with exact CLI and MCP calls for every task.", include_str!("../../../../docs/agents/usecases.md")),
    ("errors", "Every error message, its cause and the fix.", include_str!("../../../../docs/agents/errors.md")),
    ("troubleshooting", "studiomdl, config, game detection and limits.", include_str!("../../../../docs/agents/troubleshooting.md")),
    ("parity", "Which feature is in the GUI, the CLI and MCP.", include_str!("../../../../docs/agents/parity.md")),
    ("reporting-bugs", "How to report a prybar bug: two explicit yeses, redacted paths, no game files.", include_str!("../../../../docs/agents/reporting-bugs.md")),
];

pub fn list() -> Vec<Resource> {
    let spec = Resource::new(SPEC, "animate-schema")
        .with_description("The format of the specs animate_model takes: every field, and an example of every block. Read before writing one.")
        .with_mime_type("application/json")
        .with_size(ANIMATE_SCHEMA.len() as u64);
    let guides = GUIDES.iter().map(|(name, desc, text)| {
        Resource::new(format!("{SCHEME}{name}"), *name)
            .with_description(*desc)
            .with_mime_type("text/markdown")
            .with_size(text.len() as u64)
    });
    guides.chain([spec]).collect()
}

pub fn read(uri: &str) -> Option<ReadResourceResult> {
    if uri == SPEC {
        let body = ResourceContents::text(ANIMATE_SCHEMA, uri).with_mime_type("application/json");
        return Some(ReadResourceResult::new(vec![body]));
    }
    let name = uri.strip_prefix(SCHEME)?;
    let (_, _, text) = GUIDES.iter().find(|(n, _, _)| *n == name)?;
    let body = ResourceContents::text(*text, uri).with_mime_type("text/markdown");
    Some(ReadResourceResult::new(vec![body]))
}
