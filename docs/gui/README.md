# prybar-gui

Desktop interface for prybar, built with GPUI. It calls `prybar-service` like
the CLI and the MCP server do.

## Run

```sh
cargo run -p prybar-gui --release -- --sample
```

- `--sample` writes a generated model and VPK to the temp folder and opens them.
- `--screen <name>` opens on a screen by its bar label (`model`, `package`,
  `decompile`, `export`, `import`, `compile`, `publish`, `settings`, `"3d preview"`, `textures`).
- `--size <w>x<h>` opens the window at that size in points (for example
  `900x600`), to check layouts at a fixed size.
- Other arguments are files to open, including a model inside a package:
  `pak_dir.vpk:models/props/crate.mdl`. Files can also be dropped on the window.
  A `.vtf`, `.png`, `.tga`, `.jpg` or `.bmp` opens on the Textures screen,
  a `.glb`, `.gltf` or `.blend` on the Import screen.

The app is dark by default. The theme choice is saved in `gui.txt` next to the
games config (`PRYBAR_CONFIG` moves both).

## Keys

`cmd` on macOS, `ctrl` elsewhere.

| Key | Action |
|---|---|
| cmd-o | Open files |
| cmd-k, cmd-shift-p | Command palette |
| cmd-f | Search |
| cmd-shift-l | Light or dark theme |
| esc, cmd-[ | Back |
| tab / shift-tab | Move focus |
| cmd-q | Quit |

In the 3D preview, once it has focus (click it):

| Key | Action |
|---|---|
| f | Frame the model |
| r | Reset the camera |
| shift-f | Full size preview |
| w | Wireframe |
| b | Bones |
| space | Play or pause the sequence |

On the Textures screen with a model open, once the preview has focus:

| Key | Action |
|---|---|
| e | Edit the slot's texture in your image editor |
| u | UV wireframe over the texture |
| c | Compressed view of an edited texture |

## Mouse and trackpad

- Left drag orbits; the camera keeps gliding briefly after release.
- Right, middle or shift drag pans. Two-finger trackpad scroll pans.
- Wheel or pinch zooms toward the cursor; cmd or ctrl with two fingers
  zooms too.
- Double-click a point on the model to orbit around it.
- In the texture preview, drag or two fingers pan, wheel or pinch zooms
  toward the cursor, double-click or Fit shows the whole texture.

## Import

Turns a glTF or Blender file, or a folder of them, into a QC project, like
`prybar import` and the MCP tool `import_model`.

- Pick or drop the input, choose the output folder and the game the model
  is for. Materials that game has are kept, not written again. With no
  game set up the project is still written.
- Compile into the game also runs studiomdl. The compiled model then shows
  in the docked 3D view, with the project's materials, which are not in
  the game yet: copy the project's `materials/` there to see them in game. With a folder, Show in 3D on a model's card switches to it.
- More options: the original model or QC to keep what glTF cannot hold
  (`--like`), model name, scale, frame rate, overwrite, materials, units,
  up axis, subfolders and folder tree. Overwrite replaces QC and VMT files
  you changed by hand.
- Each model gets a card: where it went or why it did not compile, what
  is missing, warnings, what was changed to fit Source, materials kept as
  they are, notes, and how close it is to Source's limits. Open log shows
  everything studiomdl printed.
- Cancel stops Blender and studiomdl and skips the files not started yet.
- A `.blend` needs Blender installed; a `.glb` does not.

## Textures

One screen for both entry points: a model's skins, or a lone `.vtf` or
image in the VTF editor.

### A model's skins

- Left, one tab per skin family (Skin 0, Skin 1…, numbered like
  `--skin`) over the family's material slots as thumbnails. The tabs and
  the docked 3D view's skin chip follow each other.
- Right, the 2D preview with the 3D view beside it (under it when the
  window is narrow), the facts, and the slot actions:
  - Edit externally (key `e`): the first time, the model's textures are
    extracted as PNG into a work folder (`skins/<model>-<hash>` next to
    the config file, the same layout as `prybar skin extract`), then the
    slot's PNG opens in the app your system uses for PNGs. Every save
    there shows in the grid, the 2D preview and the 3D view within half a
    second (the files are polled four times a second; only that slot's
    texture is uploaded again).
  - Replace…: pick a PNG, TGA, JPEG, BMP or VTF, or drop one on a slot.
  - Revert: the original texture back, every edit dropped.
  - UV (key `u`) draws the material's UV wireframe over the texture;
    Compressed (key `c`) shows an edited slot as the game will get it,
    encoded like the original VTF.
  - Build…: Replace originals (same paths, the folder overrides the stock
    files as an addon) or Variant (new `_custom` names), Build to… a
    folder, then Pack… into a `.gma` (a minimal `addon.json` is added
    when the folder has none) or `.vpk`.
- Badges on a slot: Edited once its PNG differs from the extract; Alpha
  when the edit changed an alpha channel the material uses (holes,
  shine, glow); Error when the file cannot be built (size not a power of
  two, unreadable).
- Edits are kept: opening the model again picks the work folder up.
- The command palette has Edit texture externally, Replace texture…,
  Revert texture and Build skin….

The same steps from the CLI are `skin extract`, `skin replace`,
`skin revert`, `skin status`, `skin apply` and `pack`; from MCP
`extract_skins`, `edit_skin_file`, `skin_status`, `apply_skins` and
`pack_package`.

### A lone texture

The VTF editor:

- Left, the encode panel: format (Auto, DXT1, DXT5, BGR888, BGRA8888),
  version (7.2 to 7.5), mipmaps, normal map, resize to a power of two
  (only when the size needs it), and the common flags. Every chip has a
  one-line tooltip. A VTF starts from its own settings; an image starts
  as `auto`, 7.4, full mips, like `prybar texture <image> -o out.vtf`.
- Every change encodes again off the UI thread; Cancel stops waiting for
  a slow one.
- Source / Compressed shows the file as opened or the VTF the settings
  make, at the same mip. R, G, B, A toggle channels; one channel alone
  shows as grey.
- Under the preview: source and result side by side (size, format,
  version, mips, size on disk), what the format drops (alpha), and the
  last save.
- Save as VTF… writes the compressed result byte for byte. Save flags…
  (VTF only) writes only the flag changes and copies the rest, so it also
  works on animated and cubemap files, which cannot be re-encoded.
  Export PNG… writes the side on screen at full size.

Layout decisions: the skins grid replaces the material list; it has no
encode panel, because building encodes every texture like the one it
replaces (`skin apply`), so there is nothing to choose per slot. UV and
Compressed sit in the slot action row, the channel chips stay above the
preview.

## What needs a game install

Nothing to browse: models, packages, decompile, the 3D preview and the
texture preview work on any files, and so does Import without Compile. Textures are found next to the model,
in the same package, or in the games set up in Settings, so models from a
game show their textures once that game is detected. Compile needs a game
with its studiomdl (and Wine off Windows). Publish needs Steam.

## Performance

The 3D preview renders on the GPU (wgpu) off the UI thread. A 8744
triangle character renders in about 1.7 ms per frame at 2400x1500 on an
Apple Silicon Mac, well over 60 fps; the frame time is shown in the
corner of the preview. Measure on your own model with
`PRYBAR_BENCH_MDL=<model> cargo test -p prybar-gui --release bench -- --ignored --nocapture`.

## What works

Open and drop files, recent files, model inspector (version, bones,
meshes, sequences, materials, flex, body parts, companions found or missing),
package listing with filter and extract, decompile to a folder with split QC,
folder batches (see below),
game list in settings and compile, live 3D preview with sequences, skins,
body groups and LODs, texture preview with mips and R, G, B, A channels,
skin editing with live update, build and pack, VTF editor.

Folder batches: drop a folder on the window (or use "Folder…") and the
Decompile screen takes every model in it, keeping the folder tree and pulling
in `$includemodel` animation models; on the Compile screen a dropped folder or
"Folder…" compiles every `.qc` in it a few at a time. Both show the item list
with each item's state (the reason of a failure on hover), progress, Cancel and
"Open output". A folder given on the command line is the decompile input.

Export screen (bar entry "Export", or the palette): the same input as
Decompile (the open model, a package, or a picked folder) and an output
folder. Three panels. "glTF" writes one `.glb` (or `.gltf` + `.bin`) per model
with switches for Source units, every LOD, the collision model, no animations
and no included animations (the `$includemodel` sequences a player model keeps in `m_anm`,
merged in by default), and shows the
item list with Cancel and "Open output". "Render PNG" draws the open model on
the CPU (no graphics card), optionally as a four-view sheet, shows the picture
and lists the materials drawn as the pink and black checker; it needs a single
model, not a folder. "Dependencies" lists every file the input needs with where
each was found (missing first, hover for the folder or package), and "Bundle…"
copies exactly those files to a folder, or packs a `.gma` or `.vpk` when the
target ends so; "Leave out files the game ships" skips stock content. The
bundle will not replace an existing target.

Compile runs the picked game's studiomdl (through Wine or `PRYBAR_WINE` off
Windows) with the log streamed line by line, cancel and copy. "Put the model in" picks
the game folder, a `compiled` folder next to the QC, or another folder; the last
two leave the game as it is. Settings
detects games and edits a game's folder and studiomdl.

