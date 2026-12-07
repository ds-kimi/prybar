use proptest::prelude::*;
use prybar_vtf::{encode, EncodeOptions, Image, OutFormat, Vtf};

fn formats() -> impl Strategy<Value = OutFormat> {
    prop::sample::select(vec![
        OutFormat::Dxt1,
        OutFormat::Dxt5,
        OutFormat::Bgr888,
        OutFormat::Bgra8888,
    ])
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn any_pixels_encode_and_decode(sw in 0u32..7, sh in 0u32..7, seed: u64, format in formats(), minor in 2u32..=5, flags: u32, mips in proptest::option::of(0u8..10), normal: bool) {
        let (w, h) = (1 << sw, 1 << sh);
        let rgba = (0..w * h * 4).map(|i| (seed.wrapping_mul(u64::from(i) + 7) >> 13) as u8).collect();
        let img = Image { width: w, height: h, rgba };
        let flags = flags & !prybar_vtf::encode::ENVMAP;
        let opts = EncodeOptions { format, minor, flags, mips, normal };
        let vtf = Vtf::parse(encode(&img, &opts).unwrap()).unwrap();
        for level in 0..vtf.header.mips {
            vtf.decode(level).unwrap();
        }
        if matches!(format, OutFormat::Bgra8888) {
            prop_assert_eq!(vtf.decode(0).unwrap(), img);
        }
    }

    #[test]
    fn any_options_never_panic(w in 0u32..9000, h in 0u32..70, len in 0usize..4096, minor: u32, format in formats()) {
        let img = Image { width: w, height: h, rgba: vec![7; len] };
        let opts = EncodeOptions { minor, ..EncodeOptions::new(format) };
        let _ = encode(&img, &opts);
    }
}
