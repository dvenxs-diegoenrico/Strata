# M5 Lifecycle Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A new `lineage` world where people are born, age, partner, fall sick, get hurt, die and leave heirs, genes (intelligence, athleticism, constitution, appearance) are hereditary, house names rise and fall over 10+ generations, and medicine/technology relieve specific causes of death in historical order.

**Architecture:** `createLineageDefinition` reuses the M3 world and M4 mind systems and adds the systems in `packages/sim/src/lifecycle/`. Every death goes through one `killPerson`. A permanent `lineage` archive (one entity per person ever born) backs the family tree. All rules/numbers live in `data/people/*.json` behind Zod schemas (schema before data). M3/M4 code, snapshots and goldens are untouched.

**Tech Stack:** TypeScript strict, Zod, Vitest + fast-check, pnpm workspace (`@strata/sim`, `@strata/cli`, `tests/`).

**Spec:** `docs/superpowers/specs/2026-12-01-m5-lifecycle-design.md` (section numbers below refer to it).

## Global Constraints

- `packages/sim` is pure: no DOM, `Date`, `performance`, `Math.random`, timers, `process`, `node:*`, I/O. Only `zod` as dependency.
- Randomness only from named streams (`ctx.rng(name)`, declared in `System.streams`); new streams: `life.gene`, `life.birth`, `life.court`, `life.sickness`, `life.accident`, `life.mortality`, `life.genesis`, `life.practice`. A stream never shared across purposes.
- Money = integer minor units; transfers only via `ledgerOf(...).post/mint/burn/sweep`; never despawn a funded account (sweep first). Conservation runs in `World.assertConsistent`.
- Floats: only `+ - * /`, `Math.sqrt/fround/imul/floor/ceil/trunc/abs/min/max`. No `exp/log/pow/sin/...`. No NaN/Infinity in state. Hazards are integer parts-per-million tables.
- No `for...in`; every `.sort()` takes a comparator; store iteration is ascending index; collect ids first, then `despawn` (structural changes during iteration throw).
- Each system declares `reads`/`writes`/`streams` (and `mayChangeEntities` if it spawns/despawns); no state in closures.
- Every significant change emits an event with `causes: EventId[]`.
- Time: 1 tick = 1 hour; 24 h/day, 7 d/week, 4 wk/month, 12 mo/year (336-day year, 8064 ticks). Pregnancy = 252 days.
- TypeScript strict, no `any`/`@ts-ignore`, files < 400 lines, Prettier + ESLint clean (`pnpm format`).
- Never edit a golden hash to pass without a PROGRESS.md/commit explanation. Never skip/loosen a failing test.
- `data/` is content; new schemas first. Snapshot format/pipeline change for the new world only; bump + explain in PROGRESS.md.
- Commit messages: imperative, explain why; end with the attribution lines the session reminder gives.
- Acceptance command at the end: `pnpm check` AND `pnpm sim --seed 42 --ticks 10000`, real output reported.

## Review Focus

1. Tiny/odd worlds: a 1-household world or a town whose only adults die: no crash, extinction reported, no negative counts.
2. Orphans and unfunded heads: a household head dying with only minors, or with no kin at all, must still conserve money and re-home or dissolve the household.
3. Pregnancy edge cases: mother dies while pregnant (child lost, event logged); father dies before term (child still born, `father` recorded); snapshot/restore mid-pregnancy equals a straight run.
4. Entity capacity: the lineage archive consumes entity slots; births must stop gracefully near `maxEntities` (event, no throw) and a 300-year run must stay under the cap.
5. Extreme gene/data values: genes 0 and 255, all-zero hazards (no deaths), all-max hazards (everyone dies): systems must not divide by zero or emit NaN.

---

## File Structure

New, all under `packages/sim/src/lifecycle/` unless noted (each < 400 lines):
`dataSchemas.ts` (Zod for the 4 data files + surnames), `schema.ts` (tokens + event types), `genes.ts` (pure gene math), `lineage.ts` (archive records, tree queries, generation depth), `houses.ts`, `hazard.ts` (ppm hazard math), `death.ts` (`killPerson`), `estate.ts` (inheritance), `medicine.ts` (tiers, efficacy, care), `genesis.ts` (founder ages/couples/genes), `childMind.ts` (heritable mind for newborns), `systems/{aging,lineageCensus,lineageHunger,medicine,conditions,mortality,courtship,births,bereavement,housesYearly}.ts`, `definition.ts` (`createLineageDefinition`), `demography.ts` (`summarizeLife`, tree rendering), `index.ts`. Data: `data/people/{lifecycle,genes,mortality,medicine,surnames}.json`. Tests live beside code as `*.test.ts`; acceptance in `tests/lineage/`. Modified: `packages/sim/src/index.ts` (exports), `packages/cli/src/{args,run}.ts`, `docs/PROGRESS.md`, `CLAUDE.md` (command line).

