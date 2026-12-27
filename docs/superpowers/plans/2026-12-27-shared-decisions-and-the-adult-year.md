# Shared decisions and the adult year — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** the player plans each year of the life they follow, and is asked when that life is tempted to steal or could marry.

**Architecture:** a new rule layer, `choices`, off by default. A year plan replaces some of a person's weekly activities; a
*moment* holds one decision between two days. Residents take the same paths without waiting. The panels draw both, and the
game stops the days while something waits.

**Tech Stack:** Rust (pinned toolchain), serde_json data, Bevy 0.20 for the game, `packages/panels` for the screens.

**Spec:** `docs/superpowers/specs/2026-12-27-one-world-many-seats-design.md`. This is part 1 of the five in its "Delivery".
Parts 2 to 5 (people, childhood, work and the other surprises, the Life screen and switching it on) get their own plans.

## Global Constraints

- All of `CLAUDE.md`, above all: old saves replay identically; coin conserved; named streams; no iteration over unordered
  collections; only `+ - * /` and `sqrt` on floats; content in `data/`; files under 400 lines; Spanish UI; no `unwrap` on player input.
- `choices` is **off** in `CampaignOptions::GAME` and in `ALL` until part 5 has measured it.
- Save: layout-2 extra flag bit **30** (29 belongs to the credit branch). Check `replay/format2.rs` on main first and take
  the next free bit if it is gone. Bit 31 stays unused, reserved in a comment to mean "another flag word follows".
- Command tags: 209 leaning, 210 answer, 211 begin the year, 212 leave to character. Check they are free on main.
- The seat is `Campaign::followed()`. Only with `choices` on does following mean holding a seat.
- One year is 48 weekly turns; free time is shown in days (weeks × 7).
- Realism: nothing is offered that a resident of that age, home and town could not do, and no event is invented.
- Other sessions work in this repo: `git fetch` before each merge or push, never force-push, work on your own branch.

## Review Focus

1. The followed person dies with a moment waiting or a plan running: the moment goes, nothing panics, the farewell opens. (Task 5)
2. The player follows someone else mid-year: the first life goes back to its own ways; the new one gets its own page. (Task 3)
3. A sick or starving year: planned weeks yield to the character and the page says they were lost. (Task 3)
4. Saving and loading while a moment waits: it is still waiting, with the same options. (Task 4)
5. Days running at 112 a second: not one birthday or moment is passed unasked. (Task 7)

## File structure

| File | Responsibility |
|---|---|
| `data/people/years.json` (new) | leanings, their weeks and text; weeks each stage of life already owes |
| `data/people/moments.json` (new) | texts, hunches and rates of the two moments |
| `packages/sim-rust/src/campaign/years.rs` (new) | the year plan: page, commands, which week goes to what |
| `packages/sim-rust/src/campaign/moments.rs` (new) | moments: hold, show, answer, expire, delegate |
| `campaign/{state,mod,people,justice,rumors}.rs` | the option, and the four hooks |
| `replay.rs`, `replay/{format2,loading}.rs`, `rule_files.rs`, `lab.rs`, `bin/strata-report.rs` | save, data fingerprint, Lab layer, report |
| `packages/panels/src/{year,moment}.rs` (new), `lib.rs`, `sheet.rs`, `command.rs`, `life.rs` | the two sheets and their buttons |
| `apps/bevy/src/{sim,panels,main,lib}.rs` | stop the days, open the sheet, `--decisiones` |
| `packages/sim-rust/tests/{years,moments}.rs` (new) | tests |

---

### Task 1: The `choices` layer, saved and off

**Files:** Modify `campaign/state.rs`, `campaign/mod.rs`, `replay.rs`, `replay/format2.rs`, `lab.rs`,
`bin/strata-report.rs` (`--choices`), and the test literals that list every option (`rg -l 'diet: false' packages/sim-rust/src`).
Test: `tests/years.rs`. Follow every place `diet` appears; it is the last layer added the same way.

**Interfaces — Produces:** `CampaignOptions::choices: bool`; `Campaign::choices_enabled(&self) -> bool`;
`const CHOICES: u32 = 1 << 30` in `format2.rs`; Lab layer `"choices"`, no requirements, text
"Decisiones: cada año y cada encrucijada los decide una persona, y si es la que sigues, te pregunta".

