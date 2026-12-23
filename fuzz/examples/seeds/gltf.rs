use base64::Engine;

/// `import_gltf` input: our own exports, binary and as text with the
/// buffer inside.
pub fn save_all() {
    let opts = prybar_gltf::Options {
        lods: true,
        ..Default::default()
    };
    let rig = prybar_gltf::export(&prybar_testkit::models::rig(), &opts);
    let mut boneless = prybar_testkit::models::rig();
    boneless.bones.clear();
    let mut text = prybar_gltf::export(&boneless, &opts);
    let data = base64::engine::general_purpose::STANDARD.encode(&text.bin);
    let uri = format!("data:application/octet-stream;base64,{data}");
    text.json["buffers"][0]["uri"] = uri.into();
    let text = text.json.to_string().into_bytes();
    let whole = prybar_gltf::Options {
        all_sequences: true,
        physics: true,
        ..opts
    };
    let living = prybar_gltf::export(&prybar_testkit::models::living(), &whole);
    crate::save("import_gltf", "living.glb", &living.glb().expect("small"));
    crate::save("import_gltf", "rig.glb", &rig.glb().expect("small"));
    crate::save("import_gltf", "prop.gltf", &text);
}
