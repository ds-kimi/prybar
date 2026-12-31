# Contributing to prybar

## Setup

1. Install Rust with [rustup](https://rustup.rs). The workspace builds on
   stable; fuzzing needs nightly:
   ```sh
   rustup toolchain install stable nightly
   rustup component add rustfmt clippy
   ```
2. Clone and build:
   ```sh
   git clone <repo> prybar && cd prybar
   cargo build --workspace
   ```
3. Optional tools:
   ```sh
   cargo install cargo-fuzz cargo-deny
   ```
   `actionlint` (workflow linter): binary from
   <https://github.com/rhysd/actionlint/releases>, put it on `PATH`.

## Running the CLI

```sh
cargo run -p prybar-cli -- --help
cargo run -p prybar-cli -- --json list path/to/pak_dir.vpk --limit 10
```

Commands, model inputs and exit codes: `docs/cli/README.md`. The CLI and
the MCP server share `crates/prybar-service`; put new behavior there, not
in a front end. `PRYBAR_CONFIG` points both at another config file (the
CLI tests use it so they never touch the real one).

## Running the MCP server

```sh
cargo build -p prybar-mcp
./target/debug/prybar-mcp < scripts/mcp/handshake.jsonl
```

Prints the `initialize` and `tools/list` answers (JSON-RPC, one per
line). Tools, path rules and client setup: `docs/mcp/README.md`. Tests:
`cargo test -p prybar-mcp` (in-process rmcp client for every tool, plus
the same handshake against the real binary).

## Running the GUI

`crates/prybar-gui` is a desktop app built with GPUI, pinned to one Zed
commit (API notes: `docs/gui/gpui-notes.md`).

- macOS: install Xcode and launch it once. Shaders compile at launch
  (`runtime_shaders`), so the separate Metal Toolchain is not needed.
- Linux (Debian/Ubuntu):
  ```sh
  sudo apt-get install libfontconfig-dev libfreetype-dev libwayland-dev \
    libx11-xcb-dev libxkbcommon-x11-dev libvulkan1
  ```
- Windows: nothing beyond the MSVC toolchain.

```sh
cargo run -p prybar-gui --release -- --sample   # synthetic files; see docs/gui/README.md
cargo test -p prybar-gui     # GPUI test harness, no window or display needed
```

`--sample` writes a generated model and VPK to the temp folder and opens
them; other arguments are files to open. In the app, cmd-o (ctrl on Windows
and Linux) opens, cmd-shift-l switches theme, escape goes back.

The first build fetches the Zed repository and takes a few minutes.

Analytics (GUI only) are sent only when the build sets
`PRYBAR_TELEMETRY_URL`; local builds leave it empty, so nothing leaves the
machine. The collector lives in `services/telemetry-collector`
(`cargo test -p telemetry-collector`; deploy: `docs/privacy/collector.md`).
What is sent is documented in `PRIVACY.md`: change both together.

## Checks (run all before every commit)

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
sh scripts/check-limits/check-limits.sh     # Windows: scripts/check-limits/check-limits.ps1
cargo deny check advisories licenses bans sources
actionlint
```

`check-limits` enforces the repo rules rustfmt and clippy cannot: at most
4 fns per `.rs` file, 30 lines per fn, 10 `.rs` files per folder, no
trailing spaces.

A file may go past one limit only when it is obligated (a trait whose
required methods must live in one impl, generated or macro code, a match
that reads better whole) or clearly better than splitting. Say so in its
first 5 lines:

```rust
// limits: allow fns -- EntityInputHandler needs all its methods in one impl
```

The kind is `fns`, `lines` or `files` (for `files`, put the marker in any
file of the folder); the reason after `--` is required. The script prints
every exemption. Keep the overrun as small as you can.
`sh scripts/check-limits/test-marker.sh` tests the marker itself.

## Tests

- Unit tests sit next to the code; integration tests in
  `crates/<crate>/tests/`.
- Property tests (`proptest`) check every writer round-trips
  (`tests/proptest.rs`) and that mutated inputs never panic
  (`tests/mutate.rs`).
- Real-game tests read Garry's Mod files from `PRYBAR_GMOD_DIR`. Unset, the
  install is found through Steam on every OS (`prybar-tools` `paths/`):
  `PRYBAR_STEAM_DIR`, the Windows registry `SteamPath`, then the usual roots
  (`~/.steam/steam`, `~/.local/share/Steam`, Flatpak, macOS
  `~/Library/Application Support/Steam`) and every library in
  `steamapps/libraryfolders.vdf`. They skip when nothing is found. Never commit game assets.
- `prybar-tools` `tests/compile/` compiles a synthetic one-triangle QC with
  the detected GMod `studiomdl.exe` into a scratch game dir (Windows only;
  elsewhere it skips, the Wine runner is not exercised by tests).
- `prybar-workshop` links the Steam SDK only with `--features workshop`
  (`cargo test -p prybar-workshop --features workshop`, `cargo deny
  --features workshop check`). Tests only run dry runs; a real publish
  needs Steam running and logged in, and `steam_api64.dll` (Windows) /
  `libsteam_api.so` / `libsteam_api.dylib` next to the binary.
- The game config is `<user config dir>/prybar/config.toml` (`%APPDATA%`,
  `~/Library/Application Support`, `$XDG_CONFIG_HOME` or `~/.config`);
  `PRYBAR_CONFIG` points it at another file. On Linux/macOS studiomdl and
  hlmv run through `PRYBAR_WINE` (default `wine` on PATH).
- `.blend` files are read by Blender: `PRYBAR_BLENDER`, else `blender = "<path>"`
  at the top of that config, else `PATH`, else where its installers put it.
  The tests that need it (`prybar-tools` `tests/blender/`, `prybar-service`
  `tests/import/blend.rs`) print `skip:` without one.
- `prybar-mdl` `tests/gmod_anim/` decodes every animation of the GMod VPK
  (with the model's `.ani` when present); run it with `--release`, it is
  slow in debug builds.
- `tests/e2e` exports real models to glTF and compares each file with its
  MDL (joints, LOD 0 triangles and morph targets per body group choice,
  one animation per kept sequence with its frame count). It is ignored by
  default: `PRYBAR_E2E_GAME_DIR=<GarrysMod>/garrysmod cargo test --release
  -p prybar-e2e -- --ignored`. Packages it does not find are skipped.
  The same crate renders each model headless (`--test render`, four
  angles plus one posed frame); set `PRYBAR_E2E_OUT=<absolute dir>` to
  keep the PNGs and look at them.
- `prybar-render` compares renders of synthetic models with the PNGs in
  `tests/render/snapshots/` (a few pixels of tolerance). After an intended
  change, regenerate them with `PRYBAR_BLESS=1 cargo test -p prybar-render`
  and look at every image before committing.
- `prybar-service` `tests/import/` imports synthetic models and compares the
  project with `insta` snapshots; `tests/import_compile/` runs a shell script in
  place of studiomdl, so it checks what is passed on and reported, not a compile.
- QC golden tests (`prybar-export` `tests/qc/`) use `insta` snapshots in
  `tests/qc/snapshots/`. After an intended QC change, regenerate them with
  `INSTA_UPDATE=always cargo test -p prybar-export --test qc` and review
  the diff before committing.

## Fuzzing

Targets live in `fuzz/fuzz_targets/<format>.rs`, seeds in
`fuzz/corpus/<format>/`. `fuzz/` is its own workspace.

```sh
cd fuzz
cargo +nightly fuzz list
mkdir -p work/vpk
cargo +nightly fuzz run -O vpk work/vpk corpus/vpk -- -max_total_time=60
```

Pass a scratch folder first so new inputs land there and the committed
corpus stays small. Seeds are regenerated from our own writers with
`cargo run --example seeds` (in `fuzz/`). The `mdl_ani` target reads a
model plus its `.ani` file from one input: the first two bytes (u16 LE)
give the MDL length, the rest is the `.ani`. The `gltf_export` target reads
a model with its geometry: two u32 LE lengths (MDL, VVD), then the MDL, VVD
and VTX bytes back to back; the `render` target reads the same layout. The `import_gltf` target reads a
`.glb`, or a `.gltf` with its buffer embedded. The `anim_spec` target reads the JSON of an
animation spec (`crates/prybar-anim/README.md`).

On Windows (MSVC), the fuzzer needs the ASan runtime
`clang_rt.asan_dynamic-x86_64.dll` on `PATH`. It ships with Visual Studio's
"C++ AddressSanitizer" component, e.g.
`C:\Program Files\Microsoft Visual Studio\<ver>\<edition>\VC\Tools\MSVC\<msvc>\bin\Hostx64\x64`.

## Benchmarks

```sh
cargo bench -p prybar-vpk -p prybar-gma -p prybar-mdl -p prybar-export -p prybar-render
```

## Round-trip harness

Decompiles a sample of real models from the local Garry's Mod install
(GMod, HL2 and CS:S VPKs), rebuilds each with GMod's `studiomdl` in a
temp game dir, re-parses the result and compares bones and their bind-pose
positions, vertices and triangles per LOD (2% tolerance), body groups,
sequences and frames, flexes, used materials, skins, attachments,
collision solids and an untextured render of both (1% of pixels may
change). Needs Windows (or `PRYBAR_WINE` on Linux/macOS) and a GMod
install found via `PRYBAR_GMOD_DIR` or Steam; without one it prints
`skip:` and exits 0.
`studiomdl` is the one configured for `garrysmod` (`prybar games`), else
`<GMod>/bin/studiomdl.exe`.

```sh
scripts/roundtrip/roundtrip.sh 25            # 25 models per package
pwsh scripts/roundtrip/roundtrip.ps1 -Count 25
```

Writes `target/roundtrip/roundtrip.{json,md}`; exits 1 below 90% pass.
Not in CI: it needs game files.

## Optional tools (glTF verification)

Not runtime dependencies; only needed to check glTF export on real models. macOS:

```sh
brew install --cask blender   # headless import check, `blender` on PATH
npm install -g gltf-validator # Khronos validator (library; scripts/verify/validate.js wraps it)
```

```sh
scripts/verify/gltf.sh model.glb   # one JSON: validator errors/warnings + Blender counts
scripts/verify/corpus.sh           # real models by MDL version -> docs/evidence/corpus.json (local only)
```

`gltf.sh` reports vertices, triangles, bones, vertex groups, shape keys, actions with frame ranges, and images that
failed to load. `corpus.sh` needs a built `prybar` (default `target/debug/prybar`) and the games from `prybar games`.
`scripts/verify/make_sample.py` writes a Blender cube glb to sanity-check the scripts.

```sh
python3 -I scripts/verify/gltf_e2e.py target/release/prybar docs/evidence/gltf [--render] <model ref>...
```

exports each model, runs the validator and a Blender import, and checks that every mesh node keeps its vertices,
triangles and shape keys in Blender, that bones and actions match the glTF, and that joints match `prybar inspect`.
It prints one line per model and writes `report.json`; `--render` adds a Blender render per model to look at.

```sh
scripts/roundtrip/roundtrip.sh --mode gltf                    # three HL2 models, about 10 s
scripts/roundtrip/roundtrip.sh --mode gltf --model a.mdl --model "pak_dir.vpk:models/b.mdl"
```

exports models with their LODs and collision, sends each through Blender's importer and exporter, and compares what returns:
bones and bind pose, vertices (position, normal, UV, weights, shape key moves), triangles, materials, skins, every
animation key, attachments, the collision mesh, and a Blender render of both. Each copy is also imported and its
materials written as VMT and VTF: skins, alpha and every texture pixel must match what was exported. Imported over the
original MDL it must give that model back, and over its decompiled QC the files that QC names. A copy saved in a pose
must import as the same model. The import a user runs then writes two projects, one with the MDL as `like` and one over
the QC of the first, which must agree, and a third from the same scene saved as `.blend`, which must be the same; with a `studiomdl` configured the first is compiled and compared with the
original, else the report says it was not. It also measures what Blender changes (dropped extras, renamed images, 24 fps
resampling...) and fails when a Blender update changes one of those. `--includes` adds `$includemodel` sequences:
minutes instead of seconds for an NPC. `PRYBAR_BLENDER` picks another Blender than the one on `PATH`. The report
goes to `target/roundtrip/`, the files and renders to `target/roundtrip/gltf/`.

```sh
blender -b --factory-startup --python scripts/verify/blender_roundtrip.py -- in.glb out.glb [--defaults] [--posed] [--edit change.py]
blender -b --factory-startup --python scripts/verify/make_blend.py -- out.blend out.glb   # small rigged test model
```

`blender_roundtrip.py` is the trip on its own; `--edit` runs a Python file in Blender between import and export.

## Optional tools (VTF writer verification)

`srctools` is an independent VTF reader used to cross-check the writer. Homebrew Python refuses `pip install --user`,
so use a venv:

```sh
python3 -m venv ~/.venvs/prybar-verify && ~/.venvs/prybar-verify/bin/pip install srctools
~/.venvs/prybar-verify/bin/python scripts/verify/vtf_read.py file.vtf   # size, format, flags, mips, pixel hash per mip
```

The slow writer checks are ignored tests, run in release:

```sh
PRYBAR_VTF_EVIDENCE=docs/evidence/vtf cargo test --release -p prybar-vtf --test encode_sweep -- --ignored --nocapture
PRYBAR_VTF_REAL=/path/to/extracted/vtfs cargo test --release -p prybar-vtf --test encode_real -- --ignored --nocapture
cargo bench -p prybar-vtf --bench vtf -- encode   # 2048x2048 DXT5 with mips
```

`encode_sweep` encodes every size from 1x1 to 4096x4096 in every format and prints PSNR; `encode_real` re-encodes
real game textures with the "like" template and checks the header fields match.

## Structure

- One crate per format under `crates/`; `src/` split into nested module
  folders by domain, one concept per file, at most ~8 files per folder.
- Tests in `crates/<crate>/tests/`, benches in `crates/<crate>/benches/`,
  fixtures in `tests/fixtures/<format>/`, scripts in `scripts/<purpose>/`,
  docs in `docs/<topic>/`.
- All input files are untrusted: bounds-check every offset and count,
  never panic. `unsafe` is forbidden workspace-wide; see
  `docs/UNSAFE-INVENTORY.md`.
- Code and comments in English; comments explain why, not what.

## Commits

Conventional commits (`feat(vpk): ...`, `fix(mdl): ...`).

## Issues and labels

Issues use the forms in `.github/ISSUE_TEMPLATE/` (bug, model, feature,
game, docs); blank issues are off, questions go to Discussions and
vulnerabilities to `SECURITY.md`. Forms add a type label and
`needs triage`. Labels are code in `.github/labels.yml`; after editing it
run `sh scripts/github/sync-labels.sh` (needs `gh` with write access).

Triage: read new `needs triage` issues, add one `area: ...`, then
`confirmed`, `needs repro` or `needs sample`, and a priority `P1`..`P3`
for confirmed bugs. Close duplicates with `duplicate` and a link.
Pull requests follow `.github/pull_request_template.md`.

## CI

`.github/workflows/`: `ci.yml` (fmt, clippy, test, check-limits on
Windows/Linux/macOS + cargo-deny), `fuzz.yml` (60 s smoke on PRs touching
parsers, 30 min nightly), `release.yml` (tag `v*`: `prybar` and
`prybar-mcp` for Windows, Linux and macOS with SHA-256 checksums, plus
`Prybar.app` on macOS; signed and notarized when the secrets in
`docs/release/macos-signing.md` are set).
