//! Formats whose bytes are not what their name suggests at first sight.

mod support;

use prybar_vtf::Vtf;

fn pixel(id: i32, px: &[u8]) -> Vec<u8> {
    let file = support::vtf(2, id, (1, 1), 1, px);
    Vtf::parse(file).unwrap().decode(0).unwrap().rgba
}

/// `BGR565_t` of the Source SDK keeps blue in the lowest five bits.
#[test]
fn packed_565_names_the_lowest_bits_first() {
    let high = 0xf800u16.to_le_bytes();
    assert_eq!(pixel(17, &high), [255, 0, 0, 255], "BGR565");
    assert_eq!(pixel(4, &high), [0, 0, 255, 255], "RGB565");
}

/// Bump offsets are signed: no offset is the middle grey of the normal
/// map they were made from, and -1 sits right below it.
#[test]
fn dudv_channels_are_signed() {
    assert_eq!(pixel(22, &[0, 0xff]), [128, 127, 0, 255], "UV88");
    assert_eq!(
        pixel(23, &[0x80, 0x7f, 0, 1]),
        [0, 255, 128, 129],
        "UVWQ8888"
    );
    assert_eq!(pixel(26, &[0, 0, 9, 200]), [128, 128, 9, 200], "UVLX8888");
}
