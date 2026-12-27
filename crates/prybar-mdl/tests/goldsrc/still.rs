use super::builder;
use prybar_mdl::parse;

/// A still bone costs 12 bytes whatever the length of the sequence, so a
/// long idle in a small model is a normal file.
#[test]
fn long_still_sequence_is_read() {
    let mut buf = builder::build();
    builder::put(&mut buf, 1748 + 32 + 6 * 4, 5000);
    buf[2000..2024].fill(0);
    let ir = parse(&buf).unwrap();
    assert_eq!(ir.animations[0].frames.len(), 5000);
    assert_eq!(ir.animations[0].frames[4999][1].position, [1.0, 0.0, 0.0]);
}
