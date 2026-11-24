# prybar-gltf

glTF 2.0 writer for parsed Source models (`prybar-mdl` IR), built on
`prybar-scene` so the export matches the viewport and the renderer.

```rust
let doc = prybar_gltf::export(&ir, &prybar_gltf::Options::default());
std::fs::write("model.glb", doc.glb().map_err(std::io::Error::other)?)?;
// or: write doc.gltf("model.bin") to model.gltf and doc.bin to model.bin
```

## Layout of the output

- Scene roots: the armature root (named after the model, carrying the
  coordinate conversion), then one node per body group choice.
- Armature: one node per bone, bind pose as local TRS, one skin over all
  bones (joint `i` = bone `i`). Inverse bind matrices are the stored
  `pose_to_bone`, or the inverse of the composed bind pose when that is
  broken.
- Body groups: `<body part>/<choice>` nodes; `extras` holds `bodygroup`,
  `choice`, `lod` and `visible` (true for the default choice only, glTF
  has no visibility flag). Blank choices are empty nodes. Names are for
  people (a `/` inside a Source name is kept); match on `extras` indices.
- LODs: LOD 0 only unless `Options::lods`; then `<part>/<choice>/lodN`
  siblings share LOD 0's vertex accessors with their own indices.
- Limits: at most 4 million triangles per choice (the `prybar-scene`
  cap), and once the binary buffer has passed 1 GiB (checked before each
  choice and LOD, so the last one written may go over) the rest is left
  out, with one line in `Document::notes` naming the first part skipped.
  Real models never get near either; they keep a hostile file from
  exhausting memory.
- Meshes: one primitive per material, POSITION / NORMAL / TEXCOORD_0 and,
  with bones, JOINTS_0 (bytes) / WEIGHTS_0 (normalized, duplicates
  merged, unweighted vertices follow bone 0).

## Coordinates

Vertex data stays in Source model space (Z up, inches, uv v down, which
glTF shares). The armature root (or each node of a model without bones)
rotates -90 degrees about X so Z up becomes Y up, and scales by 0.0254
for meters; `Units::Source` keeps inches. Triangles are already counter
clockwise after the VTX reader.

## Checks

`tests/export` runs `scripts/verify/validate.js` (Khronos validator via
node) on synthetic models and requires 0 errors and 0 warnings; it is
skipped when node or `gltf-validator` is missing. A proptest feeds
arbitrary IR, and `fuzz/fuzz_targets/gltf_export.rs` fuzzes MDL + VVD + VTX
bytes through the writer.
