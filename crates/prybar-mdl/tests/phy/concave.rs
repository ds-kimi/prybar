//! A solid of several convex pieces ends with one more ledge: the hull
//! around all of them, flagged as having children.

use super::fixture::{build, put, LEDGE};
use prybar_mdl::parse_phy;

/// Ledge header and triangle, and the solid's size field.
const LEN: usize = 32;
const SIZE: usize = 16;

/// The synthetic `.phy` with its ledge three times over one point array.
/// Client data is the bone plus one, except in the hull.
fn three_ledges() -> Vec<u8> {
    let mut data = build();
    let one = data[LEDGE..LEDGE + LEN].to_vec();
    for _ in 0..2 {
        data.splice(LEDGE..LEDGE, one.iter().copied());
    }
    for (i, client) in [1, 1, 900].into_iter().enumerate() {
        let at = LEDGE + i * LEN;
        put(&mut data, at, ((3 - i) * LEN) as i32);
        put(&mut data, at + 4, client);
    }
    let size = i32::from_le_bytes(data[SIZE..SIZE + 4].try_into().unwrap());
    put(&mut data, SIZE, size + 2 * LEN as i32);
    data
}

fn bones(data: &[u8]) -> Vec<i32> {
    let phy = parse_phy(data).unwrap();
    phy.solids[0].pieces.iter().map(|p| p.bone).collect()
}

#[test]
fn hull_around_the_pieces_is_not_a_piece() {
    let mut data = three_ledges();
    assert_eq!(bones(&data), [0, 0, 899]);
    data[LEDGE + 2 * LEN + 8] |= 1;
    assert_eq!(bones(&data), [0, 0]);
}