- [ ] **Step 1: Failing tests**
```rust
#[test] fn the_layer_is_off_in_the_game() {
    const { assert!(!CampaignOptions::GAME.choices && !CampaignOptions::ALL.choices) };
}
#[test] fn a_save_remembers_the_layer() {
    let on = CampaignOptions { choices: true, ..CampaignOptions::GAME };
    for options in [on, CampaignOptions::GAME] {
        let world = game(3, 1, options);
        let back = replay::restore(&replay::encode(&world)).unwrap();
        assert_eq!(back.campaign().unwrap().choices_enabled(), options.choices);
        assert_eq!(replay::state_digest(&back), replay::state_digest(&world));
    }
}
```
- [ ] **Step 2:** `cargo test --release -p strata-sim --test years` → does not compile (`choices` unknown).
- [ ] **Step 3:** Add the option, flag, Lab layer and `--choices`. If a Lab test pins the share code or the number of layers,
  append the layer last so existing codes keep their meaning.
- [ ] **Step 4:** the same command, plus `--test save_fixtures --test save_format --test lab` → all pass, no fixture touched.
- [ ] **Step 5:** Commit "Add the choices layer, off, with its save flag".

### Task 2: The page of the year

**Files:** Create `data/people/years.json`, `campaign/years.rs`. Modify `rule_files.rs`, `campaign/mod.rs`. Test: `tests/years.rs`.

**Interfaces — Produces:**
```rust
pub struct LeaningOption { pub index: usize, pub label: &'static str, pub gives: &'static str,
    pub costs: &'static str, pub days: u32, pub chosen: bool, pub blocked: Option<&'static str> }
pub struct YearPage { pub person: usize, pub age: u32, pub free_days: u32, pub left_days: u32,
    pub last_year: Vec<String>, pub options: Vec<LeaningOption>, pub begun: bool }
impl World { pub fn year_page(&self, person: usize) -> Option<YearPage>; }
```
`None` without the layer, for the dead, for anyone but the followed person, and once the game is over.

Data (`weeks` is the cost; `days = weeks * 7`):

| id | activity | weeks | label | gives |
|---|---|---|---|---|
| `labor` | work | 12 | Trabajar más | cosecha |
| `save` | thrift | 12 | Trabajar y gastar poco | comodidad y calma |
| `study` | study | 10 | Estudiar | oficio y saber |
| `people` | socialize | 6 | Estar con la gente | amistades |
| `help` | help | 6 | Echar una mano | te lo agradecen |
| `faith` | pray | 6 | Rezar | sentido |
| `rest` | rest | 6 | Descansar | energía |
| `wander` | loaf | 4 | Pasear sin rumbo | ánimo |
| `treat` | spend | 3 | Darse un gusto | comodidad |
| `rival` | quarrel | 2 | Plantar cara a un rival | que se sepa |
| `play` | play | 8 | Jugar | amistades |
| `learn` | learn | 11 | Aprender | letras y oficio |
| `chores` | chore | 7 | Ayudar en casa | constancia |