The Steam badge at the right of the top bar shows your Steam picture and
name with a green dot when publishing works and a red one when it does not;
its tooltip says why (not running, not logged in, game not owned, no Steam
support in this build) and a click checks again. Every button, toggle and
control explains itself in a tooltip after a short pause.

Publish repeats what blocks Steam, if anything, with Retry, and lists your
Garry's Mod items as a grid or list (search, sort, visibility and tag
filters). A click on an item opens its details on the right: subscribers,
unique subscribers, favorites, votes, views and comments (each explained on
hover), a chart of subscribers per day, its linked addon folder and its
version history. Steam only gives today's totals, so the app saves one
snapshot per item per day each time it lists them (`workshop-stats.tsv`
next to the config) and the chart says from which date it has data. The
history is read from the item's public Workshop changelog page and cached
for a day (`changelogs/`).

New item and Edit open a popup in three steps: content (an addon folder,
whose `addon.json` type and tags and every refused file are listed as you
type, or a `.gma`), details (title, description, tags, visibility), and the
preview image. Click the square to pick an image: it shows the center crop
the Workshop shows, the size, and whether Steam gets it as is or resized to
512x512 under 1 MB (a GIF goes as is and must be under 1 MB). Empty tags
take `Addon`, the type and the tags from `addon.json` on create and keep
the current tags on edit. An edit sends only the fields you changed.
Content sent from a folder links that folder to the item
(`workshop-links.txt`); Link folder… in the details does it by hand, and
Update content then sends the linked folder in one click. Steam's stages
and bytes show during upload; Steam has no cancel for a submitted update.
Release builds include Steam support; from
source: `cargo run -p prybar-gui --features workshop` and copy
`libsteam_api.dylib` (from `target/debug/build/steamworks-sys-*/out/`) next
to the binary.