Key shared types (defined in the task that produces them):
`type LifeTokens = WorldTokens & MindTokens & LifeStores & { compiled: CompiledMind; life: LifeData }`.

---

### Task 1: Lifecycle + genes data schemas and data files

**Files:** Create `lifecycle/dataSchemas.ts` (part 1), `data/people/lifecycle.json`, `data/people/genes.json`, `data/people/surnames.json`; Test `lifecycle/dataSchemas.test.ts`.

**Interfaces:**

- Produces: `STAGE_IDS = ['infant','child','youth','young','prime','elder','twilight'] as const`; `LifecycleParams`, `GeneParams`; `parseLifecycleData(lifecycle: unknown, genes: unknown, surnames: unknown): { lifecycle: LifecycleParams; genes: GeneParams; surnames: readonly string[] }`; `stageOf(ageYears: number, p: LifecycleParams): number` (index into STAGE_IDS).
- `lifecycle.json` pins: stage start ages `[0,5,13,18,30,50,65]`; per-stage flags `{ works, marries, fertile, verbSet }` (works: youth+; marries: from 16 in data as `minMarryAge`); `gestationDays: 252`; `twinsPermille`; `fertility` curve as `{ age, perYearPermille }[]` points (linear interpolation, integer); `minBirthSpacingDays`; `courtship` weights (personality fit, shared values, proximity, wealth, age gap max `maxAgeGap`, `acceptBasePermille`); `estate: { rule: 'equalSplit'|'primogeniture', spouseSharePermille }`; `houseLine: 'patrilineal'|'matrilineal'`; `softCapPerTownPermille` (crowding throttle on fertility).
- `genes.json` pins: gene ids `intelligence, athleticism, constitution, build, complexion, hair, eyes`; `founder: { mean, spread }`; `heredity: { segregation, regressionPermille, mutationPermille, mutationStep }`; `effects`: `{ athleticismYieldPermille, athleticismAccidentPermille, intelligenceStudyWeight, intelligenceRecoveryPermille, constitutionSicknessPermille, constitutionBirthPermille }`; `stunting: { hungerAbove, maxPenalty }`.

- [ ] **Step 1: Write failing tests** `dataSchemas.test.ts`: `it('stage starts are strictly ascending and begin at 0')`, `it('rejects a fertility curve that is not sorted by age')`, `it('rejects unknown keys (strict)')`, `it('rejects gene values outside 0..255 and permille outside 0..1000')`, `it('stageOf maps 4->infant, 5->child, 17->youth, 64->elder, 65->twilight')`, `it('loads the real data files')` (reads the three JSON files from `data/people`).
- [ ] **Step 2:** Run `pnpm vitest run packages/sim/src/lifecycle/dataSchemas.test.ts` → FAIL (module missing).
- [ ] **Step 3:** Implement schemas with `z.strictObject`, integers only; refine ordering rules; implement `stageOf`. Then write the three JSON files (numbers: plausible placeholders, tuned in Task 17).
- [ ] **Step 4:** Run the test → PASS. `pnpm typecheck && pnpm lint`.
- [ ] **Step 5:** Commit `Add lifecycle and gene data schemas and content (M5)`.

### Task 2: Mortality + medicine data schemas and data files

**Files:** Extend `lifecycle/dataSchemas.ts` (or `dataSchemas2.ts` if > 400 lines), `data/people/mortality.json`, `data/people/medicine.json`; Test `dataSchemas.test.ts`.

**Interfaces:**

