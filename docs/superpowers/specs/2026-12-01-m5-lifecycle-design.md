# M5 Lifecycle — design

Status: DRAFT for approval. Roadmap row: DESIGN §17.1 #5 (done-when: _10-generation family trees render in the CLI; demography curves sane_).
Sources: DESIGN §5 (life engine), §4.1/4.2, §3.5/§5.4 (causes of death), M4 notes in PROGRESS.md.

## 1. Intent and why

Until now people are immortal except for starvation, have no kin, and are all drawn fresh at genesis. M5 makes lives _finite and
connected_: people are born, grow through stages, partner, have children, fall sick, have accidents, grow old and die, and what they
leave behind (coin, a house name, genes) shapes the next generation.

Why (from the user): (a) family lines that visibly **rise and fall over generations**, and (b) a **sound demography that later
milestones build on** (careers M6, the playable slice M7, crime M8, war M9, LOD M12, dynasty mode M13). Long replayability depends on many
different outcomes from the same rules: genes x environment x chance x money, so a run should not look like another run.

## 2. Goals / non-goals / anti-goals

Goals

- Birth, aging through the DESIGN §5 stages, partnering, death; a full family tree (parents, spouse, children, siblings derived).
- Hereditary genes: **intelligence, athleticism** (user-required), plus **constitution** and **appearance genes** (my proposal).
- Death causes in M5: old age, famine (existing), infant/child mortality, childbirth, accident, sickness (via a `condition` store).
- Inheritance of coin through the ledger; **houses** (family names) whose wealth/size over generations show rise, fall, extinction.
- Demography that is Malthusian-sane: stable-ish population bounded by food, plausible life expectancy and infant mortality.
- Chronicle lines + CLI: demography report, house report, an ASCII family tree of >= 10 generations.

Non-goals (deferred, with owner)

- Murder, execution (M8 crime/justice; M5 only keeps the `quarrel` grudge). War (M9). Contagious epidemics over a contact network
  (M5 has only endemic sickness; spread is M5b/M12). Animals, disasters, more biomes: **M5b "living world"** (user agreed).
- Full tech tree and the Medicine career track (see 5.10: M5 ships a thin hook, the full versions are later), education institutions (M6+), beliefs/rumours (M8), will contests and non-default estate laws (M8),
  adoption/step-families/illegitimacy-hidden-until-revealed (M8, needs the belief system), any UI (M7).

Anti-goals (a pass on the numbers but a failure)

- A world that either dies out or explodes in 300 years on most seeds. Everyone dying at 40 of the same cause. Identical family lines.
- Genes that are cosmetic: if intelligence/athleticism change nothing in play, M5 has failed.
- Breaking M3/M4: their snapshots and goldens (`4119cfb4841231d5`, `e53611a2990eacbd`) must not change.

## 3. Constraints (from CLAUDE.md, not negotiable)

Pure sim (no floats beyond + - * / sqrt/floor etc., no exp/pow for hazards: tables + integer permille); named RNG streams per purpose
(`life.birth`, `life.gene`, `life.sickness`, `life.accident`, `life.court`, ...: adding one must not move any other); content in
`data/people/*.json` with Zod schemas written before the data; money only via the ledger and conservation holds; every state change
emits an event with `causes`; systems declare reads/writes; snapshots are binary with signature -> the new world gets its own
definition so older worlds keep their bytes; files < 400 lines; TDD (invariants, determinism, property tests first).

## 4. Approaches considered

Death model: **A** hazard tables only (cheap, no "ill this month"); **B** full health simulation (rich, heavy, hurts the M12 scale
goal); **C hybrid (chosen by the user)**: hazard tables for age/childbirth/accident + a small `condition` store for sickness.

Family record (my call, the trade-off the user did not see): **(i)** tree built from live entity ids: breaks, because the allocator
recycles ids and the dead leave; **(ii)** append-only `lineage` archive, one permanent record per person ever born (chosen). Cost: the
archive grows (~tens of thousands of rows over 300 years, 6 small columns each) and is included in snapshots; acceptable.

Where the work lives: change `life` in place (rejected: breaks goldens) vs a new `lineage` world that reuses M3/M4 systems and adds M5
systems (chosen, same pattern as M4 over M3).

## 5. Design

### 5.1 Time and stages

