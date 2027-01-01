# Troubleshooting

## studiomdl or hlmv not found (`cannot start ...`, `has no studiomdl path configured`)

1. `prybar games --json` shows the configured games and tool paths.
2. `prybar games --detect --save` adds Steam games and their tools. `PRYBAR_GMOD_DIR` and `PRYBAR_STEAM_DIR` override detection.
3. Still empty: edit the config file (`PRYBAR_CONFIG`, else `<user config dir>/prybar/config.toml`) and set `studiomdl = "..."` in the `[[games]]` entry. MCP `config_set` refuses this field on purpose.
4. On Linux and macOS studiomdl is a Windows binary: run it through Wine or Proton.

## Game dir problems

`game_dir` is the folder holding `gameinfo.txt` (for GMod, `.../GarrysMod/garrysmod`). A wrong folder makes studiomdl report missing files or fail at start. Game names are case-insensitive.

## `find` misses a file

Read `skipped` first: broken packages, unreadable folders, links that were not followed and legacy Workshop items the game has not unpacked (`workshop download <game> <id>`) are listed there, and do not change the exit code. On Windows, a program started over SSH may not follow junctions made by a normal user: linked addon folders then show up as `cannot be opened: ... (os error 448)`; run prybar from the desktop session instead. Not searched: `custom/`, `download/`, packages inside an addon folder (Left 4 Dead 2 keeps its Workshop items in `addons/workshop/`), the content of `.bsp` maps and other games' Workshop folders. In the game folder only the content folders (`materials`, `models`, `sound`, `particles`, `maps`, `lua`, `scripts`, `resource`, `gamemodes`) are searched. Workshop items are searched for Garry's Mod only, and only when `game_dir` sits below a `steamapps` folder.

## Path refusals (`not an absolute local path`)

