# Use cases

Each recipe gives the CLI call and the MCP tool call. Add `--json` to the CLI for parseable output. MCP paths are absolute.

## Inspect an unknown .mdl

```sh
prybar inspect models/props/crate.mdl --json
```

MCP: `inspect_model {"model": "/abs/crate.mdl"}`. Returns version, name, bone/mesh/sequence/material counts and which companions (`.vvd`, `.vtx`, `.phy`, `.ani`) were found. For a model in a package use `pak01_dir.vpk:models/props/crate.mdl`.

## Decompile, edit the QC, recompile

```sh
prybar decompile crate.mdl -o work
# edit work/crate/crate.qc (and the SMD files)
prybar games --detect --save        # once
prybar compile work/crate/crate.qc -g garrysmod
```

MCP: `decompile_model {"inputs": ["/abs/crate.mdl"], "out": "/abs/work"}`, then `compile_model {"game": "garrysmod", "qc": "/abs/work/crate/crate.qc"}`. Expect counts and `failures: []`, then `success: true`. The compiled model lands in the game's `models` folder; `outputs` lists every file written.

## Fix a broken model

1. `inspect` it; a `notes` entry or a code 4 error names the broken part.
2. Decompile with all companions in the same folder.
3. Fix the QC or SMD, then compile. If compile returns `success: false`, read the log (`troubleshooting.md`).

## Find a file in the game

When you do not know which package holds it. Then pass the hit's `ref` to the other commands.

```sh
prybar games --detect --save        # once
prybar --json find oildrum -g garrysmod --ext mdl
prybar --json render "<ref>" -o drum.png
prybar --json skin extract "<ref>" -o work
```

MCP: `find_files {"game": "garrysmod", "query": "oildrum", "ext": "mdl"}`, then `render_model {"model": "<ref>", "out": "/abs/drum.png"}` and `extract_skins {"model": "<ref>", "out": "/abs/work"}`. A plain word matches anywhere in the path. Several hits for one path (an addon replacing a game file) are not ranked: the order does not say which one the game loads, so tell the user when it matters. Read `skipped`: a legacy Workshop item the game has not unpacked is listed there (`workshop download` gets it). To edit the textures, go on with "Reskin a model".

## Find and decompile models inside a package

Output mirrors the tree under the ref's prefix: `pak01_dir.vpk:models/props` gives `out/crate/`, `out/wood/box/`... (a whole package, `pak01_dir.vpk:`, gives `out/models/props/crate/`). `--flat` (MCP `flat: true`) gives `out/<name>/` per model.

```sh
prybar list pak01_dir.vpk --filter "models/props/*.mdl" --limit 20
prybar decompile "pak01_dir.vpk:models/props" -o out -r
```

MCP: `list_package {"package": "/abs/pak01_dir.vpk", "filter": "models/props/*.mdl", "limit": 20}`, then `decompile_model` with `"inputs": ["/abs/pak01_dir.vpk:models/props"], "recursive": true`.

## Extract, change and pack a GMA, then publish

```sh
prybar unpack addon.gma -o addon_src
# edit files; keep addon.json
prybar pack addon_src -o addon_new.gma
prybar publish spec.json --dry-run
prybar publish spec.json
```

`spec.json`: `{"app_id": 4000, "title": "My addon", "description": "...", "visibility": "private", "content": "/abs/addon_src", "preview": "/abs/preview.png", "change_note": "first upload"}`. `content` is an addon folder (packed for you; dry run lists every `addon.json` problem and refused file) or a `.gma`. Empty `tags` take `Addon` + type + tags from the folder's `addon.json`. The preview is cropped and resized to 512x512 (GIFs must already be under 1 MB). Add `"item_id": 123` to update an existing item. Release builds include Steam support; Steam must be running and logged in: `prybar --json publish --status 4000` says `ready`, `not_running`, `not_logged_in`, `not_owned` or `disabled`. `prybar --json publish --list 4000` lists your items. Games: `prybar --json publish --games` lists the supported ones (Garry's Mod 4000, Team Fortress 2 maps 440), which are installed here, and why L4D2, Portal 2 and others are not supported; `--game tf2` (or `--game 440`) overrides the spec's `app_id`. A TF2 item's `content` is a folder with at least one `.bsp` (in it or in `maps/`).

