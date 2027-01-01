# Edit or make a model in Blender

A tutorial for agents and people: take a Source model into Blender and back, or bring in one made there. Prybar does everything on the Source side; Blender Source Tools are not needed. Every step has the CLI call and the MCP tool. MCP paths are absolute.

## Who drives Blender

Prybar does not control Blender. Pick the first that applies:

1. **A Blender MCP server is connected** (any tool that runs Python in Blender): do steps marked *Blender* through it with the code below. It works on the user's open Blender, so never call `read_factory_settings`, `read_homefile` or `open_mainfile` there: that throws away their work and can stop the server. Opening a new file is the user's step (see step 3).
2. **You have a shell and Blender is installed**: put the same code in a file and run `blender -b --factory-startup --python-exit-code 3 --python edit.py`. No window opens. macOS: `/Applications/Blender.app/Contents/MacOS/Blender`.
3. **Neither**: do the prybar steps yourself, and give the user the menu steps from "By hand" with the full path of the file to open and the one to save. Then stop and wait until they say it is saved. Never claim an edit you could not make.

Blender must see the same disk as prybar: use absolute paths both can read.

## Edit an existing model

1. **Look**: `prybar --json inspect <model>` and `prybar --json render <model> -o before.png` (MCP `inspect_model`, `render_model` with `inline: true`). `<model>` is a `.mdl` or `<pak_dir.vpk>:models/props/crate.mdl`. For a stock prop, find it with `list` (MCP `list_package`); in Garry's Mod the Half-Life 2 ones are in `sourceengine/hl2_misc_dir.vpk`, next to the `garrysmod` folder.
2. **Export**: `prybar --json export <model> -o <dir> --lods --physics` (MCP `export_model {"inputs": [...], "out": "/abs/dir", "lods": true, "physics": true}`). `models[].file` is the `.glb`.
   - `lods`: without it the rebuilt model has no LODs. With it, a change of shape must be made to each LOD, or delete the `.../lodN` objects and accept that the model has none.
   - `physics`: adds the mesh `collision`. Change it when the outline changes. Leave the option out when the collision stays as it is: `like` brings the original back.
3. **Open** *(Blender)*. The model needs a Blender file of its own: in one with other work, names, actions and skins would mix, both ways. The code stops when the open file is saved, changed, or holds anything but Blender's default scene: never remove that check. Then ask the user to save their work and choose File > New > General (and to start their Blender MCP server again if it stopped), and run it again. Do the same before a second model.

   ```python
   import bpy
   stock = {"Cube", "Camera", "Light", "Material", "Dots Stroke", "Render Result", "Viewer Node"}
   kinds = (bpy.data.objects, bpy.data.materials, bpy.data.images, bpy.data.actions, bpy.data.armatures)
   other = [b.name for kind in kinds for b in kind if b.name not in stock]
   other += [o.name for o in bpy.data.objects if o.type == "MESH" and (len(o.data.vertices) != 8 or o.modifiers)]
   if bpy.data.filepath or bpy.data.is_dirty or other:
       raise RuntimeError(f"this Blender file holds other work: {bpy.data.filepath} {other[:10]}")
   bpy.data.batch_remove(list(bpy.data.objects))
   window = bpy.context.window or bpy.context.window_manager.windows[0]
   scene = window.scene
   scene.render.fps, scene.render.fps_base = 30, 1.0  # before the import: keys are placed by it
   with bpy.context.temp_override(window=window):
       bpy.ops.import_scene.gltf(filepath="/abs/dir/crate/crate.glb")
   for o in scene.objects:
       print(o.type, o.name, [m.name for m in o.data.materials] if o.type == "MESH" else "")
   ```

   An `Icosphere` in the collection `glTF_not_exported` only draws the bones: ignore it, it is not exported.

