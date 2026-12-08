# prybar-scene

CPU model scene built from a parsed `ModelIr` (`prybar-mdl`). It is the single
place that decides what a model looks like at a given body group, skin, LOD,
sequence frame and flex weight. The GUI viewport, the glTF writer
(`prybar-gltf`) and the headless renderer (`prybar-render`) all read it, so
the three never disagree.

## Data model

- `mesh::build(ir, &Pick) -> Scene`: flat buffers for the picked variant.
  - `Pick { body, skin, lod }`: `body[i]` is the sub-model of body part `i`
    (out of range falls back to 0), `skin` remaps material slots through
    `ir.skins`, `lod` falls back to LOD 0 when a sub-model has fewer.
  - `Scene.vertices`: `STRIDE` (8) floats per vertex: position, normal, uv
    (uv as Source stores it, v down). Every vertex of a picked sub-model is
    kept, not only the LOD's, so skin weights and flex deltas index them.
  - `Scene.indices` / `parts`: triangles, one `Part` per mesh with the
    skin-remapped material index into `ir.materials`.
  - `Scene.weights`: up to three `(bone, weight)` per vertex.
  - `Scene.spans`: where each picked sub-model sits in `vertices`
    (`part`, `model`, `base`, `count`), to map per-model data back.
  - `Scene.bounds` (finite vertices only), `Scene.bones` (bind segments).
- `mesh::single(ir, (part, model), &Pick) -> Scene`: one sub-model alone
  at the pick's skin and LOD (empty when out of range, `bones` left
  empty), for writers that keep body group choices apart;
  `mesh::single_indices` gives only its triangles and parts for another
  LOD, to share one vertex set across LODs.
- `pose::animation(ir, seq)`: the animation a sequence plays (first of its
  blend grid). Frames from `.ani` files are already in it when the service
  loaded them; empty frames mean the data is missing.
- `pose::sample(ir, seq, frame) -> Vec<Pose>`: parent-space pose per bone
  at a fractional frame (clamped; linear position, slerp rotation). Roots
  are turned from animation space back to model space; root motion is
  left out so the model stays in place.
- `pose::locals(bones, frame)`, `pose::compose(bones, locals) -> Vec<Mat4>`
  (bone-to-model; bones without a pose keep bind), `pose::world(bones,
  frame)` = both. Frames past `pose::MAX_FRAMES` (4096) are ignored.
- `pose::Clip`: a sequence's frames turned into parent-space poses for
  playback, blended and composed exactly like `sample` + `compose`;
  `skinning(world)` gives model-to-posed matrices, `pose::skin` applies
  them to a scene's bind vertices, `pose::joints` gives skeleton segments.
- `pose::inverse_bind(pose_to_bone)`: a bone's inverse bind matrix.
- `flex::apply(bind, ir, weights, &mut out)`: writes the bind vertices
  plus flex deltas into `out`. Each desc weight goes through the flex's
  target ramp (`flex::ramp`, as the engine's `RampFlexWeight`), stereo
  flexes blend their partner by vertex side. Skin `out` afterwards, as the
  engine flexes before skinning: `pose::skin_vertices(&out, &scene.weights,
  mats, &mut posed)`. Flexed normals stay unit length.

## Coordinates

Everything stays in Source model space: Z up, inches, right-handed, uv v
down. Consumers convert on their side: glTF rotates the root -90 degrees
about X and scales by 0.0254 (unless `--units source`), the renderer and
the viewport use their own cameras.

## Safety

Input is untrusted. Indices past any table are skipped, a bone's parent
counts only when it comes earlier (no loops), frame and triangle counts are
capped. NaN and infinite values never reach bounds or bone matrices, and
flex deltas or skinning never add them (they fall back to bind pose,
identity or are skipped). Vertex values are copied as stored by
`mesh::build` and pass through flex and skin unchanged, so a writer that
emits them must still check. `tests/arbitrary/` fuzzes all of it with proptest.

## Who uses what

| Consumer | Uses |
|---|---|
| GUI viewport | `mesh::build`, `Bounds`, `Clip`, `skin`, `joints`, `lods` |
| `prybar-gltf` | `mesh::single` per body group choice, `single_indices` per extra LOD, `pose::compose`, `pose::parent`, `inverse_bind`, `pose` sampling for animations, `flex` for morph targets, `material::Textures` |
| `prybar-render` | `mesh::build`, `sample` + `compose` + `skin`, `Bounds`, `material::Textures` |
| `prybar-service` | `include::include` (sequences of `$includemodel` files for export and render) |
