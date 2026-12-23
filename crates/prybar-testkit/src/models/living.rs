// limits: allow lines -- plain literals, clearer whole
use prybar_mdl::ir::{
    Attachment, Event, Flex, FlexController, FlexOp, FlexRule, Hitbox, HitboxSet, IkChain, IkLock,
    ModelIr, PoseParam, VertexDelta,
};

use super::{animated, solid};

/// A model with some of everything but eyes and `$includemodel`:
/// a blend, delta layers, a stereo flex, attachments, hitboxes, IK and
/// physics.
pub fn living() -> ModelIr {
    let mut ir = animated();
    ir.name = "test/living.mdl".into();
    // Source gives flexes only to a body part without a choice.
    ir.body_parts[0].models.truncate(1);
    ir.body_parts[0].base = 1;
    ir.surface_prop = "flesh".into();
    ir.key_values = "prop_data { \"base\" \"Wooden.Small\" }".into();
    ir.mass = 42.0;
    ir.pose_params = vec![PoseParam {
        name: "aim_yaw".into(),
        start: -45.0,
        end: 45.0,
        ..PoseParam::default()
    }];
    sequences(&mut ir);
    face(&mut ir);
    hung(&mut ir);
    ir.physics = Some(solid::boxes(42.0));
    ir
}

/// `swing`, `delta` (a `predelta`), `post` (a `delta`) and `look`, which
/// blends two animations.
fn sequences(ir: &mut ModelIr) {
    let mut other = ir.animations[0].clone();
    other.frames.iter_mut().for_each(|f| f[1].position[0] = 2.0);
    ir.animations.push(other);
    for (anim, name) in ir.animations.iter_mut().zip(["swing", "offset", "side"]) {
        (anim.name, anim.frame_count) = (format!("a_{name}"), anim.frames.len());
    }
    let like = ir.sequences[1].clone();
    let mut named = |name: &str| {
        let mut seq = like.clone();
        seq.name = name.into();
        ir.sequences.push(seq);
    };
    named("post");
    named("look");
    let [swing, delta, post, look] = &mut ir.sequences[..] else {
        return;
    };
    (delta.flags, post.flags) = (4, 4 | 0x10);
    look.anims = vec![0, 2];
    (look.group_size, look.param_index) = ([2, 1], [0, -1]);
    (look.param_start[0], look.param_end[0]) = (-45.0, 45.0);
    swing.flags = 1;
    (swing.activity_name, swing.activity_weight) = ("ACT_WALK".into(), 3);
    (swing.fade_in, swing.fade_out) = (0.4, 0.1);
    swing.bone_weights = vec![1.0, 0.5];
    swing.events = vec![Event {
        cycle: 0.5,
        name: "AE_FOOTSTEP".into(),
        ..Event::default()
    }];
    swing.ik_locks = vec![IkLock {
        pos_weight: 1.0,
        ..IkLock::default()
    }];
}

/// `smile` as a left and right pair, and a mono `frown`, on the quad.
fn face(ir: &mut ModelIr) {
    ir.flex_descs = ["base", "smileL", "smileR", "frown"]
        .map(String::from)
        .into();
    let delta = |index, side, x| VertexDelta {
        index,
        side,
        position: [x, 0.0, 0.5],
        ..VertexDelta::default()
    };
    let flex = |desc, partner, deltas| Flex {
        desc,
        partner,
        targets: [0.0, 1.0, 1.0, 2.0],
        deltas,
        ..Flex::default()
    };
    let mesh = &mut ir.body_parts[0].models[0].meshes[0];
    mesh.vertex_count = 4;
    mesh.flexes = vec![
        flex(
            1,
            2,
            vec![delta(0, 0, 1.0), delta(1, 255, 2.0), delta(2, 128, 3.0)],
        ),
        flex(3, 0, vec![delta(2, 0, -1.0)]),
    ];
    mesh.flex_count = 2;
    let slider = |name: &str| FlexController {
        kind: "phoneme".into(),
        name: name.into(),
        min: -1.0,
        max: 1.0,
    };
    ir.flex_controllers = vec![slider("smile"), slider("frown")];
    let rule = |flex, from| FlexRule {
        flex,
        ops: vec![FlexOp::Fetch(from), FlexOp::Const(0.5), FlexOp::Mul],
    };
    ir.flex_rules = vec![rule(1, 0), rule(2, 0), rule(3, 1)];
}

/// What hangs from the two bones.
fn hung(ir: &mut ModelIr) {
    let at = |name: &str, bone, local| Attachment {
        name: name.into(),
        bone,
        local,
        flags: 0,
    };
    let turned = [
        [0.0, -1.0, 0.0, 1.0],
        [1.0, 0.0, 0.0, 2.0],
        [0.0, 0.0, 1.0, 3.0],
    ];
    let plain = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, -4.0],
        [0.0, 0.0, 1.0, 5.0],
    ];
    ir.attachments = vec![at("muzzle", 1, turned), at("eyes", 0, plain)];
    ir.ik_chains = vec![IkChain {
        name: "hand".into(),
        bone: 1,
        ..IkChain::default()
    }];
    let hitbox = |bone, group| Hitbox {
        bone,
        group,
        min: [-1.0; 3],
        max: [2.0, 3.0, 4.0],
        ..Hitbox::default()
    };
    ir.hitbox_sets = vec![HitboxSet {
        name: "default".into(),
        hitboxes: vec![hitbox(0, 2), hitbox(1, 4)],
    }];
    ir.bones[1].surface_prop = "metal".into();
}
