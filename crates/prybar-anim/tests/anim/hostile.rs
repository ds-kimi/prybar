use proptest::prelude::*;
use prybar_anim::spec::{Ease, End, Follow, Keep, Key};
use prybar_anim::{bake, rig, Spec};

use super::model::model;

fn name() -> impl Strategy<Value = String> {
    let known = [
        "gun",
        "mag",
        "shoulder",
        "L Forearm",
        "L Hand",
        "model",
        "parent",
        "no",
    ];
    prop::sample::select(known.to_vec()).prop_map(String::from)
}

/// Mostly sound numbers, some of any kind.
fn number() -> impl Strategy<Value = f64> {
    prop_oneof![9 => 0.0..1.0f64, 1 => any::<f64>()]
}

fn lists() -> impl Strategy<Value = (Vec<Key>, Vec<Follow>)> {
    let ease = prop::sample::select(&[Ease::Snap, Ease::Hold, Ease::InOut][..]);
    let space = prop::option::of(name());
    let key = (
        number(),
        name(),
        prop::array::uniform3(number()),
        space,
        ease,
    );
    let key = key.prop_map(|(t, bone, v, space, ease)| Key {
        t,
        bone,
        by: Some(v),
        space,
        ease,
        ..Key::default()
    });
    let time = || prop::option::of(number());
    let follow = (
        prop::collection::vec(name(), 1..3),
        name(),
        time(),
        time(),
        time(),
    );
    let follow = follow.prop_map(|(bones, to, from, till, seat)| Follow {
        bones,
        to,
        from,
        till,
        seat,
        keep: Keep::Motion,
    });
    (
        prop::collection::vec(key, 0..4),
        prop::collection::vec(follow, 0..4),
    )
}

proptest! {
    #[test]
    fn any_spec_bakes_or_says_why((keys, follow) in lists(), loops: bool, fps in number()) {
        let spec = Spec {
            name: "any".into(),
            seconds: Some(1.0),
            fps: Some(fps * 30.0),
            looping: loops,
            end: if loops { End::Stay } else { End::Base },
            keys,
            follow,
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
        let spec = "{\"v\": 1, \"name\": \"a\", \"base\": {\"sequence\": \"work\"}, \"loop\": true}";
        bake(&ir, &Spec::parse(spec.as_bytes()).unwrap()).unwrap();
    }

    #[test]
    fn any_text_is_read(text in "[{}\\[\\]\":,a-z0-9.]{0,60}") {
        let _ = Spec::parse(text.as_bytes());
    }
}
