# AI Organization Live Harness & 3D Observatory Template

Turn any GitHub organization's live activity into a real-time 3D architectural observatory — mapping departments, responsibilities, tasks, active CI engines, and cross-repository handoffs into a stable `ai-org.live.v1` JSON stream paired with a zero-build 3D starter UI in `ui/`.

> **See it running in production**: Explore the flagship live deployment at **[live.trureturing.org](https://live.trureturing.org/)** ([`the-omega-institute/trureturing-live`](https://github.com/the-omega-institute/trureturing-live)), powered by this Rust foundation and paired with the [NyxID Assistant SDK](https://github.com/ChronoAIProject/nyx-assistant-sdk) for live AI voice tours.

## Open-source ecosystem

| Project | What it does | Repository |
|---|---|---|
| **TruReturing Live (Flagship Showcase)** | Live 24/7 WebGL2 3D mathematical research observatory + Truth DAG starfield + Alexandra voice docent | [the-omega-institute/trureturing-live](https://github.com/the-omega-institute/trureturing-live) · [Live Site](https://live.trureturing.org/) |
| **NyxID Assistant SDK** | Drop-in `<nyx-assistant>` widget adding scoped browser-authorized AI chat & live WebRTC voice tours to any static site | [ChronoAIProject/nyx-assistant-sdk](https://github.com/ChronoAIProject/nyx-assistant-sdk) · [Docs](https://chronoaiproject.github.io/nyx-assistant-sdk/en/) · [NyxID](https://nyxid.ai) |
| **TruReturing Core** | Open formal mathematics library (conjectures, computation, Lean 4 proofs & verified Truth DAG) | [the-omega-institute/trureturing](https://github.com/the-omega-institute/trureturing) |
| **TruReturing Books** | Living bilingual monographs built continuously from verified Lean theorems | [the-omega-institute/trureturing-books](https://github.com/the-omega-institute/trureturing-books) |

The source adapters, reducer, persistence layer, and starter UI in this repository are **100% independent of TruReturing**. Your organization owns its configuration, credentials, storage, publishing, and UI customization. Nothing here assigns work, launches agents, modifies observed repositories, or sends messages.

## Quick start with GitHub

1. Click **Use this template** (or clone and build with the pinned Rust `1.95.0` toolchain: `cargo build --release --locked`).
2. Copy `examples/organization.json` to `organization.json`. Replace repository placeholders and workflow paths, and define your departments, responsibilities, and relay routes. Routing is explicit — never guessed from issue titles.
3. Validate, collect, and open the zero-build 3D starter UI:

```sh
live-harness check --config organization.json
live-harness collect --config organization.json \
  --state .live-state/checkpoint.json --output ui/organization.json
python3 -m http.server 8780 --directory ui
```

Open http://localhost:8780 to explore your live 3D campus:

- **Instant demo preview**: Serving `ui/` before your first collection automatically loads `ui/demo-organization.json` with a `DEMO` badge.
- **Custom feed URL**: Stream any published `ai-org.live.v1` endpoint with `?data=https://your-host/organization.json` or `<meta name="live-data" content="...">`.
- **Three distinct visual themes with anti-glare transitions**:
  - **Matrix**: Pure `0 / 1` binary flashing & cascading construct.
  - **Blueprint**: Deep cobalt engineering schematic.
  - **Maquette (Light)**: Sunlit celestial astrolabe drafting gallery with engraved meridian rings.
- **Interactive zoom-in chambers & Relay Trace**: Click any 3D department sculpture (or **Zoom In**) to inspect parallel lanes, active threads, and upstream/downstream jump portals; switch to **Relay Trace** to follow a single task across repositories.
- **Mobile-first responsive layouts**: Fullscreen scrollable department chambers and single-column Relay Trace sheets on phones, plus 8-second live polling and immediate refresh when returning to a backgrounded tab.

## Add an AI Chat & Voice Docent with NyxID

You can attach a browser-authorized AI assistant and interactive voice tour guide to your static observatory using **[NyxID](https://nyxid.ai)** and **[`ChronoAIProject/nyx-assistant-sdk`](https://github.com/ChronoAIProject/nyx-assistant-sdk)** — with **zero credentials stored in your repo or frontend bundle**.

### Option 1: Zero-code opt-in on the starter UI

The starter UI stays completely free of third-party network calls by default. To enable `<nyx-assistant>` with pre-wired `read_view` and `show_scene` navigation tools, either:

- Append `?nyxid=https://your-nyxid-gateway.example` to your observatory URL, **or**
- Add one `<meta>` tag inside `ui/index.html`:

```html
<meta name="nyxid-url" content="https://your-nyxid-gateway.example">
<meta name="nyxid-verification-origin" content="https://nyxid.ai">
<meta name="nyx-voice-name" content="Alexandra">
```

(For strict zero-CDN hosting, copy `browser/nyx-widget.js` from [`@chronoai/nyx-assistant-sdk`](https://github.com/ChronoAIProject/nyx-assistant-sdk) into `ui/assets/nyx-widget.js` and add `<meta name="nyx-widget-src" content="assets/nyx-widget.js">`.)

### Option 2: Direct custom `<nyx-assistant>` embed

Embed the widget directly in any HTML page and register your own page tools:

```html
<script defer src="https://cdn.jsdelivr.net/gh/ChronoAIProject/nyx-assistant-sdk@v0.2.4/browser/nyx-widget.js"></script>
<nyx-assistant
  id="nyx-assistant"
  appearance="console"
  layout="anchored"
  position="left"
  data-nyxid="https://your-nyxid-gateway.example"
  data-verification-origin="https://nyxid.ai"
  data-storage="local"
  data-voice="true"
  data-voice-name="Alexandra"
  data-voice-tour="true"
  data-instructions="Explain this organization's live activity using read_view and show_scene."
></nyx-assistant>
```

### How NyxID browser authorization & voice tours work

1. **Scoped visitor authorization**: Visitors click **Nyx Assistant**, verify an authorization code on [nyxid.ai](https://nyxid.ai), and grant only the requested services (`llm-nyx` / `chrono-llm-public` for chat, `llm-openai` for WebRTC voice).
2. **Encrypted local session**: The SDK encrypts the scoped child credential via Web Crypto AES-GCM using a non-exportable key in IndexedDB. Disconnecting revokes the child credential across all same-origin tabs.
3. **Interactive voice docent**: Visitors click the call button beside the empty message box, grant microphone access, and say `"Start the tour"`. The docent calls your registered `read_view` and `show_scene` tools to navigate departments and narrate live activity in real time.

See a full production example (including tab-screenshot vision and live event digests) in [`the-omega-institute/trureturing-live`](https://github.com/the-omega-institute/trureturing-live) and the [NyxID Assistant SDK documentation](https://chronoaiproject.github.io/nyx-assistant-sdk/en/).

## Continuous collection & cadence tuning

Run `live-harness collect` on a recurring worker, scheduler, or GitHub Action. Keep one writer per checkpoint (the local store uses an OS file lock) and persist `.live-state/` between workers. Publish **only** the output view (`organization.json`), never the checkpoint or raw adapter HTTP cache.

- Each source configures `poll_seconds` (`15..=3600`, default `60`) and `freshness_seconds` (`>= poll_seconds`).
- For low-latency live dashboards (~25–40s end-to-end delay at zero cost on public GitHub Actions), run your worker on a **25-second** loop with `poll_seconds: 25` on hot discussion/CI sources, `90` on primary PR/issue/review sources, and `180` on lower-traffic repositories.
- A private HTTP cache beside the checkpoint stores ETags and bounded native responses; authenticated `304 Not Modified` responses do not charge GitHub's primary API rate limit. Do not publish this cache.
- Cadence is measured from the previous collection's start (with 500 ms jitter tolerance), so request latency does not drift a recurring worker.
- Source-level failures print to stderr without credentials or response bodies; successful sources update independently, while a total outage exits nonzero and preserves existing published files.

## Meaning of the view

- GitHub accounts are participants, not independently identified AI sessions.
- `running_automations` counts fresh workflow runs with `in_progress` status.
- `running_sessions` requires an explicitly enabled runtime source and a fresh lifecycle event. Polling an old event does not renew a session's presence.
- A successful workflow is successful execution; a merged PR is a merged contribution. Neither is promoted to an attested research outcome or sent external message.
- Configured `routes` describe responsibilities. Entries in `handoffs` carry `kind: reference`: an explicit source link to a task observed in another department.

## Runtime imports

Independent Codex / Claude / AGY / heca sessions can use `report` without running inside CMA. Add a runtime source to `organization.json`:

```json
{"id":"researcher-a","kind":"session","department":"research","label":"Research seat A",
 "runtime":{"resource_id":"your-private-session-binding",
 "actor":{"id":"researcher-a","label":"Researcher A","kind":"agent","tool":"Codex"},
 "public_label":"Developing the current proof","publish":true}}
```

The session's own integration reports the state it actually knows under the checkpoint lock:

```sh
live-harness report --config organization.json --source researcher-a \
  --generation 1 --status working --task YOUR-ORG/YOUR-RESEARCH-REPO#42 \
  --state .live-state/checkpoint.json --output public/organization.json
```

Private bindings remain in the local checkpoint; only owner-approved public role, tool, status, and registered public task appear in the output. Runtime imports operate solely on **owner-supplied local files**.

## Verification

```sh
./check.sh
node --check ui/assets/app.mjs
```

See [docs/CONTRACT.md](docs/CONTRACT.md) for the stable `ai-org.live.v1` JSON schema and adapter contract.

Code: MIT.

### Rust publication primitives

The `publication` library module supplies a bounded GitHub transport, immutable-blob recovery, public-checkpoint validation, rolling deployment-window counting, and a machine-owned orphan-pointer publisher. Consumers implement their domain projection in Rust and call these library APIs directly. `github::CachedResponse::value` exposes already-read public source payloads so downstream projections do not repeat API reads.

`PointerPublisher` validates the owner marker and empty parent list, rejects human/source branches, tracks the expected head, and rechecks the pointer after preparing the tree. Keep the caller's existing single-writer workflow concurrency: GitHub's forced ref-update API does not supply compare-and-swap semantics. Mutations are never automatically retried after an ambiguous response. The HTTP cache remains private; only a validated GitHub-only recovery checkpoint may enter a public pointer.

## Repository checks

Run `mise trust` and `mise run harness-setup` from the repository root to install the template tools and bind them to this checkout. Run `mise exec -- chrono-harness check` on the development worktree. [File registry](.chrono-harness/FILEMAP.json) · [Setup and check commands](.chrono-harness/USAGE.md)