4. **Edit** *(Blender)*. Keep the object names, the armature and the bone names. Five things that are easy to get wrong:
   - **Vertex coordinates** in `mesh.vertices` are inches with Y pointing down, because the object carries the conversion. Work in world space (meters, Z up): `p = o.matrix_world @ v.co`, change `p`, then `v.co = o.matrix_world.inverted() @ p`. Do not apply the object's transform. A mesh with shape keys (flexes) keeps its points in every key as well: change those too, or nothing moves.
   - **Game meshes have few vertices.** A flat side cannot bend: cut rings into it first (`bmesh.ops.bisect_plane`), in every LOD and in `collision`.
   - **A changed texture needs a new material name.** A material the game already has is `kept`: your pixels are not used. Rename it (`material.name = "crate_blue"`) and it becomes a new one that other models do not share. All LODs use the same material, so one rename is enough. (`--overwrite` writes over the original's path instead, which changes every model that uses it: only when the user wants that.)
   - **Pixels**: write `image.pixels`, then call `image.update()` and `image.pack()`, or the export may use the old picture. The color texture is the image linked to Base Color of the Principled BSDF, the other one is the normal map.
   - **Eyes** have the iris painted into their texture, because glTF has no eye shader. Leave their materials alone and the game's own are `kept`, with eyes that follow. A renamed one becomes a plain texture that looks ahead.

   Example, 10% wider and tinted blue:

   ```python
   import bpy
   scene = (bpy.context.window or bpy.context.window_manager.windows[0]).scene
   painted = set()
   for o in [o for o in scene.objects if o.type == "MESH" and not o.name.startswith("Icosphere")]:
       world, back = o.matrix_world.copy(), o.matrix_world.inverted()
       keys = o.data.shape_keys.key_blocks if o.data.shape_keys else []
       for points in [o.data.vertices] + [key.data for key in keys]:
           for v in points:
               p = world @ v.co
               p.x, p.y = p.x * 1.1, p.y * 1.1
               v.co = back @ p
       o.data.update()
       if o.data.materials and o.data.materials[0]:
           painted.add(o.data.materials[0])
   done = set()  # materials can share an image
   for material in painted:
       shader = next(n for n in material.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
       image = shader.inputs["Base Color"].links[0].from_node.image
       material.name += "_blue"
       if image in done:
           continue
       done.add(image)
       px = list(image.pixels)
       for i in range(0, len(px), 4):
           grey = (px[i] + px[i + 1] + px[i + 2]) / 3  # keeps the detail
           px[i], px[i + 1], px[i + 2] = grey * 0.3, grey * 0.5, min(grey * 1.8, 1.0)
       image.pixels = px
       image.update()
       image.pack()
   ```

5. **Export** *(Blender)*. These settings matter; the defaults lose data:

   ```python
   import bpy
   window = bpy.context.window or bpy.context.window_manager.windows[0]
   with bpy.context.temp_override(window=window):
       bpy.ops.export_scene.gltf(
           filepath="/abs/edited/crate.glb",
           export_format="GLB",
           use_active_scene=True,          # no other scene of the file
           export_extras=True,             # custom properties: prybar's own data
           export_force_sampling=False,    # keys as they are, not resampled
           export_animation_mode="ACTIONS",
           export_yup=True,
           export_skins=True,
           export_morph=True,
           export_cameras=False,
           export_lights=False,
       )
   ```

   Set `export_force_sampling=True` when constraints, drivers or Euler keys move the rig. Blender must be in object mode. Modifiers are not applied: apply them first, or pass `export_apply=True` when no mesh has shape keys (it drops them). Hidden objects are exported too: delete what is not part of the model.
6. **Import**: `prybar --json import /abs/edited/crate.glb -o <work> --like <model> -g <game> --name props/my_crate.mdl` (MCP `import_model {"inputs": ["/abs/edited/crate.glb"], "out": "/abs/work", "like": "<model>", "game": "garrysmod", "name": "props/my_crate.mdl"}`).
   - `like` is the model from step 1. It gives back what glTF cannot hold: hitboxes, IK, ragdoll, pose parameters, blends, flex rules, included animations. Hitboxes keep their size: after a large change of shape, edit the `$hbox` lines of the QC.
   - `name` is the path below `models/`. Without it the model keeps the original's name and, once compiled, takes its place in the whole game. Ask which one the user wants if they did not say; a new name is the safe choice.
7. **Read the report** before going on: `warnings` (something is not what you meant), `fixes` (changed to fit Source), `notes`, `materials[].status`. A material you edited must be `written`, not `kept`. Its new VMT holds the textures and transparency only: copy `$phong`, `$envmap`, `$detail` and the like from the original's VMT (`bundle` extracts it) into `materials/.../<name>.vmt`. Your edit stays on the next import.
8. **Compile**: the same call with `--compile` (MCP `"compile": true`). `compile.status` must be `ok` and `compile.missing` empty. It writes the model into the game folder. It needs the game's `studiomdl.exe` (`games --detect --save`), which runs through Wine on macOS and Linux. Without one the call stops with `no studiomdl path configured` and writes nothing: import without `compile`, then stop there: tell the user the project folder is complete, that no `.mdl` was built, and that it takes `studiomdl.exe` (Wine here, or any Windows PC with the game) to build it. Do not retry, and never write or patch `.mdl`, `.vvd`, `.vtx` or `.phy` files yourself: they can look right in a render and still break the game. To show the shape before a compile, render the edited scene in Blender.
9. **Look again**: `prybar --json render <compile.mdl> -o after.png --with <project folder>` (MCP `"with"`). The project folder is `models[].out_dir`; new materials are only there until you ship them.
10. **Ship**, once it is compiled and the user agrees to a change in their game folder: copy the project's `materials/` into the game folder to see it in game, or make an addon: `prybar --json bundle <compile.mdl> -o <addon> --with <project folder>` (MCP `bundle_model`). See `usecases.md`.

To change something, edit in Blender again and repeat from step 5 with the same `-o`. A VMT you edited by hand in the project stays. If you edited the QC, pass that QC as `like` instead of the model and leave `name` out: the QC has its own.

Once a material is shipped, the game has it, and the next import with that `game` says `kept` and does not write your new pixels. Remove the shipped copy first (with the user's agreement), or give the material another name.

## Make a new model

1. **Build it** *(Blender)*. In Blender, 1 unit is 1 meter, which becomes 39.37 Source units; a player is 1.83 m tall. Z is up. Characters face -Y, towards the viewer in Blender's front view. The origin is where the model stands.
2. **Materials**: a Principled BSDF with an Image Texture on Base Color, and optionally a Normal Map node on Normal. Source has no metallic or roughness maps: they are left out. The material's name becomes the VMT's (lower case, other characters become `_`). A plain color works too. Sizes that are no power of two are resized (see `fixes`).
3. **Unwrap** every mesh: without UVs a texture cannot show.
4. **Collision**: add a simple closed mesh named `collision`. Separate closed parts become separate convex pieces. Without one, the prop cannot be a physics prop.
5. **Export** with step 5 above, from the scene that holds the model.
6. **Import**: `prybar --json import /abs/lamp.glb -o <work> -g <game> --name props/me/lamp.mdl --compile`, without `like`. Then set what Blender does not know in the QC: `$surfaceprop` (e.g. `"wood"`), `$mass`, the activity of a sequence. From then on pass that QC as `like` (and leave `name` out), so the next import keeps it.

A `.blend` can be given to `import` directly when Blender is installed. Prybar then runs Blender in the background with the right settings, applies modifiers, and never runs scripts in the file. Save it first: `bpy.ops.wm.save_as_mainfile(filepath="/abs/lamp.blend", copy=True)`.

## Names prybar reads

| In Blender | Becomes |
|---|---|
| mesh object `lamp` | a body part of its own, always drawn |
| `hat/cap`, `hat/helmet` | body group `hat` with the choices `cap` and `helmet` |
| an empty `hat/blank` | an empty choice |
| `lamp/lamp/lod1`, `hat/cap/lod1` | LOD 1 of `lamp/lamp`, of `hat/cap`; name the full mesh `lamp/lamp` too. Distances are 10, 20... unless recorded; set `$lod` in the QC |
| mesh `collision`, `phys` or `<name>_phys` | the collision model, not drawn |
| an empty `attachment:muzzle` | `$attachment "muzzle"`, its X axis forward. It follows the bone it is parented to, or the one in its custom property `bone` |
| an action | a sequence of that name, at the scene's frame rate when a `.blend` is given; for a `.glb` made from scratch pass `--fps` if it is not 30 |
| a shape key | a flex with a controller. Only in a body part with one choice. Use letters, digits and `_`: `smile-left` becomes `smile_left` |
| material variants | skins |

Blender adds `.001` when a name is taken. Prybar undoes that for objects, not for materials: `crate_blue.001` becomes `crate_blue_001`. Working in a new file avoids it.

## Limits

| Limit | What to do |
|---|---|
| 128 bones | export deform bones only (`export_def_bones=True`), remove helper bones |
| 32 materials, skins included | join textures into one |
| 65535 vertices per body group choice, LODs included | Decimate, or split into separate objects |
| 3 bones per vertex | done for you: the 3 largest weights stay (`fixes`) |
| no bone scale | scale keys are left out (`warnings`) |

## By hand

What to tell a user who works in Blender alone:

1. New file, and delete the default cube, camera and light. Output Properties > Format > Frame Rate: 30 fps (before importing).
2. File > Import > glTF 2.0 (.glb/.gltf), pick the exported file.
3. Edit. Keep the names of objects and bones. Rename a material whose texture you change, and after painting use Image > Pack in the image editor.
4. File > Export > glTF 2.0 (.glb/.gltf), Format: glTF Binary (.glb). In the export panel tick Include > Custom Properties, and untick Animation > Sampling Animations > Always Sample Animations (leave it on if the rig uses constraints or drivers). Modifiers are left out unless you apply them first, or tick Data > Mesh > Apply Modifiers (only when no mesh has shape keys).
5. Or save the `.blend` and give prybar that file: it uses the right settings and applies modifiers itself.

If something looks wrong after the import, see "Import looks wrong" in `troubleshooting.md` (MCP resource `prybar://guides/troubleshooting`). Do not commit or redistribute game models, edited or not, without the right to.
