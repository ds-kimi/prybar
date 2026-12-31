use prybar_anim::{bake, Spec};

use super::things::rope;
use super::{same, shown, with};

#[test]
fn a_rope_gets_a_row_that_bends() {
    let mut ir = rope();
    let made = with(&mut ir, r#"[{"name": "rope", "chain": 6}]"#).unwrap();
    let at: Vec<_> = made.added.iter().map(|b| b.at).collect();
    // Along the longest side, from the top.
    assert_eq!((at[0], at[5]), ([5.0, 1.0, 60.0], [5.0, 1.0, 10.0]));
    assert_eq!(
        (&*made.added[0].name, &*made.added[5].parent),
        ("rope1", "rope5")
    );
    let vertices = &ir.body_parts[0].models[0].vertices;
    for v in vertices {
        let sum: f32 = v.weights.iter().map(|w| w.1).sum();
        assert!((sum - 1.0).abs() < 1e-5 && v.weights.len() <= 2);
    }
    assert!(vertices.iter().any(|v| v.weights.len() == 2));
    same(&rope(), &ir);
    // The row is what a `chain` block hangs and swings.
    let swing = br#"{"v": 1, "name": "swing", "seconds": 1,
        "keys": [{"t": 0.3, "bone": "rope1", "move": [20, 0, 0]}],
        "chain": [{"from": "rope1", "to": "rope6"}]}"#;
    let baked = bake(&ir, &Spec::parse(swing).unwrap()).unwrap();
    let last = shown(&ir, baked.frames.last().unwrap());
    let moved = last.iter().map(|v| v.x).sum::<f32>() / last.len() as f32;
    assert!(
        last.iter().all(|v| v.is_finite()) && moved > 15.0,
        "{moved}"
    );
}

#[test]
fn a_row_goes_the_way_it_is_told() {
    let mut ir = rope();
    let made = with(&mut ir, r#"[{"name": "r", "chain": 3, "axis": "z"}]"#).unwrap();
    assert_eq!(made.added[1].at, [5.0, 1.0, 20.0]);
    // Rings are 5 apart: bones 2 apart have none for some.
    let made = with(&mut rope(), r#"[{"name": "r", "chain": 60}]"#).unwrap();
    let few = |w: &String| w.contains("moves no vertices");
    assert!(made.warnings.iter().any(few));
}