- Produces: `MortalityData { causes: Cause[]; illnesses: Illness[]; bands: HazardBand[]; modifiers: ... }`, `MedicineData { tiers: Tier[]; knowledge: { perScholarPoints, thresholds: number[], decayPermillePerYear }; practitioners: { perTownPermille, ... } }`; `parseMortalityData(mortality: unknown, medicine: unknown): { mortality: MortalityData; medicine: MedicineData }`; `CAUSE_KINDS = ['age','hazard','condition','famine','childbirth']`.
- `mortality.json` pins (spec 5.4/5.10): causes registry ids: `old_age, famine, infant, childbirth, accident, sickness`; per-stage yearly hazards `perYearPermille` for `old_age`, `infant`(first year, scaled by household hunger), `accident` (base, `workWeekFactorPermille`), `childbirth` (per birth, age/parity bands); `illnesses`: `fever, flux, lung, pox, wound` each with `{ seasonWeights[4], onsetPerYearPermille by stage, severityStep, recoverPermille, killPermille, canWork, causeEfficacyKey }`; modifiers: hunger, crowding, wealth, constitution; `impairmentChancePermille`.
- `medicine.json` pins the T0..T6 ladder of spec 5.10; each tier has `efficacyPermille` per cause/illness id (may be 0 or negative: T2 crowding downside, pre-T4 childbed sepsis modifier), `sanitation` value, and an `unlockKnowledge` threshold; `pox` efficacy goes to ~1000 at T5; `childbirth` and `wound` high at T4/T6.

- [ ] **Step 1: Failing tests:** `it('every illness references a declared cause efficacy key')`, `it('tiers are ordered and thresholds ascend')`, `it('allows negative efficacy but not below -1000 or above 1000')`, `it('rejects a hazard band that skips an age range')`, `it('loads the real data files')`.
- [ ] **Step 2:** Run → FAIL. **Step 3:** Implement schemas + data. **Step 4:** PASS, typecheck, lint. **Step 5:** Commit `Add mortality and medicine data schemas and content (M5)`.

### Task 3: Hazard math

**Files:** Create `lifecycle/hazard.ts`, `hazard.test.ts`.

**Interfaces:** Produces `hazardPpmPerDay(perYearPermille: number): number` (integer ppm per day = `floor(perYearPermille * 1000 / 336)`); `modify(ppm: number, factorPermille: number): number` (integer, clamps ≥0); `roll(rng: Rng, ppm: number): boolean` (`rng.nextRange(0, 999_999) < ppm`); `applyEfficacy(ppm: number, efficacyPermille: number, carePermille: number): number` = `ppm * (1000 - efficacy*care/1000) / 1000`, floored, never negative, efficacy may be negative (raises hazard).

- [ ] **Step 1: Tests** (`hazard.test.ts`): `hazardPpmPerDay(0)===0`, `hazardPpmPerDay(336)===1000`; property (fast-check): `0 <= modify(p, f)`, results are safe integers; `applyEfficacy(1000, 1000, 1000) === 0`; `applyEfficacy(1000, -500, 1000) === 1500`; `roll` over 200k draws with ppm 10_000 lands within 1% ±0.2 of 10_000 hits per million (tolerance stated in test); `roll(rng, 0)` is never true, `roll(rng, 1_000_000)` always true.
- [ ] **Step 2:** FAIL. **Step 3:** Implement. **Step 4:** PASS. **Step 5:** Commit.

### Task 4: Genes

**Files:** Create `lifecycle/genes.ts`, `genes.test.ts`.

**Interfaces:** Consumes `GeneParams` (Task 1), `Rng`. Produces `GENE_IDS` (the 7 ids); `type GeneRow = Record<(typeof GENE_IDS)[number], number>`; `drawFounderGenes(rng: Rng, p: GeneParams): GeneRow`; `inheritGenes(rng: Rng, mother: GeneRow, father: GeneRow, p: GeneParams): GeneRow` (spec 5.3: mid-parent + per-parent segregation offset, `regressionPermille` toward `founder.mean`, rare mutation, clamp 0..255, fixed draw order = GENE_IDS order); `expressed(gene: number, stunting: number): number` (`max(0, gene - stunting)`).

- [ ] **Step 1: Tests:** `it('children stay in 0..255 for all parent extremes')` (fast-check over 0..255 parents), `it('offspring mean equals mid-parent pulled toward the population mean')` (10k children of fixed parents 200 and 100: mean within ±3 of expected from formula), `it('mid-parent regression: children of top-decile parents average below their parents')`, `it('mutation fires at the configured rate within tolerance')`, `it('is deterministic for a given stream state')`, `it('expressed never exceeds the stored gene and never goes below 0')`, `it('draw order is fixed: changing nothing else gives the same row')`.
- [ ] **Step 2:** FAIL. **Step 3:** Implement integer arithmetic only. **Step 4:** PASS. **Step 5:** Commit.

