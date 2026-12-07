#![no_main]

use libfuzzer_sys::fuzz_target;
use prybar_vtf::{encode, set_flags, EncodeOptions, Image, OutFormat, Vtf};

// Input: 8 option bytes (width and height exponents, format, minor,
// mips, normal, flags), then pixels. Sides stay at most 64 so runs are
// fast; the writer's output must parse and decode at every mip.
fuzz_target!(|data: &[u8]| {
    let Some((head, pixels)) = data.split_at_checked(8) else {
        return;
    };
    let (w, h) = (1u32 << (head[0] % 7), 1u32 << (head[1] % 7));
    let formats = [OutFormat::Dxt1, OutFormat::Dxt5, OutFormat::Bgr888, OutFormat::Bgra8888];
    let format = formats[usize::from(head[2] % 4)];
    let flags = u32::from(u16::from_le_bytes([head[6], head[7]])) & !prybar_vtf::encode::ENVMAP;
    let mips = (head[4] < 128).then_some(head[4] % 16);
    let opts = EncodeOptions { format, minor: u32::from(head[3] % 7), flags, mips, normal: head[5] & 1 == 1 };
    let len = w as usize * h as usize * 4;
    let rgba = pixels.iter().copied().cycle().take(len).collect::<Vec<_>>();
    let img = Image { width: w, height: h, rgba };
    let Ok(file) = encode(&img, &opts) else {
        return;
    };
    let vtf = Vtf::parse(set_flags(&file, flags ^ 1).expect("own file")).expect("own file parses");
    for level in 0..vtf.header.mips {
        vtf.decode(level).expect("own mip decodes");
    }
});
