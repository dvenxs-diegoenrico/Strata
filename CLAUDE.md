# STRATA — rules for Claude Code

Deterministic world + individual-life simulation, built in Rust. Source of truth for intent:
`docs/DESIGN.md` (§15 architecture, §17 roadmap). Challenge the design when it is technically
unsound, but say so in the plan and in `docs/PROGRESS.md`. How the Rust line differs from the
original TypeScript reference: `docs/RUST_MIGRATION.md`. Dev guide (Spanish): `docs/DESARROLLO.md`.

## Repo map

- `packages/sim-rust` (`strata-sim`) the simulation. No windowing, no filesystem, no wall clock.
  - `campaign/` daily engine: `mod.rs` (events, market, decrees), `people.rs` (needs, verbs, health,
    kinship, inheritance), `rules.rs` (tables from `data/`), `ledger.rs` (grain/coin market).
  - `demo_world.rs` world + monthly engine kept to replay old saves; `terrain.rs` map generator.
  - `calendar.rs`, `hash.rs`, `rng.rs` primitives pinned to the TypeScript reference (`27271b3`).
  - `replay.rs` binary save (seed + ordered commands, versioned). Campaigns save as v2 (`STRATAV2`: layers in
    a u64 of their own, rules fingerprint from `rulebook.rs`, `World::state_digest` of the saved world; loading
    refuses a replay that reaches another world). v1 (`STRATAR\0`) still loads; `encode_v1` only for tests.
    Frozen reference saves: `tests/fixtures/saves` (`tests/reference_saves.rs`, rewritten only on purpose,
    see `src/reference_saves.rs`). A new `data/` file the sim embeds goes in `rulebook::RULE_FILES`
    (`tests/rulebook.rs` enforces it); `reports.rs` read-only views
    (life table, descent tree, stats); `stories.rs` read-only story sifter; `bin/strata-report.rs`
    headless runner. Each rule layer (justice, rumors, unrest, polity, council, rebellion, diplomacy,
    migration, funerals, floods, spoilage) is its own file in `campaign/` with its data in
    `data/world/<layer>.json`, a header flag and a replay version (see `replay.rs`, versions 7-23).
- `apps/bevy` the game (Bevy, default member since part 7 of `docs/BEVY_PORT.md`); it runs the same sim
  through `CampaignOptions::GAME`, its panels come from `packages/panels`. Its CI job is separate (tests,
  one software-GPU frame and the browser build); the rust job excludes it.
- `tools/strata` the `cargo strata` launcher: play, test, simulate, package, art pipeline.
- `data/` game content as JSON (`world/`, `people/`, `art/`). Never hard-code content in Rust.
- `assets/` packed art (`raw_generated/` and `packed/` are pipeline output; `hand_refined/<id>.png`
  overrides generated art). `docs/ART_BIBLE.md` is the visual direction: every visible state must
  come from real simulation state.
- `docs/REPERCUSIONES.md` map of cross-layer effects: read it before adding a feature.
- `schemas/world_rules.schema.json` era rule bundles (`data/era_rules/<era_id>.json`: laws, faction events, world
  modifiers). `scripts/` (Node, no deps): `extract_registries.mjs` derives `data/registries/registries.json` from real
  data; `validate_rules.mjs` (4 gates; gate 4 runs `strata-report` when it is built, else a JS model);
  `generate_era_rules.mjs` (LLM draft + validate). The sim embeds `origins-frontier.json` in the `era_rules` layer
  (`campaign/era_rules.rs` parses, `era_layer.rs` applies; replay version-word bit 18 + 10-bit bundle fingerprint in bits 20-29, no version bump; bit 17 is `codes`).
  It is off in the game and out of the Lab's `all` until calibrated.
- Discovery layer (`campaign/discoveries.rs`, `data/world/discoveries.json`, DESIGN §9): per-town knowledge per field,
  techniques with prerequisites (held while knowledge stays over the threshold), eras as labels that follow what is held
  (can fall back; eras 4-7 have `requires: null`). Version-word bit 19, needs `careers`; off in the game and out of `all`.
  Its hooks (harvest, watch, theft, fire, rebuild, `rank_closed`) return their input unchanged when the layer is off.
- `src/audit/` + `bin/strata-audit.rs` headless balance audit: multi-seed runs (`--parallel` gives the same bytes as
  sequential), `--verify-determinism`, endings classified from registry thresholds, dead/dominant flags (<2 % / >65 %),
  `audit_report.json`. Runs stop at year 100 (`END_MONTH`). Baseline reports live in `docs/audit/`.
  `audit/life.rs` + `bin/strata-crisis.rs` measure career mobility across generations, laws, hazard repair and
  cause-chain depth, and list the largest crisis threads; `chains.rs` walks event causes up and down (read-only).
- Balance revisions (`campaign/balance.rs`, `data/world/balance.json`): a save stores the rule revision it was played
  under in version-word bits 30-31 and replays with it (old saves read 0). New games use `BALANCE_REVISION` (0);
  `LATEST_REVISION` (1) is a candidate chosen with `World::use_balance_revision` / `strata-audit --revision 1`.
- `docs/ramas/` copies of documents from the original branches. The old TypeScript tree lives at
  revision 0.7.1 (see README).

## Architecture: hard rules (do not violate)

1. `strata-sim` is pure. Time comes from the sim clock; the host passes elapsed time in. No
   `std::time`, no `std::fs`, no threads, no global mutable state.
2. All randomness comes from named streams split from the world seed (`rng.rs`). A stream is a pure
   function of `(seed, name)`; one stream per system. Adding a stream must not change another's rolls.
