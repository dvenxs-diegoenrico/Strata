# View bridge: the real simulation inside the HD-2D viewer

Status: **working demo** on `hd2d-viewer` (staging plan step D, viewer side; see
`docs/superpowers/specs/2026-12-02-strata-expansion-staging.md` on the sim line).
Owner: viewer session (`tools/viewer-3d/`). Nothing in `packages/`, `data/` or `tests/` is modified by this work.

## What it is

The viewer runs the **actual** `@strata/sim` Milestone 4 `life` world (5 towns, ~1,100 people with personality, needs,
utility AI, opinions, markets and harvests) in a Web Worker, and drives the HD-2D island and an editorial UI from it.
Same seed + same commands = same state hash in the browser, in Node and in the CLI (checked by `check/smoke.cjs`:
seed 42, 1 year = `56918b4526dd4311`, identical to `pnpm sim --seed 42 --years 1 --world life` at sim commit `325f9da`).

```
sim checkout ──build-sim.mjs──> vendor/strata-sim.js (git-ignored) ──> src/sim/worker.js ──postMessage──> src/sim/bridge.js
                                 @strata/sim + data/world + data/people          (owns the Simulation)            (pacing, RPC)
                                                                                                                       │
                                                       src/ui/demo.js (panels, cards) + anim.js / main.js (island) <───┘
```

## Game mode (Milestone 5+, default when available)

