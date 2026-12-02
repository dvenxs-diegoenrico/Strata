# STRATA: briefing for Gemini (status after Milestone 4)

Repo: `dvenxs-diegoenrico/Strata`, branch `claude/eager-bell-i2dk8m` at the time of writing (all lines are now consolidated on `claude/amazing-gates-wh8qjj`, see `docs/PROGRESS.md`). Source of truth: `docs/DESIGN.md` (bible, §15 architecture, §17 roadmap). Rules for the coding agent: `CLAUDE.md`. Per-milestone log: `docs/PROGRESS.md`.

## What it is

A deterministic world and individual-life simulation (TypeScript, pnpm monorepo). Same seed + same command log = same state, always.

- `packages/sim`: pure simulation core. No I/O, no clocks, no `Math.random`. Only dependency: `zod`.
- `packages/cli`: headless runner. The only package allowed I/O.
- `tests/`: acceptance tests (determinism, replay, golden hashes, invariants, purity).
- `data/`: all game content as JSON, validated by Zod at load (`economy/`, `world/`, `people/`).

## Hard rules (short version)

- Time: 1 tick = 1 hour. 24 h/day, 7 d/week, 4 weeks/month, 12 months/year (336-day year).
- Randomness only from named RNG streams split from the world seed.
- Money is integer coins, moved only through the kernel ledger. Conservation is asserted.
- Data lives in typed-array stores (structure-of-arrays). No per-agent objects in hot paths.
- Systems run in a fixed pipeline order and declare `reads`/`writes`.
- Floats: only `+ - * /`, `sqrt`, `floor/ceil/trunc/abs/min/max`. No `sin/cos/exp/log/pow`.
- Every significant change emits an event with causes (powers the future "Why?" button).
- Content in `/data`, never in code. Golden hashes are never edited without a documented reason.

## Done so far (4 of 14 milestones)

| #   | Milestone                                                                                                        | State               |
| --- | ---------------------------------------------------------------------------------------------------------------- | ------------------- |
| 1   | Kernel: stores, RNG streams, clock cadences, event bus, snapshots, command log                                   | done                |
| 2   | Ledger + households + food: people eat, work, buy, starve                                                        | done                |
| 3   | Map generation (hex, biomes, towns), seasons, weather, rain cycle, one grain market per town, 200-year chronicle | done                |
| 4   | Agent mind v1: personality, values, needs, utility AI, opinions                                                  | done (this session) |

Latest: `pnpm check` is green (44 test files, 218 tests). Last commit on the branch: "Add agent minds: personality, needs, utility AI, opinions (Milestone 4)".

## Milestone 4 in detail

**New `life` world** (`pnpm sim --seed 42 --years 200 --world life --chronicle`). It composes the M3 world with a mind for every person. The M3 world and its golden hash `4119cfb4841231d5` are untouched. M4 golden: `e53611a2990eacbd` (seed 42, 100 years, harvest lost in year 3).

**Stores per person**

- `mind` (who they are): day offset 0-6, Big Five, risk appetite, time preference, 10 values (wealth, status, family, faith, freedom, order, fairness, loyalty, knowledge, pleasure), up to 3 quirks.
- `psyche` (how they are now): needs (energy, social, comfort, meaning), mood, last verb, 8 opinion slots (other person's id + value from -100 to +100). Hunger stays on the original `person` store.

**Decisions (utility AI, integer maths only)**

1. Each person decides once a week on their own day, so about 1/7 of people decide per day.
2. Verbs are indexed by context key (`need:*`, `place:town`, `role:villager`). A decision gathers candidates from the person's active keys, most urgent need first, capped at 20 (DESIGN §15.9). In practice the max seen is 10.
3. Score = base duty + mood pull + need relief x urgency + values + trait fit + quirk bias + habit - risk x (1 - risk appetite) + small seeded noise (so twins differ). The blind-spot quirk picks the runner-up.
4. The winning verb applies its effects: need changes, employment for the week (feeds production and wages), opinion changes, and ledger-checked coin transfers (gifts, purchases).

**Content (`data/people/`)**

- `mind.json`: need decay, scoring constants, genesis rules, opinion rules.
- `verbs.json`: 10 verbs (work, thrift, rest, loaf, socialize, help, spend, pray, study, quarrel). Four generic kinds in code: `plain | bond | gift | purchase`.
- `quirks.json`: 11 quirks (greedy, pious, coward, gambler, generous, hoarder, vengeful, charismatic, scholar, night_owl, blind_spot).

**Opinions**

- Flat 8-slot table per person. A full table evicts the weakest feeling (lowest slot on ties).
- Weekly fade toward zero, and the dead are forgotten.
- Targets favour people already known, so friendships can build.
- Crossing +50 or -50 emits `mind.friendship` / `mind.rivalry`. Gifts emit `mind.gift`.

**Evidence**

- 200 seeds x 40 people: choice entropy above 1.8 bits, at least 8 of 10 verbs used, no verb above 45%, nearly every seed gets a different mix.
- Traits really matter: diligent people work more, agreeable people help more, extraverts socialise more.
- Never more than 20 candidates. Same seed gives the same hash. Snapshot and replay match a straight run. Money is conserved for 30 years.
- 200-year run: about 74 s, 1,003 people at the end, 109 starved in 200 years.

## Deferred on purpose (apply in later milestones)

- Skills (with careers, M6).
- Beliefs and rumours (M8).
- Episodic memory and the seasonal deliberation check for big life choices.
- **Typed relationships: friends, family, lovers.** Today opinions are plain numbers with no kinship, romance or household ties. The family tree and first relationship kinds are the plan for M5.
- Heritable genes and childhood shaping (M5).

## Known issues and open questions

- Only about 50% of people are "working" in a given week, and the plain `work` verb is chosen only about 4% of the time (thrift, help, spend and pray also count as working weeks). The economy is stable, but the verb balance needs a pass once careers exist (M6).
- A refused purchase or gift (household too poor) still costs the person that week. A smarter planner would pick an affordable alternative.
- The `life` world is about 2x slower than `world`. Revisit at LOD (M12).
- Cross-engine (WebKit) determinism is untested for all milestones so far.
- The M2 `economy` world is legacy tech debt, to be folded into the world definition later.

## Roadmap (DESIGN §17.1)

5. Lifecycle: birth, family tree, aging, death, inheritance.
6. Careers v1 (Trade, Craft, Faith) with gates.
7. Playable slice (PixiJS map, person panel, decision cards).
8. Beliefs + rumours + crime and justice.
9. Politics v1.
10. Narrative: causal graph, story patterns, director.
11. Lab: mutators, twin worlds, batch runner.
12. LOD tiers and cohorts (20k+ agents).
13. Dynasty + Patron modes.
14. Creator pipeline (replay, overlays, video).

Art direction lives in `docs/ART_BIBLE.md` (pixel x anime/cartoon x editorial). The sim must be able to explain everything the art shows.

## Working agreement with the coding agent

Plan first (list files and tests, flag design disagreements, wait for approval). Tests first. One milestone per branch. Before claiming done: `pnpm check` and `pnpm sim --seed 42 --ticks 10000`. Update `docs/PROGRESS.md` at the end of each milestone.
