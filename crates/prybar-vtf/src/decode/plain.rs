//! Uncompressed formats.

/// Missing color channels read 0 and a missing alpha reads opaque.
pub fn bytes(data: &[u8], bpp: usize, order: [Option<u8>; 4], out: &mut [u8]) {
    for (px, dst) in data.chunks_exact(bpp).zip(out.as_chunks_mut::<4>().0) {
        for (c, slot) in order.iter().enumerate() {
            let fill = if c == 3 { 255 } else { 0 };
            dst[c] = slot
                .and_then(|i| px.get(i as usize).copied())
                .unwrap_or(fill);
        }
    }
}

pub fn rgb565(data: &[u8], bgr: bool, out: &mut [u8]) {
    for (px, dst) in data
        .as_chunks::<2>()
        .0
        .iter()
        .zip(out.as_chunks_mut::<4>().0)
    {
        let [r, g, b] = super::dxt::expand565(u16::from_le_bytes([px[0], px[1]]));
        let (r, b) = if bgr { (b, r) } else { (r, b) };
        dst.copy_from_slice(&[r, g, b, 255]);
    }
}

/// Moves the channels that format `id` stores as signed bytes, as the
/// bump offset (dudv) formats do, to where an RGBA image keeps them: 0
/// becomes 128, as in a normal map. UVLX has an unsigned luminance.
pub fn unsign(id: i32, out: &mut [u8]) {
    let flip = match id {
        22 | 26 => [0x80, 0x80, 0, 0],
        23 => [0x80; 4],
        _ => return,
    };
    for px in out.as_chunks_mut::<4>().0 {
        px.iter_mut().zip(flip).for_each(|(c, f)| *c ^= f);
    }
}
