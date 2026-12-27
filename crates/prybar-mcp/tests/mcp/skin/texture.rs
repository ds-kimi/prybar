use super::work::kind;
use crate::client::{call, connect};
use serde_json::json;

fn png(path: &std::path::Path, side: u32) {
    let img = image::RgbaImage::from_fn(side, side, |_, _| image::Rgba([9, 99, 199, 255]));
    img.save(path).unwrap();
}

#[tokio::test]
async fn encode_texture_writes_a_vtf_that_texture_info_reads() {
    let tmp = tempfile::tempdir().unwrap();
    let (src, vtf) = (tmp.path().join("a.png"), tmp.path().join("a.vtf"));
    png(&src, 8);
    let c = connect().await;
    let args =
        json!({ "input": src, "out": vtf, "format": "dxt1", "mips": 1, "flags_set": ["no_lod"] });
    let (err, v) = call(&c, "encode_texture", args).await;
    assert!(!err, "{v}");
    assert_eq!(
        (v["format"].as_str(), v["width"].as_u64()),
        (Some("DXT1"), Some(8))
    );
    let (_, v) = call(&c, "texture_info", json!({ "file": vtf })).await;
    assert!(v["flag_names"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f == "no_lod"));
    assert_eq!(v["mips"], 1);
}

#[tokio::test]
async fn encode_texture_checks_size_overwrite_format_and_paths() {
    let tmp = tempfile::tempdir().unwrap();
    let (src, vtf) = (tmp.path().join("a.png"), tmp.path().join("a.vtf"));
    png(&src, 6);
    let c = connect().await;
    let (err, v) = call(&c, "encode_texture", json!({ "input": src, "out": vtf })).await;
    assert!((err, kind(&v)) == (true, "invalid_input"), "{v}");
    let ok = json!({ "input": src, "out": vtf, "resize": "pot" });
    assert!(!call(&c, "encode_texture", ok.clone()).await.0);
    for bad in [
        ok,
        json!({ "input": src, "out": vtf, "overwrite": true, "format": "dxt9" }),
        json!({ "input": "a.png", "out": vtf }),
    ] {
        let (err, v) = call(&c, "encode_texture", bad).await;
        assert!((err, kind(&v)) == (true, "usage"), "{v}");
    }
}

#[tokio::test]
async fn png_tools_refuse_to_write_over_their_input() {
    let tmp = tempfile::tempdir().unwrap();
    let c = connect().await;
    let vtf = tmp.path().join("wood.vtf");
    let pixels = crate::vtf_support::dxt1_red_blue();
    let bytes = crate::vtf_support::vtf(5, 13, (4, 4), 1, &pixels);
    std::fs::write(&vtf, &bytes).unwrap();
    let args = json!({ "input": vtf, "out": vtf });
    let (err, v) = call(&c, "decode_texture", args).await;
    assert!(err && v["kind"] == "usage", "{v}");
    assert_eq!(std::fs::read(&vtf).unwrap(), bytes);
    let mdl = crate::model::model(tmp.path(), "a");
    let args = json!({ "model": mdl, "out": mdl, "size": 16 });
    let (err, v) = call(&c, "render_model", args).await;
    assert!(err && v["kind"] == "usage", "{v}");
}
