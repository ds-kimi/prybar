mod any;

use proptest::prelude::*;
use prybar_anim::spec::End;
use prybar_anim::{bake, rig, Spec};

use crate::model::model;
use any::{chain, limbs, lists, number};

proptest! {
    #[test]
    fn any_spec_bakes_or_says_why(
        (keys, follow) in lists(), (reach, hand) in limbs(),
        chain in prop::option::of(chain()), loops: bool, fps in number(),
    ) {
        let spec = Spec {
            name: "any".into(),
            seconds: Some(1.0),
            fps: Some(fps * 30.0),
            looping: loops,
            end: if loops { End::Stay } else { End::Base },
            keys,
            follow,
            reach,
            hand,
            chain: chain.into_iter().collect(),
            ..Spec::default()
        };
        if let Ok(b) = bake(&model(), &spec) {
            let all = b.frames.iter().flatten();
            let mut all = all.flat_map(|p| p.position.into_iter().chain(p.quat));
            prop_assert!(all.all(f32::is_finite));
        }
    }

    #[test]
    fn any_model_can_be_described(
        parents in prop::collection::vec(-2i32..8, 5), at in any::<f32>(), end in any::<i32>(),
    ) {
        let mut ir = model();
        for (b, p) in ir.bones.iter_mut().zip(parents) {
            (b.parent, b.position[1], b.quat[0]) = (p, at, at);
        }
        ir.animations[1].frames[3].truncate(2);
        ir.animations[1].frames[4][0].position[0] = at;
        ir.ik_chains = vec![prybar_mdl::ir::IkChain { bone: end, ..Default::default() }];
        rig::describe(&ir, Some((1, at)));
        ir.bones[0].position[2] = 3e38;
        let spec = "{\"v\": 1, \"name\": \"a\", \"base\": {\"sequence\": \"work\"}, \"loop\": true}";
        let b = bake(&ir, &Spec::parse(spec.as_bytes()).unwrap()).unwrap();
        let mut all = b.frames.iter().flatten().flat_map(|p| p.position);
        prop_assert!(all.all(f32::is_finite));
    }

    #[test]
    fn any_text_is_read(text in "[{}\\[\\]\":,a-z0-9.]{0,60}") {
        let _ = Spec::parse(text.as_bytes());
    }
}