MCP tools take absolute paths only. UNC (`\\host\share`) and device paths (`\\.\`, `\\?\UNC\`) are refused because opening them leaks credentials. Copy the file to a local folder first.

## Compile fails (`success: false`)

Read the returned log. Frequent causes:

- A missing SMD: the QC is not next to its SMD files. Compile from the decompile output folder.
- Bone or vertex limits: studiomdl caps them; reduce in the SMD.
- A `$sequence` naming an animation that was not decompiled: the animation lives in an `.ani` or an include model. Decompile with all companions in the same folder, and keep includes on (the default) so the `$includemodel` models are decompiled too; check `warnings` for ones that were not found.

## Decompile output looks wrong

`notes` in the report lists companions that were missing or broken (`.vvd`, `.vtx`, `.phy`, `.ani`). Put all companions next to the `.mdl`, or reference the package folder (`pak_dir.vpk:models/props`). Big-endian `.phy` files from console ports (Postal III, Xbox 360, PS3) are detected and read automatically; big-endian `.mdl` (`TSDI` magic) is not supported. Vampire: Bloodlines (MDL 2531) has no `.vvd`: keep the `.dx80.vtx` next to the `.mdl` to get reference meshes, flexes (VTA) and eyeballs; pose parameters, procedural bones (VRD) and physics chains (commented `$physicschain`) are decoded too, and `.phy` solids with their own `origin`/`angles` pose are placed with it; 2531 animations are still listed in `notes` as not decoded. Known small differences: `docs/roundtrip-report.md`.

## Render looks wrong

Read `report.notes` and `report.missing`: pink and black squares are materials or textures that were not found, with the reason (missing VMT, no `$basetexture`, missing VTF). A model seen from behind or too small: change `--yaw` (0 is the front of an HL2 character) and `--pitch`; the camera frames the whole model. A `--sequence` with no frames renders the bind pose with a note. A sequence the model lacks is looked for in its `$includemodel` files; if it is still not found, those files may not be reachable (see `report.notes`). Use `--grid 4` to see several sides in one image. `report.views` gives each view's yaw and cell.

## Eyes look wrong in an exported glTF

Source draws the iris with a shader (`Eyes`, `EyeRefract`) that projects `$iris` from the front of the eyeball; the UVs of the mesh only place the white. glTF has no such shader, so `export` paints the iris into the eye's base color, looking straight ahead, and says so in `notes`. The gaze does not follow anything, and reflections are left out. A note `Material <name>: ...; the eye is drawn without its iris` gives the reason when it could not (a missing `$iris` texture, or no eyeball in the model). `render` and the app's viewport still show the white alone.

## An animation looks wrong

Look at a close-up strip first (`--strip 8 --view=+x --focus <bone> --span 20 --plain`), and read `warnings` and `checks` of the report.

- A part stays in the air or behind: it has no parent. Put the groups `animate rig` lists under `follow` into the spec's `follow`.
- It moves in another direction than meant: a key without `in` goes along the bone's own axes. Use `"in": "model"` with the axes of `render --ruler`, or read `axes` in the rig.
- A key seems to do nothing: the bone is `procedural` (the engine moves it), or the mesh it moves is in a body group that is not shown (`--bodygroup`).
- A hand does not get there: the warning says how many units are missing. Move the target closer, or the body with it.
- It jumps at the start or the end: `"end": "base"`, or `"loop": true` for a loop.
- Fingers do not close: `fist` is the most bent pose in the model's own sequences, and some have none. Take the `shape` from a sequence that holds something, or key the fingers.

## Bundle or deps lists missing files

Read `searched`: those folders and packages were tried, in order. Missing materials usually mean the game is not configured (`games --detect --save`) or the model sits outside its `models/` tree so the folder is not found; run `deps` on `pkg.vpk:models/...` for packaged models. A GMA drops files the Garry's Mod whitelist rejects; they are listed in `skipped`.

## Export looks wrong

Read each model's `notes`. A pink/black checker in a viewer means a material or texture was not found: export with the game configured (`games --detect --save`) or from a folder that holds `materials/`. A static model with no animations had no `.ani`/sequence data or was exported with `--no-animations`; a huge file can be shrunk with that flag. A player model with only a `ragdoll` animation: its shared `$includemodel` (`models/m_anm.mdl`...) was not found, see the `$includemodel ... not found` note; export it from the game package or configure the game. A player model's export is large (about 20 MB) because of those animations; `--no-includes` leaves them out. glTF has no visibility flag, so every body group choice is present: hide the ones whose node lacks `extras.visible`. Check a file with the Khronos validator or Blender before blaming the model.

## Import looks wrong

Read each model's `warnings`, `fixes` and `notes` first. A texture edit that does not show: the material's `status` is `kept` (the game or your edited VMT has it), use `--overwrite`. LODs gone (a warning says so): export with `--lods` before editing. A model turned on its side or 40 times too small or large: a file from another tool, try `--up z`, `--units source` or `--scale`. Hitboxes, IK or a ragdoll gone: pass `--like` with the original model. A mesh that lands offset after being exported mid-pose: export from Blender in the rest position. Looking at the result: `prybar render` on the compiled MDL, with `--with <project folder>` so its materials are found. Blender settings and names: `blender.md`.

## Limits

- 64 inputs per `decompile_model`, `export_model` or `import_model`; the reply shows the first 50 results, failures and warnings, the rest is on disk.
- 64 inputs per batch `compile_model`; the reply lists failures first and at most 200 items, the counts stay exact.
- `find_files` returns 200 hits by default and at most 5000 (more is a usage error); `total` counts every match.
- `list_package` returns 200 entries by default and at most 5000; `total` counts every match.
- Spec and config files over 1 MiB are refused.
- HFS `.comp` entries are listed, not extracted.
- VPK output: versions 1 and 2 only. GMA output needs `addon.json` and passes the GMod file whitelist.

## Workshop

`built without the workshop feature`: use a release build or rebuild with `--features workshop`. `Library not loaded: libsteam_api`: the Steam API library must sit next to the binary (release archives ship it). `prybar publish --status 4000` names what is missing. `steam: ...`: Steam must be running and signed in. Run with `--dry-run` first: it validates without contacting Steam. Visibility defaults to `private`. The GUI publish page shows only supported games installed on this machine (`prybar publish --games` lists them); a game in a Steam library prybar did not find can be added in Settings, in the config file or with MCP `config_set`.

## Updates

- `prybar version --check --json`: `latest: null` means GitHub was not
  reachable (offline, proxy, rate limit); it is never an error.
- `self-update` exits 6 when the check fails, 4 when the download does
  not match SHA256SUMS or its signature (nothing is installed), 5 when
  the install dir cannot be written. `action: "manual"` gives the
  command (Homebrew, cargo) or link to use instead.
- MCP: call `check_update`; tell the user to run `prybar self-update`
  and restart the MCP server.


## Workshop history is empty (`history_error`)

`workshop item` / `workshop_item` read the version history from the public changelog page, which Steam rate-limits hard. A failed read keeps the item and fills `history_error`; an older cached copy is returned with `history_stale: true`. Wait a minute and retry. The `stats` points grow by one per day an item list is read (from the app, `workshop items` or `workshop_item`); a fresh machine starts with one.

## A reskin does not show, or looks wrong

Build with `skin apply`, then look through the built folder: `render <model> -o after.png --with <out>` (MCP `render_model` with `with`), and `deps <model> --with <out>` should list your VTF as `override`. If it is still the old texture, the built path differs from the one the material names: compare `built[].path` with `skin list`. Check `skin status` before applying: a changed PNG with an error (size not a power of two) is skipped, listed in `skipped`. A texture that turned transparent or shiny in the wrong places had its alpha channel painted over while its `alpha_role` was not `none`: restore the alpha from the extracted original (`skin revert <work> <file>` puts the whole original back). In the desktop app the slot shows an Alpha badge for this; the work folder it uses lives under `skins/` next to the config file, and a `.gma` packed from it gets a minimal `addon.json` when the folder has none. A VTF that loads in game but looks blocky was encoded as DXT1; encode with `--format dxt5` or `lossless`, or give `--like` the original.

## Texture not found (`texture --material`)

The material is looked up like the engine: the model's own tree (folder above `models/`), its package, then every configured game folder and its VPKs. Run `games --detect --save` so the game's VPKs are searched, or pass the `.vtf` file directly.

## prybar itself looks broken

Exit 1, a crash or wrong output with valid input is a bug: follow `reporting-bugs.md` (ask the user twice before filing).
