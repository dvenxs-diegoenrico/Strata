# STRATA — progress log

## Fundación de Puerto, primeras obras y relieve 2D

- Antes del primer día se elige dónde fundar Puerto en la isla principal.
  El territorio y la protección contra la sequía se calculan desde la
  ubicación elegida. Los otros cuatro pueblos conservan su fundación automática.
- Las campañas con Puerto fundado permiten colocar un huerto cerca de
  agua dulce y una pesquería junto a agua con peces. La casilla determina
  el bono de producción. Una cuadrilla ocupa el 25 % del trabajo productivo
  durante los 7 días del huerto o los 5 de la pesquería.
- La vista previa y el mapa 2D dibujan crestas continuas a partir de la
  elevación de los hexágonos. El sombreado usa seis tonos de luz sobre la
  roca del atlas y se dibuja en una cuadrícula de píxeles fija al mapa. El
  relieve 3D permite fundar y colocar obras en las mismas casillas.
- El formato de repetición 13 registra fundación y obras. La finalización
  de cada obra apunta a su orden de inicio en la crónica.

## Protección del agua e inspector de desarrollo

- Un pueblo sobre un río o en un hexágono contiguo queda protegido contra
  la sequía natural y el decreto de retener lluvias. Los lagos vecinos
  amortiguan la pérdida de cosecha y ralentizan el vaciado del pozo.
- El inspector **Debug · F8** expone la lluvia bruta, el rendimiento
  efectivo, la distancia al agua y los recursos y producción de pueblos y
  casillas. La versión de escritorio copia el estado inspeccionado como JSON.
- El formato de repetición 12 activa la protección. Una campaña de las
  versiones 1–11 reproduce las reglas con las que fue grabada.

## Terreno por semilla con el arte original

- La vista previa resume los biomas por color. El juego 2D usa la misma
  geometría de hexágonos y dibuja el relieve, los campos y el agua animada
  con el atlas original. Las texturas y sprites fuente se reutilizan.
- Los edificios y caminos de los pueblos se colocan en terrenos de su
  territorio. Las fichas de Lugares abren el panorama de su posición
  cuando tiene una ubicación válida. Los habitantes, envíos y rutas se
  mantienen sobre el terreno generado, tanto en 2D como en relieve.

## Climas, agua dulce y pesca

- La semilla combina la geografía con cinco climas. Las planicies tienen
  grandes extensiones de cultivo y los mundos áridos están dominados por
  desierto. El desierto aporta potencial de sal y aprovecha el agua para
  cultivar cerca de ríos y lagos.
- Las cuencas siguen el relieve hasta la costa. Las casillas de tierra a
  cuatro hexágonos o menos de un río o lago tienen un bono de rendimiento
  decreciente. El agua salada crea zonas de pesca sin regar los cultivos.
- Los pueblos dedican parte de su trabajo a pescar si su territorio alcanza
  zonas de agua. Los hogares reciben la pesca del día como alimento local.
  La pesca queda separada del comercio y la reserva de grano.
- La vista previa muestra las cuencas y el potencial de cada casilla.
  Abasto muestra el bono de agua dulce y cuánto pescado se capturó y sirvió.
  Los materiales siguen representados como potencial territorial.
- El formato de repetición 11 activa las nuevas cuencas y la pesca. El
  generador y la economía de las versiones 1–10 se conservan al cargar.

## Mapas grandes y variantes geográficas

- Las campañas nuevas usan 128 × 128 hexágonos. La semilla elige entre una
  isla dominante con penínsulas, islas gemelas, una cadena insular y un
  archipiélago disperso. El relieve, la orientación, los islotes y el clima
  varían dentro de cada distribución.
- Las plantillas geográficas están en `data/world/geography.json`. Los cinco
  pueblos conservan sus conexiones de comercio y se sitúan más separados en
  el terreno ampliado.
- El menú muestra el tipo de mapa y una vista previa más grande. La cámara
  del relieve adapta el encuadre y los límites de desplazamiento a la partida.
- Las campañas nuevas usan la versión 10 de repetición. Las partidas de la
  versión 9 recuperan su archipiélago de 64 × 64 con sus reglas originales.

## Generador de archipiélagos

- La versión 9 genera un mundo de 64 × 64 hexágonos, con una isla
  principal y entre cinco y ocho islas pequeñas. La semilla determina el
  relieve, el clima, los biomas y la ubicación de los cinco pueblos.
- El menú propone una semilla al azar para cada partida y deja editarla o
  volver a sortearla. La vista previa muestra las casillas. La campaña abre
  el mismo terreno en relieve, con rutas marítimas trazadas sobre el agua.
- Cada bioma define su potencial de madera, piedra y metal en los datos del
  terreno. La fertilidad y el rendimiento alimentario de las casillas de un
  pueblo ajustan sus cosechas. **Abasto** indica ese ajuste y el potencial
  territorial. Queda pendiente la extracción y el comercio de esos recursos.
- El formato de repetición v9 fija el generador y la cosecha de las nuevas
  campañas. Las versiones 1–8 conservan sus reglas y los vectores de terreno
  originales siguen pasando.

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

---

## Milestone 2: Ledger + households + food — DONE

Done-when (DESIGN §17.1): _money invariant holds 500 years; population stable on default seed._ Met.

### What was built

- **Kernel ledger** (`kernel/ledger`): wallet store + `created/destroyed/postings` resource; `post / tryPost / sweep / mint / burn`
  (integer minor units, atomic, overdraft-safe, `mint/burn` emit events with causes). Conservation invariant
  `sum(wallets) = created - destroyed` (and every balance a non-negative safe integer) runs inside `World.assertConsistent`
  via a new generic `WorldSchema.invariants` hook. Despawning a funded account is detected as a violation.
- **Data + Zod** (`/data/economy/goods.json`, `economy.json`; schemas in `sim/src/economy/dataSchemas.ts`): strict objects, cross-checks
  (staple edible, price/stock thresholds coherent, starvation slower than 1 day). The sim only parses JSON handed to it; CLI/tests read files.
- **Economy** (`sim/src/economy`): one farm firm, 50 households x 4 people sharing a budget, one grain market. Daily order:
  `production -> wages -> market -> hunger`; weekly `prices`. Saturating production (diminishing returns => finite carrying capacity),
  spoilage, wages = firm cash above a reserve, rotating service order (fair rationing), sticky +/-8% price quotes with a cost floor and
  trend awareness, gradual starvation with recovery, estates swept to a treasury. `economy.setHarvest` command = famine lever.
