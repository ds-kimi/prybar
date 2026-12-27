//! VTX version 7 in its two record sizes: the common one, and the one of
//! CS:GO and its branch with topology fields after strip groups and strips.

mod common;

use common::put;
use prybar_mdl::parse_vtx;

const GROUPS: usize = 73;

fn shorts(buf: &mut [u8], at: usize, stride: usize, first: u16) {
    for i in 0..6u16 {
        let at = at + usize::from(i) * stride;
        buf[at..at + 2].copy_from_slice(&(first + i).to_le_bytes());
    }
}

/// One mesh, two strip groups of six vertices, two one-triangle strips in
/// each. `extra` is 8 with the topology fields, whose offset is set.
fn build(extra: usize) -> Vec<u8> {
    let (group, strip) = (25 + extra, 27 + extra);
    let data = GROUPS + 2 * group;
    let each = 2 * strip + 6 * 9 + 12;
    let mut b = vec![0u8; data + 2 * each];
    #[rustfmt::skip]
    put(&mut b, &[
        (0, 7), (20, 1), (28, 1), (32, 36), (36, 1), (40, 8), (44, 1), (48, 8),
        (52, 1), (56, 12), (64, 2), (68, 9),
    ]);
    for g in 0..2 {
        let (at, strips) = (GROUPS + g * group, data + g * each);
        let (verts, idx) = (strips + 2 * strip, strips + 2 * strip + 54);
        let rel = |to: usize| (to - at) as i32;
        #[rustfmt::skip]
        put(&mut b, &[
            (at, 6), (at + 4, rel(verts)), (at + 8, 6), (at + 12, rel(idx)),
            (at + 16, 2), (at + 20, rel(strips)),
            (strips, 3), (strips + strip, 3), (strips + strip + 4, 3),
        ]);
        if extra > 0 {
            put(&mut b, &[(at + 29, rel(idx) + 12), (strips + 31, 100)]);
        }
        shorts(&mut b, verts + 4, 9, g as u16 * 6);
        shorts(&mut b, idx, 2, 0);
    }
    b
}

#[test]
fn both_record_sizes_give_every_triangle() {
    for extra in [0, 8] {
        let vtx = parse_vtx(&build(extra)).unwrap();
        assert_eq!(
            vtx.body_parts[0][0][0].meshes[0],
            [[0, 2, 1], [3, 5, 4], [6, 8, 7], [9, 11, 10]],
            "{extra} extra bytes"
        );
    }
}
