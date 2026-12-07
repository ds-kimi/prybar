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
| `export_model` | same inputs as `decompile_model` to glTF 2.0 `.glb` (or `.gltf` + `.bin`): skeleton, weights, body groups, embedded textures, skins as variants, animations, morph targets. `format` glb\|gltf, `units` meters\|source, `lods`, `animations` (default true), `all_sequences`, `flat`, `recursive`. Missing textures show as a pink/black checker and are listed in each model's `notes`. Returns counts and the first 50 results (`file`, `bytes`, `notes`) |
| `render_model` | one model (`model`, file or `<package>:<path>`) to a PNG at `out`; `inline: true` also returns the image as MCP image content (`size` up to 2048). Options: `size` (16-4096, default 1024), `yaw` (0 = front of an HL2 character, positive toward the model's left, default 35), `pitch` (default 15), `bodygroups` (`["part=choice"]`, names or indexes), `skin`, `lod`, `sequence` (name or index) with `frame`, `grid` (1-16 angles in one sheet), `background` (`transparent`, `#rrggbb`, `#rrggbbaa`). Returns `file`, `bytes` and `report` (`width`, `height`, `triangles`, `views`, `materials` with status, `missing`, `notes`). Missing materials or textures are drawn as the pink/black checker |
| `model_deps` | `inputs` (files, folders, wildcards, `<package>:<path>`, max 64), `recursive`, `game` (one configured game). Lists every file the models need with `origin` (`loose`, `package`, `game_folder`, `game_vpk`, `missing`, `not_a_file`), `required_by`, plus `missing`, `searched`, `failures`. Read only |
| `bundle_model` | same inputs plus `out` (a `.gma` or `.vpk` file is packed, otherwise a folder in game layout), `skip_game`, `overwrite` + `confirm: true` (needed only to replace an existing `out`). Returns `files`, `skipped` (with reasons, e.g. GMA whitelist), `missing`, `failures` |
| `list_package` | sorted entries; `filter`, `limit` (default 200, max 5000); `total` counts all |
| `unpack_package` | extract a whole package; returns the file count |
| `pack_package` | folder to `.vpk` (v1/v2, chunks) or `.gma` (needs `addon.json`) |
| `compile_model` | studiomdl on one `qc` (a failed compile is a result with `success: false` and the log; `outputs` lists the files written), or on 1-64 `inputs` (QC files, folders, `*.qc` wildcards, `recursive`, `jobs`): `compiled`/`failed` counts and one item per QC, failures first, first 200 shown |
| `view_model` | start hlmv, returns its pid |
| `publish_workshop` | spec file publish/update (`dry_run`, `confirm`, `game` overrides the spec's app id), `game` alone lists your items for that game, `list_games` lists supported and installed games ([workshop-games](../workshop-games.md)) |
| `games_list` | configured games, `detect` Steam installs, `save` |
| `config_get` | config path + games |
| `config_set` | add/replace/remove one game (name, game_dir, packer) |
| `workshop_status` | `{game}`: Steam running, signed in, game owned; `state` names what to fix |
| `workshop_items` | your items for a game; `search`, `sort` (`subscribed`, `rated`, `favorited`, `updated`, `newest`, `title`), `reverse`, `visibility` (`public`, `friendsonly`, `private`, `unlisted`), `tag`; returns `total`, `tags`, `items` |
| `workshop_item` | one item: fields, stats, `url`, daily `stats` points, version `history` (cached a day; `history_error` on rate limit) |
| `check_preview` | preview image: size, bytes, `resized` (512x512 center crop), `problem` (over 32 MB, GIF of 1 MB or more) |
| `check_bbcode` | Steam BBCode description: `chars` vs 7999, `tags` used, `plain` text |
| `decode_texture` | `.vtf` file, or a model's `material`, to PNG (`level` = mip) |
| `privacy` | desktop app analytics choice and sent-data log; `set`, `clear_log` need `confirm: true` |
| `check_update` | `{current, latest, update_available, command}`; never installs (the user runs `prybar self-update`) |

Every GUI feature and its CLI and MCP counterparts: [parity](../agents/parity.md).

Agent-facing reference (errors, recipes, troubleshooting): `docs/agents/`. Client snippets: `docs/agents/mcp-config.md`.

## Rules

- Updates: at start the server refreshes a daily cached release check in
  the background; when a newer release is cached, the `initialize`
  instructions say so. The server never replaces itself. Off with
  `PRYBAR_NO_UPDATE_CHECK=1` or `CI`.

- Every path is absolute. Windows UNC and device paths (`\host\share`,
  `\?\UNC\...`, `\.\pipe\...`) are refused: opening one leaks NTLM
  credentials.
- Workshop spec `preview` and `content` paths must be absolute too.
- Write tools that change what others see or the user's settings
  (`publish_workshop` without `dry_run`, `privacy` with `set` or
  `clear_log`) need `confirm: true`.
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