3. Money is integer. Every transfer goes through the ledger and keeps `sum(accounts)` constant; tests
   assert conservation. Never drop a funded account without sweeping it.
4. Systems run in a fixed daily order (weather and decisions, production, wages, purchases, levies,
   health; monthly households, births, markets; yearly medicine). Keep order and streams stable.
5. Every significant change emits an `Event` with a `cause` link so "Why?" and the chronicle can walk
   it. New event kinds need a replay-safe, stable id order.
6. Player input is a timestamped command in the replay log. Seed + commands = full replay. Replay
   versions are explicit: change a rule that alters saved games only behind a new version, and keep
   loading old versions. A new layer takes the next free bit of the v2 layer word (never reuse one);
   the v1 version word is full. If `tests/reference_saves.rs` fails, a change altered saved games.
7. Floating point: only `+ - * /` and `sqrt` inside the sim. No `sin cos exp ln powf` and friends
   (platform results differ, and native and wasm must agree). Prefer integers and fixed point.
   No NaN/Infinity in state.
8. No iteration over unordered collections (`HashMap`/`HashSet`) in the sim: use `Vec`, `BTreeMap`,
   or sort ids. Iteration over people is ascending id.
9. Presentation reads state; it never writes it except through commands.

## Time model

1 tick = 1 in-game hour. 24 h/day, 7 d/week, 4 weeks/month (28 days), 12 months/year (336-day
year). Agents decide weekly on their own day offset (0-6). Speed-up = more days per frame; never
change tick semantics.

## Workflow

- Plan first: list files and tests, flag disagreements with the design, wait for approval.
- Tests first: invariants, determinism and replay equality for every system, then the code.
- One milestone per branch; do not start the next milestone's work.
- Before claiming done run, and report the real output of:
  `cargo fmt --all --check`, `cargo test --workspace --locked --release`, and
  `cargo run --release -p strata-sim --bin strata-report -- --years 100 --houses --demography --careers
  --trade --state --justice --rumors --unrest --polity --council --rebellion --diplomacy --migration
  --funerals --floods --spoilage --economy --series` (the systems the game enables, `CampaignOptions::GAME`).
  If you touched the art line also run `cargo strata arte validate`. For wasm:
  `rustup target add wasm32-unknown-unknown` then
  `cargo check -p strata-sim --target wasm32-unknown-unknown`.
- Never edit a pinned hash/vector (TypeScript parity tests, replay fixtures) to make it pass without
  stating why the behavior change is intended: what changed, why, in `docs/PROGRESS.md` and the commit.
- Never skip, loosen or delete a failing test to get green. Fix the cause.
- Whenever you create or modify an era rule bundle (`data/era_rules/*.json`) or the schema, run
  `node scripts/validate_rules.mjs <file>` and fix every gate error until it exits `0`; never loosen a gate to pass. If you
  changed the data the registries come from, run `node scripts/extract_registries.mjs` first. Build
  `cargo build --release -p strata-sim` first so gate 4 runs the real sim. Changing the embedded bundle changes its
  fingerprint: saves made with the old one stop loading (on purpose); say so in `docs/PROGRESS.md`.
- Read the `strata-report` output after each milestone; if the history is boring, fix rules before UI.
- Update `docs/PROGRESS.md` at the end of each milestone (built, decisions, open questions, next).

## Style

- Rust stable, no `unsafe`, no `unwrap` on player input or saves (return `Result`/`Err(&'static str)`).
  Small files (< 400 lines where practical). Pure functions where possible.
- Validate at boundaries (saves, commands, CLI args, data files); trust types inside the sim.
- Names follow DESIGN.md terms: agent, cohort, rank, gate, codex, mutator, story. UI text is Spanish.
- `cargo fmt` is part of done; avoid adding clippy warnings (existing ones are not yours to mass-fix).
  Commit messages: imperative, explain why.

## Commands

- `cargo strata --help`; `cargo strata jugar` (the Bevy game), `pruebas`, `web` (Bevy, WebGPU, needs `wasm-bindgen`), `servir`, `windows`,
  `mac`, `arte list|validate|build`
- `cargo test --workspace --locked` (the century campaign test takes about a minute; use `--release`)
- `strata-report`: `cargo run --release -p strata-sim --bin strata-report -- [--seed 42] [--years 100]
  [--founders 1100] [--historical] [--map] [--houses] [--family ID] [--demography]
  [--tree auto|ID] [--stats] [--stories] [--load FILE] [--record FILE]` plus the rule layers, each
  implying the earlier ones where noted: `--careers --trade --state --justice --rumors --unrest
  --polity --council --rebellion --diplomacy --migration --funerals --floods --spoilage --economy`, plus `--series` (monthly economy table),
  `--discoveries` (knowledge, techniques and eras per town), `--era-rules` (embedded bundle), `--era-bundle FILE` (a candidate; not with `--load`/`--record`) and `--era-json`
  (one machine-readable line, also without the layer as a baseline).
- `strata-crisis`: `cargo run --release -p strata-sim --bin strata-crisis -- [--seeds 4] [--first-seed 1] [--years 100]
  [--rules all] [--threads 8] [--json] [--no-repeat]`.
- `strata-audit`: `cargo run --release -p strata-sim --bin strata-audit -- [--seeds 50] [--seed-start 1] [--years 100]
  [--rules all] [--revision N] [--parallel] [--verify-determinism] [--json audit_report.json]` (exit 1 if determinism breaks).
- In the game: `F` linage panel (descent tree, stats), `C` chronicle, `P` census, `S` followed, `G` guide, `O` government, `H` stories.
