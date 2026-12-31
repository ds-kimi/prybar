# Errors

Every failure carries a `code`, the same number as the CLI exit code. In the CLI with `--json`: `{"error": {"message": "...", "code": N}}`. In MCP: a tool result with `isError: true` and `{"error": "...", "kind": "...", "code": N}`. A batch (`decompile`) never stops on one bad model: it reports `failures`, each with its own code.

| code | kind | Meaning | Next step |
|---|---|---|---|
| 0 | `ok` | success | none |
| 1 | `internal` | bug or unexpected state | rerun once; report it with the command and input |
| 2 | `usage` | bad arguments, unknown game, missing tool path, refused path, read-only format | fix the argument named in the message |
| 3 | `not_found` | input file, folder or package entry missing | check the path with `list` (packages) or the file system |
| 4 | `invalid_input` | malformed model, package, spec or config | the file is damaged or not that format; see the messages below |
| 5 | `io` | cannot read the input or write the output | check permissions and free space; pick another output folder |
| 6 | `tool` | studiomdl, hlmv or Steam failed or did not start | see `troubleshooting.md` |
| 7 | `partial` | batch where some models were written and some failed | read `failures`; fix or skip them |

When nothing was decompiled, exported or imported the run exits with the failures' shared code (4 if they differ). Code 7 means at least one model was written.

## Messages by kind

### usage (2)

