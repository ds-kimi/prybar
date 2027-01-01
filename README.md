<p align="center">
  <img src="assets/prybar.png" alt="Prybar logo" width="120" height="120">
</p>

<h1 align="center">Prybar</h1>

<p align="center">
  <strong>Source engine modding toolkit for people, AI agents and scripts</strong><br>
  <sub>Rust · MDL 04-53 · VPK / GMA / APK / HFS · Desktop app + CLI + MCP server</sub>
</p>

<p align="center">
  <a href="https://github.com/ds-kimi/prybar/releases"><img src="https://img.shields.io/github/v/release/ds-kimi/prybar?sort=semver&amp;style=for-the-badge&amp;logo=github&amp;label=release" alt="GitHub release"></a>
  <a href="https://github.com/ds-kimi/prybar/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fds-kimi%2Fprybar%2Fbadges%2Fdownloads.json&amp;style=for-the-badge&amp;logo=github" alt="Downloads"></a>
  <a href="https://github.com/ds-kimi/prybar"><img src="https://img.shields.io/github/stars/ds-kimi/prybar?style=for-the-badge&amp;logo=github" alt="GitHub stars"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT%20%2B%20Commons%20Clause%20%2B%20Attribution-orange?style=for-the-badge" alt="MIT + Commons Clause + Attribution"></a>
  <img src="https://img.shields.io/badge/macOS%20%7C%20Windows%20%7C%20Linux-0078D6?style=for-the-badge&amp;logo=rust&amp;logoColor=white" alt="macOS, Windows and Linux">
  <img src="https://img.shields.io/badge/Garry%27s%20Mod%20%2F%20Source-2581d8?style=for-the-badge" alt="Garry's Mod / Source">
</p>

<br>

Prybar is a from-scratch Rust toolkit for Source engine modding. It is a desktop app, a CLI (`prybar`) and an MCP server (`prybar-mcp`) over one core, so a person, Claude, Codex, Cursor or a script can do the same things.

**What it does**

- **Models:** inspect, decompile (MDL 04 to 53 to QC, SMD, VTA, VRD), compile with `studiomdl`, view in `hlmv`, export to glTF (.glb) with skeleton, skins, animations and flexes, render to PNG without a GPU, mark attachments, bones or any point on exact views with a unit grid, measure positions and find muzzles, import a model edited in Blender (glTF or .blend) back to QC/SMD/VMT and compile it. Agents can drive Blender through a Blender MCP server and prybar for the rest.
- **Animations:** make or change a sequence for anything with bones from a short JSON spec (keys, IK, parts that change hands, ropes and tails), give bones to props that have none, see it as a strip of pictures with automatic checks, and get the QC and SMD or the compiled model.
- **Textures and skins:** VTF to PNG and image to VTF, a skin work folder you edit in any image app, build the result into VTF and VMT files, live 3D preview in the app.
- **Find:** search a configured game by file name (its folder, VPKs, addons and GMod Workshop items) and pass the result straight to the other commands.
- **Packages:** list, unpack and pack VPK and GMA (APK and HFS read), `deps` lists every file a model needs, `bundle` copies or packs them.
- **Workshop:** publish and update Steam Workshop items, your items and stats, BBCode and preview checks, download items and whole collections into a folder.

---

## Install

