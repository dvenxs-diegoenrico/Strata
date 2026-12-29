# Children and the law, stage A: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** children of 7 to 15 now and then steal something small for a reason that is told, and the law answers by age, forgetting it when they come of age.

**Architecture:** a new rule layer `minors` (`campaign/minors.rs` + `minors/`) with its data in `data/world/minors.json`. Children's thefts run on their weekly day right after `weekly_crime` and hand
their `Offence`s to `weekly_rumors`. The sentence of any seen theft goes through one function that reads the thief's age and the town's full age. Records live in the layer, never in `traits` or `values`.

**Tech Stack:** Rust (`packages/sim-rust`), JSON data. No new dependencies.

**Spec:** `docs/superpowers/specs/2026-12-29-minors-and-the-law-design.md`, parts 1, 4, 9, 12 and 15, and "Settled" 2, 4, 5, 6.

## Global Constraints

- All hard rules of `CLAUDE.md`: pure sim, named streams, integer money through the ledger, ascending ids, events with `cause`, only `+ - * /` and `sqrt`.
- Option `minors`; second flag word, the next free bit in `replay/format2.rs` on main when it is built (0-15 are taken and 16-17 spoken for, 2026-12-29); needs `justice` and `rumors`. Own stream `campaign.minors`. Off in `GAME` and out of `ALL` until stage D.
- With the layer off, `strata-report --juego` is byte-identical to before and every frozen save replays. No frozen save of `minors` before it goes on in new games.
- No violence against children, in rules or words. Suspicion alone never brings a sentence.
- People from 16 steal by today's rules (`laws.json`), whatever the town's full age. Theft by a child: at most 60 coins.
- With `psyche` off nothing of the mind is read; `known` is respected: no text names an unseen thief to who cannot know.
- UI text Spanish; files under 400 lines; data validated when read, with no `unwrap` on saves.

## Review Focus

1. The home has fewer coins than half the fine: it pays nothing and the child works instead; no coin is created or lost (Task 3).
2. The child or the owner dies, or either home moves town, with weeks of work owed: the debt ends, nothing dangles (Task 3).
3. A child reaches full age with work still owed: it ends with the record (Task 3).
4. The followed life is a child who steals in a week the player had planned: the theft is told, the plan is kept, and the game does not stop to ask (Task 2; asking is stage D).
5. A child whose parents are both dead: whoever they live with pays; a home with no adult pays nothing and the child gets the warning or the work (Task 3).

---

### Task 1: The layer, its data and its save flag

**Files:** Create `packages/sim-rust/src/campaign/minors.rs`, `packages/sim-rust/src/campaign/minors/rules.rs`, `data/world/minors.json`, `packages/sim-rust/tests/minors.rs`. Modify `campaign/mod.rs`,
`campaign/state.rs`, `lab.rs` (`LAYERS`), `replay.rs`, `replay/format2.rs`, `rule_files.rs`, `apps/bevy/src/lab/workshop.rs` (`tool`: an existing prop). Follow `childhood_surprises` in each: it is the last layer wired.

**Interfaces, produces:**
- `CampaignOptions::minors: bool`; `Campaign::minors_enabled(&self) -> bool`
- `minors::rules::minors() -> &'static MinorRules`, with the fields of the data below in camelCase
- `Campaign::full_age(&self, town: usize) -> u32` (16 in every town until stage C)

Data (first values; the last column of Task 4 may move the chances):

```json
{
  "note": "Los menores y la ley (capa minors). Las probabilidades van en cienmilésimas por semana.",
  "fromAge": 7, "adultTheftAge": 16, "halfFromAge": 12, "fullAge": 16, "takeCap": 60,
  "chances": { "hunger": 200, "sibling": 150, "example": 20, "upset": 20, "dare": 10, "wanting": 5 },
  "siblingUnderAge": 7, "exampleWeeks": 96, "dareAgesApart": 3, "dareOpinion": 30, "dareTrait": 60, "upsetFrom": 100,
  "warning": { "familyStanding": -2, "townStanding": -2 },
  "half": { "finePercent": 50, "weeksFrom": 2, "weeksTo": 6, "coinsPerWeek": 20, "familyStanding": -5, "townStanding": -10 },
  "gossip": { "toldFromAge": 7, "strengthPercent": 50 }
}
```

- [ ] **Step 1:** failing tests in `tests/minors.rs`: `the_layer_is_kept_in_a_save` (a game with it, one year, saved and loaded: `Fidelity::Verified`, same digest, `minors_enabled()`), `without_what_it_needs_it_stays_off`
  (`minors` without `rumors` gives `!minors_enabled()`), and in `rules.rs` `bad_data_is_refused` (`fromAge` above `halfFromAge`; `weeksFrom` above `weeksTo`; `takeCap` 0: each an `Err`).