| Message | Cause and fix |
|---|---|
| ``unknown game `X` `` | no game of that name; run `games`, then `games --detect --save` |
| `query is empty: give part of a file name, or a wildcard` | `find` / `find_files` needs something to look for; to see everything in one package use `list` |
| `limit: N is over 5000; narrow the query instead` | `find` / `find_files` returns at most 5000 hits (`total` counts all): use a longer word, a wildcard or `ext` |
| ``game `X` has no studiomdl path configured`` (or `hlmv`) | edit the config file by hand or run `games --detect --save`; MCP `config_set` cannot set tool paths |
| `<field>: `V` is not an absolute local path` | MCP paths must be absolute; UNC and device paths are refused |
| `<field>: expected a path of 1 to N bytes` | empty or oversized path |
| `inputs: expected 1 to 64 items` | send at most 64 inputs per `decompile_model`, `export_model` or `import_model` call |
| `format: `V` is not valid, use glb or gltf` / `units: ... use meters or source` | `export_model` takes only those values |
| `units: ... use meters or source` / `up: ... use y or z` | `import_model` takes only those values |
| `compile needs a game: name one of the configured games` | MCP `compile` without `game`; the CLI refuses `import --compile` without `-g` first, exit 2 with `the following required arguments were not provided: --game <GAME>` |
| `name is for one model, ...` / `a QC to keep (like) is for one model, ...` | `name` and a `.qc` as `like` take one input: import the files one by one |
| `the QC to keep (like) has its own $modelname: ...` | leave out `name`, or edit the QC |
| `fps and scale must be numbers above 0` | fix `--fps` / `--scale` |
| `"X" is no model name: use a path like props/crate.mdl` | `name` is a path below `models/` |
| `<name>.qc in the output folder was changed by hand, or is not from an import: ...` | keep it with `like` set to that QC, or replace it with `overwrite` (MCP also `confirm: true`, ask the user) |
| `overwrite needs `confirm: true`; ask the user first` (`import_model`) | `overwrite` loses hand edits to the QC and VMTs |
| `...: a .blend needs Blender. ...` / `PRYBAR_BLENDER is <path>, which is no file` | install Blender, set `PRYBAR_BLENDER` or the `blender` config key, or export a `.glb` from Blender and import that |
| import warning `N animations differ from those of the same name in the $includemodel files, which play instead (...)` | an edited shared animation is not in the model: give it a new name. Nothing was edited: set the scene's frame rate in Blender to the one of the animations (30 for most) and export again |
| import warning `$includemodel <path>: ...: animations the file has from there become the model's own` | the file lost its custom properties and the shared model was not found: name the game with `--game`, or export from Blender with Custom Properties on |
| import warning `The skeleton is N times the size of the --like model's ...` | import without `--like`, or bring the file to the size of the original (`--scale`) |
| import warning `The shape keys take N flex frames, studiomdl stops at 512. ...` (an error with `like` set to a model) | each shape key counts once for every body part it is on, and each such part adds one: remove or join shape keys. `limits` has the count as `flex frames` |
| import warning `the collision mesh has N pieces, and studiomdl puts one hull around them all: add ...` | the QC given as `like` does not allow for them: add the line the message names to its `$collisionmodel` |
| `Attachment "X" is too far away for Source` / `Bone "X" is ...` / `Animation "X": it moves a bone too far away for Source` | a position past what a model's numbers hold: fix the object or key in Blender |
| warning `<model>.mdl: already exported in this run, skipped` | the model was named twice; its first file stands |
| `--out: `V` must end in .png` / `out: ...` | `render`, `texture` to PNG, `render_model` and `decode_texture` write PNG: name a `.png` file |
| `out: give a path, or set inline to true` | `render_model` needs `out` or `inline: true` |
| `unknown VTF flag "X"; known: ...` | `texture --flag`, `encode_texture` `flags_set`/`flags_clear`: use a listed name or a number such as `0x200` |
| `<out> exists; pass --overwrite to replace it` | `texture` / `encode_texture` never replace a file silently; MCP also needs `confirm: true` |
| `overwrite needs `confirm: true`; ask the user first` / `force needs ...` | `encode_texture`, `extract_skins` `overwrite` and `apply_skins` `force` replace files: ask the user, then pass `confirm: true` |
| `resize: `V` is not `pot`` / `--resize` | the only resize mode is `pot` |
| `a .vtf input is only re-saved with changed flags; <options> need(s) an image` | `texture a.vtf -o b.vtf` / `encode_texture` with a `.vtf` input only change flags: decode it to PNG and encode that to change format, version, mips, normal, resize or like |
| `format: `V` is not valid, use auto, lossless, ...` / `mode: ... use replace or variant` | `encode_texture` `format`, `apply_skins` `mode` take only those values |
| `<dir> is already a skin work folder; pass overwrite ...` / `<dir> is not empty` | `skin extract` into a new or empty folder, or `--overwrite` (your edited PNGs there are replaced) |
| `<out> is a file or package; apply writes an addon folder` | `skin apply -o` must be a folder; pack it afterwards with `pack` or `bundle` |
| `<out> already holds files apply did not write: ...; pass force` | `skin apply` refuses to replace files it did not make: pick an empty `-o` or pass `--force` |
| `suffix "X": use 1 to 32 of a-z, 0-9 and _` | `skin apply --mode variant --suffix` |
| `edit_skin_file needs `confirm: true`` / `action: `V` is not valid, use replace or revert` / `image: replace needs the picture to use` | `edit_skin_file` drops the file's current pixels: ask the user, pass `confirm: true`, and give `image` for `replace` |
| `materials/... for <model>` not found on revert | the original texture is no longer where extract found it (game not configured, model moved): configure the game or extract again |
| `inline: size N is too big to return` | `inline` takes `size` up to 2048; write bigger images to `out` |
| `background `X`: use transparent, #rrggbb or #rrggbbaa` | pass one of those colors |
| `body group`/`sequence`/`choice of ... `X` not found; the model has N: ...` | `render` names what the model has; use one of those names or an index (`inspect`) |
| `size`, `grid`, `skin`, `lod` out of range on render | size 16-4096, grid 1-16 (cells at least 16 px), skin and LOD must exist in the model |
| `View `X`: use +x, ...` / `Show `X`: use attachments, ...` | `views`/`--view` and `show`/`--show` take only the names listed |
| `Point `X`: expected `name=x,y,z`...` / `Probe `X`: expected `<view>:<across>,<up>`...` | three numbers in model units for a point; an exact view (not `3d`) and two numbers of its ruler for a probe |
| `focus`/`openings`/`bone `X` not found...` | use a name from the message, or `x,y,z` for a focus and `+x`... for openings |
| `Ruler needs an exact view` | add one of +x, -x, +y, -y, top, bottom: a perspective view has no single scale |
| `Grid turns the camera around the model; leave it out when naming views` | use `grid` or `views`, not both |
| `strip, trail, compare and gif need a sequence to show` | name a `sequence` (`animate rig`, MCP `describe_rig` list them); not needed in `animate preview` / `animate_model` |
| `from and till go with strip, trail or gif` / `frame: a strip shows many, use from and till` | one picture takes `frame`; `from` and `till` choose the part of a strip, path or GIF |
| `gif: `V` must end in .gif` | `--gif` / `gif` write an animated GIF: name a `.gif` file |
| `specs: expected 1 to 16 specs, with spec_files` / `out: needed for compile and glb` / `game: needed for compile` | `animate_model`: give a spec; to write files give `out`, to compile `out` and `game` too |
| `specs: bones alone do not move, ...` | `animate_model` with `bones` only shows them at rest: give a spec for a strip, trail, GIF or beats |
| `sequence: needed for this `what`` / `model: needed ...` | `describe_rig`: `beats` reads one `sequence`; only `format` works without a `model` |
| `compare shows the model alone: ...` / `The two models have N bones, ...` / `other: is only for the picture, ...` | `--other` / `other` is for looking: leave out `compare`, take a model with fewer bones, or give `preview` with `out` |
| `the pins of "X" and "Y" do not fit their chain ...` | the two bones are pinned further apart, or closer, than the bones between them are long: move one, or pin another bone |
| `what hangs on "X" is not shown by default ...` / `no part of the mesh hangs on "X" ...` | you keyed a bone that moves nothing you can see: look with `--bodygroup`, or key another bone |
| `<qc> has the sequence "X", which would be lost: ...` / `... has the bone "X", ...` | an earlier `animate make` / `animate_model` made it in that folder: give both specs in one call, use another `out`, or overwrite after asking the user |
| `sequence `X` is a layer or has no frames` | layers are added onto another pose and cannot be read or checked alone: take another sequence |
| note `No round opening faces that way` | the end may be square, tilted or painted on: try another side or the attachment's name, else `render --ruler` and `--probe` |
| `<out> already exists; allow overwrite to replace it` | `bundle` refuses a file or non-empty folder; pass `--overwrite` (MCP `overwrite` and `confirm: true`) after checking with the user |
| `nothing to put in <out>: every file found is left out` | all files are stock ones of the game: drop `--skip-game`, or bundle a model that is not stock |
| `can bundle into a folder, a .gma or a .vpk` | `bundle -o` takes a folder, `.gma` or `.vpk`, not another package type |
| `bundle` exit 7, `missing` not empty | the models need files nobody holds; add the game with `-g`/`games --detect --save`, include the files, or `--allow-missing` |
| `unknown game` on `deps -g` | use a name from `prybar games` |
| render `report.missing` lists a material | drawn as the pink/black checker; see `report.notes` for the cause, then configure the game (`games --detect --save`) or render from a folder that holds `materials/` |
| note `Material <name> not found (tried ...)` or `texture ... not found` | the export drew the pink/black checker; put the game's materials where the model's tree or a configured game can see them (`games --detect --save`) |
| note `delta (additive) sequences left out, --all-sequences keeps them` | pass `--all-sequences` (MCP `all_sequences`) to keep them |
| export note `No collision model to export` | `--physics` (MCP `physics`) was asked for and the model has none (no `.phy` next to the `.mdl`, or an empty one) |
| export note `$includemodel models/<name>.mdl: not found: ...` | the shared animation model is not in the model's tree or package nor a configured game; the glb has only the model's own sequences. Export from the game package or run `games --detect --save` |
| export note `$includemodel <path>: no bone name in common, its sequences were left out` | the included model animates another skeleton; nothing to fix, the rest of the export is complete |
| warning `<model>.mdl: $includemodel <name> not found` | the shared model is not in the package or under the game folder; decompile it separately or add its folder as an input. The including model is still complete |
| warning `<model>.mdl: included <name>.mdl failed: ...` | the shared model exists but cannot be decompiled; the including model is still written and the exit code is not changed |
| warning `<model>.mdl: already decompiled in this run, skipped` | the model was named twice or already pulled in as an include; its first output folder holds it |
| warning `<model>.mdl: <dir> is already used, wrote to <dir>_2` | two inputs map to the same output folder (same name with `--flat`, or two inputs with the same tree); nothing was overwritten |
| ``built without the `workshop` feature; rebuild with --features workshop`` | `publish` needs a build with the Steam SDK |
| `invalid <field>: <reason>` | Workshop spec field is wrong; fix the spec JSON (`content` must be an existing `.gma` or addon folder with a valid `addon.json` and only whitelisted files for GMod app 4000, else an existing folder) |
| `not a supported Workshop game; use 4000 (garrysmod) or 440 (tf2)` | the spec's `app_id` is not a game prybar can publish to; see `publish --games` |
| `<game> uses the legacy ... Workshop` / `has no Steam Workshop` | that game cannot take uploads from prybar; use the tool named in the message |
| `content: must be a folder with at least one compiled map (.bsp)...` | Team Fortress 2 items are map folders: put the `.bsp` in the folder or its `maps/` |
| `a real publish needs `confirm: true`` (MCP) | `publish_workshop` without `dry_run` needs `confirm: true`; dry run first and ask the user |
| ``not a Workshop id or link: `X` `` / `give at least one Workshop id or link` | `workshop download`: pass numeric ids or `...?id=123` links, separated by spaces, commas or lines |
| `invalid collection: nested more than 8 levels deep` | `workshop download`: pass the deeper sub-collection's id directly |
| `invalid collection: more than 10000 items` | `workshop download`: the collection tree is too big; download its sub-collections separately |
| ``unknown sort `X` `` / ``unknown visibility `X` `` | `workshop items`: use the values the message lists |
| `changing privacy settings needs `confirm: true`` (MCP) | `privacy` with `set` or `clear_log` changes the user's settings; ask first |
| `no user config directory on this system` | set `PRYBAR_CONFIG` to a file path |
| `<file> changed while packing; pack again` | `pack`/`publish`: a file was edited between the size pass and the copy pass; nothing was written, run it again |
| `<file> is a link to a file outside the addon folder; copy it in instead` | `pack`/`publish`: links are followed only inside the addon folder, so a folder from someone else cannot pull in your files |
| read-only format | `pack` only writes `.vpk` and `.gma`; APK and HFS are read-only |

