use proptest::prelude::*;
// limits: allow fns -- one generator per part of a spec
use prybar_anim::spec::{Chain, Ease, Follow, Hand, Keep, Key, Like, Pin, Reach, Shape};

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
    let named = prop::sample::select(&[Ease::Snap, Ease::Hold, Ease::InOut][..]);
    let curve = prop::array::uniform4(number()).prop_map(Ease::Curve);
    let ease = prop_oneof![named, curve];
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

fn reach() -> impl Strategy<Value = Reach> {
    let place = prop::option::of(prop::array::uniform3(number()));
    let time = || prop::option::of(number());
    let reach = (name(), name(), place, time(), time(), time(), number());
    reach.prop_map(|(root, to, at, from, till, blend, n)| Reach {
        bone: "L Hand".into(),
        root: (n > 0.5).then_some(root),
        to: Some(to),
        at,
        by: at,
        like: (at.is_none() && n > 0.3).then_some(Like {
            t: Some(n - 0.3),
            ..Like::default()
        }),
        through: at.into_iter().collect(),
        point: at,
        roll: n * 100.0,
        from,
        till,
        blend,
        ..Reach::default()
    })
}

fn hand() -> impl Strategy<Value = Hand> {
    let like = |t| {
        Shape::Like(Like {
            sequence: Some("work".into()),
            frame: None,
            t: Some(t),
        })
    };
    let shape = prop_oneof![
        Just(Shape::Open),
        Just(Shape::Fist),
        number().prop_map(like)
    ];
    (number(), name(), shape).prop_map(|(t, bone, shape)| Hand {
        t,
        bone,
        shape,
        ..Hand::default()
    })
}

pub fn chain() -> impl Strategy<Value = Chain> {
    let time = || prop::option::of(number());
    let pin = (name(), prop::option::of(name()), time(), time());
    let pin = pin.prop_map(|(bone, to, from, till)| Pin {
        bone,
        to,
        from,
        till,
        ..Pin::default()
    });
    let bones = prop::sample::subsequence(vec!["gun", "mag", "shoulder"], 2..4);
    let chain = (bones, prop::collection::vec(pin, 0..3), number(), time());
    chain.prop_map(|(bones, pins, stiffness, gravity)| Chain {
        bones: bones.into_iter().map(String::from).collect(),
        pins: (stiffness > 0.2).then_some(pins),
        stiffness,
        gravity,
        ..Chain::default()
    })
}

pub fn limbs() -> impl Strategy<Value = (Vec<Reach>, Vec<Hand>)> {
    (
        prop::collection::vec(reach(), 0..3),
        prop::collection::vec(hand(), 0..2),
    )
}

pub fn lists() -> impl Strategy<Value = (Vec<Key>, Vec<Follow>)> {
    (
        prop::collection::vec(key(), 0..4),
        prop::collection::vec(follow(), 0..4),
    )
}
