# STRATA — rules for Claude Code

Deterministic world + individual-life simulation. Source of truth: `docs/DESIGN.md`
(§15 architecture, §17 roadmap). Challenge the design when it is technically unsound,
but say so in the plan and in `docs/PROGRESS.md`.

## Repo map

- `packages/sim` pure simulation core (`@strata/sim`). Only dependency: `zod`.
- `packages/cli` headless runner. The only package allowed I/O and wall-clock reads.
- `tests/` cross-cutting acceptance tests: determinism, replay, golden, invariants, purity, scale.
- `data/` ALL game content (JSON), never in code. Created from Milestone 2 on (`economy/`, `world/`, `people/`).
- `docs/ART_BIBLE.md` visual direction (pixel x anime/cartoon x editorial). Presentation work (M7+) follows it; the sim must
  never contradict it: every visible state has to come from real simulation state. The logo on the reference boards is
  discarded for now. Concept boards live in `docs/art/references/`.
- `docs/` `DESIGN.md` (bible), `PROGRESS.md` (per-milestone log), `superpowers/` (milestone specs and plans;
  `specs/2026-12-02-strata-expansion-staging.md` is the staged plan toward the playable demo).
  Unit tests live next to the code as `*.test.ts`.
- Art line (separate toolchain, Python 3 + Pillow; excluded from ESLint and Prettier):
  - `tools/art-pipeline/` procedural pixel-art generator, validator and packer (`ART_PIPELINE_HANDOFF.md`).
  - `data/art/` palette, character layers and recipes. Validated by the Python pipeline, not Zod; never read by `packages/sim`.
  - `assets/raw_generated/` and `assets/packed/` are pipeline output (regenerate, do not hand-edit);
    `assets/hand_refined/<asset-id>.png` overrides generated art and is never written by the pipeline.
  - `tools/viewer-3d/` zero-build Three.js HD-2D viewer reading `assets/packed/` (contracts: ART_BIBLE §21).
  - `tests/art/test_pipeline.py` (pipeline rules) and `tools/viewer-3d/check/smoke.cjs` (headless viewer checks).
    The sim never imports art code. The bridge between them is the planned view-export (staging plan, step D).

## Architecture: hard rules (do not violate)

1. `packages/sim` is pure: no DOM, `Date`, `performance`, `Math.random`, timers, `process`,
   `node:*` imports, or I/O. ESLint + `tests/purity` enforce this. Time comes from the sim clock,
   wall-clock elapsed time is passed IN by the host (see `TimeController`).
2. All randomness comes from named streams split from the world seed (`kernel/rng`). A stream's
   state is a pure function of `(seed, name)`; one stream per system/purpose. Never share a stream
   across unrelated systems; adding a stream must not change any other stream's rolls.
3. Money is integer minor units (safe integers, assert `Number.isSafeInteger`). Every transfer goes
   through the kernel ledger (`ledgerOf(...).post/mint/burn`); the conservation invariant
   (`sum(wallets) = created - destroyed`) runs in `World.assertConsistent`. Never despawn a funded account: `sweep` it first.
4. Component data lives in typed-array structure-of-arrays stores. No per-agent class instances or
   object graphs in hot paths. Entity ids carry a generation; always go through the allocator.
5. Systems run in a fixed order declared in the pipeline; each declares `reads`/`writes`
   and receives only those stores. No hidden state in system closures: all state lives in stores,
   resources or RNG streams so snapshots are complete.
6. Every significant state change emits an event with `causes: EventId[]` (or a cause label).
7. Player/system inputs are timestamped commands in the command log. seed + commands = full replay.
8. Content (traits, goods, careers, laws, mutators, text) lives in `/data` and is validated by Zod
   schemas at load. Write the schema before the data file.
9. Floating point: only `+ - * /`, `Math.sqrt`, `Math.fround`, `Math.imul`, `Math.floor/ceil/trunc/abs/min/max`
   (IEEE-exact). NO `sin cos tan exp log pow hypot cbrt` etc. (engines differ: V8 vs WebKit).
   Use fixed-point/table code of our own. Fixed operation order. NaN/Infinity must never enter state.
10. No iteration over unordered collections without sorting ids; `.sort()` always takes a comparator;
    no `for...in`. Store iteration is ascending entity index.
11. Snapshots are little-endian binary with a schema/pipeline signature. Changing the format or the
    pipeline order is a deliberate, versioned change (bump the version, explain in PROGRESS.md).

## Time model

1 tick = 1 in-game hour. Calendar: 24 h/day, 7 d/week, 4 weeks/month, 12 months/year (336-day year);
cadences nest hour ⊂ day ⊂ week ⊂ month ⊂ year. Agents decide on their own `dayOffset` (0-6).
Speed-up / time skip = run more ticks per host frame or `advance*` helpers; never change tick semantics.

## Workflow

- Plan first: list files and tests, flag disagreements with the design, wait for approval.
- Tests first: invariants + determinism (+ property tests) for every system, then the code.
- One milestone per branch; do not start the next milestone's work.
- Before claiming done run: `pnpm check` (typecheck + lint + tests) AND
  `pnpm sim --seed 42 --ticks 10000`, and report the real output. If you touched the art line, also run
  `python3 tests/art/test_pipeline.py` and `python3 tools/art-pipeline/pipeline.py validate --root .`.
- Never edit a golden test/hash to make it pass without stating why the change in behavior is intended
  (what changed, why, in PROGRESS.md and the commit message).
- Never skip, loosen or delete a failing test to get green. Fix the cause.
- Read the CLI chronicle after each milestone; if the history is boring fix rules before adding UI.
- Update `docs/PROGRESS.md` at the end of each milestone (built, decisions, open questions, next step).

## Style

- TypeScript strict, no `any`, no `@ts-ignore`. Small files (< 400 lines). Pure functions where possible.
- Validate at boundaries (Zod for config, commands, CLI args, data); trust types inside the kernel.
- Names follow DESIGN.md terms: agent, cohort, rank, gate, codex, mutator, story.
- Prettier (`pnpm format`) and ESLint are part of done. Commit messages: imperative, explain why.

## Commands

- `pnpm check` typecheck + lint + all tests - `pnpm test` / `pnpm test:watch`
- `pnpm sim --seed 42 --ticks 10000` (also `--days N`, `--years N`)
- `pnpm sim --seed 42 --years 100 --world economy [--shock 3:500:336]` (M2 economy; shock = year:harvest-permille:days)
- `pnpm sim --seed 42 --years 200 --world world --map --chronicle [--shock ...]` (M3 world: map, towns, 200-year chronicle)
- `pnpm sim --seed 42 --years 200 --world life --chronicle` (M4 life: agents with personality, needs, utility AI, opinions; also `--map`)
- `pnpm sim --seed 42 --years 100 --world lineage --demography --houses --tree auto --chronicle` (M5 lineage: birth, ageing, marriage, sickness, death, inheritance, houses; `--demography` life-table report, `--houses` top houses, `--tree auto|<lineage id>` ASCII descent tree, also `--map`)
- `pnpm demo` build and serve the browser demo on :8080 (see docs/DEMO.md); `pnpm demo:typecheck`
- Art: `python3 tools/art-pipeline/pipeline.py build --root .` (generate + validate + pack), `python3 tests/art/test_pipeline.py`,
  viewer: `python3 -m http.server 8000` from the repo root, open `/tools/viewer-3d/`;
  smoke: `NODE_PATH=$(npm root -g) node tools/viewer-3d/check/smoke.cjs` (needs Playwright).