When the sim checkout has `apps/demo/src/game.ts` (the sim line's own player game, on `claude/charming-faraday-veuh9l`),
`build-sim.mjs` bundles its `Game` class and the worker plays **that**: the M5 `lineage` world with names, ages, life stages,
spouses, children, parents, illness and medicine tiers, the "gentle" preset, decrees with providence (bless +45% for a year
costs 1, withholding rain -50% earns 2), the four century goals and the score. The 2D demo (`apps/demo`) and this diorama
therefore share one rule set. Because `Game` trims the sim's event log behind its cursor, the worker advances one day at a
time, indexes every event first (bounded, for *Why?*) and then lets `Game` do its own bookkeeping. The view model gains
`who` (names for ids in the feed) and `game {providence, goals, score, over, year, medicine, log, lifeLog, followed}`;
`person` gains `name, surname, age, stage, illness, spouse, children, parents, pregnant, verbText`. Ops `decree {town, kind}`
and `follow {id}` are added. `start {world: 'life'}` forces the bare M4 world. Smoke check: browser == Node `Game` run,
seed 42, 1 year = `c2c20e2c187e4617` at sim commit `768e94e`.

## Running it

```bash
git worktree add ../strata-sim origin/claude/charming-faraday-veuh9l   # the canonical sim line (any checkout works)
(cd ../strata-sim && pnpm install)
node tools/viewer-3d/build-sim.mjs ../strata-sim                     # -> tools/viewer-3d/vendor/strata-sim.js
python3 -m http.server 8000                                          # from the repo root
# open http://localhost:8000/tools/viewer-3d/            (?seed=7 for another world, ?nosim for the art-only viewer)
```

After step D merges the sim line into the same tree, `node tools/viewer-3d/build-sim.mjs` (no argument) builds from the repo
root. Without a bundle the viewer still works and shows a note on how to build one.

## Worker protocol (`src/sim/worker.js`)

Request `{ id, op, args }`, reply `{ id, ok, result | error }`. All reads go through public `@strata/sim` exports.

| op | args | result |
|---|---|---|
| `start` | `{ seed, town? }` | `{ seed, names[], focus, verbIds[], quirkIds[], commands[], build, hash }`. The focus town defaults to the most populous town. |
| `advance` | `{ ticks }` (≤ 1 year per call) | view model (below) after running the ticks |
| `view` | | view model |
| `person` | `{ id }` | `{ id, alive, household, coins, members[], town, hunger, employed, traits{}, values{}, quirks[], needs{}, mood, verb, dayOffset, opinions[{who,value,alive}], story[] }` |
| `why` | `{ id }` | the event's cause chain, oldest first (walks `causes`, up to 12 events) |
| `submit` | `{ type, payload }` | queues a command at `tick + 1`; rejects command types the sim does not define |
| `hash` | | `{ tick, hash }` |

**View model:** `{ tick, cal {year, month, dayOfMonth, dayOfWeek, hour, dayIndex, season}, world {population, households,
starved, money}, mind {meanMood, employedShare, friendships, rivalries}, focus, towns[{index, name, population, workers,
price, granaryDays, yield, lever}], people[{id, household, hunger, employed, mood, verb, dayOffset}] (focus town),
feed[last 60 {id, tick, type, town, text, actors[], causes[]}] }`.

The feed is curated for reading: weather, harvests, price moves, rain cycles, starvation and orders from every town;
friendships and rivalries in the focus town (one line per bond); hunger summarised as one line per week ("84 villagers
went hungry this week", whose "Why?" follows one real sufferer's causes); gifts only in each person's own story.

## How sim state becomes pictures (and what is presentation only)

| On screen | Comes from |
|---|---|
| Season (snow, autumn leaves, crops) | `cal.season` (months 0-2 spring … 9-11 winter, as in sim `world/climate.ts`) |
| Sky / time of day | `cal.hour`, at the 1 h/s "live" speed only (faster speeds would strobe day and night) |
| Who walks the streets | the 4 walkers are real villagers; they walk only in weeks whose verb takes them out (work, spend, socialize, help, quarrel) and stop when hungry ≥ 50 |
| Villager poses | the weekly verb → socializing, arguing, eating (spend), carrying (help, work); hunger ≥ 50 → illness; mood < 40 → grieving |
| Portrait expression | mood, hunger and verb → one of the 8 portrait expressions |
| Town intelligence | `summarizeWorld` / `summarizeMind`: population, workers, grain price and trend, granary days, harvest lever |
| Life ledger | traits, values, quirks, needs, mood, weekly verb, household coins (ledger), household members, opinions |
| Chronicle + Why? | the sim's causal event log |
| **Presentation only** | which 12 villagers are on screen (living, deterministic order; the followed life is always one of them); which cast sprite and portrait a person wears (their slot's character, else a stable hash); "Villager #id" instead of names. M4 people have no names or ages yet: these come with Milestone 5. |

## Playing

- **Follow a life:** the camera follows villager slot 0. Click any villager, chronicle name or ledger link to follow
  someone else.
- **Speeds:** pause, 1 h/s (the sky follows the clock), 1 day/s, 1 week/s, 1 month/s.
- **Decision cards** pause time (Art Bible §07). Today the sim has exactly one player command, `world.setHarvest`. Each new
  year a card offers *Bless the fields (125%)*, *Let nature decide* or *Send a blight (40%)* for the focus town. The
  harvest, prices, rationing, hunger and starvation that follow are the simulation's own (e.g. seed 42: blight → harvest
  41% → grain 20 → 37 coins, the whole town on rations).
- **Life mode** (with the playable world, PR dvenxs-diegoenrico/Strata#1): on the day before the followed person's weekly
  decision day, at 1 h/s or 1 d/s, a card offers the verbs open to their life stage (`Game.choices`) plus *Let them decide*.
  The choice is a `life.choose` command; the chronicle shows `Your order -> You choose X's week -> X does as you chose`.

## Requests to the sim line (M7 scope; the viewer already codes against these names)

1. ~~`life.choose`~~ and 2. ~~cause links for orders~~: built by the viewer session as the playable world
   (`createPlayableDefinition`, PR dvenxs-diegoenrico/Strata#1), with `Game` on top (`choices`, `choose`, `order`, `onEvents`, and decrees
   whose year-end reset no longer blocks later commands).
3. Optional **`summarizePerson(world, tokens, id)`**, so the worker stops reading store columns directly
   (`person`, `mind`, `psyche`, `residence`).
4. From Milestone 5: names, ages and kinship in the view (lineage stores are already exported). The ledger will show them
   when `createLifeDefinition` (or its M5 successor) includes them.
