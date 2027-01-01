---
name: prybar
description: Decompile, inspect, compile and package Source engine models and addons (MDL 04-53, QC/SMD/VTA/VRD, VPK, GMA, APK, HFS, studiomdl, Steam Workshop) with the prybar CLI or MCP server. Use when the user works with Garry's Mod or Source models, .mdl/.vpk/.gma files, wants to edit or make a Source model in Blender (.blend, .glb, glTF), wants an animation made or changed (reload, draw, swing, wave, door, rope), or asks to decompile, recompile, reskin, retexture, unpack, pack or publish them.
---

# prybar

Source engine modding toolkit: CLI `prybar` and MCP server `prybar-mcp`. Prefer the MCP tools when they are registered (`docs/agents/mcp-config.md`), otherwise run the CLI with `--json`.

## When to use

- Turn a `.mdl` (+ `.vvd`, `.vtx`, `.phy`, `.ani`) into editable QC, SMD, VTA, VRD. Vampire: Bloodlines (MDL 2531) needs only the `.dx80.vtx` next to it.
- Find a file by name in everything a configured game loads.
- List, extract or build `.vpk` / `.gma` packages; read `.apk` and `.hfs`.
- Compile a QC with the game's studiomdl; open a model in hlmv.
- Publish or update a Steam Workshop item; list, search and sort your items, read an item's stats and version history.
- Check a preview image or a BBCode description before upload.
- Decode a VTF texture (file or a model's material) to PNG, encode an image to VTF, or reskin a model (change a skin family's textures and build an addon folder).
- Read or change the desktop app's analytics choice and see what it sent.

## Workflow

