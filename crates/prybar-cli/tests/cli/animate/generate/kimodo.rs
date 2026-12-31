use super::generate;
use crate::fixture::json;
use std::os::unix::fs::PermissionsExt;
use tempfile::tempdir;

/// Stands in for `kmd-generate`: a figure that stands still.
const PROGRAM: &str = r#"#!/bin/sh
cp "$3" "$1.prompt"
echo "$# $4 $5 $6" > "$1.args"
mkdir -p "$7"
i=0
while [ $i -lt "$4" ]; do
  printf '\000\000\000\000\000\000\200\077\000\000\000\000' >> "$7/root_positions.f32"
  j=0
  while [ $j -lt 30 ]; do
    printf '\000\000\000\000\000\000\000\000\000\000\000\000\000\000\200\077'
    j=$((j+1))
  done >> "$7/local_rotations_xyzw.f32"
  i=$((i+1))
done
"#;

fn program(to: &std::path::Path) {
    std::fs::write(to, PROGRAM).unwrap();
    std::fs::set_permissions(to, std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn the_program_of_the_config_is_asked() {
    let tmp = tempdir().unwrap();
    let args = ["--provider", "kimodo", "--seconds", "1", "--seed", "7"];
    let why = |r: &serde_json::Value| r["error"]["message"].as_str().unwrap().to_owned();
    let r = json(generate(tmp.path(), "A person waves", &args), 3);
    assert!(why(&r).contains("motion-models.md"), "{r}");
    let file = |name: &str| tmp.path().join(name);
    let config = format!(
        "[motion.kimodo]\nprogram = {:?}\nmodel = {:?}\ntext = {:?}\n",
        file("kmd"),
        file("soma.gguf"),
        file("text.gguf")
    );
    std::fs::write(file("config.toml"), config).unwrap();
    program(&file("kmd"));
    std::fs::write(file("soma.gguf"), "x").unwrap();
    let r = json(generate(tmp.path(), "A person waves", &args), 3);
    assert!(why(&r).contains("motion.kimodo.text: "), "{r}");
    std::fs::write(file("text.gguf"), "x").unwrap();
    let r = json(generate(tmp.path(), "A person waves", &args), 0);
    assert_eq!(
        (&r["provider"], &r["model"]),
        (&"kimodo".into(), &"soma".into())
    );
    assert_eq!(r["clips"].as_array().unwrap().len(), 1);
    let read = |name: &str| std::fs::read_to_string(file(name)).unwrap();
    assert_eq!(read("soma.gguf.prompt"), "A person waves");
    assert_eq!(read("soma.gguf.args"), "7 30 50 7\n");
    assert!(read("out/waves_s7.bvh").contains("Frames: 30"));
}