Age is in years of the 336-day calendar, derived from `birthTick` in the lineage record. Stages (DESIGN §5 ages): infant 0-4, child 5-12,
youth 13-17, young adult 18-29, prime 30-49, elder 50-64, twilight 65+. Stage boundaries and per-stage flags (may work, may marry,
fertile range, decision verb set) are data in `data/people/lifecycle.json`. Children/infants do not enter the working census.

### 5.2 Stores (new; all on the `lineage` world only)

- `lineage` (permanent entities, never despawned): `mother`, `father` (lineage ids, 0 = founder), `birthTick`, `deathTick` (0 = alive),
  `cause` (death-cause index), `house`, `sex`, genes (see 5.3). Founders at genesis get synthetic ages (spread over stages) so the world
  starts with a realistic age pyramid, not 1000 twenty-year-olds.
- `person` (existing) gains a link `lineage` (lineage id). The mind stores are reused; children get minds at birth.
- `kin` (on person): `spouse` (person entity id), `pregnantUntil` (tick, 0 = not), `partnerLineage` of the unborn handled via the
  father's lineage id stored at conception.
- `condition` (on person): `illness` (index + 1, 0 = healthy), `severity` u8, `since` tick. One active illness per person.
- `house` (permanent): `name` index, `founder` lineage id, `members` live count, `peakMembers`, `wealthYearly` (last sampled), `status`
  (alive/extinct), `extinctTick`. Yearly sampling feeds the rise/fall report.
- `person` also gains `practice` (0-3) and `impairment` (u8); `town` gains `sanitation`, `careCapacity`; a `medicine` resource holds `techTier` and the knowledge counter.
- `lifeTally` resource: births, deaths per cause per stage, marriages, houses extinct, etc. (feeds CLI/chronicle/tests).

### 5.3 Genes

Stored 0-255 per person in the lineage record: `intelligence`, `athleticism`, `constitution` + appearance genes (`build`,
`complexion`, `hair`, `eyes`; exact set to be checked against `docs/ART_BIBLE.md`). Founders: bell draw (reuse `bell` style).
Child gene = integer blend: `(mother + father)/2` mid-parent, plus a per-parent segregation offset (random in +-segregation, data),
pulled `regressionPermille` toward the population mean (no runaway lines), plus rare mutation (`mutationPermille`, +-mutationStep),
clamped 0-255. Heritability/regression/segregation constants are data. Environmental shaping: severe hunger or serious illness in
childhood applies a one-time malus to the _expressed_ trait (`expressed = gene - stunting`), not to the gene, so a gifted child
stunted by famine still passes the gene on. Personality (Big Five etc.) becomes partly heritable the same way (data weight) +
household culture drift for values; quirks stay random.

Effects (must be live in M5):

- athleticism: labour yield multiplier in production (small, data), lower accident/violence-adjacent hazard, lower childbirth/age frailty slightly.
- intelligence: raises `study` score and weight of `thrift/spend` decision quality (utility term), recovery chance from illness
  (care/learning), and is stored for M6 career gates. Both genes also mildly affect `meaning`/mood so they are felt.
- constitution: sickness onset resistance, survival odds, childbirth survival, longevity band shift.

### 5.4 Death: one pipeline, many causes

All deaths go through one function `killPerson(ctx, person, cause, causes[])` in `packages/sim/src/lifecycle/death.ts`: emits
`person.died` (cause label + parent event ids), writes lineage `deathTick/cause`, updates household members/house members, runs
inheritance (5.6), dissolves empty households (sweep first, per ledger rule), despawns the person entity. The `lineage` world replaces
the M3 hunger system with a variant that calls `killPerson` with cause `famine`.

`data/people/mortality.json` (Zod schema first): cause registry (`id`, `label`, `kind: age | hazard | condition | famine | childbirth`),
per-stage yearly hazards in permille (converted to a per-day integer probability with a fixed-point carry so no float), modifiers
(athleticism, constitution, hunger, season, medicine). Medicine is not one number: it is the tier/care model in 5.10 (per-cause efficacy, practitioners, sanitation).
Sickness: onset hazard by age band, hunger, season, crowding (town population / capacity), constitution; illness types in data
(fever, flux, lung, pox, ...) with severity progression, recovery, `canWork`, kill chance; sick people cannot work (feeds employment) and
may infect nobody yet (no contagion in M5). Accident: base hazard by stage, raised when the week's verb is work, lowered by athleticism;
the death event carries the verb as cause label. Childbirth: risk at birth scaled by constitution/age/medicine. Old age: rising hazard in
elder/twilight bands (table, not exp/Gompertz). Infant/child mortality: high first-year hazard, sensitive to household hunger.