Download takes Workshop item or collection ids or links (spaces, commas or
one per line) for the game picked on Publish, and an output folder (your
Downloads folder by default). Collections inside collections are followed
and each item is listed once. Steam fetches up to 16 items at once while the
finished ones are extracted on four threads, each into a new
`<title>_<id>` folder, so nothing already there is overwritten. Rows turn
Done or Failed as each item lands; hover a failure for Steam's reason.
Up-to-date local copies are reused unless Download again is on; Keep the
.gma files saves each addon's `.gma` too. Cancel stops waiting for the
items not finished; Steam may still fetch them in the background.

### Manual Workshop test (owner only)

Tests only use a mocked Steam. One real upload checks the whole path:

1. Start Steam, log in with the account that owns Garry's Mod.
2. Build and run with Steam support (see above); open Publish. The line
   The badge must show your name with a green dot; Publish lists your items.
3. Make a test folder: `addon.json` with
   `{"title": "prybar test", "type": "tool", "tags": ["fun"]}` and
   `lua/autorun/prybar_test.lua` with `print("prybar")`.
4. New item: content the folder, title `prybar test`, visibility `Hidden`,
   click the square and pick a png of any size. Dry run, then Publish.
5. Expect the stages, then "Published item <id>" and Open in Steam. On the
   page: private, preview 512x512, tags Addon / tool / fun.
6. Update: click the item, Edit, change the title to `prybar test 2` and
   the note to `second`, Save to Workshop. The page shows the new title and
   the change note; the description and tags are untouched. Back in the
   details, Update content sends the linked folder again.
7. Delete the item on its Steam page.


## Updates and privacy

The app checks for updates at launch and installs them on restart (Settings >
Updates; `PRYBAR_NO_UPDATE_CHECK=1` turns the check off). Anonymous launch and
crash analytics are on by default with a first-launch opt-out; everything sent
is listed in Settings > Privacy. See [PRIVACY.md](../../PRIVACY.md).
