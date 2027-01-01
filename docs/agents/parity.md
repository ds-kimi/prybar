# GUI, CLI and MCP parity

Everything the desktop app does can be done from the CLI (`prybar --json ...`) and the MCP server (`prybar-mcp`). All three call `prybar-service`, so the same input gives the same result. Writes that others see, change the analytics choice or replace the user's files need `confirm: true` in MCP; `config_set` takes none.

| Feature | GUI | CLI | MCP |
|---|---|---|---|
| Model summary (version, bones, meshes, sequences, materials, companions) | Model screen | `inspect <model>` | `inspect_model` |
| Decompile to QC/SMD/VTA/VRD (tree, includes) | Decompile screen (file, package, or a picked/dropped folder; switches for subfolders, tree, includes, split QC; item list, cancel) | `decompile <inputs> -o <dir> [--flat] [--no-includes]` | `decompile_model` (`flat`, `with_includes`) |
| Export to glTF (.glb/.gltf, textures, skins, animations, morph targets) | Export screen › Export glTF (switches for text glTF, Source units, LODs, collision model, animations, included animations; item list, cancel, Open output) | `export <inputs> -o <dir> [--format] [--units] [--lods] [--no-animations] [--all-sequences] [--physics] [--no-includes] [--flat]` | `export_model` (`format`, `units`, `lods`, `animations`, `all_sequences`, `physics`, `with_includes`, `flat`) |
| Import a glTF or `.blend` into a studiomdl project, and compile it | Import screen, or drop a `.glb`, `.gltf` or `.blend` on the window (game, compile switch; More options: original model or QC, name, scale, fps, overwrite, materials, inches, Z up, subfolders, tree; item list, cancel, report per model, compiled model in 3D, Open folder, Open log). `--units meters` over what a file says is CLI and MCP only | `import <inputs> -o <dir> [-g game] [--compile] [--like <mdl\|qc>] [--name] [--units] [--up] [--scale] [--fps] [--overwrite] [--no-materials] [-r] [--flat]` | `import_model` (`game`, `compile`, `like`, `name`, `units`, `up`, `scale`, `fps`, `overwrite` + `confirm`, `materials`, `recursive`, `flat`) |
| Find a file by name in a whole game | not yet | `find <query> -g <game>` | `find_files` |
| Browse a package (search) | Package screen | `list <pkg> --filter <wildcard>` | `list_package` |
| Extract a package | Package screen › Extract | `unpack <pkg> -o <dir>` | `unpack_package` |
| Build a VPK or GMA | Package screen | `pack <dir> -o <out>` | `pack_package` |
| Compile with the log | Compile screen (streamed) | `compile <qc> -g <game>` (log in the report) | `compile_model` `qc` (log in the result) |
| Choose where compiled models go | Compile screen › Put the model in (game folder, subfolder of the QC, another folder) | `compile ... [-o <dir> \| --beside-qc]` | `compile_model` `out` or `beside_qc` |
| Batch compile a folder | Compile screen › Folder… or drop a folder (item list, cancel, Open output) | `compile <dir\|*.qc>... -g <game> [-r] [-j N]` | `compile_model` `inputs`, `recursive`, `jobs` |
| Open in hlmv | Model screen | `view <mdl> -g <game>` | `view_model` |
| Texture preview (VTF decode, mip level) | Textures screen | `texture <vtf> -o <png> [--level]`, `texture <model> --material <m> -o <png>` | `decode_texture` |
| Encode an image to VTF, read a VTF header, change flags | Textures screen with a lone `.vtf` or image open: encode panel, Source/Compressed, Save as VTF…, Save flags…, Export PNG… | `texture <img> -o <vtf> [--format] [--version] [--mips\|--no-mips] [--normal] [--like] [--flag] [--clear-flag] [--resize pot] [--overwrite]`, `texture <vtf> --info`, `texture <a.vtf> -o <b.vtf> --flag` | `encode_texture`, `texture_info` |
| Reskin a model: skins, extract PNG + UV template, check, build VTF/VMT | Textures screen with a model open: skin family tabs, slot grid with Edited/Alpha badges, docked 3D view, Edit externally (live update), Replace… or drop a picture on a slot, Revert, UV and Compressed toggles, Build… (replace or variant) then Pack… | `skin list`, `skin extract <model> -o <dir> [--all-maps] [--overwrite]`, `skin status <dir>`, `skin replace <dir> <file> <image>`, `skin revert <dir> <file>`, `skin apply <dir> -o <out> [--mode replace\|variant] [--suffix] [--force]`, `pack <out> -o <x.vpk\|x.gma>` | `list_skins`, `extract_skins`, `skin_status`, `edit_skin_file` (`action` replace/revert, `confirm`), `apply_skins` (`confirm` with `overwrite` / `force`), `pack_package`; tutorial resource `prybar://guides/skins` |
| Preview files not packed yet | Textures screen with a model open: the docked 3D view draws every edited or replaced slot live, before Build… | `--with <folder>` on `render`, `export`, `deps` | `with` on `render_model`, `export_model`, `model_deps` |
| 3D model preview | Model screen viewport (live); Export screen › Render PNG (headless picture, optional four-view sheet, missing materials listed) | `render <mdl> -o <png> [--size] [--yaw] [--pitch] [--bodygroup] [--skin] [--lod] [--sequence] [--frame] [--grid] [--background]` (CPU renderer, same meshes and pose as the viewport) | `render_model` (`out`, `inline`, `size`, `yaw`, `pitch`, `bodygroups`, `skin`, `lod`, `sequence`, `frame`, `grid`, `background`) |
| A sequence over time: strip, paths, compare, GIF | not yet | `render --sequence <s> --strip --from --till --trail --compare --gif` | `render_model` (`strip`, `from`, `till`, `trails`, `compare`, `gif`) |
| What a model has to animate, its sequences as tables, checks | not yet | `animate rig <mdl>`, `animate beats <mdl> --sequence <s>`, `animate check <mdl>`, `animate schema` | `describe_rig` (`what`: `rig`, `beats`, `checks`, `format`), resource `prybar://animate/schema` |
| Bones for a model that has too few | not yet | `animate bones <mdl> [--spec <bones>] [-o <png>]`; `--bones <bones>` on `animate rig`, `preview`, `beats`, `make` | `describe_rig` (`what: "pieces"`, `bones`), `animate_model` (`bones`) |
| Make animations from a written spec | not yet | `animate preview <spec> --like <mdl> -o <png> [--other <mdl>] [--other-spec <spec>]`, `animate beats <mdl> --spec <spec>`, `animate make <spec>... --like <mdl> -o <dir> [--compile -g game] [--check-only] [--glb] [--lua] [--overwrite]` | `animate_model` (`lua`, `specs`, `spec_files`; no `out`: picture and checks only; `out`, `compile`, `game`, `glb`, `overwrite` + `confirm`, `preview`, `beats`, `other`) |
| Body motions from a text prompt | not yet | `animate generate "<prompt>" -o <dir> [--like <mdl>] [--seconds] [--seeds] [--seed] [--path] [--name] [--overwrite] [--provider] [--yes]`; `animate setup [--yes]` | `generate_motion` (`prompt`, `out`, `model`, `seconds`, `seeds`, `seed`, `path`, `name`, `provider`, `overwrite` + `confirm`; `confirm` is also the yes to an online `provider`); setup is CLI only, on purpose |
| Positions on a render, positions as numbers | not in the app yet | `render --view --show --mark --ruler --focus --span --slice --plain`; `measure --show --openings --probe --point` | `render_model` (`views`, `show`, `marks`, `ruler`, `focus`, `span`, `slice`, `plain`); `measure_model` |
| Model dependencies and bundle | Export screen › Dependencies (file list, origin, missing first) and Bundle… (folder, GMA, VPK; leave out game files) | `deps <inputs> [-r] [-g]`, `bundle <inputs> -o <dir\|gma\|vpk> [--skip-game] [--overwrite] [--allow-missing] [--with <folder>]` | `model_deps`, `bundle_model` (`with`) |
| Games: list, detect, save | Settings › Games | `games [--detect] [--save]` | `games_list`, `config_get` |
| Games: add, edit, remove one | Settings › Games | edit the config file (`PRYBAR_CONFIG`) | `config_set` (no tool paths, on purpose) |
| Steam status and signed-in account | Publish avatar badge | `publish --status <game>` | `workshop_status` |
| Workshop games supported and detected | Publish game chips | `publish --games` | `publish_workshop {"list_games": true}` |
| My items: search, sort, filter, tags | Publish › My items | `workshop items <game> [-s] [--sort] [--reverse] [--visibility] [--tag]` | `workshop_items` |
| Item stats, chart points, version history | Item details panel | `workshop item <game> <id>` | `workshop_item` |
| Create an item | Create popup | `publish <spec.json>` (no `item_id`) | `publish_workshop` + `confirm` |
| Edit title, description, tags, visibility | Edit popup | `publish <spec.json>` with `item_id` and only the changed fields | `publish_workshop` + `confirm` |
| Update content from a folder | Edit popup › folder | spec `content` = folder or `.gma` | same |
| Preview image check and crop | Image previewer | `workshop preview <image>` (the crop happens on publish) | `check_preview` |
| BBCode description check and render | Description editor + live preview | `workshop bbcode <file\|->` (plain text render) | `check_bbcode` |
| Download items and collections (nested), extract each to its own folder | Download screen | `workshop download <game> <id\|link...> -o <dir> [--gma] [--force]` | `workshop_download` |
| Dry run before upload | Create/edit popup checks | `publish --dry-run` | `publish_workshop {"dry_run": true}` |
| Update check | Update button | `version --check` | `check_update` |
| Install an update | Restart to update | `self-update` | none: the server never replaces itself; tell the user to run `prybar self-update` |
| Analytics on/off, sent-data log, clear log | Settings › Privacy | `privacy [--on\|--off] [--clear-log]` | `privacy` (+ `confirm` to change) |

Formats used everywhere:

- Descriptions are Steam BBCode: `[h1] [h2] [h3] [b] [i] [u] [strike] [spoiler] [noparse] [hr] [url=…] [img] [list] [olist] [*] [quote=…] [code] [table] [tr] [th] [td]`, at most 7999 bytes (an accented letter is two). Unknown or unclosed tags show as text.
- Titles at most 128 bytes, at most 32 tags of 255 bytes. Garry's Mod tags: `Addon`, `gamemode`, `map`, `weapon`, `vehicle`, `npc`, `entity`, `tool`, `effects`, `model`, `servercontent`, `fun`, `roleplay`, `scenic`, `movie`, `realism`, `cartoon`, `water`, `comic`, `build`. TF2: `Maps`.
- Visibility: `public`, `friendsonly`, `private` (default), `unlisted`.
- Preview: PNG, JPEG or GIF under 32 MB; still images are center-cropped to 512x512; a GIF must be under 1 MB.