MCP: `unpack_package`, `pack_package {"src": ..., "out": "/abs/addon_new.gma"}`, `publish_workshop {"spec": "/abs/spec.json", "dry_run": true}` (add `"game": "tf2"` to target another game; `{"list_games": true}` lists the games, `{"game": "garrysmod"}` your items). A real publish also needs `"confirm": true`: ask the user first.

## Pack a VPK

```sh
prybar pack content -o mypak_dir.vpk --vpk-version 2 --chunk-size 200000000
```

`--chunk-size` splits data into `mypak_000.vpk`, `mypak_001.vpk`...; the output name must end in `_dir.vpk`.

## Batch work

Folders, wildcards and many inputs run in parallel. A bad model never stops the batch:

```sh
prybar decompile "models/*.mdl" other_dir -o out -r --json
```

Check `failures` in the report. Exit 0 means all done, 7 some failed, otherwise the shared failure code (see `errors.md`). The output mirrors each input's folder tree.

## Decompile a model with its shared animations

Characters often pull their sequences from other models through `$includemodel` (`models/humans/male_shared.mdl`, `*_gestures.mdl`). They are decompiled with the model by default, once per run:

```sh
prybar decompile "hl2_misc_dir.vpk:models/humans/group01/male_01.mdl" -o out --json
```

Included models carry `included_from`; ones that cannot be found are listed in `warnings`. MCP: `decompile_model` does the same (`with_includes: false` to skip).

## Export a model to glTF

For Blender, three.js or Windows 3D Viewer. Textures are embedded, skins are material variants, sequences are animations, flexes are morph targets.

```sh
prybar --json export "pak01_dir.vpk:models/props/crate.mdl" -o out
prybar --json export models -r -o out --format gltf --lods
```

A player model keeps almost all its animations in a shared `$includemodel` file (`models/m_anm.mdl`, `f_anm`, `z_anm`); they are merged in by default, bones matched by name, and listed in `models[].included` (`{path, sequences}`). Export from the game package, or with the game configured, so the shared file is found; `--no-includes` (MCP `with_includes: false`) gives only the model's own sequences.

```sh
prybar --json export "garrysmod_dir.vpk:models/player/kleiner.mdl" -o out
```

MCP: `export_model {"inputs": ["/abs/pak01_dir.vpk:models/props/crate.mdl"], "out": "/abs/out"}`. Attachments are empties named `attachment:<name>`; add `--physics` (MCP `physics: true`) to get the collision model as a mesh named `collision`, for editing it in Blender. Read `models[].notes` for anything drawn as a stand-in (pink/black checker) or left out. Do not commit or redistribute the exported files of game models.

## Edit a model in Blender and put it back in the game

```sh
prybar --json export "pak01_dir.vpk:models/props/crate.mdl" -o out --lods --physics
# edit out/.../crate.glb in Blender, export it again as glTF (settings: blender.md)
prybar --json import edited/crate.glb -o work --like "pak01_dir.vpk:models/props/crate.mdl" -g garrysmod --compile
```

Full tutorial with the Blender Python, for a Blender MCP server, a shell or by hand: `blender.md` (MCP resource `prybar://guides/blender`). A texture you changed needs a new material name in Blender, and `--name props/my_crate.mdl` keeps the original model in place.

`like` keeps what glTF cannot hold (hitboxes, IK, ragdoll, includes). Read `models[].warnings` and `fixes`, then `materials[].status`: `kept` means the game already has that material, so your texture edit is not used until `--overwrite`. After `--compile`, check `compile.status` and `compile.missing`. New materials stay in the project (a warning says so): copy its `materials/` into the game folder, or `pack` it, to see them in game. To change the QC by hand, edit it, then import with `--like work/crate/crate.qc` so it is kept. A `.blend` can be imported directly when Blender is installed. MCP: `import_model {"inputs": ["/abs/edited/crate.glb"], "out": "/abs/work", "like": "/abs/pak01_dir.vpk:models/props/crate.mdl", "game": "garrysmod", "compile": true}`.

## Bring in a model made in Blender

```sh
prybar --json import lamp.blend -o work -g garrysmod --name props/me/lamp.mdl --compile
```

