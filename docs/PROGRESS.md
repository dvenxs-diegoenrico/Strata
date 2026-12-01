# STRATA — progress log

## Milestone 1: Kernel — DONE

Done-when (DESIGN §17.1): _same seed -> same state hash after 10,000 ticks._ Met.

### What was built

Monorepo (pnpm workspaces): `packages/sim` (pure core, only dep `zod`), `packages/cli`, `tests/`.
Tooling: TypeScript 5.9 strict (+ `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes`), Vitest 5, fast-check 4,
Zod 4, ESLint 10 (typescript-eslint strict-type-checked) with sim purity rules, Prettier. `pnpm check` = typecheck + lint + tests.

Kernel (`packages/sim/src/kernel`):

- **hash** — 64-bit, two 32-bit murmur-style lanes, integer-only. Pinned vectors in `hash.test.ts`.
- **rng** — xoshiro128** seeded via SplitMix32. Stream state = f(seed, name) only, so adding/reordering streams
  cannot change existing ones. Seeds: any non-negative safe integer (53 bits).
- **entity** — id = generation*2^24 + index (safe integer); FIFO slot reuse; fixed capacity.
- **store** — SoA typed-array columns, direct-indexed by entity index + presence bitset; ascending-index iteration;
  slots zeroed on removal; per-slot generation rejects stale ids; structural change during iteration throws;
  `ResourceStore` for world singletons.
- **clock** — 1 tick = 1 in-game hour; 24h/7d/4w/12m = 336-day year, all cadences nest; `cadenceFlags`,
  `isAgentDay(tick, dayOffset)` for staggered decisions (§15.9); `TimeController` (host-side speed/time-skip,
  pure: host passes elapsed ms; presets paused/normal(1 day/s)/fast/faster/ultra(1 year/s); per-frame cap).
- **events** — id (from 1), tick, type, actors, causes[], flat payload, `importance` u8 (reserved), label; running
  chain hash; no re-entrant subscribers (cursor reads via `since(pos)`).
- **commands** — timestamped, tick-ordered `CommandLog`, Zod-validated at submit and at parse; canonical JSON.
  Applied after clock advance, before systems; every command emits `command.issued` (+ `command.rejected` on failure).
- **snapshot** — little-endian binary: magic, version, schema signature, pipeline signature, body, checksum trailer.
  **State hash = hash of the exact body bytes a snapshot restores** (one source of truth, cannot diverge).
- **pipeline** — fixed declared order; systems declare `reads/writes/streams/mayChangeEntities` and only receive
  those handles; `verify` mode hashes everything undeclared around each system and fails on any write.
- **Simulation** — `create / step / advanceTicks|Days|Years|Until / submit / saveSnapshot / loadSnapshot / replay / stateHash`.
- **demo** — `demo.counter` (hourly) and `demo.walker` (daily, staggered, cause-chained events), plus
  `walker.spawn` / `walker.despawn` commands (exercise ids, generations, rejection, replay).

### Evidence (run on this branch)

- `pnpm check`: typecheck clean, lint clean, **107 tests / 25 files passing**.
- `pnpm sim --seed 42 --ticks 10000` ×3 -> `hash: b255e6b5b79cd58e` every time (~18-25 ms, 3,875 events).
- Acceptance: determinism (3 runs; stepping vs bulk; snapshot->load->continue at random split points incl. original
  continuing), replay (live == replay from JSON log == snapshot+log tail), RNG independence (unit + world level),
  model-based property tests for stores and allocator, 20,000-agent scale test, purity tests, golden hash.
- Speed check: `pnpm sim --seed 42 --years 100 --walkers 2000` -> 806,400 ticks in ~5.7 s (9.6M events).

### Decisions (and deviations from DESIGN.md)

1. **Tick = 1 hour; fixed 336-day calendar** (§15 left it undefined). Constants, not config: changing them breaks saves/replays.
2. **xoshiro128\*\*** over PCG32 (no 64-bit multiply / BigInt needed in JS).
3. **Transcendental `Math` banned in sim** (lint + CLAUDE.md rule 9). §15.6's "fixed operation order" is not enough: sin/exp/log/pow
   differ between V8 (Node, Chromium) and JavaScriptCore (Tauri on macOS/Linux WebKit). Use fixed-point/tables.
4. **Persistence story clarified**: snapshot = authoritative state; command log = replay; event log = derived/optional. Snapshot
   stores only the event id counter + chain hash. Causes are validated as "earlier id", not "still in the log" (M10 compaction).
5. **Fixed entity capacity** (config, default 65,536, max 2^24): no growth avoids stale column references. Revisit in M12.
6. **Stores are direct-indexed + bitset** rather than sparse sets: canonical ascending order independent of history.
   Cost: every column is allocated at capacity. Fine at 20k; reconsider for very sparse components.
7. Seeds are up to 53-bit integers; string seeds should be hashed to that range at the UI/CLI edge.
8. `--ticks` is the primary CLI option (`--days`/`--years` added as aliases for time skip); `--years` in DESIGN §17.4 now works.
9. Compression of snapshots (§15.7) is intentionally outside the pure sim (CLI/host, later).

### Open questions

- Event log retention/compaction and "event log since snapshot" persistence format (M10): in-memory array of objects for now;
  the CLI runs with `keepEventLog: false`. Chain hashing costs ~1 µs/event; revisit if events/tick grows.
- Money representation for M2 ledger: recommend safe integers in Float64 columns with `Number.isSafeInteger` assertions.
- Cross-engine determinism is only _tested_ on Node/V8. Add a JavaScriptCore/WebKit run (Playwright webkit) of the golden hash before M7.
- `golden/m1.golden.json` is recorded from this implementation (no external reference exists for a custom hash/format).
- CI: `.github/workflows/ci.yml` runs `pnpm check` + the CLI golden-hash smoke on push/PR (not yet run on GitHub; verify on first push).
- Should `data/` hold the calendar defaults? Current answer: no (engine constants).

### Recommended first step for Milestone 2 (Ledger + households + food)

1. Plan: files + tests; flag design issues. Keep the ledger invariant first: write the **money-conservation invariant test**
   (`total = created - destroyed`, checked every tick in verify mode, 500-year run) before any code.
2. Add `packages/sim/src/kernel/ledger` (`ledger.post()` double-entry, integer minor units, accounts as an SoA store) and make
   `World.assertConsistent` call the ledger invariant.
3. Create `data/` with `goods.json` + a Zod schema first (§17.3 item 5), and a loader in `packages/sim/src/data`
   that takes already-parsed JSON (the CLI does the file I/O, sim stays pure).
4. Add a nightly long determinism run (e.g. 200 simulated years) to the CI workflow.