Decisions during build (tasks 10 and 11):
- Sickness progresses daily, not weekly: onset, severity, recovery and death are one draw per sick person per day; the data was tuned to daily steps.
- Mortality uses one stacked competing-risk draw per person per day on stream `life.mortality` (old age, then infant, then accident, by where the draw lands) instead of separate `life.accident` and infant streams. Trade-off: the draws are not independent across people, because one person's state change (a death or a different hazard) shifts the stream position for everyone processed after them; determinism is unaffected.
- Stress raises sickness onset through the psyche mood (bereavement lowers mood): `modifiers.stress` in mortality.json.
- The constitution longevity shift never pulls anyone into an old-age band before the first band's start age (a constitution-0 person of 44 has no old-age hazard).

### 5.5 Partnering, births, growth

- Courtship (weekly, `life.court` stream): adults in the same town, unmarried, within an age gap (data), score attraction from
  personality fit, shared values, proximity, status/wealth (data weights), existing opinion; chance of acceptance; on success a `spouse`
  tie, a household merge/move (new household when both are leaving parents), a `life.marriage` event with causes. Rejections feed opinion.
- Births (daily): couples in the fertile range, probability per day from a data fertility curve x household food security x
  `fecundity` x spacing since last birth; pregnancy lasts 9 months (252 days) tracked by `pregnantUntil`; at term a child is spawned
  (`mayChangeEntities`), joins the mother's household, gets lineage record + genes + mind (inherited mix), emits `life.birth` (causes =
  marriage/conception event). Twins/multiples: data permille. Births are throttled by a soft food/housing cap so the world cannot
  explode (anti-goal), but the cap acts through hunger and fertility, not a hard limit.
- Growth: stage transitions emit `life.stage` events; youths may set up a household at marriage; orphans move to the nearest kin
  household (grandparent, sibling, aunt/uncle via the tree) else the town's poorest-ranked household (data rule).

### 5.6 Inheritance and houses

At a household head's death the household wallet (and inventory goods) passes by the estate rule in data: `equalSplit` (default) or
`primogeniture`. Heirs = living children (adult households first), else spouse, else siblings, else treasury sweep. Coin moves through
`ledger.post` only; inventory splits in whole units, remainder to eldest. Minors' shares are held by the guardian household. The
spouse keeps a data share first. Money conservation test runs for 300 years on several seeds.
Houses: a person's house = father's house (data switch for matrilineal); a founding couple of a new house when the first founder of
a name marries in unmarked. Yearly (`life.houses`) records `members`, summed household wealth, and status. A house with zero living
members becomes extinct (chronicle line "the House of X ended with Y"); rising/falling = wealth + members trend over generations.

### 5.7 Mind coupling

Verbs get a `stages` filter in `data/people/verbs.json`; children use new verbs (`play`, `learn`, `chore`) that drive needs/aptitude, and
elders tilt toward `pray`/`rest`/`help`. Kin and spouse opinions get a floor/ceiling from the tree (derived each week, not stored twice),
so family feuds and loyalty emerge; `quarrel` between kin raises a persistent grudge value that M8 will turn into crime.

### 5.10 Real-world factors, medicine, technology and careers (researched)

