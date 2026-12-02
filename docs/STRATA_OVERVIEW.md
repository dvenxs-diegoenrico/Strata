# STRATA: complete game overview (plain-text companion to the slide deck)

One file so a person or an AI model can understand the whole game. Every section carries a status label:

- **BUILT**: code exists and tests pass (Milestones 1 to 4).
- **IN PROGRESS**: Milestone 5 (lifecycle), designed and planned, implementation under way.
- **DESIGNED**: specified in `docs/DESIGN.md`, not coded yet (Milestones 6 to 14).
- **CONCEPT ART**: mood and interface boards that set the look. They are direction, not in-engine screenshots. There is no graphical client yet; the first playable slice is Milestone 7.
- **REAL ENGINE OUTPUT**: text and a map printed by the running headless engine.

Sources of truth: `docs/DESIGN.md` (design bible), `docs/ART_BIBLE.md` (visual direction), `docs/PROGRESS.md` (per-milestone log), `CLAUDE.md` (engineering rules). Images are in `docs/deck-assets/`.

## 1. What it is

STRATA is a living world of thousands of simulated people. You live one life inside it, then your children's, while history happens around you and because of you. Pitch: _Every life is a career ladder. Every world is an experiment. Every story actually happened._ Nothing is scripted; drama comes from rules colliding. Every person has a body, a mind, a wallet, a social web and a memory, and acts on what they believe, not on the true state of the world. Every significant event stores its causes, so any number can answer "why?".

Example of the intended experience: you are born a fisherman's daughter on a volcanic island in year 212; at 34 you own the grain house; at 41 a plague kills your partner and the grain price triples; you choose between hoarding and feeding the town; forty years later your grandson leads a revolt using the hatred your hoarding left behind. You can click back through every step.

Audience: life-sim players (BitLife, The Sims, Crusader Kings), systems fans (Dwarf Fortress, Victoria, RimWorld), and creators who make simulation videos (Petri Planet, Simulated, Mr. Ranks style).

### Six pillars

1. Truthful causality. 2. One life matters, a million lives exist. 3. Ladders with real mechanics (careers show how a domain really works). 4. Rules are toys (any law can be bent and compared). 5. Long time, deep memory (families, grudges, ruins, legends persist). 6. Every run is a video.

### Three layers, one law

World (map, climate, ecology), Society (culture, law, economy, politics, knowledge), Individual (body, mind, family, career). They push on each other both ways. Core laws: rules first, story second; same seed plus same commands gives the same history; content lives in data files; every outcome keeps its cause chain.

### Five play modes (DESIGNED; one shared save)

| Mode     | You control                             | Fail state                    |
| -------- | --------------------------------------- | ----------------------------- |
| Life     | one person's choices at decision points | death, then pick an heir      |
| Dynasty  | a family line across generations        | line extinct or disowned      |
| Patron   | a faction, firm or church               | institution dissolves         |
| Observer | camera, time, spotlight, charts         | none                          |
| Lab      | world rules, A/B splits, batch runs     | none, or custom win condition |

Scenario mode wraps any mode with a seed, a goal and a par score. Three loops: moment (decision cards, seconds), season (monthly plan and ledger), life (ambitions, biography, heir). Time: pause, 1 day/s, 1 week/s, 1 month/s, 1 year/s, skip to next decision, auto-pilot with an interrupt threshold.

## 2. The world

**BUILT (Milestone 3):** seeded hex map (48 by 48 in the sample run) from height, temperature and rainfall; 9 biomes (mountain, glacier, tundra, desert, steppe, jungle, marsh, forest, plains); towns placed where food and water overlap; four seasons; yearly weather; a 6 to 7 year rain cycle; one grain market per town.
**DESIGNED:** tectonic plates, rivers, 14 biomes, resource deposits, wildlife and disease reservoirs, per-tile fertility/water/forest/pollution, presets (Island, Twin Valleys, Archipelago, Continent, Ring World, Custom painter).
**DESIGNED (Milestone 5b, the living world):** ecology (fish, game and forests regrow on a logistic curve; over-harvest collapses them for decades) and disasters, each with warning signs and long tails: volcano, earthquake, flood, drought, wildfire, epidemic, locusts or blight, storm or tsunami, meteor (mutator only). Every disaster has a rumor phase.

## 3. People

