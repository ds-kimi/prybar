# prybar-mcp

MCP server over stdio (rmcp). Same operations as the CLI, through the
shared `prybar-service` crate.

## Client config

```json
{ "mcpServers": { "prybar": { "command": "/abs/path/to/prybar-mcp" } } }
```

## Tools

| Tool | Does |
|---|---|
| `inspect_model` | header summary of one model, no files written |
| `decompile_model` | 1-64 inputs (files, folders, packages, `pkg:inner`, wildcards) to QC/SMD/VTA/VRD in a tree mirroring the source (`flat: true` for one folder per name), with `$includemodel` models (`with_includes`, default true); counts + first 50 results/failures/warnings |
| `export_model` | same inputs as `decompile_model` to glTF 2.0 `.glb` (or `.gltf` + `.bin`): skeleton, weights, body groups, embedded textures, skins as variants, animations, morph targets, attachments as empty nodes. `format` glb\|gltf, `units` meters\|source, `lods`, `animations` (default true), `all_sequences`, `physics` (the collision model as a mesh named `collision`), `with_includes` (default true: sequences of `$includemodel` files such as a player model's `m_anm` are merged in, bones matched by name), `flat`, `recursive`, `with` (folder searched first). Missing textures show as a pink/black checker and are listed in each model's `notes`. Returns counts and the first 50 results (`file`, `bytes`, `included` as `{path, sequences}`, `notes`) |
| `import_model` | 1-64 `inputs` (`.glb`, `.gltf`, `.blend` files, folders, wildcards) to a studiomdl project per file under `out`. `game` (keep its materials), `compile` (needs `game`), `like` (`.mdl`, `<package>:<path>.mdl` or `.qc`), `name`, `units` meters\|source, `up` y\|z, `scale`, `fps`, `materials` (default true), `flat`, `recursive`, `overwrite` + `confirm: true`. Returns `imported`, `failed`, `compile_failed` and the first 50 results (`qc`, `modelname`, `warnings`, `fixes`, `notes`, `limits`, `materials` with `status`, `compile` with `status`, `errors`, `mdl`, `missing`), failed compiles first |
| `render_model` | one model (`model`, file or `<package>:<path>`) to a PNG at `out`; `inline: true` also returns the image as MCP image content (`size` up to 2048). Options: `size` (16-4096, default 1024), `yaw` (0 = front of an HL2 character, positive toward the model's left, default 35), `pitch` (default 15), `bodygroups` (`["part=choice"]`, names or indexes), `skin`, `lod`, `sequence` (name or index; one the model lacks is looked for in its `$includemodel` files unless `with_includes` is false) with `frame`, or over time with `strip` (1-64 moments in one picture, size 1536 by default), `from`, `till`, `trails` (paths of bones, attachments or marks), `compare` (another sequence above it) and `gif` (a path; see [Motion](../cli/README.md#motion)), `grid` (1-16 angles in one sheet), `background` (`transparent`, `#rrggbb`, `#rrggbbaa`), `with` (absolute folder searched first, e.g. the `out` of `apply_skins`). Returns `file`, `bytes` and `report` (`width`, `height`, `triangles`, `views`, `materials` with status, `missing`, `notes`). Missing materials or textures are drawn as the pink/black checker. Positions: `show` (`attachments`, `origin`, `bones`, `hitboxes`, `hull`, `eye`, `illum`, `all`), `marks` (`["name=x,y,z"]`), `views` (exact views `+x`, `-x`, `+y`, `-y`, `top`, `bottom`, plus `3d`, `quad`, `all`), `ruler`, `focus` (name or `x,y,z`), `span` (units across), `slice` (leave out what is more than this many units in front of the focus, to see inside), `plain` (light grey, no textures). They add `report.markers` (exact positions) and per view `across`/`up` (units along the edges) and `spots` (pixel, `visible`/`hidden`/`outside`) |
| `measure_model` | positions of one `model` as numbers; writes nothing. `show` as above, `openings` (a view such as `+x`, or an attachment: round openings facing that way with `center`, `radius`, `tilt`, `depth`, `open`, `bone`, `material`), `probes` (`["+x:1.05,4.3"]`: surfaces at that spot of the view), `points` (`["name=x,y,z:+x@bone"]`, aim and bone optional: nearest surface, offset from the attachment of that name, `$attachment` line), `focus`, `bodygroups`, `lod`, `sequence`, `frame`, `with_includes`. Attachments and origin when asked for nothing |
| `describe_rig` | what a `model` has to animate; writes nothing. `what`: `rig` (default: `bones`, `limbs`, `follow`, `moves`, `sequences`, placed as in `sequence` + `frame`; at most 60 sequences, `filter` by name or activity, `sequences_total`, `truncated`), `beats` (one `sequence` as a table), `checks` (what is probably wrong with one `sequence` or all, first 60), `pieces` (the connected pieces of the mesh with a numbered picture as image content, to give bones to a thing that has too few), `format` (the format of a spec and of `bones`; needs no `model`). `bones` adds bones first, for `rig`, `beats` and `pieces`. Same reports as CLI `animate rig`, `beats`, `check`, `bones`, `schema` |
| `animate_model` | sequences for `model` from `specs` (JSON objects) and `spec_files` (absolute paths, taken first), 1-16 in all. `bones` (one JSON object) adds bones to the model first and may come without specs; the answer then has `bones` (`added`, `warnings`). Without `out` nothing is written: `problems` (every warning and check as a line, empty when there is none), `sequences` (with `warnings` and `checks`), `notes` on reading the model, `picture.report`, and the picture of the last spec as image content (a model with nothing to draw, such as an animation-only one, gives `picture.error` instead). `preview` says how to draw it: the look and motion options of `render_model`, and `file` (a PNG to write as well); `size` up to 2048. `other` (`model`, `spec`) puts a second model in the picture, such as the rope in the hands. With `out` the studiomdl project in `<out>/<model name>/` (`project`, `qc_lines`), a picture only if `preview` is given, `glb`, `compile` + `game` (a failed compile is in `project.compile`, not an error), `overwrite` + `confirm: true`. `beats: true` adds the last sequence as a table. See [Animate](../cli/README.md#animate) |
| `generate_motion` | body motions from a text `prompt`, on this machine, for a `model` with two legs: for each of `seeds` (default 4, from `seed`) a `.bvh` and a spec in `out`, `seconds` (0.5-10, default 3), `path` (`[[left, forward], ...]` in metres), `name`. With `model` also `picture` (a strip) and `made.checks`; `clips` has the fewest findings first and the picture of the first comes as image content. Go on with animate_model and `spec_files`. A seed that fails is in `failures`, the clips before it stay. Not set up: error of kind `not_found`, the user runs `prybar animate setup`; the tool never installs. `overwrite` needs `confirm: true`. `provider`: `local` (default), `kimodo` (the user's own build), or the online services `uthana` and `meshy` for the user's own key and money: without `confirm: true` the error says what would be sent and the price, show it to the user first. They can take minutes, Uthana up to half an hour: after a time-out of the client do not order again, `<name>_s<seed>.ordered.txt` in `out` names the job that runs. See [motion-models.md](../motion-models.md). See [Motion from a prompt](../cli/README.md#motion-from-a-prompt) |
| `model_deps` | `inputs` (files, folders, wildcards, `<package>:<path>`, max 64), `recursive`, `game` (one configured game), `with` (folder searched first, listed as `override`). Lists every file the models need with `origin` (`loose`, `package`, `game_folder`, `game_vpk`, `missing`, `not_a_file`), `required_by`, plus `missing`, `searched`, `failures`. Read only |
| `bundle_model` | same inputs plus `out` (a `.gma` or `.vpk` file is packed, otherwise a folder in game layout), `skip_game`, `with` (folder searched first, e.g. the `out` of `apply_skins`: its files replace the originals in the bundle), `overwrite` + `confirm: true` (needed only to replace an existing `out`). Returns `files`, `skipped` (with reasons, e.g. GMA whitelist), `missing`, `failures` |
| `find_files` | files by name in everything a configured `game` can load (its folder, VPKs, addons, for Garry's Mod the Workshop items). `query` (part of a path, or a wildcard over the whole path), `ext`, `limit` (default 200, max 5000). Returns `total`, `truncated`, `hits` (`ref`, `path`, `size`, `origin`, `container`, `addon`), `searched`, `skipped`; same report as CLI `find`. Several hits for one path are not ranked. Read only |
| `list_package` | sorted entries; `filter`, `limit` (default 200, max 5000); `total` counts all |
| `unpack_package` | extract a whole package; returns the file count |
| `pack_package` | folder to `.vpk` (v1/v2, chunks) or `.gma` (needs `addon.json`) |
| `compile_model` | studiomdl on one `qc` (a failed compile is a result with `success: false` and the log; `outputs` lists the files written), or on 1-64 `inputs` (QC files, folders, `*.qc` wildcards, `recursive`, `jobs`): `compiled`/`failed` counts and one item per QC, failures first, first 200 shown. `out` (absolute folder) or `beside_qc` (`compiled/` next to each QC) puts the files there as `models/...` instead of in the game folder |
| `view_model` | start hlmv, returns its pid |
| `publish_workshop` | spec file publish/update (`dry_run`, `confirm`, `game` overrides the spec's app id), `game` alone lists your items for that game, `list_games` lists supported and installed games ([workshop-games](../workshop-games.md)) |
| `games_list` | configured games, `detect` Steam installs, `save` |
| `config_get` | config path + games |
| `config_set` | add/replace/remove one game (name, game_dir, packer) |
| `workshop_status` | `{game}`: Steam running, signed in, game owned; `state` names what to fix |
| `workshop_items` | your items for a game; `search`, `sort` (`subscribed`, `rated`, `favorited`, `updated`, `newest`, `title`), `reverse`, `visibility` (`public`, `friendsonly`, `private`, `unlisted`), `tag`; returns `total`, `tags`, `items` |
| `workshop_item` | one item: fields, stats, `url`, daily `stats` points, version `history` (cached a day; `history_error` on rate limit) |
| `workshop_download` | `{game, items, out}`: item or collection ids or links, nested collections followed; Steam fetches up to 16 at once while finished items are extracted, each into a new `<title>_<id>` folder; `keep_gma`, `force`; per-item `status`, `path`, `files`, `case_collisions`, `error` |
| `check_preview` | preview image: size, bytes, `resized` (512x512 center crop), `problem` (over 32 MB, GIF of 1 MB or more) |
| `check_bbcode` | Steam BBCode description: `chars` vs 7999, `tags` used, `plain` text |
| `decode_texture` | `.vtf` file, or a model's `material`, to PNG (`level` = mip) |
| `encode_texture` | image (`input`: png, tga, jpg, bmp) to a VTF at `out`; or a `.vtf` `input` to change flags only (encode options with it are `usage`). `like` (original VTF to copy version, format, flags, mips from), `format` (`auto`, `lossless`, `dxt1`, `dxt5`, `bgr888`, `bgra8888`), `version` 2-5, `mips`, `normal`, `flags_set` / `flags_clear` (names or numbers), `resize: "pot"`. Not a power of two without `resize` is `invalid_input`. Replacing an existing `out` needs `overwrite` + `confirm: true`. Returns size, format, version, flag names, mips, `notes` |
| `texture_info` | `file` (.vtf): width, height, format, version, flags and names, mips, frames, faces, depth, bytes. Read only |
| `list_skins` | `model`: families, and per material its VMT, textures (size, format, flags), users and `alpha_role`. Read only |
| `extract_skins` | `model`, `out` (work folder), `all_maps`: PNG per texture grouped by family, `_uv.png` templates, `skin.json`. `overwrite` + `confirm: true` to replace PNGs already there |
| `skin_status` | `dir` (work folder): `changed` files with `problems` (error blocks the file, warning does not), `unchanged`, `missing`, `ok`. Read only |
| `edit_skin_file` | `dir`, `file` (work file as listed by `extract_skins`), `action` `replace` (with `image`, absolute png/tga/jpg/bmp/vtf) or `revert` (the extracted original back), `confirm: true` (the file's pixels are lost). Returns `file`, `vtf`, `width`, `height`, `original` |
| `apply_skins` | `dir`, `out` (addon folder), `mode` `replace` (default) or `variant`, `suffix`, `force` + `confirm: true` to overwrite files it did not make. Returns `built`, `skipped`, `how_to_use`, `qc` (variant). Then `render_model` / `model_deps` with `with` = `out` |
| `privacy` | desktop app analytics choice and sent-data log; `set`, `clear_log` need `confirm: true` |
| `check_update` | `{current, latest, update_available, command}`; never installs (the user runs `prybar self-update`) |

Every GUI feature and its CLI and MCP counterparts: [parity](../agents/parity.md).

Agent-facing reference (errors, recipes, troubleshooting): `docs/agents/`. Client snippets: `docs/agents/mcp-config.md`.

## Resources

The agent guides are compiled into the server and served as Markdown resources (`resources/list`, `resources/read`), so an agent with only the server can read them. The `initialize` instructions name them.

| URI | Source |
|---|---|
| `prybar://guides/skins` | `docs/agents/skins.md`: reskin tutorial, read before any texture or skin change |
| `prybar://guides/animate` | `plugins/prybar/skills/prybar/animate.md`: animation tutorial with tested specs, read before you make one |
| `prybar://guides/blender` | `docs/agents/blender.md`: Blender tutorial, read before any Blender, glTF or `.blend` work |
| `prybar://guides/textures` | `docs/agents/textures.md`: VTF formats, sizes, normal maps, flags |
| `prybar://guides/usecases` | `docs/agents/usecases.md`: recipes |
| `prybar://guides/errors` | `docs/agents/errors.md` |
| `prybar://guides/troubleshooting` | `docs/agents/troubleshooting.md` |
| `prybar://guides/parity` | `docs/agents/parity.md` |
| `prybar://guides/reporting-bugs` | `docs/agents/reporting-bugs.md` |
| `prybar://animate/schema` | the format of an animation spec, JSON; same as `describe_rig` with `what: "format"` |

## Rules

- Updates: at start the server refreshes a daily cached release check in
  the background; when a newer release is cached, the `initialize`
  instructions say so. The server never replaces itself. Off with
  `PRYBAR_NO_UPDATE_CHECK=1` or `CI`.

- Every path is absolute. Windows UNC and device paths (`\\host\share`,
  `\\?\UNC\...`, `\\.\pipe\...`) are refused: opening one leaks NTLM
  credentials.
- Workshop spec `preview` and `content` paths must be absolute too.
- Write tools that change what others see or the user's settings
  (`publish_workshop` without `dry_run`, `privacy` with `set` or
  `clear_log`) need `confirm: true`, and so do `edit_skin_file` and
  every `overwrite` or `force`, which replace files. `config_set` and
  `games_list` with `save` write the config file and take no `confirm`.
- `decode_texture`, `render_model` and the `preview.file` of
  `animate_model` write only a `.png`, `gif` only a `.gif`; an existing one
  is replaced.
- A result that is a list comes as `{ "items": [...] }`.
- `config_set` cannot set `studiomdl` or `hlmv` (unknown fields are
  refused). `compile_model`/`view_model` run those paths and
  `unpack_package` can write files anywhere, so a prompt-injected agent
  could otherwise run a program it wrote. Tool paths come from
  `games_list` with `detect` + `save`, the CLI, or a hand edit of the
  config file; `config_set` keeps the ones already there.
- Errors are tool results with `isError: true` and
  `{ "error", "kind", "code" }`; `code` is the CLI exit code
  (`docs/cli/README.md`). Arguments that break the JSON schema are
  rejected by rmcp before prybar runs.

## Manual handshake

```sh
cargo build -p prybar-mcp
./target/debug/prybar-mcp < scripts/mcp/handshake.jsonl
```

Prints the `initialize` answer and the `tools/list` answer, then exits
when stdin closes.