Takes a `.blend` (Blender installed) or a `.glb`. Object names make body groups, LODs, collision and attachments: see `blender.md`. Edit the QC for `$surfaceprop` and `$mass`, then pass it as `--like work/lamp/lamp.qc` (without `--name`) on the next import. MCP: `import_model {"inputs": ["/abs/lamp.blend"], "out": "/abs/work", "game": "garrysmod", "name": "props/me/lamp.mdl", "compile": true}`.

## Recompile a whole decompiled folder

```sh
prybar decompile models -r -o work --json
prybar compile work -r -g garrysmod --json
```

Every `.qc` under `work` is compiled (`.qci` includes are not compiled on their own), at most half the cores at a time (`-j N` to change). Each item has `status` (`ok`, `failed`), the `errors` lines and the `outputs`; the logs are left out, so compile one failing QC alone to read its full log. Exit 7 when some failed. MCP: `compile_model {"game": "garrysmod", "inputs": ["/abs/work"], "recursive": true}`.

The models go into the game folder. `-o <dir>` (MCP `out`) puts them in another folder and `--beside-qc` (MCP `beside_qc`) in `compiled/` next to each QC, as `models/...`; the game is then not touched.

## Update my addon's description with a changelog

```sh
prybar --json workshop items garrysmod --search "crate"        # find the item id
prybar --json workshop item garrysmod 123456789                 # current description + history
# write the new description in desc.txt (Steam BBCode)
prybar --json workshop bbcode desc.txt                          # too_long must be false
```

Put the text in a spec `{"app_id": 4000, "item_id": 123456789, "description": "...", "change_note": "v1.2: fixed collisions"}` (fields left out keep their Steam value), then `prybar publish spec.json --dry-run` and `prybar publish spec.json`.

MCP: `workshop_items {"game": "garrysmod", "search": "crate"}`, `workshop_item {"game": "garrysmod", "item_id": 123456789}`, `check_bbcode {"text": "[h1]v1.2[/h1][list][*]fixed collisions[/list]"}`, then `publish_workshop {"spec": "/abs/spec.json", "dry_run": true}` and, after the user agrees, `{"spec": "/abs/spec.json", "confirm": true}`.

## Download Workshop items or a whole collection

```sh
prybar --json publish --status garrysmod                        # state must be "ready"
prybar --json workshop download garrysmod   "https://steamcommunity.com/sharedfiles/filedetails/?id=123456789" 987654321   -o /abs/downloads
```

Ids and links can be mixed; a collection is expanded, nested collections too, and each item is listed once. Every item lands in a new `<title>_<id>` folder (a second run makes `<title>_<id> (2)`, never overwriting). Steam's up-to-date local copy is reused unless `--force`; `--gma` keeps the `.gma` too. Exit 0 when all landed, 7 when some failed (see each item's `error`), 6 when none did. MCP: `workshop_download {"game": "garrysmod", "items": ["123456789"], "out": "/abs/downloads"}`.

## Publish a new GMod addon from a folder

```sh
prybar --json publish --status garrysmod                        # state must be "ready"
prybar --json workshop preview /abs/preview.png                 # ok must be true
prybar publish spec.json --dry-run
prybar publish spec.json
```

`spec.json`: `{"app_id": 4000, "title": "Crate pack", "description": "[b]Crates[/b] for builds", "visibility": "private", "content": "/abs/crate_addon", "preview": "/abs/preview.png", "change_note": "first upload"}`. No `item_id` creates the item; the report gives its id. Update content later with the same spec plus `item_id`.

MCP: `workshop_status {"game": "garrysmod"}`, `check_preview {"image": "/abs/preview.png"}`, `publish_workshop {"spec": "/abs/spec.json", "dry_run": true}`, then with `"confirm": true`.

## Most subscribed items, or only private ones

```sh
prybar --json workshop items garrysmod --sort subscribed
prybar --json workshop items garrysmod --visibility private --tag weapon
```

MCP: `workshop_items {"game": "garrysmod", "sort": "subscribed"}`. Sorts: `subscribed`, `rated`, `favorited`, `updated`, `newest`, `title`; `reverse` flips the order.

## See a model's texture

```sh
prybar --json inspect crate.mdl                                 # material names
prybar --json texture crate.mdl --material models/props/crate01 -o crate01.png
prybar --json texture materials/models/props/wood.vtf -o wood.png --level 1
```

MCP: `decode_texture {"input": "/abs/crate.mdl", "material": "models/props/crate01", "out": "/abs/crate01.png"}`.