### Task 5: Tokens, stores and lineage queries

**Files:** Create `lifecycle/schema.ts`, `lifecycle/lineage.ts`, `lineage.test.ts`; Test `schema` via `lineage.test.ts`.

**Interfaces:**

- `createLifeTokens(causeIds: readonly string[], illnessIds: readonly string[])` returns: `lineage` store (`mother, father` f64, `birthTick`, `deathTick` f64, `cause` u8, `house` f64, `sex` u8 (0 f,1 m), + one u8 column per gene id), `vita` (on person: `lineage` f64 link, `practice` u8 0..3, `impairment` u8, `stunting` u8, `lastBirthTick` f64), `kin` (on person: `spouse` f64, `pregnantUntil` f64, `unbornFather` f64), `condition` (on person: `illness` u8, `severity` u8, `since` f64), `house` (`name` u16, `founder` f64, `members` u16, `peakMembers` u16, `wealth` f64, `status` u8 0 alive/1 extinct, `extinctTick` f64), `townHealth` (on town: `sanitation` u8, `careCapacity` u16), `medicine` resource (`techTier` u8, `knowledge` f64), `lifeTally` resource (births, deaths, marriages, widowed, orphaned, `died_<cause>` per cause, `capBlocked`, extinct houses).
- `LIFE_EVENT_TYPES = ['person.died','life.birth','life.marriage','life.stage','life.sick','life.recovered','life.impaired','life.houseExtinct','life.techTier','life.capBlocked','life.bereaved']`.
- `lineage.ts` produces: `addLineage(ctx|world, t, rec: LineageInit): EntityId`; `ancestorsOf(world, t, id, depth)`, `generationDepth(world, t, id): number` (longest chain of ancestors), `longestDescent(world, t): { root: EntityId; generations: number }`, `childrenOf(world, t, id): EntityId[]` (sorted ascending; built from a one-pass scan, not stored), `ageYears(birthTick: number, tick: number): number`.

- [ ] **Step 1: Tests (`lineage.test.ts`)** on a hand-built world of 4 generations: `generationDepth` returns 4; `longestDescent` picks the deepest; `childrenOf` sorted; `ageYears(0, 8064*3+10) === 3`; archive entities are never removed when persons despawn; `schema column names are valid and unique`.
- [ ] **Step 2:** FAIL. **Step 3:** Implement. **Step 4:** PASS. **Step 5:** Commit.

### Task 6: Genesis (founder ages, couples, genes, houses)

**Files:** Create `lifecycle/genesis.ts`, `childMind.ts` (stub with `drawChildMind` signature only if Task 12 needs it; implement here), `houses.ts`, `genesis.test.ts`.

**Interfaces:** Consumes `initWorld`, `seedMinds` (M4), Tasks 1,4,5. Produces `seedLineage(world: World, t: LifeTokens): void` — runs after `seedMinds`; for every household: founders get `sex` (alternating draw from `life.genesis`), synthetic `birthTick` (negative offset encoded as `0 - age` stored as an _epoch-shifted_ value: **birthTick is stored as `birthTick + EPOCH_TICKS`** with `EPOCH_TICKS = 100 * 8064`; document in `lineage.ts` and use `ageYears` only), the first two adults of a household become a couple (`kin.spouse` symmetric), the rest become children/elders so the age pyramid is plausible (data: `genesis.ageMix`), genes via `drawFounderGenes`, a `house` per household couple with a surname from `surnames.json` (cycled by draw, ids not strings: `name` is an index). `drawChildMind(c: CompiledMind, rng: Rng, mother: MindSeed['mind'], father: MindSeed['mind'], heritabilityPermille: number): MindSeed` (traits blend + noise, values drift to household, quirks random as `drawMind`).

- Also `houses.ts`: `addHouse(world, t, founder: EntityId, name: number): EntityId`, `houseOfChild(t, mother, father, rule)`.

- [ ] **Step 1: Tests:** `it('every person has exactly one lineage record and the link round-trips')`, `it('spouse is symmetric and the pair are adults')`, `it('founder ages cover several stages (pyramid, not a cohort)')`, `it('same seed same genesis')`, `it('drawChildMind keeps traits in 0..100 and correlates with parents over 2000 children')`.
- [ ] **Step 2:** FAIL. **Step 3:** Implement. **Step 4:** PASS. **Step 5:** Commit.