Download the archive for your system from the [releases](https://github.com/ds-kimi/prybar/releases) page. Each one has the desktop app, the CLI `prybar` and the MCP server `prybar-mcp`:

- macOS: `Prybar.app`, plus `prybar` and `prybar-mcp` next to it.
- Windows: `prybar-gui.exe`, `prybar.exe`, `prybar-mcp.exe`.
- Linux: `prybar-gui`, `prybar`, `prybar-mcp`, with a desktop entry and icons under `share/`. The app needs Vulkan and X11 or Wayland.

Keep the Steam library that ships next to the binaries (`libsteam_api` / `steam_api64.dll`): Workshop publishing uses it.

Or build it:

```sh
cargo build --release -p prybar-cli -p prybar-mcp -p prybar-gui
# Workshop publishing: add --features prybar-cli/workshop,prybar-mcp/workshop,prybar-gui/workshop
```

Binaries land in `target/release/` (`prybar`, `prybar-mcp`, `prybar-gui`). Setup details are in [CONTRIBUTING.md](CONTRIBUTING.md).

## Quickstart

```sh
prybar inspect models/props/crate.mdl                       # what is in this model
prybar decompile crate.mdl -o out                           # QC + SMD (+ VTA, VRD)
prybar export crate.mdl -o out                              # glTF (.glb) for Blender
prybar import crate.glb -o work --like crate.mdl           # back from Blender to QC/SMD/VMT
prybar render gun.mdl -o gun.png --show attachments,origin --ruler  # positions on numbered views
prybar render crate.mdl -o crate.png                          # headless PNG, missing textures as a pink/black checker
prybar deps crate.mdl                                         # every file it needs, found or missing
prybar bundle crate.mdl -o crate_addon.gma                    # copy or pack the model with those files
prybar find oildrum -g garrysmod --ext mdl                  # which package holds it
prybar list pak01_dir.vpk --filter "models/*.mdl" --limit 20
prybar unpack addon.gma -o addon_src
prybar games --detect --save                                # find Steam games once
prybar compile out/crate/crate.qc -g garrysmod              # studiomdl
prybar pack addon_src -o addon.gma                          # needs addon.json
prybar texture wood.png -o wood.vtf                         # image to VTF (VTF to PNG: swap the arguments)
prybar skin extract crate.mdl -o crate_skin                 # skin textures as PNG in a work folder
prybar skin apply crate_skin -o addon --mode variant       # build your edits into VTF and VMT files
```

Add `--json` for one machine-readable document on stdout. Exit codes are stable: see [docs/cli/README.md](docs/cli/README.md).

## Performance

Decompiling all 2,201 models of Half-Life 2's `hl2_misc_dir.vpk` (QC, reference, LOD, physics and animation SMDs), same machine (Apple M5, 10 cores), same input:

| Tool | Time | |
|---|---:|---|
| **prybar**, all cores | **3.8 s** | `▏` |
| **prybar**, one core | **16.6 s** | `███` |
| Crowbar 0.74 | 128 s | `████████████████████████` |

About **30× faster** than Crowbar on a multi-core machine and about **8× faster** on a single core. Every model decompiled with no failures in both tools.

## MCP server

`prybar-mcp` speaks MCP over stdio and exposes the same operations as tools: `inspect_model`, `decompile_model`, `export_model`, `import_model`, `render_model`, `measure_model`, `describe_rig`, `animate_model`, `generate_motion`, `model_deps`, `bundle_model`, `find_files`, `list_package`, `unpack_package`, `pack_package`, `compile_model`, `view_model`, `list_skins`, `extract_skins`, `skin_status`, `apply_skins`, `edit_skin_file`, `decode_texture`, `encode_texture`, `texture_info`, `publish_workshop`, `workshop_items`, `workshop_item`, `workshop_status`, `workshop_download`, `check_bbcode`, `check_preview`, `games_list`, `config_get`, `config_set`, `privacy`, `check_update`. Client snippets for Claude Desktop, Claude Code, Cursor, Codex and VS Code: [docs/agents/mcp-config.md](docs/agents/mcp-config.md).

## For AI agents

Put `prybar` and `prybar-mcp` from the [releases](https://github.com/ds-kimi/prybar/releases) on your PATH first.

**Claude Code** (skill + MCP server in one plugin):

```
/plugin install prybar --marketplace ds-kimi/prybar
```

On older Claude Code versions: `/plugin marketplace add ds-kimi/prybar`, then `/plugin install prybar@prybar`.

**Codex CLI:**

```sh
codex mcp add prybar -- prybar-mcp
```

**Cursor:** [Add to Cursor](https://cursor.com/en/install-mcp?name=prybar&config=eyJjb21tYW5kIjoicHJ5YmFyLW1jcCJ9)

**VS Code:**

```sh
code --add-mcp '{"name":"prybar","command":"prybar-mcp"}'
```

**Claude Desktop and others:** config snippets in [docs/agents/mcp-config.md](docs/agents/mcp-config.md). ChatGPT on the web and in the app only connects to remote MCP servers, so use Codex there, or any agent with a shell through the CLI ([AGENTS.md](AGENTS.md)).

- Skill source: [plugins/prybar/skills/prybar/SKILL.md](plugins/prybar/skills/prybar/SKILL.md)
- Error reference, recipes, troubleshooting: [docs/agents/](docs/agents/)

## Updates

- Desktop app: checks at launch, downloads and verifies the new version in the background, then shows "Restart to update". Switch it off in Settings > Updates.
- CLI and MCP server: at most once a day, one line on stderr says a newer version exists; `prybar self-update` installs it. Output on stdout never changes.
- Everywhere: `PRYBAR_NO_UPDATE_CHECK=1` turns the check off (it is also off in CI).

## Privacy

Only the desktop app sends anonymous analytics (launch and crash events, no IDs, no paths), on by default with a first-launch opt-out, and every payload sent is listed in Settings > Privacy. `PRYBAR_TELEMETRY=0` or `DO_NOT_TRACK=1` turns it off. The CLI and MCP server send none. The counts are public: [live stats](https://ds-kimi.github.io/prybar/). Details: [PRIVACY.md](PRIVACY.md).

## Documentation

| Doc | Content |
|---|---|
| [docs/cli/README.md](docs/cli/README.md) | commands, inputs, JSON output, exit codes |
| [docs/mcp/README.md](docs/mcp/README.md) | MCP tools and safety rules |
| [docs/formats.md](docs/formats.md) | public sources behind each format (clean-room provenance) |
| [docs/roundtrip-report.md](docs/roundtrip-report.md) | decompile, recompile and compare results on real models |
| [PRIVACY.md](PRIVACY.md) | what the app sends, what it never collects, how to turn it off |
| [docs/gui/README.md](docs/gui/README.md) | desktop app: run, keys, 3D preview, Textures screen and skins |
| [docs/agents/blender.md](docs/agents/blender.md) | edit or make a model in Blender, for agents (works with a Blender MCP server) |
| [docs/agents/skins.md](docs/agents/skins.md) | reskin a model step by step, for agents |
| [docs/motion-models.md](docs/motion-models.md) | animations from a sentence: which motion model for your computer, licences, prices |
| [CONTRIBUTING.md](CONTRIBUTING.md) | build, test, fuzz, bench |

## License

Prybar is source-available under **MIT + Commons Clause 1.0**, with a credit condition for commercial use. It is not OSI open source.

- Models, addons and anything else you make with Prybar are yours. Non-commercial use needs no credit.
- Commercial use is fine **with credit**: a visible, direct link to this repository, for example on the store page or in the description. Where a link is not possible, write the name and the address as text. One credit per product or server is enough:

  ```md
  Made with [Prybar](https://github.com/ds-kimi/prybar)
  ```

- Forks, modifications, republication and free repacks are allowed. Keep the license notice, which carries the credit.
- Do not sell Prybar itself, as is or repacked.

Full text in [LICENSE](LICENSE).

## Thanks

Prybar is inspired by [Crowbar](https://github.com/ZeqMacaw/Crowbar). Thanks to ZeqMacaw for creating it and to everyone who worked on it over the years. Without it, this project would not exist.