## Turn off the app's analytics, or see what was sent

```sh
prybar --json privacy                 # on, blocked_by, log of every payload
prybar --json privacy --off           # also drops anything queued
prybar privacy --clear-log
```

MCP: `privacy {}` to read; `privacy {"set": false, "confirm": true}` after the user asks. `DO_NOT_TRACK=1` or `PRYBAR_TELEMETRY=0` block sending whatever the choice says.

## File a bug found while working

See `reporting-bugs.md`: ask, check `gh auth status`, search duplicates, draft redacted, ask again, `gh issue create`.

## Find what a model needs, and ship it complete

```sh
prybar --json deps zombie.mdl -g garrysmod
prybar --json bundle zombie.mdl -o zombie_addon.gma --skip-game
```

`deps` reads each file's `origin`: `missing` entries are materials, textures, included models or sounds that no folder, package or configured game holds. `bundle` writes only what was found; it exits 7 when something is missing (use `--allow-missing` to accept that) and lists files a GMA cannot hold under `skipped`. MCP: `model_deps {"inputs": ["/abs/zombie.mdl"]}`, `bundle_model {"inputs": [...], "out": "/abs/zombie_addon.gma"}`. Sound script names (`Zombie.Pain`) are listed as `not_a_file`: the game's sound scripts resolve them, prybar does not.

## Look at a model without a viewer

Renders a PNG on the CPU: no GPU, no window.

```sh
prybar --json render "pak01_dir.vpk:models/props/crate.mdl" -o crate.png
prybar --json render zombie.mdl -o sheet.png --grid 4 --sequence idle01 --bodygroup head=headcrab
prybar --json render "garrysmod_dir.vpk:models/player/kleiner.mdl" -o run.png --sequence run_all_01 --frame 5
```

MCP: `render_model {"model": "/abs/crate.mdl", "out": "/abs/crate.png", "inline": true}` returns the image so you can look at it. Check `report.missing` (drawn as pink/black checker) before trusting colors. Do not commit or share renders of game models.

## See where things are, fix an attachment

Attachments, bones and the origin on exact, numbered views, and the same positions as numbers. Example: a weapon whose muzzle flash comes out of the wrong place, barrel along +X.

```sh
prybar --json render gun.mdl -o look.png --show attachments,origin --ruler             # where everything is
prybar --json measure gun.mdl --show attachments --openings +x                         # candidates: center, radius, depth
prybar --json render gun.mdl -o check.png --mark muzzle=25.1,0.98,4.6 --focus 25.1,0.98,4.6 --span 4 --ruler
prybar --json measure gun.mdl --point muzzle=25.1,0.98,4.6                             # offset from the old one, QC line
```

MCP: `render_model {"model", "inline": true, "show": ["attachments", "origin"], "ruler": true}`, `measure_model {"model", "show": ["attachments"], "openings": "+x"}`, `render_model {"model", "inline": true, "marks": ["muzzle=25.1,0.98,4.6"], "focus": "25.1,0.98,4.6", "span": 4, "ruler": true}`, `measure_model {"model", "points": ["muzzle=25.1,0.98,4.6"]}`.

- Which way does it point? The first picture shows it. Views are named by the side the camera is on: a barrel along +X is seen from the front in `+x`.
- Read coordinates off the numbers on the edges, not off pixels: `across` and `up` of each view stay right when the image is scaled. Look a spot up with `--probe +x:0.98,4.6`.
- A cross is a point in plain view, a hollow square one behind or inside the model. The middle of a bore is a cross from the front and a square from the side.
- Inside something? `--slice 0` cuts the model open at the focus (`--slice 2` keeps 2 units in front of it). Too dark to see? `--plain`.
- A new attachment is turned like the model; aim it with `--point "exhaust=13.2,-103.3,20.6:-y"` (forward toward -y). One that exists keeps its turn.
- `openings` are candidates. `tilt` is how far the rim leans: a slanted mouth has its center between its near and far lip. The largest `radius` is often the outside of the barrel around the bore; `depth` 0 is a closed disc, often a painted-on hole. Confirm on the picture.
- Replace the attachment's line in the decompiled QC with the `qc` one and compile. If the game places the effect from Lua instead, use `position` (model space) or `local` (bone space).
- `--sequence` and `--frame` move the positions with the pose. The QC line is meant for the bind pose: leave them out for it.