### Workshop download item errors

`workshop download` exits 7 when some items failed and 6 when none landed; each failed item carries its own `error` in the report:

| Item `error` | Fix |
|---|---|
| `not found: private, removed, or not an item of this game` | the id is wrong, hidden from your account, or belongs to another game (`status: not_found`) |
| `steam: Steam refused to download ...` | not a Workshop item of this game; check the id and `<game>` |
| `steam: download stalled for 5 minutes` | a started item, or the whole batch, moved no byte for 5 minutes (items still queued in Steam are not timed): check Steam's Downloads page and your connection, then run again |
| `steam: init failed (is Steam running?)` | start Steam, log in with an account that owns the game |
| `invalid addon: no .gma in <dir>` | Steam's install folder holds no addon; run again with `--force` |
| `invalid addon: ...: legacy Workshop addon: ...` / `not a GMA file` | a pre-2013 `.bin` item that is damaged; nothing was written |
| `invalid addon: unsafe entry path ...` | the addon names a path that escapes its folder, or, on Windows, a device name (`con`, `nul`, ...) or a character Windows refuses; the item is skipped and its folder removed |
| `cancelled` | the run was cancelled before this item finished |

Entries in `case_collisions` differ only in letter case: on Windows the last one written wins.

### not_found (3)

`not found: no .glb, .gltf or .blend matches <arg>` (`import`): the folder or wildcard holds none (`-r` for subfolders). `not found: game folder <dir>` (`find`, `find_files`): the configured `game_dir` is gone, for example the game was uninstalled; run `games --detect --save` or fix the game with `config_set`. `not found: <path>`: the model, package, QC, spec or the inner entry of `pkg:inner` does not exist. Use `list --filter` to see the real entry names. Also `not found: materials/<name>.vtf` (`texture --material`: no search root holds it; configure the game with `games --detect --save`), `not found: <file> is not a work file of <dir>` (`skin replace`, `skin revert`, `edit_skin_file`: name a PNG listed in `skin.json`, such as `skin0/body.png`, not a `_uv.png` template or another file) and `not found: Workshop item N among your items` (`workshop item`: wrong id or game, or not your item).