**BUILT (Milestone 4):** Big Five traits, risk appetite, time preference, 10 values (wealth, status, family, faith, freedom, order, fairness, loyalty, knowledge, pleasure), 11 quirks, needs (hunger, energy, social, comfort, meaning), mood, utility-AI decisions (one decision a week on each person's own day, 10 verbs, never more than 20 candidates, seeded noise so twins differ, a blind-spot quirk picks the runner-up), opinions (8 slots, -100 to +100, weekly fade, friendship and rivalry events).
**DESIGNED:** about 45 skills in 7 families; belief store (facts with confidence and source; lies and rumors are false beliefs spread on purpose); about 40 episodic memories each; inherited grudges; deliberation for big life choices; level of detail tiers T0 protagonist (hourly), T1 named (daily, 200 to 2,000), T2 local (weekly, 5,000 to 20,000), T3 statistical cohorts (monthly, 100,000+), with promotion and demotion (Milestone 12).

### Life engine (IN PROGRESS: Milestone 5)

Eight stages: infancy 0 to 4, childhood 5 to 12, youth 13 to 17, young adult 18 to 29, prime 30 to 49, elder 50 to 64, twilight 65+, legacy after death. Milestone 5 builds: heritable genes (intelligence, athleticism, constitution, appearance; stored 0 to 255; child = mid-parent blend + segregation + pull toward the mean + rare mutation; famine stunts expression, not the stored gene); causes of death (old age, famine, infancy, childbirth, accident, sickness; murder and execution wait for Milestone 8, war for Milestone 9); a sickness condition store; medicine tiers matched to technology (folk remedy through antibiotics, each easing specific causes in historical order, early physic can even harm); practitioners (midwife, healer, physician) as care capacity; a permanent lineage archive and houses (family names whose wealth and size rise and fall; extinct lines are chronicled); inheritance through the money ledger; realism targets: life expectancy at birth 25 to 45, infant mortality 150 to 350 per 1,000 before modern medicine, completed fertility 4 to 7, maternal mortality 5 to 20 per 1,000 births before germ theory. Task progress so far: data schemas, hazard math and the gene math are built; remaining tasks are listed in `docs/superpowers/plans/2026-12-01-m5-lifecycle.md`.
**DESIGNED:** courtship and romance, education, ambitions (about 60), will contests, adoption and step-families (Milestone 8 and later).

## 4. Society, economy, politics (DESIGNED unless noted)

- **Culture:** about 25 norm sliders, language, cuisine, architecture; drift and mixing; fashion.
- **Religion:** 5 to 8 tenets from about 60; prophets, schisms; secular ideologies use the same engine.
- **Institutions:** guilds, churches, banks, universities, armies, courts, newspapers, gangs, parties; each has members, ranks, treasury, charter, leader.
- **Law and crime (Milestone 8):** laws with penalty, enforcement, corruption; justice pipeline report, investigation, arrest, trial, sentence, prison, release with a record; organized crime from prohibition; class is calculated; rumors mutate; newspapers broadcast biased beliefs.
- **Economy:** BUILT today: households eat, work for wages, buy grain, can starve; one grain market per town; prices move with stock and demand; every coin moves through an integer ledger with a checked conservation invariant. DESIGNED: about 60 goods in 6 tiers (raw, basic, goods, complex, luxury, services) with recipes; order-book markets; money forms from barter to coin to notes to fiat; banks (lending creates money, defaults destroy it); credit and leverage; firms with a monthly profit and loss; labor, unions; 8 tax types; shadow economy.
- **Politics and war (Milestone 9):** polities (band to corporate state), offices as Rank 7 to 10 slots, about 120 laws, interest groups; unrest ladder protests, strikes, riots, rebellion, civil war; war in 8 steps (grievance, hawks and doves, casus belli and propaganda, mobilization, campaigns, battles, peace, aftermath); diplomacy; espionage.
- **Knowledge and technology:** about 150 techniques held by living practitioners and books, so they can be lost; discovery rolls; diffusion and loss; eras named after the fact (Stone, Bronze, Iron, Sail, Print, Steam, Electric, Information); technology changes careers.

## 5. Careers, verbs, narrative, lab (DESIGNED)

- **Career engine (Milestone 6):** every ladder has 10 ranks; bands: 1-2 labor (trade time), 3-4 skill, 5-6 people (hire, set wages), 7-8 capital (leverage, risk), 9-10 rules (write laws, start eras). Gates are data: stat, credential, capital, reputation per audience, sponsor, vacancy, membership, secret, law. 42 tracks in 8 families (Land, Craft, Trade, State, Force, Mind, Faith and Culture, Shadow). Worked example, Trade: Porter, Stall hand, Peddler, Shopkeeper, Wholesaler, Merchant house, Trading company, Magnate, Banker-patron, Shadow architect, each unlocking one real mechanic (arbitrage, inventory turns, trade credit, floor-plan financing, risk sharing, vertical integration, credit as power, writing tariffs). A Hidden Mechanics Codex of 400+ cards. Falls and comebacks are designed in. Medicine (midwife, healer, physician) is proposed as a fourth early track.
- **Player verbs:** about 120 in 10 groups (Body, Work, Learn, Social, Family, Money, Business, Civic, Faith, Shadow); decision cards with 2 to 6 options, risk bands, gut feeling and advisors; schemes; negotiation; contracts; consequence rules (every choice changes a visible number and a memory; delayed consequences are flagged in the chronicle; reputation is per audience).
- **Narrative (Milestone 10):** causal event graph; story sifter with about 40 patterns (rags to riches, fall from grace, revenge, forbidden love, prophet, last of their kind, hubris, rivalry, betrayal, prodigal return, unlikely hero, dynasty); spotlight director; chronicle, biographies, obituaries, barks, legends; optional LLM narrator limited to event-graph facts; history tools (timeline, family tree, Why? button).
- **Experiment Lab (Milestone 11):** 80+ mutators in 8 groups (Economy, Life and death, Society, Knowledge, Law and politics, Mind, World, Absurd); A/B split worlds, twin worlds, batch Monte Carlo, sweeps, challenges; reports with a headline finder.
- **Creator pipeline (Milestone 14):** deterministic replay, shot list builder, overlays, script draft, export 16:9 and 9:16, shareable seed code such as `STRATA-7F3K-NOMONEY-ISLAND`.

## 6. Presentation (DESIGNED; CONCEPT ART exists)

Seven zoom levels on one camera: planet, region, town, street, building, person, mind. Art: pixel-art structure about 60%, anime and cartoon character language about 25%, editorial interface about 15%. Principle: stylized, not childish; detailed, not noisy; charming, not comedic by default; cinematic, not glossy; every visible state comes from real simulation state. Interface palette: INK `#171916`, PARCHMENT `#E7DDC9`, MIST `#A7A28E`, MOSS `#68765B`, RUST `#B65A3C`, SLATE `#54758A`, BRASS `#D0AE71`. Editorial serif for titles and documents, functional sans for labels. Portrait faces follow genetics so children resemble parents. UI: every number answers why, three panels at most, graded notifications (whisper, nudge, knock, alarm). Audio: adaptive music by state, ambient beds by zoom level, event stingers, per-language gibberish barks. Accessibility: colorblind-safe palettes, scalable text, full keyboard, pause anywhere.

The logo on the original concept boards was discarded by decision (`docs/art/references/README.md`); the cropped images below leave it out.

### Image index (`docs/deck-assets/`)

CONCEPT ART (cropped from the three boards in `docs/art/references/`):

| File                         | Shows                                                               |
| ---------------------------- | ------------------------------------------------------------------- |
| `c01-world-island.png`       | island world map with volcano, towns, river, legend                 |
| `c02-city.png`               | isometric pixel-art city with cathedral, aqueduct, market           |
| `c03-people-generations.png` | one character at ages 6, 18, 32, 48, 72                             |
| `c04-life-ledger.png`        | Life Ledger card (health, hunger, happiness, housing, money, goals) |
| `c05-crisis-card.png`        | decision card: failed harvest, three options                        |
| `c06-career-ladder.png`      | career ladder with ranks, requirements, salary                      |
| `c07-cause-effect.png`       | cause-and-effect chain from drought to election                     |
| `c08-experiment-lab.png`     | A/B worlds: free trade versus high tax                              |
| `c09-town-hud.png`           | town view with side menu                                            |
| `c10-character-panel.png`    | character panel with stats, traits, tabs                            |
| `c11-family-tree.png`        | family tree browser                                                 |
| `c12-newspaper.png`          | in-world newspaper front page                                       |
| `c13` to `c15`               | style options: classical pixel, editorial minimal, painterly retro  |
| `c16-sprite-families.png`    | character sprites and landmark buildings                            |
| `c17-hero-landscape.png`     | hill-town landscape mood                                            |
| `c18-town-view.png`          | town with speed controls overlay                                    |
| `c19-world-map-overlay.png`  | world map colored by peace, tension, conflict, war                  |
| `c20-plaza.png`              | market plaza scene                                                  |
| `c21-cause-chain.png`        | cause chain timeline with charts                                    |
| `c22` to `c24`               | career paths, life stages, simulation controls panels               |
| `c25-era-strip.png`          | era strip from ruins to skyline to space                            |
| `c26-palette-icons.png`      | palette and icon language                                           |

REAL ENGINE OUTPUT: `e01-engine-world-map.png` (world map for seed 42), `e02-engine-chronicle.png` (run summary and chronicle excerpt), and the raw text in `engine-run-seed42-60y.txt` (command: `pnpm sim --seed 42 --years 60 --world life --map --chronicle`). That run: 1,003 people, 262 households, 5 towns, 109 starved, money conserved (524,800 created, 0 destroyed), 3.17 million decisions, 148,832 gifts, 34,501 friendships, 204 rivalries; late frosts and grain price spikes appear in the chronicle.

## 7. How it is built

TypeScript pnpm monorepo: `packages/sim` (pure core, only dependency zod), `packages/cli` (headless runner, the only code with I/O), `tests/` (determinism, replay, golden hashes, invariants, purity, scale), `data/` (all content JSON validated by Zod), `docs/`. Rules: no clocks, `Math.random` or I/O in the sim; named random streams split from the seed; money is integer coins through a conserved ledger; typed-array (structure of arrays) stores; fixed system order with declared reads and writes; every significant change emits an event with causes; inputs are timestamped commands so seed plus commands is a full replay; content is data; floats limited to exact operations (no sin, cos, exp, log, pow); sorted iteration; binary snapshots with a version signature. Time: 1 tick is 1 in-game hour; 24 h a day, 7 days a week, 4 weeks a month, 12 months a year (a 336-day year). Golden hashes: M3 `4119cfb4841231d5`, M4 `e53611a2990eacbd`. Commands: `pnpm check`, `pnpm sim --seed 42 --years 200 --world life --map --chronicle`.

## 8. Roadmap and status

| #   | Milestone                          | Done when                                             | Status      |
| --- | ---------------------------------- | ----------------------------------------------------- | ----------- |
| 1   | Kernel                             | same seed gives same hash after 10,000 ticks          | BUILT       |
| 2   | Ledger, households, food           | money invariant holds 500 years                       | BUILT       |
| 3   | Map, seasons, town markets         | 200-year chronicle, bad harvest spikes prices         | BUILT       |
| 4   | Agent mind v1                      | 200-seed variance test, at most 20 candidates         | BUILT       |
| 5   | Lifecycle                          | 10-generation trees, sane demography                  | IN PROGRESS |
| 6   | Careers v1 (Trade, Craft, Faith)   | NPCs climb and fall, pyramid of ranks                 | DESIGNED    |
| 7   | Playable slice (PixiJS)            | new player lives one life in 30 minutes               | DESIGNED    |
| 8   | Beliefs, rumors, crime and justice | false rumors change prices; crimes get tried          | DESIGNED    |
| 9   | Politics v1                        | wars have causes and peace                            | DESIGNED    |
| 10  | Narrative                          | players can name a story they followed                | DESIGNED    |
| 11  | Lab v1                             | no-inheritance versus control gives a readable report | DESIGNED    |
| 12  | LOD and cohorts                    | 20,000+ agents in budget                              | DESIGNED    |
| 13  | Dynasty and Patron modes           | 5-generation run feels continuous                     | DESIGNED    |
| 14  | Creator pipeline                   | 5-minute video in under an hour                       | DESIGNED    |

Milestone 5b (animals, disasters, richer biomes) follows Milestone 5. Known limits today: no graphical client; about half of people work in a given week; a 200-year run takes about 74 seconds; determinism is not yet tested across JavaScript engines. At the end of Milestone 4: 44 test files, 218 tests green.

## 9. Glossary

agent (one simulated person), cohort (a statistical group standing in for many people), rank and gate (a career step and its condition), codex (cards explaining a revealed mechanic), mutator (a switch that bends a world rule), story (a detected pattern in the causal graph), verb (a chooseable action), tick (one in-game hour), seed and command log (the inputs that fully determine a history), golden hash (a recorded state fingerprint), house and lineage (a family name and the permanent record of everyone born, Milestone 5).
