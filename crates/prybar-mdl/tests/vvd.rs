//! VVD fixup tables: the order they give, and what they may cost.

mod common;

use common::put;
use prybar_mdl::parse_vvd;

const TABLE: usize = 64;

/// `count` vertices whose x is their index, and `(start, count)` fixups.
fn build(count: usize, fixups: &[(i32, i32)]) -> Vec<u8> {
    let pool = TABLE + fixups.len() * 12;
    let end = pool + count * 48;
    let mut buf = vec![0u8; end];
    buf[..4].copy_from_slice(b"IDSV");
    #[rustfmt::skip]
    put(&mut buf, &[
        (4, 4), (12, 1), (16, count as i32), (48, fixups.len() as i32),
        (52, TABLE as i32), (56, pool as i32), (60, end as i32),
    ]);
    for (i, &(start, n)) in fixups.iter().enumerate() {
        put(
            &mut buf,
            &[(TABLE + i * 12 + 4, start), (TABLE + i * 12 + 8, n)],
        );
    }
    for i in 0..count {
        put(
            &mut buf,
            &[(pool + i * 48 + 16, (i as f32).to_bits() as i32)],
        );
    }
    buf
}

#[test]
fn fixups_reorder_the_pool() {
    let vvd = parse_vvd(&build(4, &[(2, 2), (0, 2)])).unwrap();
    let xs: Vec<f32> = vvd.vertices.iter().map(|v| v.position[0]).collect();
    assert_eq!(xs, [2.0, 3.0, 0.0, 1.0]);
}

/// Each 12-byte fixup naming the whole pool would turn 50 KB into 200000
/// vertices, and a larger file into more than the memory there is.
#[test]
fn fixups_cannot_multiply_the_pool() {
    assert!(parse_vvd(&build(1000, &[(0, 1000); 200])).is_err());
}
