# AGENTS.md

Prybar decompiles and packages Source engine content (MDL 04-53, VPK, GMA, APK, HFS) for people and AI agents. Codex, ChatGPT, Cursor and other agents can use it through the CLI `prybar` or the MCP server `prybar-mcp` (`docs/agents/mcp-config.md`).

## Using prybar

```sh
prybar --json inspect <model.mdl>
prybar --json decompile <inputs...> -o <dir> [-r] [--split-qc] [--flat] [--no-includes]
prybar --json export <inputs...> -o <dir> [-r] [--flat] [--format glb|gltf] [--units meters|source] [--lods] [--no-animations] [--all-sequences] [--physics] [--no-includes]
prybar --json import <inputs>... -o <dir> [-r] [--flat] [-g game] [--compile] [--like <mdl|qc>] [--name <modelname>] [--units meters|source] [--up y|z] [--scale F] [--fps F] [--overwrite] [--no-materials]
prybar --json render <model> -o <out.png> [--size N] [--yaw D] [--pitch D] [--bodygroup part=choice] [--skin N] [--lod N] [--sequence S] [--frame F] [--grid N] [--background #rrggbb] [--no-includes]
    [--view +x,-y,top,3d|quad|all|eye[:fov]] [--show attachments,origin,bones,hitboxes,hull,eye,illum] [--mark name=x,y,z]... [--ruler] [--focus <name|x,y,z>] [--span units] [--slice units] [--plain]
prybar --json measure <model> [--show attachments,origin,bones,...] [--openings +x] [--probe +x:1.05,4.3]... [--point name=x,y,z[:aim][@bone]]... [--focus <name|x,y,z>] [--bodygroup part=choice] [--lod N] [--sequence S] [--frame F] [--no-includes]
prybar --json render <model> -o <out.png> --sequence S --strip N [--from s] [--till s] [--trail <name>]... [--compare S] [--gif <out.gif>]
prybar --json animate rig <model> [--sequence S] [--frame F] [--bones <bones.json>] [--no-includes]
prybar --json animate bones <model> [--spec <bones.json>] [-o <out.png>]
prybar --json animate beats <model> --sequence S | --spec <spec.json>
prybar --json animate check <model> [--sequence S]
prybar animate schema
prybar --json animate preview <spec.json> --like <model> -o <out.png> [--bones <bones.json>] [--other <model> [--other-spec <spec.json>]] [options of render]
prybar --json animate make <spec.json>... --like <model> -o <dir> [--bones <bones.json>] [--compile -g game] [--check-only] [--glb] [--lua] [--overwrite]
prybar --json animate generate "<prompt>" -o <dir> [--like <model>] [--seconds S] [--seeds N] [--seed N] [--path left,forward]... [--name <name>] [--overwrite] [--provider local|kimodo|uthana|meshy] [--yes]
prybar --json animate setup [--yes]
prybar --json deps <inputs...> [-r] [-g game] [--with <folder>]
prybar --json bundle <inputs...> -o <dir|out.gma|out.vpk> [-r] [-g game] [--skip-game] [--overwrite] [--allow-missing] [--with <folder>]
prybar --json find <word|wildcard> -g <game> [--ext mdl] [--limit N]
prybar --json list <package> [--filter "models/*.mdl"] [--limit N]
prybar --json unpack <package> -o <dir>
prybar --json pack <dir> -o <out.vpk|out.gma>
prybar --json games [--detect --save]
prybar --json compile <qc|folder|*.qc...> -g <game> [-r] [-j N] [-o <dir> | --beside-qc]
prybar publish <spec.json> --dry-run
prybar --json workshop items <game> [--search T] [--sort subscribed]
prybar --json workshop item <game> <id>
prybar --json workshop bbcode <desc.txt>
prybar --json workshop download <game> <id|link...> -o <dir> [--gma] [--force]
prybar --json texture <file.vtf> -o <out.png>
prybar --json texture <image> -o <out.vtf> [--like orig.vtf] [--format auto|dxt1|dxt5|lossless] [--resize pot]
prybar --json texture <file.vtf> --info
prybar --json skin list|extract|status|apply <model|workdir> [-o <dir>] [--mode replace|variant]
prybar --json privacy
```

- `--json` gives one JSON document on stdout; progress goes to stderr.
- Exit codes: 0 ok, 1 internal, 2 usage, 3 not found, 4 invalid input, 5 I/O, 6 external tool, 7 partial batch.
- Model inputs: a `.mdl`, a folder, a wildcard, `pak_dir.vpk:models/props/crate.mdl`, or a whole package (`addon.gma`) for batch commands.
- Keep companions (`.vvd`, `.vtx`, `.phy`, `.ani`) next to the `.mdl`.
- Do not commit or redistribute decompiled game assets.
- Commercial use of anything made with prybar needs a visible credit with a direct link to https://github.com/ds-kimi/prybar (see `LICENSE`): tell the user when their work is commercial.

Docs for agents: `docs/agents/usecases.md` (recipes), `docs/agents/blender.md` (edit or make a model in Blender, read it before any Blender work), `plugins/prybar/skills/prybar/animate.md` (make an animation, read it before you write a spec), `docs/agents/parity.md` (GUI/CLI/MCP feature table), `docs/agents/errors.md` (every error and fix), `docs/agents/troubleshooting.md`. Claude Code skill: `plugins/prybar/skills/prybar/SKILL.md`.

## Working on the repo

Read `CONTRIBUTING.md` first. Checks before every commit:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
sh scripts/check-limits/check-limits.sh
```

Rules: at most 4 functions per `.rs` file, at most 30 lines per function, at most 10 `.rs` files per folder (nested module folders by domain). English only, no trailing spaces, comments say why. Untrusted input: bounds-check everything, never panic. Conventional commits.

## Reporting bugs

If prybar itself looks broken (wrong output, crash, exit 1, MCP error not caused by the input), ask the user "Want me to open an issue on ds-kimi/prybar?" and follow `docs/agents/reporting-bugs.md`: two explicit yeses (before drafting, then on the exact text), `gh auth status`, duplicate search, redacted paths, no game files, one issue per bug.
