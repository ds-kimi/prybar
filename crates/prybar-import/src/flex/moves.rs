use std::collections::BTreeMap;

use prybar_mdl::ir::{Flex, VertexDelta};

/// studiomdl's ramp of a plain `flex`: off at 0, full from 1 on.
const RAMP: [f32; 4] = [0.0, 1.0, 10.0, 11.0];

/// What one flex adds to one vertex.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Move {
    pub flex: u16,
    pub position: [f32; 3],
    pub normal: [f32; 3],
}

/// Whether two vertices are moved alike, within `by`: lips that touch
/// share a place and part when the mouth opens.
pub fn same(a: &[Move], b: &[Move], by: f32) -> bool {
    let near = |x: &[f32; 3], y: &[f32; 3]| x.iter().zip(y).all(|(p, q)| (p - q).abs() <= by);
    let mut pairs = a.iter().zip(b);
    a.len() == b.len()
        && pairs.all(|(x, y)| {
            x.flex == y.flex && near(&x.position, &y.position) && near(&x.normal, &y.normal)
        })
}

/// The flexes of a mesh whose vertices have `moves`, in flex order.
pub fn flexes(moves: &[Vec<Move>]) -> Vec<Flex> {
    let mut all: BTreeMap<u16, Vec<VertexDelta>> = BTreeMap::new();
    // More vertices than an index can name are refused elsewhere.
    for (index, moves) in (0..=u16::MAX).zip(moves) {
        for m in moves {
            all.entry(m.flex).or_default().push(VertexDelta {
                index,
                position: m.position,
                normal: m.normal,
                ..VertexDelta::default()
            });
        }
    }
    let flex = |(desc, deltas): (u16, Vec<VertexDelta>)| Flex {
        desc: i32::from(desc),
        targets: RAMP,
        deltas,
        ..Flex::default()
    };
    all.into_iter().map(flex).collect()
}