### Task 7: Death and inheritance

**Files:** Create `lifecycle/death.ts`, `lifecycle/estate.ts`, `death.test.ts`.

**Interfaces:** Produces `killPerson(ctx: SystemContext, t: LifeTokens, person: EntityId, cause: number, causes: readonly EventId[]): EventId` and `DEATH_ACCESS(t): { reads: AccessToken[]; writes: AccessToken[] }` (callers spread it into their declarations). Behaviour (spec 5.4/5.6): emit `person.died` (payload: cause label, age); write lineage `deathTick/cause`; decrement household `members` and house `members`; clear the spouse's `spouse` (emit `life.bereaved` for spouse/children/parents with the death event as cause); if the mother is pregnant, the pregnancy is lost (event); estate: if the dying person was the household's last adult member, run `settleEstate(ctx, t, household, rule)` via `ledgerOf`: heirs = living children's households (equal split or primogeniture), else spouse's, else siblings', else `ledger.sweep(hh, treasury)`; inventory goods split in whole units, remainder to eldest heir; minors are re-homed to the nearest kin household (grandparent, sibling, aunt/uncle by tree) else the town's household with fewest members; empty households are swept then despawned; finally `ctx.despawn(person)`.

- [ ] **Step 1: Tests:** `it('conserves money when a head with heirs dies')` (sum of wallets unchanged, `assertConsistent` passes); `it('splits equally between two heir households with the remainder to the eldest')`; `it('primogeniture gives all to the eldest')`; `it('orphans move to a grandparent household, else the smallest town household')`; `it('a lone person dying sweeps the household into the treasury and despawns it')`; `it('pregnant mother dying logs the lost pregnancy')`; `it('death event lists the supplied causes')`; property: random death sequences keep `members` equal to live persons per household.
- [ ] **Step 2:** FAIL. **Step 3:** Implement (collect-then-act, ascending ids). **Step 4:** PASS. **Step 5:** Commit.

### Task 8: Aging, lineage census, lineage hunger

**Files:** Create `systems/aging.ts`, `systems/lineageCensus.ts`, `systems/lineageHunger.ts`, tests `systems/aging.test.ts` etc.

**Interfaces:** `agingSystem(t: LifeTokens): System` (day cadence; on a person's stage change emits `life.stage`, sets `stunting` if hunger stayed above `genes.stunting.hungerAbove` through childhood, caps children's `employed`=0); `lineageCensusSystem(t): System` (replaces `censusSystem`: counts population, workers excluding children, sick-and-`canWork=false`, weighting workers by athleticism: `workers = floor(Σ (1000 + athleticismYieldPermille * (athl-128)/128) / 1000)`, elders at their stage factor); `lineageHungerSystem(t): System` (same hunger rules as M3, but dying persons go through `killPerson` with cause `famine`; infants/children hunger scaling from data).

- [ ] **Step 1: Tests:** `it('a child never counts as a worker')`; `it('a high-athleticism town produces measurably more workers than a low one with equal headcount')`; `it('starvation kills via killPerson and writes a lineage cause of famine')`; `it('stage events fire exactly once per stage')`; `it('sustained hunger in childhood lowers expressed genes but not stored genes')`.
- [ ] **Step 2–5:** FAIL, implement, PASS, commit.

### Task 9: Medicine tiers and practitioners

**Files:** Create `lifecycle/medicine.ts`, `systems/medicine.ts`, tests.

**Interfaces:** `efficacyPermille(tier: number, key: string, m: MedicineData): number`; `townCarePermille(capacity: number, population: number, tier: number, m: MedicineData): number` (practitioners per head x tier base, 0..1000, folk fallback = tier base only); `medicineSystem(t): System` (yearly: advance `knowledge` by Σ over persons whose last verb is `study` weighted by `intelligence`, minus decay; raise `techTier` at data thresholds, emit `life.techTier`; recompute `townHealth.sanitation` and `careCapacity`; assign `practice` by minimal apprenticeship: persons with `help`/`study` history, intelligence ≥ gate, up to `perTownPermille` of population, stream `life.practice`; practitioners keep `employed=1`).

