# prybar CLI

```
prybar [--json] [--quiet] <command> [args]
```

| Command | What it does |
|---|---|
| `inspect <model>` | Version, bones, meshes, materials, sequences of one model |
| `decompile <inputs>... -o <dir> [-r] [--split-qc] [--flat] [--no-includes]` | QC + SMD + VTA + VRD (+ GoldSrc BMP textures), one subfolder per model mirroring the source tree, `$includemodel` models too, models in parallel |
| `export <inputs>... -o <dir> [-r] [--flat] [--format glb\|gltf] [--units meters\|source] [--lods] [--no-animations] [--all-sequences] [--physics] [--no-includes] [--with <folder>]` | glTF 2.0: meshes, skeleton and weights, body groups, embedded textures, skins as `KHR_materials_variants`, sequences as animations (with those of `$includemodel` files), flexes as morph targets, attachments as empties; same inputs and output tree as `decompile` |
| `import <inputs>... -o <dir> [-r] [--flat] [-g game] [--compile] [--like <mdl\|qc>] [--name <modelname>] [--units meters\|source] [--up y\|z] [--scale F] [--fps F] [--overwrite] [--no-materials]` | glTF (`.glb`, `.gltf`) or `.blend` to a studiomdl project: QC, SMD, VTA, `materials/`; `--compile` builds the MDL ([Import](#import)) |
| `render <model> -o <png> [--size N] [--yaw D] [--pitch D] [--bodygroup part=choice]... [--skin N] [--lod N] [--sequence S] [--frame F] [--grid N] [--background transparent\|#rrggbb[aa]] [--view +x,-y,top,3d\|quad\|all\|eye[:fov]] [--show attachments,origin,bones,hitboxes,hull,eye,illum] [--mark name=x,y,z]... [--ruler] [--focus <name\|x,y,z>] [--span units] [--slice units] [--plain] [--no-includes] [--with <folder>] [--strip N] [--from s] [--till s] [--trail <name>]... [--compare S] [--gif <file.gif>]` | One model to a PNG with the CPU renderer (no GPU, no window); same materials as `export`; a `--sequence` the model lacks is looked for in its `$includemodel` files. `--view` names exact views without perspective by the side the camera is on (`quad` = +x, -y, top, 3d; `all` = the six), and `eye` is a view model as the player sees it, dark where a 16:9 screen ends (`eye:62` for a `ViewModelFOV` other than 54); `--show` and `--mark` draw positions (cross = visible, hollow square = hidden behind the model) and list them under `report.markers`; `--ruler` adds a numbered unit grid; `--focus` and `--span` zoom in; `--slice N` leaves out what is more than N units in front of the focus, to see inside; `--plain` is light grey without textures, for dark parts; the options from `--strip` on show a sequence over time, see [Motion](#motion) |
| `measure <model> [--show attachments,origin,bones,...] [--openings +x] [--probe +x:1.05,4.3]... [--point name=x,y,z[:aim][@bone]]... [--focus <name\|x,y,z>] [--bodygroup part=choice] [--lod N] [--sequence S] [--frame F] [--no-includes]` | Positions as numbers, no file written: `markers` (model space, bone space, axes, `$attachment` line), `openings` (round ones: center, radius, tilt, depth, bone), `probes` (surfaces at a spot of an exact view, in its ruler's units), `points` (nearest surface, offset from the attachment of that name, `$attachment` line). Lists attachments and origin when asked for nothing |
| `animate rig <model> [--sequence S] [--frame F] [--bones <bones.json>] [--no-includes]` | What there is to animate: `bones` (place, axes, likely role), `limbs`, `follow` (loose parts that go together), `moves` (hinges and slides), `sequences` with their events |
| `animate make <spec.json>... --like <model> -o <dir> [--bones <bones.json>] [--compile -g game] [--check-only] [--glb] [--lua] [--overwrite]` | The sequences the specs describe, in one studiomdl project of the model. See [Animate](#animate) |
| `animate preview <spec.json> --like <model> -o <png> [--bones <bones.json>] [--other <model> [--other-spec <spec.json>]] [--compare S] [...]` | What a spec makes, as a picture, before anything is written: a strip of 12 moments, or as the options of `render` say. `problems` has every warning and check, one a line. `--other` puts a second model in the picture (the rope in the hands, the weapon in the fist): with `--other-spec` it does that, without one its bones go with those of the same name. See [Motion](#motion) |
| `animate bones <model> [--spec <bones.json>] [-o <png>] [...]` | The connected pieces of the mesh, numbered on a picture, or the new bones of the file. See [Bones for things that have none](#bones-for-things-that-have-none) |
| `animate beats <model> --sequence S [--spec <spec.json>]` | A sequence as a table: what moves when and how far, who holds what, pauses, events. See [Beats and checks](#beats-and-checks) |
| `animate check <model> [--sequence S]` | What is probably wrong with the sequences a model has |
| `animate schema` | The format of a spec, with an example of every block |
| `animate generate "<prompt>" -o <dir> [--like <model>] [--seconds S] [--seeds N] [--seed N] [--path left,forward]... [--name <name>] [--overwrite] [--provider local|kimodo|uthana|meshy] [--yes]` | Body motions from a text prompt, made on this machine unless `--provider` names an online service. See [Motion from a prompt](#motion-from-a-prompt) |
| `animate setup [--yes]` | What `generate` needs and what is missing; `--yes` downloads the motion model |
| `deps <inputs...> [-r] [-g game] [--with <folder>]` | Every file a model needs (companions, materials, textures, `$includemodel`s, animation-event sounds) with where each was found (`loose`, `package`, `game_folder`, `game_vpk`) or `missing`; `-g` searches one configured game instead of all |
| `bundle <inputs...> -o <dir\|out.gma\|out.vpk> [-r] [-g game] [--skip-game] [--overwrite] [--allow-missing] [--with <folder>]` | Copies exactly those files into a game-layout folder or packs them (`--with`: a folder searched first, e.g. `skin apply` output, whose files replace the originals); exit 7 when files are missing unless `--allow-missing`; refuses a non-empty `-o` without `--overwrite`; `--skip-game` leaves out stock game content |
| `find <query> -g <game> [--ext <ext>] [--limit <n>]` | Files by name in everything a configured game can load: its content folders, its VPKs, the folders and packages in `addons/`, and Garry's Mod Workshop items ([Find](#find)) |
| `list <package> [--filter <wildcard>] [--limit <n>]` | Entries of a VPK, GMA, APK or HFS |
| `unpack <package> -o <dir>` | Extract every entry |
| `pack <dir> -o <out.vpk\|out.gma> [--vpk-version 1\|2] [--chunk-size <bytes>]` | Build a VPK or GMA |
| `compile <inputs>... -g <game> [-r] [-j N] [-o <dir> \| --beside-qc]` | studiomdl of the configured game. One .qc: full log, JSON `outputs` lists the files written (.mdl, .vvd, .vtx, .phy, .ani, .cvvd). Folders, wildcards or several QCs: compiled a few at a time (default half the cores), one item per QC with `status`, `errors`, `warnings`, `outputs`. The files go into the game folder; `-o <dir>` puts them in that folder and `--beside-qc` in `compiled/` next to each QC, both as `models/...` and without touching the game |
| `view <mdl> -g <game>` | hlmv of the configured game, detached |
| `publish <spec.json> [--dry-run] [--game <game>]` / `publish --list <game>` / `publish --status <game>` / `publish --games` | Steam Workshop create/update (needs `--features workshop`). `<game>` is `garrysmod`, `tf2` or the app id; `--games` lists supported games, the installed ones and why others are unsupported ([workshop-games](../workshop-games.md)) |
| `workshop items <game> [-s <text>] [--sort <key>] [--reverse] [--visibility <v>] [--tag <t>]` | Your items, searched and sorted like the app's list; sort keys `subscribed`, `rated`, `favorited`, `updated` (default), `newest`, `title`; visibility `public`, `friendsonly`, `private`, `unlisted` |
| `workshop item <game> <id>` | One item: fields, stats, daily stats points, version history from the changelog page |
| `workshop preview <image>` | Preview check: size, 512x512 crop, refusal reason |
| `workshop bbcode <file\|->` | BBCode description check: length (max 7999 bytes), tags used, plain text |
| `texture <file.vtf> -o <out.png> [--level <n>]` / `texture <model> --material <name> -o <out.png>` | Decode a VTF to PNG; with `--material` it is found like the engine does (model tree, package, configured games) |
| `texture <image> -o <out.vtf> [--format auto\|lossless\|dxt1\|dxt5\|bgr888\|bgra8888] [--version 2-5] [--mips N\|--no-mips] [--normal] [--like <vtf>] [--flag <name>]... [--clear-flag <name>]... [--resize pot] [--overwrite]` | Encode a PNG, TGA, JPEG or BMP to VTF. `--like` copies version, format, flags and mip count of the original so a reskin behaves like it in game. Width and height must be powers of two (exit 4 names the nearest) unless `--resize pot`. Flags by name (`no_lod`, `clamp_s`, `0x200`); an unknown name is exit 2 listing them. An existing `-o` needs `--overwrite` |
| `texture <a.vtf> -o <b.vtf> [--flag <name>]... [--clear-flag <name>]...` | Change flags only; the pixels are copied byte for byte (works on animated, cubemap and volume files too) |
| `texture <file.vtf> --info` | Header only: size, format, version, flags (number and names), mips, frames, faces, depth, bytes |
| `skin list <model>` | Skin families and, per material, its VMT, every texture it names (size, format, flags, mips), the body groups and meshes using it and `alpha_role` (`none`, `transparency`, `alphatest`, `envmap_mask`, `phong_mask`, `selfillum_mask`, `unknown`) |
| `skin extract <model> -o <workdir> [--all-maps] [--overwrite]` | One PNG per texture (grouped by skin family), a `_uv.png` wireframe per material, and `skin.json`. `--all-maps` adds bump maps and masks |
| `skin status <workdir>` | Which PNGs changed, with problems (errors: size not a power of two; warnings: aspect or alpha changed where `alpha_role` is not `none`). Exit 4 when a changed file has an error |
| `skin replace <workdir> <file> <image>` | Writes a picture (PNG, TGA, JPEG, BMP or VTF) as the work PNG `<file>` (as listed in `skin.json`, e.g. `skin0/body.png`). Returns `file`, `vtf`, `width`, `height`, `original`. Exit 3 for a file that is not listed |
| `skin revert <workdir> <file>` | Writes the work PNG again from the texture it was extracted from (model tree, then configured games): every edit to it is dropped, `original` is true |
| `skin apply <workdir> -o <addon-folder> [--mode replace\|variant] [--suffix <s>] [--force]` | Builds the changed PNGs into VTF and VMT files under `<addon-folder>/materials/`. `replace` keeps the original paths (the folder overrides stock files as an addon); `variant` writes `<material>_<suffix>` and prints QC lines. Files left out: exit 7 when others were built, 4 when none. Refuses files it did not make unless `--force` |
| `render`, `export`, `deps` take `--with <folder>` | A folder searched before the model's tree and the games, such as the output of `skin apply`: preview or list built textures before packing (`origin: override`) |
| `privacy [--on\|--off] [--clear-log]` | The desktop app's analytics choice and its log of sent data (the CLI itself sends nothing) |
| `games [--detect] [--save]` | Configured games; detect Steam installs |
| `version [--check]` | Version; `--check` gives `{current, latest, update_available}` (`latest` is `null` offline) |
| `self-update` | Download, verify (SHA256SUMS + minisign) and install the latest release; `{current, latest, action, detail}` with `action` `up_to_date`, `installed` or `manual` (command or link in `detail`) |

Every GUI feature and its CLI and MCP counterparts: [parity](../agents/parity.md).

## Find

```sh
prybar --json find oildrum -g garrysmod --ext mdl
```

A plain word matches anywhere in the path; with `*` or `?` the pattern covers the whole path (`models/*drum*.mdl`).
Case and slash direction do not matter. `--limit` is 200 by default and at most 5000; `total` counts every match.

Each hit has a `ref`: the file, or `<package>:<path>`. `inspect`, `render`, `decompile`, `skin` and the other model
commands take the `ref` of a `.mdl` as it is. `texture` reads a loose `.vtf`, not one inside a package: use `texture
<model> --material <name>`, or `unpack` the package. A hit also has `path`, `size`, `origin` (`game_folder`,
`game_vpk`, `addon_folder`, `addon_gma`, `addon_vpk`, `workshop`), `container` and `addon`, the name of the addon
folder or the id of the Workshop item. Hits are sorted by path. A path found in several places is listed once for
each: the order does **not** say which one the game loads.

`searched` counts the places read per origin. `skipped` lists what was not read and why (broken packages, unreadable
folders, links inside a game or addon folder, legacy Workshop items the game has not unpacked); it does not
change the exit code. No match is exit 0 with `total: 0`, an unknown game exit 2, a configured game whose folder is
gone exit 3. Folders whose name starts with `.` are left out.

Not searched: other folders of the game (only `materials`, `models`, `sound`, `particles`, `maps`, `lua`, `scripts`,
`resource` and `gamemodes` are), `custom/`, packages inside an addon folder (Left 4 Dead 2 keeps its Workshop items
in `addons/workshop/`), and the content of `.bsp` maps.

## Model inputs

- a `.mdl` file, a folder (`-r` to recurse), or a wildcard (`models/*.mdl`);
- a model inside a package: `pak_dir.vpk:models/props/crate.mdl`;
- a folder or wildcard inside a package: `pak_dir.vpk:models/props`,
  `addon.gma:models/*.mdl` (one folder level; with `-r`, `*` also
  matches subfolders);
- a whole package: `addon.gma` or `addon.gma:` means every model in it,
  at any depth (batch commands: `decompile`, `export`, `deps`, `bundle`).

Companions (`.vvd`, `.dx90.vtx`/`.vtx`/`.dx80.vtx`/`.sw.vtx`, `.phy`,
`.ani`, GoldSrc `T.mdl` and `NN.mdl`) are read from the same place.
Vampire: Bloodlines (MDL 2531) keeps its vertices in the `.mdl` and needs
only the `.dx80.vtx` (or `.dx7_2bone.vtx`) for triangles; there is no `.vvd`. A
missing or broken companion becomes a `notes` entry; the model is still
decompiled.

Each model's folder sits at its path relative to the input (the folder,
the wildcard's folder, or the package prefix), so the source tree is
mirrored and `a/crate.mdl` and `b/crate.mdl` never meet:
`decompile models -r -o out` writes `out/props/crate/`. A model found
through an `$includemodel` outside that tree keeps its game path
(`out/models/humans/male_shared/`). `--flat` puts every model in
`<out>/<name>/` instead; a clash there gets `_2`, `_3`... and a
`warnings` entry, never an overwrite.

Models named by `$includemodel` (shared `*_animations`, `*_gestures`,
`*_postures` models) are decompiled too, once per run, and carry
`included_from` in the report. They are looked up in the same package,
under every folder above the model (the game folder), the input folder,
and next to the model. One that is not found is a `warnings` entry, not
a failure. `--no-includes` turns this off.

## Export

`export` takes the inputs of `decompile` and writes `<name>.glb` (or
`<name>.gltf` + `<name>.bin` with `--format gltf`) into the model's
folder of the same tree (`--flat` for `<out>/<name>/`). Existing files
are overwritten. Textures are found like the viewer does: the model's
tree or package, then every configured game; each one is embedded as
PNG. A material or texture that is not found is drawn with the pink and
black checker and listed in the model's `notes`. Default units are
meters (Y up); `--units source` keeps inches. LOD 0 only unless
`--lods`; `--no-animations` leaves sequences out; delta sequences need
`--all-sequences`. The sequences of `$includemodel` files (a player
model's shared `models/m_anm.mdl`, `f_anm`, `z_anm`; an NPC's
`*_animations`, `*_gestures`) are merged in like the engine does: found
by game path (the model's tree or package, then the games), bones matched
by name, a name the model already has kept from the model. Each model's
`included` lists `{path, sequences}`; an include that is not found is a
note. `--no-includes` leaves them out. Body group choices are nodes named
`<body part>/<choice>`; the default choice carries `extras.visible`.
Attachments are empty nodes `attachment:<name>`. `--physics` adds the
collision model as a mesh named `collision`, one closed part per convex
piece: it covers the model in viewers, so it is off by default. The
report has `models` (`input`, `file`, `bytes`, `included`, `notes`),
`failures` and
`warnings`; exit codes follow `decompile` (7 when some models failed).

## Import

`import` reads a model made or edited in Blender (glTF 2.0 from the stock
exporter, or a `.blend` when Blender is installed) and writes an editable
studiomdl project per file into `<out>/<name>/`: `<name>.qc`, reference,
LOD, physics and sequence SMDs, VTA for shape keys, `materials/` with VMT
and VTF, and `import.json`. Inputs are files, folders or wildcards.

- `--like <mdl>` takes what glTF cannot hold (hitboxes, IK, pose
  parameters, ragdoll, includes, flex rules) from the model you exported;
  `--like <file.qc>` keeps your QC and writes the files it names.
- `-g <game>` keeps the materials that game already has. `--compile`
  (needs `-g`) runs its studiomdl and reports the MDL, errors, warnings,
  `compile.log` and `missing` files.
- A material with `status` `kept` is one the game has, or a VMT you
  edited: what the file says about it is not used. `--overwrite` writes it.
- SMD, VTA and VTF files are written again on every import: edit the
  source in Blender, not those. Hand edits are kept only in the QC and VMTs.
- A QC in the output folder changed by hand stops that model (exit 2):
  use `--like <that qc>` to keep it or `--overwrite` to replace it.
- `--name`, and `--like <qc>`, take one input only.
- `.blend` needs Blender: set `PRYBAR_BLENDER` or `blender = "<path>"` at
  the top of the config file if it is not found. Scripts in the file never
  run.

The report has `models` (`qc`, `modelname`, `warnings`, `fixes` made to
fit Source, `notes`, `limits`, `materials`, `textures`, `compile`),
`failures` and `warnings`. A project that failed to compile counts as a
failed model: exit 6 when none compiled, 7 when some did.

## Animate

`animate` makes a sequence for a model from a JSON file that says which
bones move when. `animate schema` prints the format;
`crates/prybar-anim/README.md` explains it.

1. `animate rig gun.mdl`: names, axes, and which loose parts must `follow`
   which. Many weapons have no hierarchy: a gun moved alone leaves its slide
   in the air.
2. Write the spec: `keys` move bones, `follow` hands parts from one to
   another, `reach` sends a hand or foot to a place and bends the limb (or
   keeps it planted), `hand` shapes the fingers, `chain` lets
   ropes and tails hang and swing. `animate preview spec.json --like gun.mdl
   -o look.png`, and look at it.
   A person that waves or walks starts from a motion file: `"base": {"bvh":
   "wave.bvh"}` puts a BVH file on any body with two legs; the path counts from
   the folder of the spec, and `source` in the report has `bones`, `still`,
   `unused`, `travel` and `speed`.
3. `animate make spec.json --like gun.mdl -o work`: QC and SMDs in
   `work/gun/`, all other sequences as they were. `--compile -g <game>` runs
   studiomdl, `--glb` adds the model as glTF for Blender, `--lua` an example
   that plays it in Garry's Mod ([Playing it](../agents/usecases.md#playing-it-in-garrys-mod)).

A sequence of the spec's name (in any case) is replaced and keeps its
events, activity and fades unless the spec gives its own; another name adds
one. A `base` may be a sequence of an `$includemodel` file. Several specs go
into one project, in order; a later one may use an earlier one as its base.
The report has `sequences` (each with `replaced`, `seconds`, `fps`, `frames`,
`max_frames`, `loop`, `warnings`, `checks`, `qc_lines`), `bones`, `notes`, `project` (as a model
of `import`, with `compile`), `glb` and `lua`. Exit codes: 4 for a spec or model that
cannot work, with the place in the spec (`keys[2].bone: ...`); 2 when the QC in
the output folder was changed by hand or has sequences this run does not make
or a bone made with `--bones` before (`--overwrite` replaces it); 6 when studiomdl failed.

### Motion from a prompt

`animate generate "a person waves with the right hand" --like kleiner.mdl -o clips`
makes four clips of 3 seconds with
[SprongMotion](https://github.com/SegerEnd/sprongmotion-runtime) by Seger
Endendijk ([segerend.nl](https://segerend.nl)), on the CPU, in seconds. Nothing
is sent anywhere. Other models, by computer, licence and price:
[motion-models.md](../motion-models.md). Set it up once:

1. `animate setup` shows source, size (33 MB), licence (Apache-2.0) and
   checksum of the model file; `animate setup --yes` downloads it to `motion/`
   beside the config file.
2. Build the helper `prybar-motion` ([tools/motion](../../tools/motion/README.md))
   and put it beside `prybar`, or set `PRYBAR_MOTION` to it.
   `PRYBAR_MOTION_MODEL` names another model file.

For each seed there is `<name>_s<seed>.bvh`, a spec `.json` with it as its
`base`, and with `--like` a strip `.png`. The report has `clips`, the fewest
findings of the checks first, and `unknown_words` of the prompt. **Few findings
do not mean that a clip shows what you asked for:** a figure that hardly moves
has none. Look at every strip, then reword, or try other seeds.

Good for simple actions of the whole body. A clip has no fingers and knows no
objects: put `hand`, `reach`, `follow` and `chain` on top in the spec, then
`animate preview` and `make` as for any other. `--seconds` is 0.5 to 10,
`--path 0,0 --path 0,2 --path 1,3` gives places to pass, in metres to the left
and forward (local model only). When a seed fails it stops there and
keeps the clips before it (`failures`). Exit codes: 3 when it is not set up, 6
when the helper made nothing, 7 when some clips are missing.

`--provider kimodo` runs a kimodo.cpp you built, named under `[motion.kimodo]`
in the config file. `--provider uthana` and `--provider meshy` are online
services for your own key in `UTHANA_API_KEY` or `MESHY_API_KEY`: without
`--yes` nothing is sent, and the error (exit 2) says what would be and the
price. They get the prompt and the length, never the model, its name or a path.
With these three there is one clip unless you give `--seeds`, and for a
service the seed only numbers the files. An order is never sent twice:
`<name>_s<seed>.ordered.txt` names the job while it runs and stays when it went
wrong, and the same call is refused until you delete it. A clip that cannot be
read is kept as `<name>_s<seed>.unreadable.bvh`.

### Bones for things that have none

Most props have one bone: a cupboard whose door cannot turn, a rope that
cannot bend. A second small file gives parts of the mesh bones of their own:

```json
{ "v": 1, "bones": [
  { "name": "door", "take": [ { "pieces": [2, 5] } ], "edge": ["-x", "-y"] },
  { "name": "rope", "take": [ { "material": "rope" } ], "chain": 16 } ] }
```

1. `animate bones cupboard.mdl -o pieces.png` lists the connected pieces of the
   mesh (`pieces`: `id`, `materials`, `triangles`, `min`, `max`, the biggest
   first, 200 at most of `pieces_total`) and numbers the first 40 on the picture.
2. Write the file. `take` says what the bone moves: `pieces`, `material`,
   `part`, `model` or a `box`; without it everything. It turns around `pivot`,
   or around the `edge` of the box around what it takes. `chain` makes a row of
   bones (`rope1`, `rope2`...) with blended weights, for a `chain` block.
   `attachments` go along when named. All fields: `bones` in `animate schema`.
3. `animate bones cupboard.mdl --spec bones.json -o look.png` tells what each
   bone moves (`bones.added`) and draws them.
4. `--bones bones.json` on `rig`, `preview`, `beats` and `make` adds them first,
   so bones and animations become one project. `make --bones` works without a
   spec too.

The model looks the same at rest and in every sequence it has. `$staticprop` is
taken off, as such a model has one bone. `bones.warnings` tells of triangles cut
in two (they stretch), of bones that move nothing, and of the collision: when it
is one solid, its convex parts that lie in what a bone moves go with that bone;
one hull around everything stays where it is. Several solids suit a
`prop_dynamic`; a `prop_physics` takes them for a ragdoll.

### Beats and checks

`animate beats gun.mdl --sequence reload` tells how an existing animation is
made. `parts` lists what moves most, each cut into beats where its motion
changes: `from` and `till`, `frames`, `share` of the clip, units and degrees, and how far it is
from its first pose then. A beat that is no hold has `units_per_second` and
`degrees_per_second`, and with 4 frames or more `fastest` (when, 0 to 1 of the
beat) and `even` (share of it near that speed: 1 is one speed all the way). `held` says which loose part goes with which bone and
when, `pauses` when nothing moves, `settle` from when on everything is almost
at its end, `returns` whether it ends as it began. With `--spec` it reads what
the spec makes instead.

`make` and `preview` check what they made, `animate check` what a model has.
Each entry of `checks` has `check` (`jump`, `loop_gap`, `not_back`,
`foot_slide`, `floor`, `lost_grip`, `left_behind`, `wrong_bend`, `past_range`,
`bent_wrist`, `even_speed`, `frozen`, `out_of_view`, `crossing`), `t`, `frame`,
`bone`, `amount` with its `unit`, and a `hint`. They are warnings, never an error: a door may well leave
the picture. `animate check` reports `checked` (how many), `skipped` (layers and
sequences without frames, which are not looked at), `sequences` (those with
findings) and `notes` (`$includemodel` files not found). `crates/prybar-anim/README.md` has the thresholds.

## Motion

`render --sequence <name>` and `animate preview` show a sequence over time.
One camera frames the whole motion, so what moves in the picture moves in the
model.

- `--strip N`: N moments at even times (1 to 64), each with its time, its frame
  and, in yellow, the events that fire nearest to it. `--from` and `--till`
  (seconds) show a part of it. Every `--view` is a row. The size is 1536
  unless `--size` says otherwise.
- `--trail <bone, attachment or --mark>`: its path, with a tick at every even
  time: far apart is fast. Without `--strip` it is drawn once, on
  `--view quad` unless told otherwise, with the time at each tick; on a strip a
  dot shows where it is. A `--mark name=x,y,z@bone` is at x,y,z at the first
  moment shown and then goes with its bone. `report.trails` has `length`, `ticks` (time, place,
  units a second) and `fastest`.
- `--compare <sequence>`: that one in the row above, at the same times. After
  its end the shorter one keeps its last frame and says `(over)`. In
  `animate preview` it is a sequence of the model as it is, also the one the
  spec replaces.
- `--gif <file>`: also an animated GIF, for people.

`--focus <bone>` centers on the middle of the bone's path, without following
it; with `--span` it is a close-up. `--plain` helps with dark weapons. Each
entry of `report.views` has `sequence`, `t`, `frame`, `events` and `over`.
`report.markers` are those of the first cell.

## Output

`--json` prints exactly one JSON document on stdout; progress goes to
stderr. Errors in JSON mode, bad arguments included: `{"error": {"message": "...", "code": N}}`.
A batch never stops on a bad model: it lands in `failures` with its own
code.

## Update notice

At most once a day (cached), a background check may print one line on
stderr at the end of a command:
`prybar 0.3.0 is available (you have 0.2.1): prybar self-update`.
stdout and `--json` output never change. The check is skipped with
`--quiet`, when stderr is not a terminal, when `CI` is set, or with
`PRYBAR_NO_UPDATE_CHECK=1`. It sends nothing but a plain GitHub API
request. Installed by Homebrew, `cargo install` or a package manager,
`self-update` prints that tool's command instead of replacing files;
an unsigned release gives the download link only.

## Exit codes (stable)

| Code | Meaning |
|---|---|
| 0 | success |
| 1 | internal error |
| 2 | usage error (bad arguments, unknown game, missing tool path, read-only format) |
| 3 | input not found |
| 4 | invalid input (malformed model, package or Workshop item) |
| 5 | I/O error (unreadable input, unwritable output) |
| 6 | external tool failed (studiomdl, hlmv, Steam) |
| 7 | batch partly failed |

When nothing was decompiled or exported the run exits with the failures' shared
code (4 if they differ); 7 means some models were written. Batch
compile follows the same rule: 7 when some QCs compiled, 6 when every
one failed in studiomdl, 3 when the inputs named no .qc.
