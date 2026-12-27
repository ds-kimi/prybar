use prybar_service::texture::{encode_file, EncodeSettings};
use prybar_vtf::encode::POINT_SAMPLE;
use prybar_vtf::{EncodeOptions, Image, OutFormat, Vtf};

/// A texture drawn with hard pixels says so in its header: a new picture
/// made like it gets no blended colours when it is resized.
#[test]
fn a_point_sampled_template_resizes_without_blending() {
    let tmp = tempfile::tempdir().unwrap();
    let mut o = EncodeOptions::new(OutFormat::Bgra8888);
    o.flags |= POINT_SAMPLE;
    o.mips = Some(1);
    #[rustfmt::skip]
    let old = Image { width: 8, height: 8, rgba: vec![255; 256] };
    let like = tmp.path().join("old.vtf");
    std::fs::write(&like, prybar_vtf::encode(&old, &o).unwrap()).unwrap();
    let png = tmp.path().join("new.png");
    let hard = |x, _| image::Rgba([if x % 2 == 0 { 0 } else { 255 }, 0, 0, 255]);
    image::RgbaImage::from_fn(7, 8, hard).save(&png).unwrap();
    let out = tmp.path().join("new.vtf");
    let s = EncodeSettings {
        resize_pot: true,
        ..Default::default()
    };
    encode_file(&png, &out, Some(&like), &s, false).unwrap();
    let img = Vtf::parse(std::fs::read(&out).unwrap()).unwrap();
    let img = img.decode(0).unwrap();
    let blended = img.rgba.chunks(4).filter(|p| p[0] != 0 && p[0] != 255);
    assert_eq!((img.width, blended.count()), (8, 0));
}