- [ ] **Step 2:** run `cargo test --release -p strata-sim --test minors`: fails to compile, no field `minors`.
- [ ] **Step 3:** wire the layer; `fn parse(text: &str) -> Result<MinorRules, String>` checks the data.
- [ ] **Step 4:** the same command passes, and so do `--test rule_lists --test save_format --test save_fixtures` and `cargo test -p strata-bevy lab`.
- [ ] **Step 5:** commit "Add the layer for children and the law, with nothing in it yet".

### Task 2: Why a child takes something

**Files:** Create `campaign/minors/thefts.rs`, `campaign/minors/tests.rs`. Modify `campaign/mod.rs` (day order), `campaign/justice.rs` (`steal` takes the cap and the reason's cause).

**Interfaces**
- Consumes: Task 1; `justice::morals`, `easy_home`, `desperate`; `Offence`.
- Produces: `pub enum Reason { Hunger, Sibling(usize), Example(usize), Upset, Dare(usize), Wanting }`; `Campaign::reason_to_steal(&self, world: &World, child: usize) -> Option<Reason>` (the first that holds, in that order; no dice; `Wanting` always holds);
  `Campaign::weekly_young_thefts(&mut self, world: &mut World) -> Vec<Offence>`, called between `weekly_crime` and `weekly_rumors`, its offences after the adults';
  `MinorTotals { thefts: u32, by_reason: [u32; 6], seen: u32, warnings: u32, halves: u32, work_weeks: u32 }` through `Campaign::minor_totals()`.

What each reason needs: *Hunger* their `hunger > 0`; *Sibling* the hungriest member of the home under 7 with `hunger > 0`; *Example* somebody at home with a `Justice` sentence in the last 96 weeks; *Upset* (only with `psyche`) anger or grief of 100 or more;
*Dare* a living friend of the town within 3 years of age, with an opinion of 30 or more and trait 0 of 60 or more, the lowest id among the best liked. The chance is the reason's × (255 − morals) / 255, one roll of 100 000 per child and week, whatever
the reason; a second roll chooses the home and a third whether the guard sees it, drawn only when the first succeeds. The take is the adult's, capped at 60.

The event is a `Crime` with actors `[child, owner]`; its cause is what gave the reason (the hunger, the sentence), else none. Texts, with `{n}` the child, `{t}` the coins and an age in words of the child ("de 9 años"):
- seen: `{n}, de {a} años, intentó llevarse {t} monedas de un hogar vecino{why}.`; unseen: `{n}, de {a} años, se llevó {t} monedas de un hogar vecino{why} y nadie lo vio.`
- `{why}`: hunger ` porque pasaba hambre`; sibling ` para dar de comer a {s}`; example ` como había visto hacer en casa`; upset ` en un mal momento`; dare ` por un reto de {f}`; wanting, nothing.

- [ ] **Step 1:** failing tests in `minors/tests.rs`: `each_reason_is_found_and_the_strongest_wins` (a case per reason, and hunger over a dare); `nobody_under_seven_or_over_fifteen_steals_here` (chances at 100 000 for a year: every young thief is 7 to 15);
  `a_child_takes_at_most_sixty_and_no_coin_is_lost` (same setup: every loss ≤ 60, `total_coins` constant); `the_scrupulous_steal_less` (traits and values at 100 against 0); `a_followed_child_keeps_their_plan` (with `choices`: nothing waits, `begin_year`'s plan is unchanged after the theft).
- [ ] **Step 2:** `cargo test --release -p strata-sim minors` fails: no `reason_to_steal`.
- [ ] **Step 3:** write `thefts.rs`.
- [ ] **Step 4:** the same passes, with `--test justice --test rumors --test save_fixtures`.
- [ ] **Step 5:** commit "Let a child take something small, for a reason that is told".

### Task 3: What the law does by age, and the clean start

**Files:** Create `campaign/minors/sentence.rs`, `campaign/minors/record.rs`. Modify `campaign/justice.rs` (the seen branch of `steal` asks `sentence_for`), `campaign/people.rs` (weekly choice: a week owed is a `Chore`), wherever a child grows up or dies (`end_childhood`'s callers).

**Interfaces**
- Produces: `pub enum Sentence { Warning, Half { fine: u64 }, Work { weeks: u32 }, Full { fine: u64 } }`; `Campaign::sentence_for(&self, world: &World, thief: usize, take: u64) -> Sentence`;
  `pub struct Record { cases: Vec<usize>, owed: Option<(usize, u32)>, standing: [i8; 2] }` (events of each case, owner and weeks owed, standing taken); `Campaign::record_of(&self, person: usize) -> Option<&Record>`; `Campaign::clean_start(&mut self, world: &World, person: usize)`.

Rules: 7 to 11 `Warning`. From 12 to full age: `Half` with 50 % of the adult fine of that take if the home can pay it all, else `Work` of `take / 20` weeks within 2 to 6. From full age, `Full`, as today (and by the same code when the layer is off). Fines go to the treasury through the same transfer.
A person of 16 or more is only judged as young when the town's full age is higher. The home that pays is the thief's household; without anyone of 16 or more in it, it pays nothing: `Warning`, or `Work` from 12. A week of work replaces that week's activity, moves no coin and raises the owner's opinion by 4 through `move_opinion`;
the last one is an event caused by the sentence. The clean start happens once, on the day they reach the full age of their town: cases and owed weeks go, and the standing taken is given back; opinions and memories stay.

`Justice` texts: warning `La guardia de {town} sorprendió a {n}, de {a} años, y avisó a los suyos; no se llevó nada.` (nobody at home of age: `… y le hizo una advertencia; …`); half `La guardia de {town} sorprendió a {n}, de {a} años: su hogar paga {f} monedas, la mitad de la multa; no se llevó nada.`;
work `La guardia de {town} sorprendió a {n}, de {a} años: trabajará {w} semanas para {o}; no se llevó nada.` Work done: `{n} terminó las semanas de trabajo que debía a {o}.` Clean start: `{n} llega a la edad de responder por sí y {town} olvida lo que hizo de niño.` (feminine `de niña`), only for who had a record.
A warning gives the mind no tone; half and work give −1, as an adult's fine.

- [ ] **Step 1:** failing tests: `the_same_theft_is_judged_by_age` (ages 7, 11, 12, 15, 16 give Warning, Warning, Half, Half, Full, fines 0, 0, f/2, f/2, f); `a_home_that_cannot_pay_sends_the_child_to_work` (coins below half: 2 to 6 weeks, the home keeps every coin); `the_weeks_owed_are_worked_and_told`;
  `work_ends_with_whoever_dies_or_leaves` (child, owner, and each home moving town); `full_age_wipes_the_slate_but_not_what_people_think`; `an_orphan_answers_with_the_home_that_took_them_in`; `sixteen_steals_as_an_adult_where_the_young_answer_until_eighteen` (with `full_age` set to 18 in the test: take up to 300, sentence `Half`).
- [ ] **Step 2:** `cargo test --release -p strata-sim minors` fails: no `sentence_for`.
- [ ] **Step 3:** write both files; keep the adult path in `justice.rs` as it reads now.
- [ ] **Step 4:** the same passes, with `--test justice --test careers --test childhood --test save_fixtures`; the digest of `strata-report --juego` without the layer is unchanged.
- [ ] **Step 5:** commit "Judge the young by their age and forget it when they grow up".

### Task 4: Gossip, a report, and how often it happens

**Files:** Modify `campaign/rumors.rs`, `packages/sim-rust/src/bin/strata-report.rs` (only an argument that is not a rule: `--minors-list`), `docs/PROGRESS.md`, `docs/REPERCUSIONES.md`, `CLAUDE.md`. Create `packages/sim-rust/src/reports/minors.rs`.

**Interfaces, produces:** `reports::minors::cases(&World) -> Vec<Case>` with `Case { event, child, age, reason, owner, sentence }`, ascending by event.

Rules: with the layer on, a tale about somebody under 7 is started as today and never retold; one about somebody under the full age is believed at half its strength (`strengthPercent`), its opinion cost halved with it. Any age can still be suspected.

- [ ] **Step 1:** failing tests in `minors/tests.rs`: `a_tale_about_a_small_child_goes_no_further` (believers stay 1 after six weeks), `a_tale_about_a_child_is_believed_by_halves` (the listener's belief is half of what the same tale gives about an adult), `a_newborn_can_still_be_suspected`.
- [ ] **Step 2:** run them: the first two fail.
- [ ] **Step 3:** change `weekly_rumors`; write the report.
- [ ] **Step 4:** they pass, with `--test rumors`.
- [ ] **Step 5:** 12 seeds × 100 years, `game` against `game,minors`: share of people who reached 16 and had stolen before (aim 3 to 10 %), reasons (hunger first), cases judged per 100 people and year (at most 1), thefts by adults, riots, time (under +3 %). If an aim is missed, move `chances` by what a row means and never on one seed; write the table in `docs/PROGRESS.md`.
- [ ] **Step 6:** read 20 cases of two islands as a player would, and fix what reads badly.
- [ ] **Step 7:** full checks of `CLAUDE.md` (Workflow), documents, commit "Halve the gossip about children, and measure how often they steal".