### invalid_input (4)

Format of the message: `<input>: <detail>`.

| Detail | Cause and fix |
|---|---|
| `not an MDL file (magic ...)` | wrong file; check with `inspect` on another one |
| `only .glb, .gltf and .blend files can be imported` | `import` was given another file type |
| `Not a valid glTF: ...`, `Accessor N ...`, `Buffer N has no data`, `Cannot read <file>, which the file needs: ...` | damaged or incomplete glTF; export it again, keep the `.bin` and images next to a `.gltf` |
| `The model has N <what>, Source allows M. ...` / `The skeleton has N bones, Source allows 128. ...` / `... more than 65535 vertices ...` | a studiomdl limit: follow the advice in the message in Blender (fewer bones or materials, split the object) |
| `spec: ...`, `keys[2].bone: the model has no bone "X". ...`, `follow[0].till: ...` (`animate`, `animate_model`) | the place in the spec and what is wrong with it, often with the nearest valid name: fix that field. Bone names: `animate rig` / `describe_rig`; the format: `animate schema` / `what: "format"` |
| `bones[0].take[1]: no vertex is that. ...` / `bones[0].name: there is a bone "X" already` (`--bones`, MCP `bones`) | the place in the file of new bones: `animate bones <mdl>` / `what: "pieces"` lists pieces and materials; in one entry of `take` everything must be true, entries add up |
| `base.bvh: no joint is known to be "X": name it in "map" ...` | the names in the motion file say nothing: `"map": {"joint": "bone"}` for the pelvis, thighs, calves and feet it lists |
| `base.bvh: with no joint turned the skeleton of the file does not stand upright ...` | export it with a T-pose as its rest (Kimodo: `--bvh_standard_tpose`) |
| `base.bvh: the model has no pelvis and two legs ...` | a view model, a prop or a creature: a motion file needs a body; use `keys`, `reach`, `chain` |
| `the motion model is not set up ...` | `animate generate` / `generate_motion` need a model file and a helper once: show the user `prybar animate setup`, and run it with `--yes` only after they agree to the download |
| `the clip could not be made: ...` | what the program or the service said. Local: build `prybar-motion` again from `tools/motion` if it does not start. `the key was refused`, `no credit ...`: for the user to settle with the service |
| `... It was ordered as <job> and may be paid ...`, `no answer to the order ...` | the user looks at the service's site first; never order again by yourself |
| `<file>.ordered.txt exists (...): this clip was ordered before ...` | a call for it still runs, or was cut off or failed after the order. Wait, or let the user look at the site; delete the file only after they agree to pay again |
| `nothing was sent yet. <site> would get the prompt ...` | the offer of an online provider: show it to the user, then `--yes` / `confirm: true` only after they agree |
| `UTHANA_API_KEY is not set ...`, `MESHY_API_KEY is not set ...` | the user puts their own key in the environment of prybar or of the MCP server; never ask for it in the chat |
| `kimodo is not set up ...`, `motion.kimodo.<file>: ...` | `[motion.kimodo]` in the config file names the program and its two files with full paths: `docs/motion-models.md` |
| `<file> exists: use another folder, name or seed, or overwrite it` | `generate` made it before, and the spec may have been worked on: `--overwrite` / `overwrite` + `confirm` only after asking |
| `bones[0]: what it takes has no length that way, ...` | a row (`chain`) along an `axis` in which the mesh is flat: leave `axis` out |
| `The spec is over 16 MiB` / `The model has N bones, at most 128 can be animated` | limits of `animate` |
| `skin.json: <file>: path leaves the work folder` | a hand-edited `skin.json` names a file outside the work folder; `skin status`/`apply` refuse it. Extract again |
| `MDL version N is not supported yet` | version outside 04-53 or a variant not implemented |
| `<what> has invalid value N` | corrupt or modified model; check the `.vvd`/`.vtx` match the `.mdl` |
| `read of N bytes at offset O exceeds buffer of S bytes` | truncated file |
| `count N exceeds sanity cap C` | corrupt count field; the file is damaged or hostile |
| `string at offset O has no terminator within M bytes` | corrupt string table |
| `string at offset O is not valid UTF-8` | corrupt string table |
| `<file.vtf>: ...` | `texture`: not a VTF, truncated, or a format not decoded; the message names it |
| `<image>: ... is not a power of two ...` | `texture`, `encode_texture`: resize the image to the nearest power of two named in the message, or pass `--resize pot` / `resize: "pot"` |
| `<image>: ...` (unreadable image, side over the VTF limit) | `texture`, `encode_texture`: use PNG, TGA, JPEG or BMP |
| `<a.vtf>: ...` (animated, cubemap or volume) | such files can only be re-flagged (`texture a.vtf -o b.vtf --flag ...`), never re-encoded |
| `skin.json: ...` | `skin status` / `apply`: the work folder is not from `skin extract`, or its `skin.json` was edited into something invalid; extract again |
| `<image>: ...` | `workshop preview`: not a readable PNG, JPEG or GIF |
| `not a VPK directory file` | pass the `_dir.vpk`, not a `_000.vpk` chunk |
| `unsupported VPK version N` | only v1 and v2 |
| `bad entry terminator at offset O` | damaged VPK directory |
| `<p> is stored in a numbered archive, but this file is not a _dir.vpk` | the dir file was renamed; give it back its `name_dir.vpk` name and keep the `name_NNN.vpk` files next to it |
| `multi-archive output name must end with _dir.vpk` | `--chunk-size` needs `-o name_dir.vpk` |
| `too many archives or data too large for VPK` | raise `--chunk-size` |
| `CRC mismatch for <file>` | damaged package or entry (VPK, GMA) |
| `not a GMA file`, `unsupported GMA version N` | wrong file or newer format |
| `entry "<name>" has an invalid size` | damaged GMA |
| `files not allowed by the gmod whitelist: [...]` | remove those files from the folder before packing a `.gma` |
| `addon.json: <detail>` | GMA packing needs a valid `addon.json` in the source folder |
| `unsafe entry path "<p>"` | entry escapes the output folder (`..`, absolute path); the package is hostile, that entry is not written |
| `path is not valid UTF-8: ...` | rename the file; names must be UTF-8 |
| `not an APK package` | wrong file |
| `not an HFS package: no end-of-directory record` | wrong or truncated file |
| `bad record signature 0x... at offset O` | damaged HFS |
| `"<name>" is a .comp entry; its compression is not supported` | HFS `.comp` entries are listed, not extracted |
| `invalid config <path>: <detail>` | config TOML is broken; fix or delete it |
| `larger than 1 MiB` | the spec or config file is not a real one |