0. Do not know which package holds the file ("the oil drum")? `find <word> -g <game> [--ext mdl]` (MCP `find_files`) searches the game folder, VPKs, addons and GMod Workshop items; pass a hit's `ref` to the next commands. Several hits for one path are not ranked.
1. `inspect` the model: version and which companions exist.
2. `decompile` to an output folder (one subfolder per model, mirroring the source tree; `$includemodel` models come along, see `included_from` and `warnings`; `--flat`, `--no-includes`).
2b. To view a model elsewhere, `export` it to glTF instead (`export <inputs> -o <dir> [--format glb|gltf] [--units meters|source] [--lods] [--no-animations] [--all-sequences] [--physics] [--no-includes]`; MCP `export_model`): `.glb` with skeleton, textures, skins, animations (a player model's shared `m_anm`/`f_anm`/`z_anm` ones included, see `included`) and morph targets, attachments as `attachment:<name>` empties, with `--physics` the collision model as a mesh `collision`; read `notes` for missing textures (pink/black checker).
2b2. To bring a model edited in Blender back, `import <inputs>... -o <dir> [-r] [--flat] [-g game] [--compile] [--like <mdl|qc>] [--name <modelname>] [--units meters|source] [--up y|z] [--scale F] [--fps F] [--overwrite] [--no-materials]` (MCP `import_model`): a `.glb`/`.gltf`/`.blend` becomes an editable project (QC, SMD, VTA, VMT, VTF). Pass `--like` with the original model, `-g <game> --compile` to build it. Read `warnings`, `fixes`, `materials[].status` (`kept` = your texture edit is not used without `--overwrite`) and `compile.missing`. `--overwrite` loses hand edits: ask the user first (MCP `confirm: true`).
2c. To look at a model, `render <model> -o <png> [--size] [--yaw] [--pitch] [--bodygroup part=choice] [--skin] [--lod] [--sequence] [--frame] [--grid N] [--background]` (MCP `render_model`; `--sequence run_all_01` works on a player model, its animations are looked up in its `$includemodel` files, `inline: true` returns the image). Pink/black checker = a material or texture not found, listed in `report.missing`/`notes`.
2c2. To know where things are (attachments, bones, origin, a muzzle), add `--show attachments,origin --ruler` to `render`: exact views with a numbered unit grid; `--mark name=x,y,z` draws your own point, `--focus <name|x,y,z> --span <units>` zooms in, `--slice 0` cuts it open there, `--plain` shows dark parts. `measure <model> [--show ...] [--openings +x] [--probe +x:1.05,4.3] [--point name=x,y,z]` gives the same as numbers, finds round openings and writes the `$attachment` QC line (MCP `render_model` with `show`, `ruler`, `marks`, `views`, `focus`, `span`; `measure_model`). Never guess a position from pixels: read the ruler, then check the point with `--mark`. Recipe: `docs/agents/usecases.md`, "See where things are".
2d. To change how a model looks, see "Reskin a model" below.
2e. To know what a model needs, or ship it complete, `deps <inputs...> [-r] [-g game]` lists every file with where it was found or `missing`; `bundle <inputs...> -o <dir|out.gma|out.vpk> [--skip-game] [--overwrite] [--allow-missing] [--with <folder>]` copies or packs exactly those (`--with` puts a reskin's built files in place of the originals) (MCP `model_deps`, `bundle_model`; `overwrite` needs `confirm: true`). Bundle exits 7 when files are missing: tell the user which.
2f. To make or change an animation (reload, swing, door, wave, rope, tail), read [animate.md](animate.md) first (MCP resource `prybar://guides/animate`): the loop, the traps and a tested spec per kind.
2f2. To animate a body from a sentence, `animate generate "<prompt>" --like <model> -o <dir>` (MCP `generate_motion`) on this machine; which other models there are, by computer, licence and price: `docs/motion-models.md`. `--provider uthana|meshy` costs the user money: only when they ask for it, and `--yes` (MCP `confirm: true`) only after they saw the offer.
3. Edit the QC or SMD files.
4. `games --detect --save` once, then `compile -g <game>` on a .qc, or on the whole output folder with `-r` (per-QC report, exit 7 if some failed).
5. `pack` the addon folder to `.gma` (needs `addon.json`) or `.vpk`.
6. `publish --dry-run`, then `publish`. Supported Workshop games: `garrysmod` (4000, addon folder or .gma) and `tf2` (440, map folder with a .bsp); pick with `--game`, list with `publish --games`. Descriptions are Steam BBCode.

Workshop helpers: `workshop items <game> [--search --sort --reverse --visibility --tag]`, `workshop item <game> <id>`, `workshop preview <image>`, `workshop bbcode <file|->`, `workshop download <game> <id|link...> -o <dir> [--gma] [--force]` (MCP `workshop_items`, `workshop_item`, `check_preview`, `check_bbcode`, `workshop_status`, `workshop_download`). Textures: `texture <vtf> -o out.png` or `texture <model> --material <name> -o out.png` (MCP `decode_texture`). Privacy: `privacy [--on|--off] [--clear-log]` (MCP `privacy`, `confirm: true` to change).

Recipes with exact calls: `docs/agents/usecases.md`. GUI/CLI/MCP feature table: `docs/agents/parity.md`.

## Blender

Tutorial: `docs/agents/blender.md` (MCP resource `prybar://guides/blender`). Read it before any Blender, glTF or `.blend` work: it has the exact Blender Python and the export settings.

1. Who drives Blender: a Blender MCP server if one is connected, else a shell (`blender -b --factory-startup --python edit.py`), else the user by hand with the menu steps from the guide. Never reset the user's open file.
2. `export <model> -o <dir> --lods --physics` (MCP `export_model`), then import the `.glb` in a new Blender file at 30 fps; if the open one holds other work, ask the user to save it and open a new one.
3. Edit: vertices in world space, keep object and bone names, give a material with a changed texture a new name.
4. Export a `.glb` from Blender with custom properties on and "Always Sample Animations" off.
5. `import <glb> -o <work> --like <original> -g <game> --name props/my_crate.mdl [--compile]` (MCP `import_model`). Without `--name` it replaces the original model in the game: ask.
6. Read `warnings` and `materials[].status`, then `render <mdl> --with <project folder>`. No studiomdl: import without `--compile`, say no `.mdl` was built and stop; never write MDL files yourself or copy untested files into the game.

New models: same steps 4 to 6 without `--like`. Names: `<part>/<choice>[/lodN]`, `collision`, `attachment:<name>`.

## Reskin a model

Tutorial: `docs/agents/skins.md` (MCP resource `prybar://guides/skins`; textures: `prybar://guides/textures`). "Second skin" means skin 1.

1. `skin list <model>` (MCP `list_skins`): `families`, `used_slots` (only those slots are drawn), per material `families`, textures and `alpha_role` (`none` = alpha is free; masks and transparency: keep the alpha).
2. `render <model> -o before.png --skin N` (MCP `render_model`, `inline: true`). `report.missing` must be empty.
3. `skin extract <model> -o <work>` (MCP `extract_skins`): `skin<N>/<Material>.png`, `<Material>_uv.png` (guide only), `skin.json`.
4. Edit `skin<N>/*.png` in place, same size (or a higher power of two), alpha kept. Agents: a Pillow script (colorize the grayscale to keep the detail); never flat-fill.
5. `skin status <work>` (MCP `skin_status`): your files under `changed`, `ok: true`.
   Without an image editor: `skin replace <work> <file> <image>` or `skin revert <work> <file>` (MCP `edit_skin_file`, `confirm: true`).
6. `skin apply <work> -o <addon> [--mode replace|variant] [--suffix S]` (MCP `apply_skins`): `built`, empty `skipped`. `confirm: true` only with `force`/`overwrite`, after asking the user.
7. `render ... --skin N --with <addon>` (MCP `with`) for the after image; `deps ... --with <addon>` to check origins.
8. Ship the folder as a GMod addon, or `pack <addon> -o x.vpk` (`.gma` needs `addon.json`). Only your own textures go in it.

Single textures: `texture <image> -o <out.vtf> --like <original.vtf> [--resize pot]`, `texture <vtf> --info` (MCP `encode_texture`, `texture_info`).

## Gotchas

- MCP paths are absolute; UNC and device paths are refused.
- Package inner paths: `pak_dir.vpk:models/props/crate.mdl`; folders and wildcards work too; a bare `addon.gma` means every model in it (batch commands).
- Multi-archive VPK: use the `_dir.vpk`.
- A bad model in a batch lands in `failures`; the batch continues.
- `compile_model` failing is `success: false` with the log, not a tool error. On success `outputs` lists the written files. Batch: `inputs` (files, folders, `*.qc`) + `recursive`, items with `status` and `errors`, no logs.
- MCP `config_set` cannot set `studiomdl` or `hlmv` paths on purpose; use `games --detect --save` or edit the config file.
- Descriptions are Steam BBCode, at most 7999 bytes; run `check_bbcode` first. Visibility: `public`, `friendsonly`, `private`, `unlisted`.
- Writes need `confirm: true` in MCP (`publish_workshop` without `dry_run`, `privacy` changes, `import_model` with `overwrite`): ask the user first.
- Never commit or redistribute game assets you decompile.
- Commercial use of anything made with prybar needs a visible credit with a direct link to https://github.com/ds-kimi/prybar (see `LICENSE`): tell the user when their work is commercial.

## Reporting a prybar bug

Wrong output, a crash, exit 1 or an MCP error not caused by the input: stop and ask "Want me to open an issue on ds-kimi/prybar?". Continue only on an explicit yes. Check `gh auth status` (else give the prefilled text and the new-issue URL), search duplicates with `gh issue list --search`, draft the bug form fields with redacted paths and no game files, show the exact title, body and labels, ask again, and run `gh issue create` only after the second explicit yes. One issue per bug. Details: `docs/agents/reporting-bugs.md`.

## JSON and exit codes

`--json` prints exactly one JSON document on stdout; progress is on stderr. Exit codes: 0 ok, 1 internal, 2 usage, 3 not found, 4 invalid input, 5 I/O, 6 external tool, 7 partial batch. MCP errors: `{error, kind, code}` with the same codes.

## Reference

- [animate.md](animate.md): make an animation
- `docs/agents/errors.md`: every error, cause, fix
- `docs/agents/usecases.md`: task recipes
- `docs/agents/blender.md`: edit or make a model in Blender
- `docs/agents/skins.md`, `docs/agents/textures.md`: reskin tutorial, VTF formats and flags
- `docs/agents/troubleshooting.md`: studiomdl, config, limits
- `docs/agents/reporting-bugs.md`: how to file a bug (two confirmations)
- `docs/cli/README.md`, `docs/mcp/README.md`: full command and tool reference