- **CLI**: `--world economy`, `--shock year:permille:days`, `--data dir`. File I/O stays in the CLI.

### Evidence

- `pnpm check`: typecheck + lint clean, **141 tests / 30 files** passing.
- `pnpm sim --seed 42 --years 500 --world economy`: 4,032,000 ticks in ~7.6 s; population 200 (starved 0), money 24,000 conserved, price 5.
- Tests: 500-year run asserting after **every month** (`assertConsistent`, population, money); property test (mint/post/burn/sweep) of conservation;
  verify mode (undeclared writes) over 2 years; determinism + snapshot-mid-famine + JSON replay; bad season (price 5->9, nobody dies, recovers);
  lost year (price 5->73, 97 starve, money conserved, cause chain `person.hungry -> person.starved`, price returns to 5);
  golden `m2.golden.json` (seed 42, 100 y, lost year): `314c48c6854318a1`.

### Problems found in my own first model (fixed, and why)

The first version passed its tests but the numbers were wrong, so I inspected trajectories instead of trusting green:

1. Price collapsed to 1 forever (permanent overcapacity, farm never planted less) -> added `minPrice` (cost floor) and the farm
   now stops planting at `highStockDays` of stock.
2. A 70% harvest failure killed 95% of people in a month (4 unfed days = death, all-or-nothing rations) -> starvation is gradual
   (`perDayUnfed 5`, `recoverPerDayFed 10`, die at 100).
3. The default world itself starved 50 people: the granary started at 3 days of grain, below the "scarce" band, so the price rose
   until households could not afford it (fixed money supply + wage payout lag). -> start inside the band; `payoutDivisor 3`.
4. Price stuck at its famine peak forever (stock sat exactly at the target = "hold"), and kept rising while the granary was already refilling.
   -> glut is `>= target` judged on stock _at market open_; scarce-but-refilling holds (`lastReviewStock`).
   Shock test magnitudes were chosen from the physics (a 50% harvest year is survivable only for ~65 of 200 people), not tuned to pass.

### Decisions

- Production uses only `+ - * / floor`; no RNG yet in the economy (so the seed currently affects the hash but not macro outcomes).
- Wallet balances are f64 columns holding integers (asserted safe); a ledger journal is deliberately not kept (postings counter only).
- `World.despawn` does not move money; callers must `sweep` first (invariant enforces it).

### Known limitations / open questions