- [ ] **Step 1: Tests:** `it('tier rises only when knowledge crosses its threshold and can slip back when scholars vanish')`; `it('a town without practitioners gets only folk care')`; `it('practitioner count never exceeds the data share')`; `it('negative efficacy raises the hazard (applyEfficacy integration)')`; `it('same seed same tier history')`.
- [ ] **Step 2–5.**

### Task 10: Conditions (sickness, impairment)

**Files:** Create `systems/conditions.ts`, test.

**Interfaces:** `conditionsSystem(t): System` (day cadence, stream `life.sickness`): onset hazard per person from `mortality.illnesses` onset × stage × season weight × crowding (town population / capacity) × hunger × wealth × `constitution` effect × (1 − sanitation effect) × bereavement stress; one illness at a time; weekly progression: recover (`recoverPermille` + intelligence/care), worsen, or die via `killPerson(..., cause 'sickness', causes: [onset event])`; survivors of severe illness/wounds may gain `impairment` (event `life.impaired`); sick people cannot work if `canWork` false (sets `employed`=0 for the week).

- [ ] **Step 1: Tests:** `it('all-zero onset data yields no illness')`; `it('all-max onset and kill data kills everyone without NaN or a throw')`; `it('flux and fever concentrate in the seasons their weights name')`; `it('higher constitution means lower onset over 5000 persons')`; `it('pox onset collapses once techTier reaches the vaccination tier')`; `it('deaths from sickness carry the onset event in causes')`.
- [ ] **Step 2–5.**

### Task 11: Mortality (old age, infancy, accident)

**Files:** Create `systems/mortality.ts`, test.