Research (historical demography; sources at the end) says pre-industrial mortality was driven mostly by infant/child deaths, nutrition,
urban crowding and sanitation, with medicine mattering late: effective medicine only arrives with germ theory/antisepsis (1860s+),
vaccination (1796+), antibiotics and transfusion (1940s+); earlier "doctors" helped little and could harm (e.g. childbed fever).
Birth spacing followed breastfeeding and wages (a child's death shortened the next interval; hard times lengthened it).
Decisions (include in M5 / later / skipped):

| Factor                                                   | Decision                      | How it appears in the game                                                                                                                                    |
| -------------------------------------------------------- | ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Nutrition of mother and child                            | **M5**                        | household hunger drives infant mortality, stunting of expressed genes, low birth survival                                                                     |
| Wealth / class gradient                                  | **M5**                        | household wealth shifts sickness and child survival, with a data caveat that rich infants are not always safer (wet-nursing, crowding)                        |
| Urban density and sanitation                             | **M5**                        | per-town `sanitation` (from tech tier + investment later) and crowding raise or lower sickness; towns pay an "urban penalty" until sanitation arrives         |
| Seasonality                                              | **M5**                        | each illness has seasonal weights (summer flux, winter lung)                                                                                                  |
| Occupation hazards                                       | **M5 basic**, M6 detailed     | accident hazard rises in work weeks; trades get their own hazards with careers                                                                                |
| Birth spacing / breastfeeding                            | **M5**                        | a child's death shortens the mother's next interval; real wages/food security lengthen or shorten it                                                          |
| Age at marriage, maternal age, parity                    | **M5**                        | fertility and childbirth risk curves in data; marriage age is a cultural parameter                                                                            |
| Medicine level, midwives, healers, doctors               | **M5 hook**, M6+ full         | see below                                                                                                                                                     |
| Injury and disability                                    | **M5**                        | survivors of accidents and severe illness may keep an `impairment` that lowers expressed athleticism/yield, a lasting cost of bad luck                        |
| Grief and stress                                         | **M5**                        | losing a spouse/child/parent hits mood and social need in proportion to the opinion held; stress raises sickness susceptibility. Feeds the existing mind loop |
| Hereditary disease (rare gene-linked conditions)         | M5b                           | cheap to add on top of genes later                                                                                                                            |
| Contagion, quarantine, plague                            | M5b/M12 (spread), M9 (policy) | needs a contact network or polities                                                                                                                           |
| Murder, war, execution                                   | M8/M9                         | need justice and polities                                                                                                                                     |
| Pollution, industrial hazards, dementia, vices (alcohol) | later (tech era / M8+)        | no source system yet; deliberately not faked                                                                                                                  |
| Suicide                                                  | **skipped**                   | not modelled; a despair state is shown through mood, nothing more                                                                                             |

**Medicine matched to technology and careers (the "life's pain" ladder).** `data/people/medicine.json` defines tiers; each tier has
per-cause _efficacy_ (permille, may be zero or negative at early tiers) so progress relieves specific pains in the order history did:
T0 folk remedy and untrained midwives; T1 herbalists and bonesetters (injury survival); T2 learned physic and monastic hospitals
(small benefit, crowding downside); T3 public health and clean water (urban penalty, flux, fever); T4 germ theory and antisepsis
(childbirth, wound sepsis, surgery); T5 vaccination (pox hazard to near zero); T6 antibiotics and transfusion (lung, sepsis, hemorrhage).
Effective care in a town = tier efficacy x `careCapacity`, the number of practitioners per head. M5 ships a _thin_ practitioner hook:
a `practice` column (0 none, 1 midwife, 2 healer, 3 physician) filled by a minimal apprenticeship rule (needs the `study` or `help`
verb history plus an intelligence gate, a handful per town, paid like skilled work through the existing wage path). Without a
practitioner, a town falls back to household folk care at the tier's base. The tier is a world resource that advances from accumulated
town knowledge (scholars = people studying, weighted by intelligence), thresholds in data, and can slip back if scholars vanish. This is a
deliberately small stand-in that DESIGN §9 (knowledge as living, losable) later replaces; the interface (`techTier`, `careCapacity`,
per-cause efficacy) stays. **Roadmap proposal (needs your call):** add Medicine (midwife, healer, physician) as a fourth career track in
M6 next to Trade, Craft and Faith, so doctors climb and fall like any other rank and the M5 hook becomes a proper ladder.

### 5.8 Pipeline order (lineage world)

climate, weather, **aging**, needs, decide, census (excludes children/sick), production, wages, market, **hunger(lineage)**,
**conditions**, **mortality**, **courtship** (weekly), **births**, prices, opinions, **houses** (yearly). Pipeline signature changes
only for this world; version bumped and explained in PROGRESS.md.

### 5.9 CLI / chronicle

`pnpm sim --seed 42 --years 300 --world lineage --chronicle [--demography] [--houses] [--tree <house|auto>]`: demography block
(population by stage, births/deaths per cause, life expectancy, infant mortality, TFR), top houses by wealth/size and extinct houses,
and an ASCII family tree of the longest descent (>= 10 generations in the acceptance run). Chronicle gets yearly births/deaths and
house milestones. Presentation text lives in data.

## 6. Acceptance (tests first)

- Determinism: same seed same hash; `verify` mode a year; snapshot mid-run == straight run; replay with a lost harvest == straight run.
- Invariants: every living person has exactly one lineage record and valid parents (ancestor birth < descendant birth); spouse symmetric
  and both alive; `members` equals live persons per household; pregnancy implies a living mother and a living-or-recorded father; genes
  in 0-255; dead have `deathTick >= birthTick`; money conserved 300 years; no floats/NaN in state.
- Genetics (property + statistical, 200 seeds): mid-parent/offspring correlation within data heritability +-tolerance; offspring mean
  regresses; mutation rate matches data; stunting changes expressed but not stored gene.
- Demography (several seeds, 300 y): population stays within [0.5x, 4x] of start with no extinction on >=95% of seeds; life expectancy
  at birth 30-50; infant mortality 100-300 permille; completed fertility 3-6; each cause of death present and none > 60% of deaths;
  age pyramid shape (more young than old).
- Family lines: >= 10 generations exist on the default seed within 300 years; houses show both growth and extinction across seeds;
  200-seed variance check that final house-size distributions and cause-of-death mixes differ.
- Genes live: high-athleticism groups yield more and have fewer accidents; high-intelligence study more (statistical, controlled).
- Medicine/tech (data-driven, run with a forced tier schedule): childbirth, pox, flux and sepsis deaths fall at the tiers that target them and not before; T2 can raise crowding deaths; a town without practitioners fares worse than one with; infant mortality is higher in poor households in famine years; a child's death shortens the next birth interval; bereavement lowers mood in proportion to the opinion held.
- M3/M4 goldens unchanged; new golden `m5.golden.json` (seed 42, N years, lost year) documented in PROGRESS.md.
- Final: `pnpm check` and `pnpm sim --seed 42 --ticks 10000`, plus a read of the 300-year chronicle (boring history => fix rules first).

## 7. Risks (called out so they are decided early)

- Performance: more people and births make a 300-year run slower than M4's 74 s per 200 y; target <= ~3 min for 300 y; the lineage
  archive and 10-generation requirement force >= ~250 simulated years. Mitigation: SoA, no per-person objects, yearly/weekly cadences.
- Balance: demography will need a calibration pass (fertility vs food); budgeted as part of the milestone, tuned in data not tests.
- Design disagreement noted per CLAUDE.md: DESIGN lists "10-generation trees" in M5; with ~25-year generations that needs >= 250 years,
  longer than the usual 200-year check. Accepted: acceptance uses 300 years.

## 8. Left to the builder

Exact data tables (hazard bands, illnesses, fertility curve), the appearance gene set (read ART_BIBLE), orphan-placement rule details,
courtship scoring weights, the lineage record column list, and file layout under `packages/sim/src/lifecycle/` (small files).
Calls I made that you should check (new in this revision: the thin practitioner hook and knowledge-to-tier stand-in; suicide skipped; Medicine as a 4th M6 track is a proposal): new `lineage` world (not editing `life`); archive vs entity ids for the tree; constitution and
appearance genes added; patrilineal default houses; 300-year acceptance; no contagion/murder in M5.

## 9. Research sources (factor selection)

- Nutrition, infant/child mortality and class gradients: NBER working papers on pre-industrial and long-run mortality (https://www.nber.org/papers/w1802.pdf, https://www.nber.org/papers/w1402.pdf); Fogel/McKeown debate summarised there.
- Sanitation, germ theory, vaccination, antibiotics, maternal mortality: CFR overview (https://www.cfr.org/education/learn/reading/how-did-humans-come-live-longer-and-healthier-lives), Harvard Public Health history (https://hsph.harvard.edu/news/innovations-through-public-health-history/).
- Birth spacing, breastfeeding, wages and fertility: Cinnirella, Klemp and Weisdorf, "Malthus in the Bedroom" (https://web.econ.ku.dk/klemp/doc/Malthus_in_the_Bedroom-Cinnirella_Klemp_Weisdorf.pdf); rural Bologna study (https://pubmed.ncbi.nlm.nih.gov/22530256/).
- Not found in the searches (judgement calls, tuned in data): seasonality weights, urban penalty size, marriage-age norms. Numbers in `data/` are plausible placeholders to calibrate against the demography targets, not citations.