- **Treasury hoards**: estates go to a treasury that never spends (no taxes/state until M9; §16 #1 wants state recycling), so a famine
  permanently removes ~10% of money from circulation. Revisit with taxes (M9) or an earlier inheritance rule (M5).
- **Money-constrained famine**: the firm accumulates cash and pays out only 1/3 of its excess per day, so above a price of roughly 35
  households cannot afford food that is physically in stock. Realistic emergent deflation, but a candidate for banks/credit (§7.3-7.4).
- Only one firm/market/good; no unemployment, children, aging, births (M5) or towns/maps (M3). Population is "stable" because nothing can be born.
- Production function: at harvest <= ~30% no population is sustainable (marginal output < 1 grain/worker); intended carrying-capacity behaviour.
- Rationing order rotates daily by household index (fair on average, not random); revisit when agents have needs/priorities (M4).

### Recommended first step for Milestone 3 (map gen + tiles + seasons + one market per town)

Write the tests first for: (1) a seeded map generator that is a pure function of the seed (same seed -> same tile arrays; hash pinned),
(2) seasons as a calendar function (quarters of the 336-day year) feeding the harvest factor (replace the global `harvestPermille` by tile yields),
(3) the §15.9 price test: daily moves < +/-15% in normal years while a forced 50% harvest loss still multiplies prices over weeks.
Use fixed-point/table noise (no `Math.sin`), keep the grain firm as "a farm on tiles", and generalise the single market into a per-town
market entity (the M2 market system already loops households, so make it loop towns).

---

## Milestone 3: Map + tiles + seasons + one market per town — DONE

Done-when (DESIGN §17.1): _CLI prints a 200-year chronicle with harvests, famines, price swings; daily price moves stay under +/-15%
in normal years while a forced bad harvest still spikes prices (§15.9)._ Met.

### What was built

- **Kernel `GridStore`** (`defineGrid`): dense fixed-size typed-array grids for map tiles, wired into `World`, pipeline access control
  (`ctx.grid`, `verify` mode fingerprints them) and snapshots. The grid section is written only by worlds that declare grids, so the
  M1/M2 snapshot bytes and golden hashes are unchanged.
- **Map generation** (`sim/src/world`): pure function of the seed. Integer value noise (`noise.ts`, no `Math.sin`), hex "odd-r" geometry
  (`hex.ts`), island falloff, **sea level by histogram quantile** (land fraction is controlled), temperature (latitude + lapse), rainfall,
  data-driven biome rules (`data/world/terrain.json`, first match wins, mandatory catch-all), fertility, greedy town siting by claimable
  land with minimum spacing, nearest-town tile claiming. Town names = a seeded shuffle of prefix x suffix (distinct, no state).
- **Seasons, weather, climate** (`climate.ts`): four seasons of three months; configurable harvest window; yearly per-town weather
  (three-draw bell curve + late frost); ENSO-like triangle-wave rain cycle of 3-7 years that scales all towns' yields (famines cluster).
- **World simulation**: each town is a farm cooperative + market (wallet, grain inventory, posted price). Systems in fixed order:
  `climate(month) -> weather(year) -> census -> production -> wages -> market -> hunger (day) -> prices(week)`. Grain is produced only in
  the harvest window; population follows land carrying capacity; spoilage is in ppm (grain ~0.03%/day).
- **Pricing relative to the harvest cycle**: scarce/glut thresholds are "days of stock vs (days until next harvest + safety margin)";
  sticky +/-8% quotes, cost floor, trend-aware (no hiking while the granary refills).
- **Granary rationing + fair sharing**: while stock cannot last until harvest each household may buy only its share of
  stock/(demand x wait); inside a household the unfed rotate daily. Starvation needs sustained < ~50% rations.
- **Chronicle** (`chronicle.ts`) from the causal event log (`weather.year -> harvest.result -> market.price_spike`,
  `person.hungry -> person.starved`) and a text **map** (`render.ts`, glyphs from data). CLI: `--world world --map --chronicle`.
- **Data**: `data/world/{goods,terrain,world,names}.json`, Zod-validated with cross-checks (granary must hold highSafety + the longest wait,
  `minPrice * stepPercent >= 100` so a 1-coin step never exceeds the percent step, spacing >= 2*radius+1, unique biome glyphs, ...).
- **Art bible** saved as `docs/ART_BIBLE.md` with the reference boards in `docs/art/references/` (logo discarded for now).

### Evidence

- `pnpm check`: typecheck + lint clean; all suites green (see the final run in the commit message).
- Acceptance (`tests/world`): data validates; real terrain gives >= 5 biomes and 5 towns on 12 seeds; grid equals the generated map; grain
  only rises inside the harvest window; **daily price moves <= 15% in every town for 200 years**; **a forced 50% harvest multiplies
  prices >= 3x in most towns within 40 weeks**; frost rate matches config; every harvest result is caused by a weather event; every
  starvation by a hunger event; ENSO bounded and 3-7-year cycles; money conserved monthly for 200 years; `verify` mode for 3 years;
  snapshot-mid-bad-harvest -> load -> continue == straight run == replay from JSON log; chronicle deterministic and mentions towns/frosts/price climbs.
- `pnpm sim --seed 42 --years 200 --world world --map --chronicle`: ~19 s with the event log; 1 famine in 200 years (94 starved in one
  town), 33 late frosts, 71 price spikes. Golden `m3.golden.json` (seed 42, 100 y, lost year 3): `4119cfb4841231d5`.

### Problems found in my own first model (fixed in the model, not the tests)

1. Every town hit the same granary cap each year (capacity far above need; same population everywhere), so even a 50% harvest never
   caused scarcity. -> population follows `landPoints` (carrying capacity), granary ~1 year, surplus ~+10-15%.
2. A 1-coin minimum step was a 20% move at price 5 (broke the +/-15% property). -> coarser price scale + schema rule.
3. No rationing: towns sold at full rate until the granary emptied, then a single late frost wiped out a 224-person town. -> granary rationing.
4. Within a household the first person (by index) was always fed and the last always starved. -> rotating shares.
5. My seasonality test read the wrong entity (`idAt(0)` is the treasury). Test bug, fixed.
6. The grid section initially changed every world's snapshot bytes (caught by the M1/M2 goldens) -> conditional section.
   Hunger in this world recovers at the same rate it accrues (`recoverPerDayFed 5`), so ~half rations are sustainable and less is lethal.

### Decisions

- Square-array storage with hex neighbour math (offset coordinates), as DESIGN calls for a hex map. Rivers, wind-driven rainfall, plates and
  disasters from §3.1/§3.5 are deliberately deferred (M3 only needs elevation/climate/biome/fertility).
- The M2 `economy` world is kept as-is (legacy, own goldens). The world has its own goods file and its own market/hunger systems, so a
  small amount of logic is duplicated. **Tech debt:** retire or fold the M2 world into the world definition once M4+ no longer needs it.
- Per-town markets are isolated (no trade/arbitrage yet); prices differ by local harvest only.
- `maxEntities` is part of the hashed state; the CLI and tests both use 4096 for the world.

### Known limitations / open questions

- Towns never grow or recover (no births until M5) and a famine permanently shrinks one; the treasury never spends (taxes in M9).
- A town's firm accumulates cash and pays out 1/3 of its excess a day; at high prices households can still be priced out.
- The 200-year acceptance suite shares one run but still takes ~1.5 min; the golden/CLI smoke in CI covers regressions cheaply.
- `Math.floor`-based integer noise/yield math is deterministic, but cross-engine (WebKit) runs are still untested (see M1 note).

### Art direction input (docs/ART_BIBLE.md) and what it implies for the sim

The simulation must be able to _explain_ what the art shows. Already true: causal event chains (chronicle), seasonal/crop stages (harvest
window and granary stock), per-town state (prices, rations, hunger). Needed by later milestones: stable per-person **appearance genes**
inherited from parents (M5), explicit **era/stage** and **culture/biome tags** on towns and buildings, building **footprint/condition/
occupancy/production state** (M3+ buildings), a **notification level** on events (whisper/nudge/knock/alarm), and an event **category** for
the symbol system. None of these should be invented by the renderer.

### Recommended first step for Milestone 4 (agent mind v1)

Tests first: (1) a decision candidate index (verbs indexed by place/role/need) that never scores more than 20 candidates (§15.9),
(2) staggered decisions on `isAgentDay`, (3) a 200-seed variance check that personalities make behaviour differ, (4) opinions as a
sparse store with deterministic iteration. Start from the existing `person` store (`hunger`, `employed`) and add needs/personality columns
via a Zod-validated `data/people/*.json`; keep the daily systems' declared reads/writes strict so verify mode keeps proving purity.

## Milestone 4: Agent mind v1 — DONE

Done-when (DESIGN §17.1): _200-seed test shows varied behavior (variance check passes); no decision scores more than 20 candidate
actions (§15.9)._ Met.

### What was built

- **`life` world** (`pnpm sim --world life`): the M3 world plus a mind for every person. It is a separate definition that reuses the M3
  systems and `initWorld`, so the M3 world, snapshot bytes and golden (`4119cfb4841231d5`) are unchanged.
- **Two stores on the person entity**: `mind` (who they are: dayOffset, Big Five + risk appetite + time preference, 10 values, up to 3
  quirks) and `psyche` (how they are: needs energy/social/comfort/meaning, mood, last verb, 8 opinion slots). Hunger stays on `person`.
- **Content in `data/people/`** (Zod-validated, cross-checked): `mind.json` (need decay, scoring constants, genesis, opinion rules),
  `verbs.json` (10 verbs: work, thrift, rest, loaf, socialize, help, spend, pray, study, quarrel), `quirks.json` (11 quirks incl. a
  blind spot). Verbs are compiled at load to dense typed arrays; kinds are `plain | bond | gift | purchase`.
- **Verb index** (`verbIndex.ts`): verbs are indexed by key (`need:*`, `place:town`, `role:villager`). A decision gathers candidates
  from the agent's active keys, most urgent need first, capped at `maxCandidates` (<= 20, schema-enforced).
- **Utility AI** (`utility.ts`): integer scoring = base + mood pull + need relief x urgency + values + trait fit (centred on 50) - risk x
  (1 - risk appetite) + habit + quirk bias + seeded noise (so twins differ). A blind-spot quirk picks the runner-up. No floats in state.
- **Staggered decisions**: each person decides once a week on their own `dayOffset` (`isAgentDay`), ~1/7 of people per day. The week's
  verb sets `employed` (feeds census -> production -> wages), applies need deltas, moves opinions, and (gift/purchase) transfers coins
  through the ledger with a reserve floor. Decisions run before the census.
- **Opinions**: a flat 8-slot table per person (id + value -100..100). Updates are keyed by id; a full table evicts the weakest feeling
  (lowest slot on ties); weekly fade toward 0 and forgetting of the dead. Listing is sorted by id. Targets favour people already known
  (`acquaintancePermille`) so friendships can actually build. Crossing +50 / -50 emits `mind.friendship` / `mind.rivalry`; gifts emit
  `mind.gift` (and cause the bond events).
- **Chronicle** gets a yearly "social life" line; the CLI prints decisions, max candidates, mood, working share, gifts/friendships/
  rivalries and the verb mix.

### Evidence

- `pnpm check`: typecheck + lint clean; 44 files / 218 tests green (see the final run in the commit message).
- Acceptance (`tests/mind`): over **200 seeds x 40 people** the choice entropy is > 1.8 bits, >= 8 of 10 verbs are used, no verb exceeds
  45% and nearly every seed gets its own mix (> 190 distinct); diligent people work more than idle ones, agreeable people help more,
  extraverts socialise more, quirks (pious, scholar) bend choices, and the blind spot never picks the best verb. In the world: max
  candidates <= 20, every person decides exactly once a week with ~1/7 per day, friendships form and opinions stay bounded/sorted.
  Determinism: same seed same hash, `verify` mode for a year, snapshot mid-run == straight run, replay (with a lost harvest) == straight
  run, money conserved for 30 years. Unit tests: data schema rejections, the 120-verb catalog never yields more than the cap
  (property), opinion table invariants (property).
- `pnpm sim --seed 42 --years 200 --world life --chronicle`: ~74 s; 1003 people, 109 starved in 200 years (one early dip plus the M3
  style local famine), ~2,300 gifts and ~450 friendships a year. Golden `m4.golden.json` (seed 42, 100 y, lost year 3): `e53611a2990eacbd`.

### Problems found in my own first model (fixed in the model, not the tests)

1. Resting won 40% of choices and nobody worked: decay was tuned per day but relief is weekly. Fixed by weekly-scale decay/effects and a
   per-verb `base` (duty) term.
2. No friendships ever formed: with random neighbours the same pair never met twice. Added acquaintance-biased targets.
3. Quarrel and loaf never won, so rivalry never existed. Added a mood term (low mood leans toward conflict and idleness, DESIGN §4.5).
4. Needs sat near zero because weekly relief < weekly decay; rebalanced the data.

### Decisions

- Decisions are weekly "main activity" choices (the T1/T2 cadence of §4.7 collapsed to one tier for now) with one-shot weekly effects.
- Employment is derived from the week's verb (`works` flag). It is the only coupling from mind to economy; money moves only via the ledger.
- Verbs/quirks are content, effects are four generic kinds in code. Adding a verb is a data change unless it needs a new kind.
- The mind stores are not part of the M3 world, so M3 content/goldens are untouched. `initWorld` is now exported and shared.
- `packages/sim/src/mind` joins the lint override that allows `!` on typed-array indexing, like the other sim folders.

### Known limitations / open questions

- **Deferred by agreement (to be applied later, with the milestone that needs them):** skills (later with careers, M6), beliefs and
  rumours (M8), episodic memory, the seasonal deliberation check for big life choices, and **relationships proper (friends, family,
  lovers)** as a typed social web: today opinions are plain numbers with no kinship, romance or household ties (family tree M5,
  romance/attraction M5+). Genes/heritable traits and childhood shaping come with the lifecycle (M5).
- Only ~50% of people are "working" in a given week and `work` itself is chosen rarely (thrift/help/spend/pray also count as working
  weeks). The economy is stable, but the verb data wants a balance pass once careers exist (M6).
- Refused purchases/gifts (a poor household can't afford them) are still counted as a decision and cost the person that week; a
  smarter planner would pick an affordable alternative.
- A 200-year `life` run is ~2x slower than `world` (74 s vs 19 s without the log); acceptable for now, to revisit at LOD (M12).
- Cross-engine (WebKit) determinism of the new integer-only code is untested, like M1-M3.

### Recommended first step for Milestone 5 (lifecycle)

Tests first: births/aging/death curves and inheritance (money through the ledger sweep), a family-tree store (parents, spouse, children
as entity ids), heritable genes feeding `drawMind` (traits partly inherited, per ART_BIBLE appearance genes), and the first relationship
kinds (kin, spouse, friend) layered on the opinion table. Keep the daily systems' declared reads/writes strict so `verify` keeps proving
purity, and give births their own RNG stream.

## Milestone 5: Lifecycle (births, family lines, ageing, death, inheritance, medicine) — DONE

Done-when (DESIGN §17.1): _10-generation family trees render in CLI; demography curves sane._ Met:
`pnpm sim --seed 42 --years 300 --world lineage --demography --houses --tree auto` prints a 15-generation tree:
962 alive from 1112, life expectancy at birth 38.5 y, infant mortality 180 per mille, completed fertility 3.9, deaths
old age 43% / infant 24% / famine 19% / sickness 12% / accident 1% / childbirth 1%, 31 houses alive and 247 extinct.
Run time: 169 s alone before the merge of the two sessions' rules; 303 s for the merged rules while `pnpm check` was
running in parallel, so the 3-minute target needs a clean re-measure.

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

---

## Milestone 2: Ledger + households + food — DONE

Done-when (DESIGN §17.1): _money invariant holds 500 years; population stable on default seed._ Met.

### What was built

- **Kernel ledger** (`kernel/ledger`): wallet store + `created/destroyed/postings` resource; `post / tryPost / sweep / mint / burn`
  (integer minor units, atomic, overdraft-safe, `mint/burn` emit events with causes). Conservation invariant
  `sum(wallets) = created - destroyed` (and every balance a non-negative safe integer) runs inside `World.assertConsistent`
  via a new generic `WorldSchema.invariants` hook. Despawning a funded account is detected as a violation.
- **Data + Zod** (`/data/economy/goods.json`, `economy.json`; schemas in `sim/src/economy/dataSchemas.ts`): strict objects, cross-checks
  (staple edible, price/stock thresholds coherent, starvation slower than 1 day). The sim only parses JSON handed to it; CLI/tests read files.
- **Economy** (`sim/src/economy`): one farm firm, 50 households x 4 people sharing a budget, one grain market. Daily order:
  `production -> wages -> market -> hunger`; weekly `prices`. Saturating production (diminishing returns => finite carrying capacity),
  spoilage, wages = firm cash above a reserve, rotating service order (fair rationing), sticky +/-8% price quotes with a cost floor and
  trend awareness, gradual starvation with recovery, estates swept to a treasury. `economy.setHarvest` command = famine lever.
- **CLI**: `--world economy`, `--shock year:permille:days`, `--data dir`. File I/O stays in the CLI.

### Evidence

- `pnpm check`: typecheck + lint clean, **141 tests / 30 files** passing.
- `pnpm sim --seed 42 --years 500 --world economy`: 4,032,000 ticks in ~7.6 s; population 200 (starved 0), money 24,000 conserved, price 5.
- Tests: 500-year run asserting after **every month** (`assertConsistent`, population, money); property test (mint/post/burn/sweep) of conservation;
  verify mode (undeclared writes) over 2 years; determinism + snapshot-mid-famine + JSON replay; bad season (price 5->9, nobody dies, recovers);
  lost year (price 5->73, 97 starve, money conserved, cause chain `person.hungry -> person.starved`, price returns to 5);
  golden `m2.golden.json` (seed 42, 100 y, lost year): `314c48c6854318a1`.

### Problems found in my own first model (fixed, and why)

The first version passed its tests but the numbers were wrong, so I inspected trajectories instead of trusting green:

1. Price collapsed to 1 forever (permanent overcapacity, farm never planted less) -> added `minPrice` (cost floor) and the farm
   now stops planting at `highStockDays` of stock.
2. A 70% harvest failure killed 95% of people in a month (4 unfed days = death, all-or-nothing rations) -> starvation is gradual
   (`perDayUnfed 5`, `recoverPerDayFed 10`, die at 100).
3. The default world itself starved 50 people: the granary started at 3 days of grain, below the "scarce" band, so the price rose
   until households could not afford it (fixed money supply + wage payout lag). -> start inside the band; `payoutDivisor 3`.
4. Price stuck at its famine peak forever (stock sat exactly at the target = "hold"), and kept rising while the granary was already refilling.
   -> glut is `>= target` judged on stock _at market open_; scarce-but-refilling holds (`lastReviewStock`).
   Shock test magnitudes were chosen from the physics (a 50% harvest year is survivable only for ~65 of 200 people), not tuned to pass.

### Decisions

- Production uses only `+ - * / floor`; no RNG yet in the economy (so the seed currently affects the hash but not macro outcomes).
- Wallet balances are f64 columns holding integers (asserted safe); a ledger journal is deliberately not kept (postings counter only).
- `World.despawn` does not move money; callers must `sweep` first (invariant enforces it).

### Known limitations / open questions

- **Treasury hoards**: estates go to a treasury that never spends (no taxes/state until M9; §16 #1 wants state recycling), so a famine
  permanently removes ~10% of money from circulation. Revisit with taxes (M9) or an earlier inheritance rule (M5).
- **Money-constrained famine**: the firm accumulates cash and pays out only 1/3 of its excess per day, so above a price of roughly 35
  households cannot afford food that is physically in stock. Realistic emergent deflation, but a candidate for banks/credit (§7.3-7.4).
- Only one firm/market/good; no unemployment, children, aging, births (M5) or towns/maps (M3). Population is "stable" because nothing can be born.
- Production function: at harvest <= ~30% no population is sustainable (marginal output < 1 grain/worker); intended carrying-capacity behaviour.
- Rationing order rotates daily by household index (fair on average, not random); revisit when agents have needs/priorities (M4).

### Recommended first step for Milestone 3 (map gen + tiles + seasons + one market per town)

Write the tests first for: (1) a seeded map generator that is a pure function of the seed (same seed -> same tile arrays; hash pinned),
(2) seasons as a calendar function (quarters of the 336-day year) feeding the harvest factor (replace the global `harvestPermille` by tile yields),
(3) the §15.9 price test: daily moves < +/-15% in normal years while a forced 50% harvest loss still multiplies prices over weeks.
Use fixed-point/table noise (no `Math.sin`), keep the grain firm as "a farm on tiles", and generalise the single market into a per-town
market entity (the M2 market system already loops households, so make it loop towns).

---

## Milestone 3: Map + tiles + seasons + one market per town — DONE

Done-when (DESIGN §17.1): _CLI prints a 200-year chronicle with harvests, famines, price swings; daily price moves stay under +/-15%
in normal years while a forced bad harvest still spikes prices (§15.9)._ Met.

### What was built

- **Kernel `GridStore`** (`defineGrid`): dense fixed-size typed-array grids for map tiles, wired into `World`, pipeline access control
  (`ctx.grid`, `verify` mode fingerprints them) and snapshots. The grid section is written only by worlds that declare grids, so the
  M1/M2 snapshot bytes and golden hashes are unchanged.
- **Map generation** (`sim/src/world`): pure function of the seed. Integer value noise (`noise.ts`, no `Math.sin`), hex "odd-r" geometry
  (`hex.ts`), island falloff, **sea level by histogram quantile** (land fraction is controlled), temperature (latitude + lapse), rainfall,
  data-driven biome rules (`data/world/terrain.json`, first match wins, mandatory catch-all), fertility, greedy town siting by claimable
  land with minimum spacing, nearest-town tile claiming. Town names = a seeded shuffle of prefix x suffix (distinct, no state).
- **Seasons, weather, climate** (`climate.ts`): four seasons of three months; configurable harvest window; yearly per-town weather
  (three-draw bell curve + late frost); ENSO-like triangle-wave rain cycle of 3-7 years that scales all towns' yields (famines cluster).
- **World simulation**: each town is a farm cooperative + market (wallet, grain inventory, posted price). Systems in fixed order:
  `climate(month) -> weather(year) -> census -> production -> wages -> market -> hunger (day) -> prices(week)`. Grain is produced only in
  the harvest window; population follows land carrying capacity; spoilage is in ppm (grain ~0.03%/day).
- **Pricing relative to the harvest cycle**: scarce/glut thresholds are "days of stock vs (days until next harvest + safety margin)";
  sticky +/-8% quotes, cost floor, trend-aware (no hiking while the granary refills).
- **Granary rationing + fair sharing**: while stock cannot last until harvest each household may buy only its share of
  stock/(demand x wait); inside a household the unfed rotate daily. Starvation needs sustained < ~50% rations.
- **Chronicle** (`chronicle.ts`) from the causal event log (`weather.year -> harvest.result -> market.price_spike`,
  `person.hungry -> person.starved`) and a text **map** (`render.ts`, glyphs from data). CLI: `--world world --map --chronicle`.
- **Data**: `data/world/{goods,terrain,world,names}.json`, Zod-validated with cross-checks (granary must hold highSafety + the longest wait,
  `minPrice * stepPercent >= 100` so a 1-coin step never exceeds the percent step, spacing >= 2*radius+1, unique biome glyphs, ...).
- **Art bible** saved as `docs/ART_BIBLE.md` with the reference boards in `docs/art/references/` (logo discarded for now).

### Evidence

- `pnpm check`: typecheck + lint clean; all suites green (see the final run in the commit message).
- Acceptance (`tests/world`): data validates; real terrain gives >= 5 biomes and 5 towns on 12 seeds; grid equals the generated map; grain
  only rises inside the harvest window; **daily price moves <= 15% in every town for 200 years**; **a forced 50% harvest multiplies
  prices >= 3x in most towns within 40 weeks**; frost rate matches config; every harvest result is caused by a weather event; every
  starvation by a hunger event; ENSO bounded and 3-7-year cycles; money conserved monthly for 200 years; `verify` mode for 3 years;
  snapshot-mid-bad-harvest -> load -> continue == straight run == replay from JSON log; chronicle deterministic and mentions towns/frosts/price climbs.
- `pnpm sim --seed 42 --years 200 --world world --map --chronicle`: ~19 s with the event log; 1 famine in 200 years (94 starved in one
  town), 33 late frosts, 71 price spikes. Golden `m3.golden.json` (seed 42, 100 y, lost year 3): `4119cfb4841231d5`.

### Problems found in my own first model (fixed in the model, not the tests)

1. Every town hit the same granary cap each year (capacity far above need; same population everywhere), so even a 50% harvest never
   caused scarcity. -> population follows `landPoints` (carrying capacity), granary ~1 year, surplus ~+10-15%.
2. A 1-coin minimum step was a 20% move at price 5 (broke the +/-15% property). -> coarser price scale + schema rule.
3. No rationing: towns sold at full rate until the granary emptied, then a single late frost wiped out a 224-person town. -> granary rationing.
4. Within a household the first person (by index) was always fed and the last always starved. -> rotating shares.
5. My seasonality test read the wrong entity (`idAt(0)` is the treasury). Test bug, fixed.
6. The grid section initially changed every world's snapshot bytes (caught by the M1/M2 goldens) -> conditional section.
   Hunger in this world recovers at the same rate it accrues (`recoverPerDayFed 5`), so ~half rations are sustainable and less is lethal.

### Decisions

- Square-array storage with hex neighbour math (offset coordinates), as DESIGN calls for a hex map. Rivers, wind-driven rainfall, plates and
  disasters from §3.1/§3.5 are deliberately deferred (M3 only needs elevation/climate/biome/fertility).
- The M2 `economy` world is kept as-is (legacy, own goldens). The world has its own goods file and its own market/hunger systems, so a
  small amount of logic is duplicated. **Tech debt:** retire or fold the M2 world into the world definition once M4+ no longer needs it.
- Per-town markets are isolated (no trade/arbitrage yet); prices differ by local harvest only.
- `maxEntities` is part of the hashed state; the CLI and tests both use 4096 for the world.

### Known limitations / open questions

- Towns never grow or recover (no births until M5) and a famine permanently shrinks one; the treasury never spends (taxes in M9).
- A town's firm accumulates cash and pays out 1/3 of its excess a day; at high prices households can still be priced out.
- The 200-year acceptance suite shares one run but still takes ~1.5 min; the golden/CLI smoke in CI covers regressions cheaply.
- `Math.floor`-based integer noise/yield math is deterministic, but cross-engine (WebKit) runs are still untested (see M1 note).

### Art direction input (docs/ART_BIBLE.md) and what it implies for the sim

The simulation must be able to _explain_ what the art shows. Already true: causal event chains (chronicle), seasonal/crop stages (harvest
window and granary stock), per-town state (prices, rations, hunger). Needed by later milestones: stable per-person **appearance genes**
inherited from parents (M5), explicit **era/stage** and **culture/biome tags** on towns and buildings, building **footprint/condition/
occupancy/production state** (M3+ buildings), a **notification level** on events (whisper/nudge/knock/alarm), and an event **category** for
the symbol system. None of these should be invented by the renderer.

### Recommended first step for Milestone 4 (agent mind v1)

Tests first: (1) a decision candidate index (verbs indexed by place/role/need) that never scores more than 20 candidates (§15.9),
(2) staggered decisions on `isAgentDay`, (3) a 200-seed variance check that personalities make behaviour differ, (4) opinions as a
sparse store with deterministic iteration. Start from the existing `person` store (`hunger`, `employed`) and add needs/personality columns
via a Zod-validated `data/people/*.json`; keep the daily systems' declared reads/writes strict so verify mode keeps proving purity.

## Milestone 4: Agent mind v1 — DONE

Done-when (DESIGN §17.1): _200-seed test shows varied behavior (variance check passes); no decision scores more than 20 candidate
actions (§15.9)._ Met.

### What was built

- **`life` world** (`pnpm sim --world life`): the M3 world plus a mind for every person. It is a separate definition that reuses the M3
  systems and `initWorld`, so the M3 world, snapshot bytes and golden (`4119cfb4841231d5`) are unchanged.
- **Two stores on the person entity**: `mind` (who they are: dayOffset, Big Five + risk appetite + time preference, 10 values, up to 3
  quirks) and `psyche` (how they are: needs energy/social/comfort/meaning, mood, last verb, 8 opinion slots). Hunger stays on `person`.
- **Content in `data/people/`** (Zod-validated, cross-checked): `mind.json` (need decay, scoring constants, genesis, opinion rules),
  `verbs.json` (10 verbs: work, thrift, rest, loaf, socialize, help, spend, pray, study, quarrel), `quirks.json` (11 quirks incl. a
  blind spot). Verbs are compiled at load to dense typed arrays; kinds are `plain | bond | gift | purchase`.
- **Verb index** (`verbIndex.ts`): verbs are indexed by key (`need:*`, `place:town`, `role:villager`). A decision gathers candidates
  from the agent's active keys, most urgent need first, capped at `maxCandidates` (<= 20, schema-enforced).
- **Utility AI** (`utility.ts`): integer scoring = base + mood pull + need relief x urgency + values + trait fit (centred on 50) - risk x
  (1 - risk appetite) + habit + quirk bias + seeded noise (so twins differ). A blind-spot quirk picks the runner-up. No floats in state.
- **Staggered decisions**: each person decides once a week on their own `dayOffset` (`isAgentDay`), ~1/7 of people per day. The week's
  verb sets `employed` (feeds census -> production -> wages), applies need deltas, moves opinions, and (gift/purchase) transfers coins
  through the ledger with a reserve floor. Decisions run before the census.
- **Opinions**: a flat 8-slot table per person (id + value -100..100). Updates are keyed by id; a full table evicts the weakest feeling
  (lowest slot on ties); weekly fade toward 0 and forgetting of the dead. Listing is sorted by id. Targets favour people already known
  (`acquaintancePermille`) so friendships can actually build. Crossing +50 / -50 emits `mind.friendship` / `mind.rivalry`; gifts emit
  `mind.gift` (and cause the bond events).
- **Chronicle** gets a yearly "social life" line; the CLI prints decisions, max candidates, mood, working share, gifts/friendships/
  rivalries and the verb mix.

### Evidence

- `pnpm check`: typecheck + lint clean; 44 files / 218 tests green (see the final run in the commit message).
- Acceptance (`tests/mind`): over **200 seeds x 40 people** the choice entropy is > 1.8 bits, >= 8 of 10 verbs are used, no verb exceeds
  45% and nearly every seed gets its own mix (> 190 distinct); diligent people work more than idle ones, agreeable people help more,
  extraverts socialise more, quirks (pious, scholar) bend choices, and the blind spot never picks the best verb. In the world: max
  candidates <= 20, every person decides exactly once a week with ~1/7 per day, friendships form and opinions stay bounded/sorted.
  Determinism: same seed same hash, `verify` mode for a year, snapshot mid-run == straight run, replay (with a lost harvest) == straight
  run, money conserved for 30 years. Unit tests: data schema rejections, the 120-verb catalog never yields more than the cap
  (property), opinion table invariants (property).
- `pnpm sim --seed 42 --years 200 --world life --chronicle`: ~74 s; 1003 people, 109 starved in 200 years (one early dip plus the M3
  style local famine), ~2,300 gifts and ~450 friendships a year. Golden `m4.golden.json` (seed 42, 100 y, lost year 3): `e53611a2990eacbd`.

### Problems found in my own first model (fixed in the model, not the tests)

1. Resting won 40% of choices and nobody worked: decay was tuned per day but relief is weekly. Fixed by weekly-scale decay/effects and a
   per-verb `base` (duty) term.
2. No friendships ever formed: with random neighbours the same pair never met twice. Added acquaintance-biased targets.
3. Quarrel and loaf never won, so rivalry never existed. Added a mood term (low mood leans toward conflict and idleness, DESIGN §4.5).
4. Needs sat near zero because weekly relief < weekly decay; rebalanced the data.

### Decisions

- Decisions are weekly "main activity" choices (the T1/T2 cadence of §4.7 collapsed to one tier for now) with one-shot weekly effects.
- Employment is derived from the week's verb (`works` flag). It is the only coupling from mind to economy; money moves only via the ledger.
- Verbs/quirks are content, effects are four generic kinds in code. Adding a verb is a data change unless it needs a new kind.
- The mind stores are not part of the M3 world, so M3 content/goldens are untouched. `initWorld` is now exported and shared.
- `packages/sim/src/mind` joins the lint override that allows `!` on typed-array indexing, like the other sim folders.

### Known limitations / open questions

- **Deferred by agreement (to be applied later, with the milestone that needs them):** skills (later with careers, M6), beliefs and
  rumours (M8), episodic memory, the seasonal deliberation check for big life choices, and **relationships proper (friends, family,
  lovers)** as a typed social web: today opinions are plain numbers with no kinship, romance or household ties (family tree M5,
  romance/attraction M5+). Genes/heritable traits and childhood shaping come with the lifecycle (M5).
- Only ~50% of people are "working" in a given week and `work` itself is chosen rarely (thrift/help/spend/pray also count as working
  weeks). The economy is stable, but the verb data wants a balance pass once careers exist (M6).
- Refused purchases/gifts (a poor household can't afford them) are still counted as a decision and cost the person that week; a
  smarter planner would pick an affordable alternative.
- A 200-year `life` run is ~2x slower than `world` (74 s vs 19 s without the log); acceptable for now, to revisit at LOD (M12).
- Cross-engine (WebKit) determinism of the new integer-only code is untested, like M1-M3.

### Recommended first step for Milestone 5 (lifecycle)

Tests first: births/aging/death curves and inheritance (money through the ledger sweep), a family-tree store (parents, spouse, children
as entity ids), heritable genes feeding `drawMind` (traits partly inherited, per ART_BIBLE appearance genes), and the first relationship
kinds (kin, spouse, friend) layered on the opinion table. Keep the daily systems' declared reads/writes strict so `verify` keeps proving
purity, and give births their own RNG stream.

## Milestone 5: Lifecycle (births, family lines, ageing, death, inheritance, medicine) — DONE

Done-when (DESIGN §17.1): _10-generation family trees render in CLI; demography curves sane._ Met:
`pnpm sim --seed 42 --years 300 --world lineage --demography --houses --tree auto` prints a 15-generation tree in 169 s
(target <= 3 min): 880 alive from 1112, life expectancy at birth 37.7 y, infant mortality 173 per mille, completed
fertility 3.9, deaths old age 47% / famine 28% / infant 14% / sickness 10% / accident 1% / childbirth 1%, 40 houses alive
and 238 extinct, medicine reaching tier T2.

### What was built

A separate `lineage` world (`createLineageDefinition`, `packages/sim/src/lifecycle/`) that reuses the M3 world and the M4
mind and adds: permanent `lineage` archive (one record per person ever born, epoch-shifted birth ticks), genes
(`genes.ts`, integer heredity with regression and mutation, stunting), founder genesis (couples, age pyramid, houses and
surnames), `killPerson` (the one death path: lineage, widowhood, grief, lost pregnancies, estate by ledger, orphan
placement), ageing, a lineage census and hunger (stage-scaled), courtship, births (conception from the fertility curve,
twins, inherited genes and minds, childbirth risk, capacity guard), sickness and impairment, mortality (old age, infancy,
accident), medicine tiers with practitioners, yearly houses. Per-age hazards are compiled once into tables
(`tables.ts`, exact compounding instead of p/336), so per-person cost is table lookups and one RNG draw per system.
Life-stage verbs: `verbs.lineage.json` adds a `stages` filter and three child verbs (play, learn, chore); the M3/M4 worlds
and goldens are untouched. Pipeline order is spec 5.8. CLI: `--world lineage --demography --houses --tree [auto|id]`.
Also: `EventBus.sinceId/trimBefore`, a browser demo (`apps/demo`, docs/DEMO.md) and an M4 decision speed-up (~24%).

### Evidence

- `pnpm check` green: typecheck (sim, cli, tests, demo), lint, 416+ tests.
- Acceptance: `tests/lineage` — determinism (same seed same hash, verify mode, snapshot mid-pregnancy == straight run,
  replay with a lost harvest), invariants every 10 years over 3 seeds x 60 years, life-stage verbs, demography over 3 seeds
  x 100 years (population in [0.5x, 4x], infant mortality 100-300, fertility 3-6, every cause present and none above 60%,
  more young than old, 5+ generations, mean life expectancy 30-50). Golden `m5.golden.json` (seed 42, 100 y, lost year 3).
- Unit tests next to every module; M1-M4 goldens unchanged.

### Calibration changes (data only, and why)

First full runs emptied the world: illness lethality killed a third to a half of the sick, and a first marriage took ~17
years. After merging both sessions' work (Sonnet's per-stage rations, sex ratio, monthly fertility, newborn risk and
mutual courtship are kept as the base) the world was food-limited with 28-50% famine deaths and life expectancy ~22.
Final data: illness onset x0.45 and lethality x0.7, accident bands x0.5, fertility x0.85, soft cap 550 per mille of the
founding density (`carryingPeople`, not grain capacity). Reducing disease alone only moves deaths to famine (the world
is food-limited), so the soft cap on births is what brings life expectancy up. Seed 42, 100 years: 999 alive, mean cohort
life expectancy 37.6, infant mortality 180 per mille, completed fertility 5.5, deaths old age 42% / infant 23% / famine 21%
/ sickness 11%. The acceptance bound on life expectancy is on the mean of three seeds (cohorts are small).
Golden `m5.golden.json` was re-recorded after this merge and calibration (hash changed because the rules and data did).

### Decisions

- The lineage world is a new definition; `life` (M4) stays byte-identical. Its snapshot/pipeline signature is its own.
- Bereavement is applied inside `killPerson` (systems cannot read events).
- Courtship seek rate = 1/(mean first-marriage age - minimum) divided by the base acceptance.
- Both sessions built tasks 7-9 in parallel; the Sonnet versions of death/estate, ageing, census, hunger and medicine were
  kept, the Opus versions of mortality, conditions, courtship, births, tables and the definition.

### Known limitations / open questions

- Famine is still 28% of deaths: the world is food-limited (more health only moves deaths to hunger). A real fix is
  economic (food distribution, trade, storage), M6+/M9 territory.
- Medicine reaches T2 in 300 years; T3 (public health) needs more scholarship. Knowledge-to-tier numbers are placeholders.
- Cross-engine (WebKit) determinism of the lineage code is untested, like M1-M4.
- The 3D diorama (`tools/viewer-3d`) still runs the M4 world; `apps/demo` runs the lineage world.
- Not done by design: contagion, hereditary disease, murder, war (spec 5.10, M5b+). `life.choose` (player verb override)
  is requested by the viewer session and belongs to M7.

### Recommended first step for Milestone 6 (careers v1)

Tests first: data schema for tracks and gates (Trade, Craft, Faith, plus Medicine as a fourth track so the M5 practitioner
hook becomes a ladder), rank distribution pyramid over 200 seeds, and `life.choose` as a replayable command. Keep the
census/wage coupling through the existing ledger path.

## Repository consolidation (record)

The work had split across six branches. All of it now lives on `claude/amazing-gates-wh8qjj`:

- Simulation: `claude/charming-faraday-veuh9l` (the parallel M5 build) + the two newer commits of `claude/eager-bell-i2dk8m`.
  Clean merge.
- Art: `hd2d-viewer` (superset of `claude/practical-lovelace-hmpmwu`): Python pixel-art pipeline (`tools/art-pipeline`,
  `data/art`, `assets/`), the Three.js HD-2D viewer (`tools/viewer-3d`), `ART_PIPELINE_HANDOFF.md`, ART_BIBLE §21. Conflicts only
  in `.gitignore` (union) and `docs/ART_BIBLE.md` (art line's version is the old one plus §21).
- `main` / `claude/amazing-hypatia-vo2jxx` hold only the original bible, already here as `docs/DESIGN.md`.

Fixes needed to make the merged tree pass its own checks:

- `tests/lineage/stages.test.ts` did not typecheck (raw lineage column value passed where an `EntityId` is expected). Cast added,
  the same way the sim code does it. Behaviour unchanged.
- ESLint tried to type-check the viewer's browser JS; `tools/**` and `assets/**` are now ignored (separate toolchain).
- Prettier: `tools/`, `assets/`, `data/art/` are ignored because the Python pipeline writes those files itself. The handwritten docs
  and `tests/golden/m3.golden.json` were reformatted (whitespace only; hash value unchanged).
- CI gains an `art` job (Pillow, `tests/art/test_pipeline.py`, `pipeline.py validate`). The viewer smoke test needs Playwright and
  the Three.js CDN, so it stays a manual check.

Evidence on the consolidated tree: `pnpm check` green (69 files, 415 tests); `pnpm sim --seed 42 --ticks 10000` prints
`hash: b255e6b5b79cd58e`; art pipeline 107 tests OK and `validate` OK (420 assets); viewer smoke: all checks passed.

The sim and the art line still do not talk to each other. The bridge is step D of
`docs/superpowers/specs/2026-12-02-strata-expansion-staging.md` (CLI view-export in the viewer's layout format).