## Make an animation

Full tutorial with a tested spec per kind (reload, swing, door, wave, rope, tail): `plugins/prybar/skills/prybar/animate.md` (MCP resource `prybar://guides/animate`).

Anything with bones: a reload, a door, a wave, a rope. You write a spec (JSON), look at a strip of pictures, fix it, then write the project. Example: a door that turns its handle and swings open.

```sh
prybar --json animate rig door.mdl                        # bones, axes, what must go together, sequences
prybar --json animate beats door.mdl --sequence open      # how a real one is timed
prybar animate schema                                     # the format, with an example of every block
prybar --json animate preview open_wide.json --like door.mdl -o look.png
prybar --json animate make open_wide.json --like door.mdl -o work --compile -g garrysmod
```

```json
{ "v": 1, "name": "open_wide", "seconds": 1.6, "activity": "ACT_DOOR_OPEN",
  "events": [ { "t": 0.05, "sound": "DoorHandles.Unlocked1" }, { "t": 0.3, "sound": "Doors.Move1" } ],
  "keys": [
    { "t": 0.2, "bone": "handle", "ease": "out", "turn": { "axis": "z", "deg": 45 } },
    { "t": 0.5, "bone": "handle", "turn": { "axis": "z", "deg": 45 } },
    { "t": 0.65, "bone": "handle", "ease": "out", "turn": { "axis": "z", "deg": 0 } },
    { "t": 0.22, "bone": "door", "in": "model", "turn": { "axis": "z", "deg": 0 } },
    { "t": 1.2, "bone": "door", "in": "model", "turn": { "axis": "z", "deg": 98 } },
    { "t": 1.6, "bone": "door", "in": "model", "turn": { "axis": "z", "deg": 94 } } ] }
```

MCP: `describe_rig {"model"}`, `describe_rig {"what": "format"}`, `describe_rig {"model", "what": "beats", "sequence": "open"}`, `animate_model {"model", "specs": [{...}]}` (returns the picture, writes nothing), again until it is right, then `animate_model {"model", "specs": [{...}], "out": "/abs/work", "compile": true, "game": "garrysmod"}`.

- Look at every picture, after `problems` in the answer: it has every warning and check, and tells what numbers can: a hand that cannot reach, jumps, lost grips, sliding feet. A check may be meant (a door may leave the picture, a slide that starts locked back does not come back): then say so.
- A view model: `--view eye` (`"views": ["eye"]`) is what the player sees. A rope in the hands or a weapon in the fist: `--other rope.mdl --other-spec rope.json` (`other`) draws both models.
- Close-up: `--strip 8 --view=+x --focus <bone> --span 20 --plain` (MCP `"preview": {"strip": 8, "views": ["+x"], "focus": "<bone>", "span": 20, "plain": true}`). A part of it: `--from`, `--till`. The path of a bone: `--trail <bone>` (`trails`). Beside the old one: `--compare <sequence>`. A part that does not show may be in another body group: `--bodygroup`.
- A whole body that waves, walks or sits: start from a motion file, `"base": {"bvh": "wave.bvh"}` (motion capture, or any text-to-motion tool that writes BVH). It fits any body with a pelvis and two legs; `"in_place": true` for a walk, and `source.speed` tells how fast the entity must move. Fingers and hands on things come on top: `hand`, `reach`. In a spec given in the call (MCP `specs`) the path must be absolute.
- No motion file at hand: `animate generate "a person waves with the right hand" --like <mdl> -o clips` (MCP `generate_motion {"prompt", "model", "out"}`) makes four on this machine. Look at all four strips: they are sorted by faults, not by whether they show the prompt. One plain action per prompt; reword it when `unknown_words` is not empty. Then work on the spec of the best one. Not set up: tell the user what `animate setup` says, and download only after a yes. Another model, for a graphics card or online: `docs/motion-models.md`, `--provider kimodo|uthana|meshy`. The last two cost money and send the prompt: use them only when the user asks for them, show the offer that the first call returns, and add `--yes` (MCP `confirm: true`) only after they agree.
- The part has no bone (a cupboard door, a lid, a rope in one piece): `animate bones thing.mdl -o pieces.png` numbers the pieces, then `--bones bones.json` on `preview` and `make` with `{"v": 1, "bones": [{"name": "door", "take": [{"pieces": [2]}], "edge": ["-x", "-y"]}]}`; a rope is `{"name": "rope", "chain": 16}`. MCP: `describe_rig {"model", "what": "pieces"}`, then `bones` of `animate_model`. Nothing has to be compiled in between. Read `bones.warnings`: a collision in one hull does not open with the door.
- Weapons often have no hierarchy: put the groups `follow` lists into the spec's `follow`, or the gun moves without its slide.
- A sequence of the same name is replaced, all others stay. Give all new sequences of a model in one call: a later run without them is refused, as they would be lost (`--overwrite`, MCP `overwrite` + `confirm`; ask the user first).
- For a sequence there is: `render <mdl> --sequence <s> --strip 12`, MCP `render_model {"model", "inline": true, "sequence", "strip": 12}`.