### io (5)

`io error on <path>: <os error>`: permission denied, disk full, file in use, or an output path that is a file where a folder is needed. Directory-walk failures end here too.

### tool (6)

| Message | Cause and fix |
|---|---|
| `cannot start <exe>: <os error>` | the configured studiomdl or hlmv path does not exist or is not executable (on Linux and macOS it is a Windows exe: use Wine) |
| `Blender could not export the file: ...` | the `.blend` is damaged or from a newer Blender; open it in Blender and export a `.glb` yourself |
| `steam: <detail>` | Steam is not running, not signed in, or the app is not owned; start Steam and retry |
| `tool task failed: ...` | the task crashed; retry |
| `update check: <detail>` | `self-update` could not reach GitHub; check the network and retry |
| `network: ...`, `no release asset for ...`, `cannot install here: ...` | `self-update` download or install failed; use the release page |

A failed `import` compile is in `models[].compile` (`status`, `code`, `errors`, `log`), not in `failures`; the CLI exits 6, or 7 when other models compiled; `import_model` counts them in `compile_failed`. A compile that ran but failed is not an MCP error: `compile_model` returns `success: false` with the studiomdl log. The CLI exits 6 for it. In a batch, a failed QC, a missing input (`no .qc matches <arg>`) or a studiomdl that will not start is an item with `status: failed` and its `code`; the call still succeeds. `qc or inputs: expected 1 to 64 paths`: send `qc` or 1-64 `inputs`.

### partial (7) and internal (1)

`partial` has no message of its own: read `failures` in the report. `internal` is a bug: keep the command and the input.