**Interfaces:** `mortalitySystem(t): System` (day cadence, streams `life.mortality`, `life.accident`): old-age hazard from stage bands (constitution shifts band by `constitutionSicknessPermille` data), infant/child hazard scaled by household hunger and wealth, accident hazard = base × (work-week factor if the person's week verb works) × athleticism factor × occupation (none yet), apply medicine efficacy for `accident`/`infant`; deaths via `killPerson`.

- [ ] **Step 1: Tests:** `it('nobody dies of old age before the first old-age band')`; `it('hazard curve: 70-year-olds die more than 40-year-olds over 10k trials')`; `it('athleticism lowers accident deaths')`; `it('hungry infants die more than fed infants')`; `it('zero hazards => zero deaths over a simulated year')`.
- [ ] **Step 2–5.**

### Task 12: Courtship and births

**Files:** Create `systems/courtship.ts`, `systems/births.ts`, tests.

**Interfaces:** `courtshipSystem(t): System` (week cadence, stream `life.court`): unmarried adults ≥ `minMarryAge` in the same town within `maxAgeGap`; attraction = weighted personality fit + shared values + proximity + wealth + opinion; acceptance chance; on success set symmetric `spouse`, create/merge households (new household funded by a dowry share through `ledger.post`), emit `life.marriage` (causes = both persons' last events), rejection nudges opinion; `birthsSystem(t, c: CompiledMind): System` (day cadence, streams `life.birth`, `life.gene`; `mayChangeEntities`): conception hazard from the fertility curve × food security × spacing since `lastBirthTick` (a dead child shortens it: spec 5.10) × crowding throttle; `pregnantUntil = tick + gestationDays*24`; at term spawn the child (twins by `twinsPermille`), `addLineage` with `inheritGenes`, person + mind + psyche via `drawChildMind`, house per `houseLine`, join the mother's household, childbirth risk through mortality data/medicine efficacy (`killPerson(mother,'childbirth')` and the infant may also be lost); blocks births (event `life.capBlocked`) when live+archive entities ≥ 90% of capacity.

- [ ] **Step 1: Tests:** `it('marriages are symmetric, same-town and respect the age gap')`; `it('a pregnant mother carries until exactly 252 days')`; `it('newborn genes lie between inheritance bounds and ancestors predate descendants')`; `it('father dying before term still gets his child recorded as father')`; `it('mother dying while pregnant loses the pregnancy')`; `it('capacity guard stops births at 90% without throwing')`; `it('a child death shortens the next birth interval')`; `it('twins share a birth tick and distinct lineage ids')`.
- [ ] **Step 2–5.**

### Task 13: Mind coupling (stage verbs, bereavement, kin)

**Files:** Modify `data/people/verbs.json` (add child verbs `play`, `learn`, `chore` and a `stages` filter), `packages/sim/src/mind/dataSchemas.ts` (optional `stages` field, default all), `mind/verbIndex.ts` only if the filter needs it; Create `systems/bereavement.ts`; tests in `mind/dataSchemas.test.ts` + `systems/bereavement.test.ts`.

**Interfaces:** `bereavementSystem(t): System` (event-driven: reads `life.bereaved` events this tick via `ctx` — if the kernel offers no event reads, `killPerson` writes a `psyche` mood/social hit directly instead; choose that and drop the system): hit = opinion strength of the deceased × data factor, plus a persistent `kin` floor/ceiling on opinions of living kin applied weekly by `opinionsSystem` wrapper.
Constraint: M4's `life` world data must stay byte-identical (the new verbs are added with `stages` so the existing world only loads verbs flagged for all stages; a separate `verbs.lineage.json` is allowed if that is simpler).

- [ ] **Step 1: Tests:** `it('M4 life world golden is unchanged')` (`tests/golden/golden.life.test.ts` still green); `it('children never choose work or quarrel')`; `it('losing a spouse lowers mood proportionally to the opinion held')`; `it('kin opinions never fall below the data floor')`.
- [ ] **Step 2–5.**

### Task 14: Yearly houses and chronicle events

**Files:** Create `systems/housesYearly.ts`, test.

**Interfaces:** `housesYearlySystem(t): System` (year cadence): recompute each house's live `members`, `peakMembers`, `wealth` (sum of household wallets of members); a house with 0 living members becomes `extinct`, emitting `life.houseExtinct` (causes = last death event). Produces data for `--houses`.

- [ ] **Step 1: Tests:** `it('an extinct house stays in the archive and is flagged once')`; `it('members equals living persons by house')`; `it('wealth is the sum of member households and conserved against the ledger')`.
- [ ] **Step 2–5.**

### Task 15: Definition, pipeline, exports

**Files:** Create `lifecycle/definition.ts`, `lifecycle/index.ts`; Modify `packages/sim/src/index.ts`; Test `lifecycle/definition.test.ts`.

**Interfaces:** `createLineageDefinition(data: WorldData, mind: MindData, life: LifeData): SimDefinition<LifeTokens>`; pipeline order (spec 5.8): `climate, weather, aging, needs, decide, lineageCensus, production, wages, market, lineageHunger, medicine(yearly), conditions, mortality, courtship(weekly), births, prices, opinions, housesYearly`; `init`: `initWorld`, `seedMinds`, `seedLineage`. New stores/resources go in the schema; **do not** alter M3/M4 definitions. Exports: `createLineageDefinition`, `parseLifeData`, `summarizeLife`, tree helpers.

- [ ] **Step 1: Tests:** `it('builds and runs 1 simulated year without throwing, verify mode on')` (uses `maxEntities: 65_536`); `it('all systems declare exactly what they touch (verify mode proves purity)')`; `it('M3 and M4 definitions and goldens are untouched')`.
- [ ] **Step 2–5.** Note in PROGRESS.md later: pipeline/snapshot signature differs for this world only.

### Task 16: Demography summary, CLI and chronicle

**Files:** Create `lifecycle/demography.ts`, `demography.test.ts`; Modify `packages/cli/src/args.ts` (`world: 'lineage'`, flags `--demography --houses --tree [<auto|lineage id>]`), `run.ts`, `packages/sim/src/world/chronicle.ts` only via a lineage-specific chronicle builder (new file `lifecycle/chronicle.ts`), `CLAUDE.md` commands line; test `packages/cli/src/cli.test.ts`.

**Interfaces:** `summarizeLife(world: World, t: LifeTokens): LifeSummary { population, byStage: number[7], births, deaths, deathsByCause: Record<string, number>, lifeExpectancyAtBirth, infantMortalityPermille, completedFertility, marriages, housesAlive, housesExtinct, topHouses: HouseRow[], longestGenerations, techTier }`; `renderTree(world, t, root: EntityId, maxGenerations: number): string[]` (ASCII, one line per person: name index, house, birth–death years, cause, genes summary); `renderDemography(s: LifeSummary): string[]`; `renderHouses(world, t, top: number): string[]`.

- [ ] **Step 1: Tests:** summary on a hand-made 3-generation world gives exact counts and life expectancy; `renderTree` prints all 10 generations of a synthetic chain with stable indentation (snapshot test); CLI parses `--world lineage --demography --houses --tree` and rejects `--tree` for other worlds with a `CliError`.
- [ ] **Step 2–5.**

### Task 17: Acceptance tests and calibration

**Files:** Create `tests/lineage/{helpers,determinism,invariants,genetics,demography,medicine}.test.ts`, `tests/golden/golden.lineage.test.ts` + `m5.golden.json`; Modify data files for calibration.

**Interfaces:** `lineageSim(seed, opts: { log?: boolean; verify?: boolean; maxEntities?: number })` (default `maxEntities: 65_536`).

- [ ] **Step 1: Write acceptance tests (spec 6):** determinism (same seed same hash; `verify` mode 1 year; snapshot mid-run == straight run including mid-pregnancy; replay with lost harvest == straight run); invariants over 300 years x 3 seeds (one lineage record per person, ancestors born before descendants, spouse symmetric and alive, `members` matches, pregnant implies living mother, genes 0..255, `deathTick >= birthTick`, money conserved, no NaN); genetics (200 seeds: offspring/mid-parent correlation within heritability ± tolerance, regression, mutation rate, stunting vs stored gene); demography (5 seeds, 300 y: population in [0.5x,4x] start with no extinction on ≥ 95%, life expectancy at birth 30–50, infant mortality 100–300‰, completed fertility 3–6, every cause appears, none > 60%, more young than old); family lines (default seed ≥ 10 generations in 300 y; houses both grow and go extinct across seeds; variance across 200 short seeds); genes live (athleticism → yield/accidents, intelligence → study, controlled); medicine (forced tier schedule: childbirth/pox/flux/sepsis fall at their tiers and not before; T2 crowding downside; no practitioners worse than some; infant mortality higher in poor households in famine years; bereavement lowers mood).
- [ ] **Step 2:** Run `pnpm vitest run tests/lineage` → expected FAIL on demography ranges before calibration.
- [ ] **Step 3:** Calibrate **data only** (`data/people/*.json`) until demography/medicine tests pass; never loosen a test. Record each change and the reason.
- [ ] **Step 4:** Create `m5.golden.json` (seed 42, 100 y, harvest lost year 3) from a real run and commit with an explanation; goldens `m1`–`m4` must be unchanged.
- [ ] **Step 5:** Commit `Calibrate lineage demography and add M5 acceptance tests`.

### Task 18: Chronicle read, performance, PROGRESS.md and final check

**Files:** Modify `docs/PROGRESS.md`.

- [ ] **Step 1:** Run `pnpm sim --seed 42 --years 300 --world lineage --chronicle --demography --houses --tree auto`; read the chronicle; if history is boring (one house dominates, no extinctions, same death cause everywhere), fix the rules in data first and re-run.
- [ ] **Step 2:** Record the 300-year run time (target ≤ ~3 min) and population/entity counts; if the archive exceeds 90% of `maxEntities`, raise the CLI default for this world and note it.
- [ ] **Step 3:** Write the M5 section of `docs/PROGRESS.md` (built, decisions, calibration changes, open questions, next step M5b; the roadmap proposal to add a Medicine track to M6).
- [ ] **Step 4:** Run `pnpm check` and `pnpm sim --seed 42 --ticks 10000`; paste the real output in the report. All goldens m1–m4 unchanged.
- [ ] **Step 5:** Commit `Complete Milestone 5: lifecycle, genes, family lines, medicine`.

---

## Self-review

- **Spec coverage:** 5.1 stages (T1,8), 5.2 stores (T5), 5.3 genes + effects (T4, 8, 11, 17), 5.4 deaths (T2,3,7,10,11), 5.5 courtship/births/growth (T12,13), 5.6 inheritance/houses (T7,14), 5.7 mind coupling (T13), 5.8 pipeline (T15), 5.9 CLI/chronicle (T16), 5.10 medicine/tech/practitioners (T2,9,10), section 6 acceptance (T17), risks (T17–18).
- **Type consistency:** `LifeTokens`, `killPerson`, `DEATH_ACCESS`, `addLineage`, `inheritGenes`, `efficacyPermille`, `applyEfficacy`, `summarizeLife` are named identically wherever consumed.
- **Gap noted for the builder:** if the kernel exposes no way for a system to read this tick's events, bereavement is written directly by `killPerson` (Task 13 states the fallback).
