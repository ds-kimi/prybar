# Privacy

Prybar is a tool you run on your own machine. It does not need an account and does not phone home by default, with two exceptions described here: update checks, and anonymous analytics in the desktop app (`prybar-gui`) only. A third download, for motions from text, only happens when you ask for it, and prompts go to an online service only when you choose one and agree.

## Anonymous analytics (desktop app only)

On by default in release builds of `prybar-gui`. The first launch shows a notice with two equal buttons, "Keep on" and "Turn off". Nothing is queued or sent before you answer.

The CLI (`prybar`) and the MCP server (`prybar-mcp`) send no analytics at all.

### Exactly what is sent

Two events exist. Nothing else is sent.

`app_start`, once per launch:

```json
{"event":"app_start","version":"0.3.0","os":"macos","arch":"aarch64"}
```

`crash`, sent on the next launch after a panic:

```json
{"event":"crash","version":"0.3.0","os":"macos","arch":"aarch64","message":"...","frames":["prybar_mdl::..."]}
```

- `version`, `os`, `arch`: the app version, operating system and CPU type.
- `message`: the panic message with paths, file names, quoted text and your user name removed, at most 500 characters.
- `frames`: up to 32 backtrace frames, only from prybar's own code.

The collector refuses any other field, any value that is not short plain text, and any frame that is not prybar code.

### What is never collected

- No install ID, user ID, device ID or hardware ID. Events cannot be linked to each other or to a person.
- No file names, folder paths, model names, package contents or game names.
- No IP address is stored. The collector keeps no headers and no timestamps finer than a day. The hosted collector (Cloudflare Workers) has no request logging and never reads the address; the self-hosted one rate-limits in memory only and wipes it every minute.
- No usage tracking of screens, buttons or features.

"Active users" is the number of `app_start` events per day, version and OS. It is an estimate of launches, not of people.

### Where it goes

To the collector the maintainers run, set at build time (`PRYBAR_TELEMETRY_URL`). A build without it is "not configured" and sends nothing. Official releases send to `https://prybar-telemetry.progamerkimi.workers.dev/v1/event`, run from [services/telemetry-worker](services/telemetry-worker) on Cloudflare Workers. A self-hostable version is in [services/telemetry-collector](services/telemetry-collector) ([deployment notes](docs/privacy/collector.md)).

### Retention

The collector stores one counter per day, event, version, OS and CPU type, and the sanitized crash reports. It does not delete them automatically today; they are kept until the operator removes them. The counts are public: anyone can see them at [ds-kimi.github.io/prybar](https://ds-kimi.github.io/prybar/) (last 60 days). Crash messages are not public; only the maintainer can read them.

### Turn it off

Any one of these is enough, and it takes effect at once:

- In the app: the first-launch notice, or Settings > Privacy. Turning it off deletes queued reports.
- Environment: `PRYBAR_TELEMETRY=0` or `DO_NOT_TRACK=1`.
- `CI` set: always off.

### See what was sent

Every event queued or sent is appended to `sent.jsonl` in the `telemetry` folder next to the app's config (set `PRYBAR_CONFIG` to move it). Settings > Privacy lists each entry with its time and size; click one to see the full JSON. The same page opens the file and clears it.

## Update checks

The desktop app checks for a new release at launch; the CLI and MCP server check at most once a day. This is a plain request to the GitHub releases API and sends nothing about you or your files. Downloads are verified with SHA256 and a minisign signature before anything is replaced.

Turn it off with `PRYBAR_NO_UPDATE_CHECK=1` (also off in CI), or the auto-update switch in the app's Settings > Updates.

## Motions from text

`prybar animate setup --yes` downloads one file, the SprongMotion model, from huggingface.co and checks its SHA-256. That is a plain request that sends nothing about you. Nothing is downloaded without `--yes`. `prybar animate generate` and the MCP tool `generate_motion` run on your machine: prompts, models and clips stay there.

Two online services can be used instead, with your own API key. Each is asked only when you name it, and nothing is sent before you agree with `--yes` (MCP: `confirm: true`); without that you are told what would be sent and the price.

| Provider | Address | What it gets |
|---|---|---|
| `uthana` | uthana.com | the prompt, the length, your `UTHANA_API_KEY` |
| `meshy` | api.meshy.ai; the clip comes from assets.meshy.ai | the prompt, the length, your `MESHY_API_KEY` |

They also see your IP address, as any site does. Your model, its name and your paths are never sent. The key is read from the environment, and prybar does not store or print it. What the services do with prompts and results is in their terms: [Uthana](https://uthana.com/terms) says it may train on them. `kimodo` is a program on your machine and sends nothing.

## Questions

Open an issue at https://github.com/ds-kimi/prybar/issues.