An option is listed only if `verbs()[activity].allows(stage)`. Before writing `gives`, check in the code that the activity
really does that (`make_decisions`, `careers.rs:636`, `discoveries.rs:704`, `letters.rs:260`) and correct the text if not;
`costs` says the coin (help, treat) or is empty. Blocked: `help` and `treat` when `coins <= reserve` ("En casa no alcanza
el dinero."), `rival` when nobody has opinion ≤ −50 ("No tienes rivales."), and any whose weeks exceed those left ("No te quedan días.").

Weeks already owed per stage: infant 44, child 20, youth 24, young 28, prime 30, elder 26, twilight 36; plus 3 for each
living child under five, at most 9. `free = 48 − owed`, never below 4. Owed weeks are not forced labour: the character
decides them as today.

- [ ] **Step 1: Failing tests** `free_days_shrink_with_small_children` (prime, none → `18 * 7`; with two under five → `12 * 7`);
  `a_page_offers_only_what_that_age_can_do` (age 30 has `study`, not `play`; age 8 the reverse); `nobody_else_gets_a_page`;
  `the_page_never_offers_more_than_the_home_can_pay`; `every_leaning_names_a_real_activity` (loads the data).
- [ ] **Step 2:** Run → fail. **Step 3:** Implement; register the file in `rule_files.rs`.
- [ ] **Step 4:** `--test years` and the `rule_files` test → pass. **Step 5:** Commit "Offer a page of leanings for each year of a followed life".

### Task 3: Living the year

**Files:** Modify `campaign/years.rs`, `campaign/people.rs` (`make_decisions`), `campaign/mod.rs` (`Input::{Lean, Begin}`),
`replay.rs`, `replay/loading.rs`. Test: `tests/years.rs`.

**Interfaces — Consumes:** Task 2. **Produces:**
```rust
impl World {
    pub fn lean(&mut self, person: usize, leaning: usize, on: bool) -> Result<(), &'static str>;
    pub fn begin_year(&mut self, person: usize) -> Result<(), &'static str>;
    pub fn year_due(&self, person: usize) -> bool; // a birthday passed, or the first page, and the year not begun
}
impl Campaign { fn planned(&mut self, person: usize) -> Option<Activity>; }
```
Records: tag 209 `person << 7 | leaning << 1 | on`, tag 211 `person`.

Rules: `lean` works before and during the year; turning one off gives back only weeks not yet lived. In `make_decisions`
**always call `choose` first** so the decision stream takes the same rolls, then replace its answer with `planned`, unless a
`pending` order exists, `hunger > 0`, or `condition.is_some()`. Planned weeks are spread evenly:
```text
credit += planned_weeks_at_last_change; if credit >= turns_left_at_last_change { credit -= that; take the leaning with most weeks left (lowest index on ties) }
```
A turn lost to hunger, illness or a pending order adds its credit but takes nothing, so the week is made up later while turns remain
(one a turn). Weeks still unlived at the birthday are the lost ones.
At the birthday: unlived weeks are dropped, and `last_year` is filled from the coin, skill rank and hunger then and now, the
events of that year with this person (marriage, birth, death in the home, rank, crime, at most five, newest last), and
"No hubo tiempo para «…»." for each leaning that lost weeks. Following someone else drops the plan.

- [ ] **Step 1: Failing tests**
```rust
#[test] fn a_year_of_study_is_a_year_of_study() // healthy adult, `study` on: `planned` returns Study on exactly 10 of 48 turns
#[test] fn weeks_are_spread_not_bunched()       // no two study weeks fall in the same 28 days more than 2 times
#[test] fn an_unplanned_year_is_the_same_as_no_layer_for_the_plan() // begin_year with nothing chosen: same digest as never opening it
#[test] fn hunger_and_illness_take_the_week()   // sick for the whole year: no planned turn; the next page says so
#[test] fn too_many_leanings_are_refused()      // Err("No te quedan días.") and nothing recorded
#[test] fn following_another_life_ends_the_plan()
#[test] fn plans_replay_to_the_same_world()     // five years with changes mid-year, encode/restore digest equal
#[test] fn coin_is_conserved_through_ten_planned_years() // total_coins() every month
```
- [ ] **Step 2:** Run → fail. **Step 3:** Implement. **Step 4:** `--test years --test save_fixtures` → pass.
- [ ] **Step 5:** Commit "Let a year's plan fill the weeks of the followed life".

### Task 4: Moments, with temptation

**Files:** Create `data/people/moments.json`, `campaign/moments.rs`. Modify `campaign/justice.rs` (`weekly_crime`),
`campaign/mod.rs` (`Input::{Answer, Delegate}`, start of `advance`), `replay.rs`, `replay/loading.rs`, `rule_files.rs`.
Test: `tests/moments.rs`.

**Interfaces — Produces:**
```rust
pub enum MomentKind { Temptation, Match }                       // stable order: saved as 0, 1
impl World {
    pub fn moment(&self, person: usize) -> Option<Card>;        // the existing Card, so the panel can draw it
    pub fn answer(&mut self, person: usize, option: Option<usize>) -> Result<(), &'static str>; // None: the character decides
    pub fn delegate(&mut self, person: usize, kind: MomentKind, on: bool) -> Result<(), &'static str>;
    pub fn waiting(&self) -> bool; // the followed person has a moment, or a year due
}
impl Campaign { fn holds(&self, person: usize, kind: MomentKind) -> bool; } // layer on, followed, not delegated
```
Records: tag 210 `person << 3 | option` (7 = the character decides), tag 212 `person << 2 | kind << 1 | on`.

Rules:
- `answer` acts at once, between days. If a day is advanced with a moment waiting, the usual answer happens before anything
  else that day. At most one moment waits per kind; `moment` shows the oldest.
- `weekly_crime` keeps its first roll `r`. `r < chance` is the usual theft; `chance ≤ r < urge` is a temptation resisted.
  - Resident, `r < chance`: exactly today's path and rolls.
  - Resident, resisted: a roll of stream `campaign.choices`; under `warnPermille` (100) they warn the owner.
  - Held seat: pick the victim and whether the watch would notice, from `campaign.crime` if `r < chance` (the rolls a resident
    would take) and from `campaign.choices` otherwise. No victim, no moment. Store both, and the usual answer (steal or leave).
- Take the act itself out of `weekly_crime` into `fn steal(&mut self, world, thief, victim_home, noticed) -> Option<Offence>`,
  used by both. An offence from an answer joins the next `weekly_rumors`.
- Options: **Llevártelo** (`+N monedas`; risk from the watch level: < 200 ‰ low, < 500 medium, else high), **Dejarlo**,
  **Avisar** (the owner's opinion of you +15; yours of them +5). `N` is worked out again when it happens.
- The hidden result (noticed or not) must not be readable through the public API.
- A held answer emits `EventKind::Choice` with cause `hunger_cause`; the theft's event links to it.

- [ ] **Step 1: Failing tests**
```rust
#[test] fn with_every_kind_delegated_history_is_the_same_as_without_a_seat() // 10 years, seeds 1..=4, digests equal
#[test] fn the_player_is_tempted_as_often_as_anyone() // moments of the held person == turns with r < urge and a victim, via totals
#[test] fn the_same_theft_leaves_the_same_state()     // `steal` through an answer and through a resident: homes, treasury, standing equal
#[test] fn letting_a_day_pass_lets_the_character_decide()
#[test] fn warning_the_owner_is_remembered()
#[test] fn a_waiting_moment_survives_a_save()
#[test] fn an_answer_to_nothing_is_refused()          // Err, no input recorded
#[test] fn coin_is_conserved_and_answers_replay()     // 10 years cycling the three options
```
  For the frequency test add a read-only counter `Campaign::choice_totals() -> ChoiceTotals { temptations, matches, warned }`.
- [ ] **Step 2:** Run → fail. **Step 3:** Implement. **Step 4:** `--test moments --test justice --test rumors --test save_fixtures` → pass.
- [ ] **Step 5:** Commit "Ask the followed life when it is tempted to steal".

### Task 5: Moments, a match

**Files:** Modify `campaign/people.rs` (couples), `campaign/moments.rs`, `data/people/moments.json`. Test: `tests/moments.rs`.

**Interfaces — Consumes:** Task 4. **Produces:** `fn marry(&mut self, world, groom, bride, cause: Option<usize>)`, taken out of the couples loop.

Rules: rolls stay as today. A couple with the held person waits as a moment; the usual answer is to marry. Options **Casarse**,
**Esperar** (neither is matched again for 6 months), **Rechazar** (their opinion of you −20; never matched together again).
Residents: a roll of `campaign.choices` per couple, under `waitPermille` (40) wait, under a further `refusePermille` (20) refuse.
The situation names who they are, their age, trade and what they think of you. The answer is refused with a reason, and the
moment withdrawn with a `Choice` event, if either has died, married or moved town.

- [ ] **Step 1: Failing tests** `the_player_is_asked_before_marrying`; `waiting_gives_six_months_of_peace`;
  `a_refused_match_does_not_come_back`; `marrying_through_an_answer_equals_marrying_alone` (home, partner, coins);
  `a_death_withdraws_the_moment` (kill the match, then the held person: `moment` is `None`, days go on);
  extend `with_every_kind_delegated…` to both kinds.
- [ ] **Step 2:** Run → fail. **Step 3:** Implement. **Step 4:** `--test moments --test campaign` → pass.
- [ ] **Step 5:** Commit "Ask the followed life before it marries".

### Task 6: The sheets

**Files:** Create `packages/panels/src/year.rs`, `moment.rs`. Modify `lib.rs`, `sheet.rs`, `command.rs`, `life.rs`. Tests: in each new file, as the crate does.

**Interfaces — Consumes:** `YearPage`, `World::{moment, year_due}`. **Produces:** `year::sheet(&World, &YearPage, picks: u32) -> Sheet`;
`moment::sheet(&World, &Card) -> Sheet`; `Action::Lean(usize)`; `Command::{Year(usize, u32), Answer(usize, Option<usize>), Delegate(usize, MomentKind)}`;
`Draft::leanings: Option<u32>` (a bit per leaning; `None` = as the world has them).

- The year follows the spec's sketch: heading "`{name}` cumple `{age}`", last year first, "días libres: 126 · quedan 56", one row per
  leaning with its days and what it gives, buttons "Vivir este año" and "Que decida `{name}`". Picks live in the draft; `Year` sends only
  the differences and then `begin_year`. The page can be reopened from the Life panel ("Este año") to add things.
- The moment reuses the look of `card.rs` (share its drawing, do not copy it), with "Que decida `{name}`" and
  "Que lo decida siempre" instead of "Decidir luego".
- [ ] **Step 1: Failing tests** `picks_count_down_the_days`; `a_blocked_leaning_cannot_be_pressed`; `living_the_year_sends_only_changes`;
  `a_moment_offers_the_character`; `the_life_panel_is_unchanged_without_the_layer`.
- [ ] **Step 2–4:** `cargo test -p strata-panels` fails, implement, passes (check the package's name in its `Cargo.toml`).
- [ ] **Step 5:** Commit "Draw the page of the year and the moment".

### Task 7: In the game

**Files:** Modify `apps/bevy/src/{sim,panels,lib,main}.rs`. Test: `apps/bevy/tests/headless.rs`.

- `advance_sim` checks `world.waiting()` before **each** day: if so, speed 0 and stop, dropping the backlog.
- One system opens the sheet for whichever waits, the moment before the year, the farewell before both. Closing the sheet leaves
  the days stopped; pressing play opens it again. Without the layer `offer_card` is untouched; with it, the old cards still show.
- `--decisiones` starts a new game with `choices` on (tested through `Sim`); loading a save keeps its own setting. `--captura` accepts it.
- [ ] **Step 1: Failing tests** `the_days_stop_at_every_birthday_at_full_speed` (112 days a second, three years: three pages);
  `play_does_not_skip_a_waiting_moment`; `a_death_shows_the_farewell_first`; `without_the_layer_the_clock_is_as_before`.
- [ ] **Step 2–4:** `cargo test -p strata-bevy` fails, implement, passes.
- [ ] **Step 5:** Capture the page and a moment with `cargo run --release -p strata-bevy -- --decisiones --captura …`, look at both, fix
  what does not read, and keep them in the pull request, not in the repo. Commit "Stop the days for the year and its moments".

### Task 8: Is it a good life? Measure and write down

**Files:** Modify `bin/strata-report.rs`, `docs/PROGRESS.md`, `CLAUDE.md` (the layer, its bit, tags and files), `docs/DESARROLLO.md`.

- [ ] **Step 1:** Add `strata-report --choices --live N`: follows N lives from age 16 to death, once per simple strategy
  (always study, always work, always people, balanced, character decides), and prints per strategy age at death, final coin, best
  rank, children, moments per year and lost weeks. Test: the same line twice gives the same bytes.
- [ ] **Step 2:** Run it with 16 lives on seeds 1 to 4, in parallel processes. **If plans change nothing a player would notice,
  or one strategy wins at everything, stop and show Diego the table** before touching rules.
- [ ] **Step 3:** `strata-audit --seeds 24 --parallel` with and without `choices`: population, hunger, riots, endings. Report the two
  side by side. The layer stays off either way.
- [ ] **Step 4:** Run every check in `CLAUDE.md` ("Before claiming done"), plus `cargo test -p strata-bevy` and the wasm check, and paste the real output.
- [ ] **Step 5:** Update the documents and commit "Measure the planned year and record it".