### Playing it in Garry's Mod

`animate make ... --lua` (MCP `animate_model` with `"lua": true`) also writes a small example per sequence to `<out>/<model>/lua/`, chosen by what the sequence is for:

| Sequence | File | What it does |
|---|---|---|
| view model (`ACT_VM_*`, or a `v_` model) | `lua/weapons/*.lua` | A scripted weapon. A reload calls `DefaultReload`, so ammunition comes back when the sequence ends; a draw plays on `Deploy`, a primary attack on left click, anything else on right click. Attacks wait until it is over |
| player model (under `player/`, with `ValveBiped` bones) | `lua/autorun/*.lua` | A console command that plays it as a gesture for everyone |
| anything else | `lua/entities/*.lua` | An entity: a loop plays all the time, else when used |

Copy the `lua` folder into an addon beside the compiled model; the header of each file says how to try it. The examples are checked for Lua syntax and use the names of the [official wiki](https://wiki.facepunch.com/gmod/), but **none was run in the game**: try it and tell the user so. The weapon's world model and ammunition are placeholders.

A gesture that is to play while the player walks or crouches needs `weights` in its spec, or it takes the legs along: `{"Spine": 0.2, "Spine1": 0.6, "Spine2": 0.9, "Spine4": 1}` (full bone names) is what the stock reloads use. It needs the sequence in the model the player wears, so it is for a player model of your own. Never replace `m_anm.mdl` or other shared animation files; adding a gesture to every player model is not covered here.

## Reskin a model (make skin 1 dark blue)

Full tutorial with the mistakes to avoid: `skins.md` (MCP resource `prybar://guides/skins`).

```sh
prybar --json skin list "pak01_dir.vpk:models/props_c17/oildrum001.mdl"     # families, used_slots, alpha_role
prybar --json render "pak01_dir.vpk:models/props_c17/oildrum001.mdl" -o before.png --skin 1
prybar --json skin extract "pak01_dir.vpk:models/props_c17/oildrum001.mdl" -o work
# edit work/skin1/*.png in place: same size, keep alpha (not *_uv.png)
prybar --json skin status work                                               # changed + ok: true
prybar --json skin apply work -o addon                                       # addon/materials/...
prybar --json render "pak01_dir.vpk:models/props_c17/oildrum001.mdl" -o after.png --skin 1 --with addon
prybar --json pack addon -o oildrum_blue.vpk
```

MCP: `list_skins {"model"}`, `render_model {"model", "out", "skin": 1, "inline": true}`, `extract_skins {"model", "out"}`, edit the PNGs with your own tools, `skin_status {"dir"}`, `apply_skins {"dir", "out"}`, `render_model {..., "with": "/abs/addon"}`, `pack_package`. Use `"mode": "variant", "suffix": "blue"` to keep the stock texture and get new material names instead. Swap a whole texture without editing it: `prybar --json skin replace work skin1/<file>.png new.png` (MCP `edit_skin_file`, `action: "replace"`, `confirm: true`); `skin revert` undoes it. Desktop app: Textures screen, same steps with a live 3D view (`docs/gui/README.md`).

## Replace one texture

```sh
prybar --json texture oil_drum001c.vtf --info
prybar --json texture my_drum.png -o addon/materials/models/props_c17/oil_drum001c.vtf --like oil_drum001c.vtf
```

MCP: `texture_info {"file"}`, `encode_texture {"input", "out", "like"}`. Formats, sizes, normal maps and flags: `textures.md`.
