use proptest::prelude::*;
// limits: allow fns -- one generator per part of a spec
use prybar_anim::spec::{Ease, Follow, Keep, Key};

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
pub fn number() -> impl Strategy<Value = f64> {
    prop_oneof![9 => 0.0..1.0f64, 1 => any::<f64>()]
}

fn key() -> impl Strategy<Value = Key> {
    let ease = prop::sample::select(&[Ease::Snap, Ease::Hold, Ease::InOut][..]);
    let space = prop::option::of(name());
    let key = (
        number(),
        name(),
        prop::array::uniform3(number()),
        space,
        ease,
    );
    key.prop_map(|(t, bone, v, space, ease)| Key {
        t,
        bone,
        by: Some(v),
        space,
        ease,
        ..Key::default()
    })
}

fn follow() -> impl Strategy<Value = Follow> {
    let time = || prop::option::of(number());
    let follow = (
        prop::collection::vec(name(), 1..3),
        name(),
        time(),
        time(),
        time(),
    );
    follow.prop_map(|(bones, to, from, till, seat)| Follow {
        bones,
        to,
        from,
        till,
        seat,
        keep: Keep::Motion,
    })
}

pub fn lists() -> impl Strategy<Value = (Vec<Key>, Vec<Follow>)> {
    (
        prop::collection::vec(key(), 0..4),
        prop::collection::vec(follow(), 0..4),
    )
}
