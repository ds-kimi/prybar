use super::clip::Clip;
use super::file::{at, Glb};
use super::nodes::{name, world};
use super::piece::Piece;
use super::skins;
use super::vertex::Skin;
use glam::DMat4;
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct Joint {
    pub name: String,
    pub parent: String,
    /// Bind pose in world space, inches, from the inverse bind matrix.
    pub bind: DMat4,
}

/// What must survive a trip through Blender, in an order that does not
/// depend on how the file lists things.
#[derive(Debug, Clone)]
pub struct Scene {
    /// Names as the skin lists them.
    pub joint_order: Vec<String>,
    pub joints: Vec<Joint>,
    pub pieces: Vec<Piece>,
    pub clips: Vec<Clip>,
    pub materials: Vec<String>,
    pub variants: Vec<String>,
    /// `attachment:` nodes in the world, by name.
    pub attachments: Vec<(String, DMat4)>,
}

impl Scene {
    pub fn read(glb: &Glb) -> Result<Self, String> {
        let world = world(glb);
        let (place, mut joints) = joints(glb, &world).ok_or("unreadable skin")?;
        let joint_order: Vec<String> = joints.iter().map(|j| j.name.clone()).collect();
        joints.sort_by(|a, b| a.name.cmp(&b.name));
        let clip =
            |a| Clip::read(glb, a).ok_or_else(|| format!("unreadable animation {}", name(a)));
        let clips = glb.list("animations").iter().map(clip);
        let mut clips = clips.collect::<Result<Vec<_>, _>>()?;
        clips.sort_by(|a, b| a.name.cmp(&b.name));
        let mut materials: Vec<String> = glb.list("materials").iter().map(name).collect();
        materials.sort();
        let rank = |n: &String| joints.partition_point(|j: &Joint| j.name < *n);
        let rank: Vec<usize> = joint_order.iter().map(rank).collect();
        let skin = Skin { place, rank: &rank };
        Ok(Self {
            joint_order,
            joints,
            pieces: pieces(glb, &world, skin)?,
            clips,
            materials,
            variants: skins::declared(glb),
            attachments: attachments(glb, &world),
        })
    }
}

fn attachments(glb: &Glb, world: &[DMat4]) -> Vec<(String, DMat4)> {
    let nodes = glb
        .list("nodes")
        .iter()
        .map(name)
        .zip(world.iter().copied());
    let mut out: Vec<_> = nodes.filter(|n| n.0.starts_with("attachment:")).collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn pieces(glb: &Glb, world: &[DMat4], skin: Skin) -> Result<Vec<Piece>, String> {
    let nodes = glb.list("nodes").iter().zip(world);
    let mut out = Vec::new();
    for (node, own) in nodes.filter(|(n, _)| !n["mesh"].is_null()) {
        let own = Skin {
            place: *own,
            ..skin
        };
        let skin = if node["skin"].is_null() { own } else { skin };
        let piece = Piece::read(glb, node, skin);
        out.push(piece.ok_or_else(|| format!("unreadable mesh {}", name(node)))?);
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

/// The matrix that places skinned vertices in the bind pose, and the
/// joints of the first skin (prybar and Blender write one).
fn joints(glb: &Glb, world: &[DMat4]) -> Option<(DMat4, Vec<Joint>)> {
    let Some(skin) = glb.list("skins").first() else {
        return Some((DMat4::IDENTITY, Vec::new()));
    };
    let ids: Vec<usize> = skin["joints"].as_array()?.iter().filter_map(at).collect();
    let (ibm, _) = glb.numbers(&skin["inverseBindMatrices"])?;
    let ibm: Vec<DMat4> = ibm
        .as_chunks()
        .0
        .iter()
        .map(DMat4::from_cols_array)
        .collect();
    let place = *world.get(*ids.first()?)? * *ibm.first()?;
    let nodes = glb.list("nodes");
    let holds = |n: &&Value, i: usize| {
        let kids = n["children"].as_array();
        kids.is_some_and(|k| k.iter().any(|k| at(k) == Some(i)))
    };
    let joint = |(&i, m): (&usize, &DMat4)| Joint {
        name: nodes.get(i).map(name).unwrap_or_default(),
        parent: nodes
            .iter()
            .find(|n| holds(n, i))
            .map(name)
            .unwrap_or_default(),
        bind: place * m.inverse(),
    };
    Some((place, ids.iter().zip(&ibm).map(joint).collect()))
}
