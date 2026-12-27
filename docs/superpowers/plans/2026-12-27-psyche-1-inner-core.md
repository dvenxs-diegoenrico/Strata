# The inner core (psyche, piece 1) — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** every resident gets character, feelings, memories and stress that real events move, and that tilt their weekly
activity and their opinions; a «Mente» page shows it with its causes.

**Architecture:** a new rule layer, `psyche`, off by default. At the end of each day it reads the day's new events from
the log and lets each person they reach *appraise* them (reach, weight, expectation, blame) into feelings and memories.
On each person's weekly turn feelings fade, stress moves, and a tilt is added to the scores of `choose`. No dice.

**Tech Stack:** Rust (pinned toolchain), serde_json data, `packages/panels` for the page, Bevy 0.20 for the game.

**Spec:** `docs/superpowers/specs/2026-12-27-psyche-design.md`, sections 1 to 5 and 17, "How it meets the rules" and
"Rulings a builder needs". This is piece 1 of 8. Bonds, upbringing, beliefs, effort, ambitions, norms, crowds, creeds and
eras are **not** in this plan; do not start them.

## Global Constraints

- All of `CLAUDE.md`: pure sim, integer state, ascending-id iteration, no `HashMap` iteration, only `+ - * /` on floats,
  content in `data/`, files under 400 lines, Spanish UI text, no `unwrap` on saves or player input.
- With `psyche` off nothing changes: every frozen save and every options set without it gives today's digest.
- `psyche` is **off** in `CampaignOptions::GAME` and in `ALL`.
- Piece 1 rolls no dice. The stream name `campaign.psyche` is reserved for later pieces; do not create it yet.
- Piece 1 moves no coin and adds no rule of its own: its only effects are the tilt on the weekly activity, changes
  to `opinions`, and events of kind `Feeling`.
- The 7 `traits` and 10 `values` of `Life` are never written by this layer.
- Quantities are `u8`, 128 = ordinary, unless a type below says otherwise.
- Save (as built, after merging main on 2026-12-27): main's second flag word (`MORE` = bit 31, written after the game
  length; bit 0 `necessity`, 1-4 spoken for by plans). **`psyche` is bit 5 of that word**, and one more header word,
  written last, holds the level, `1` here. Task 1's text below describes the first layout and is superseded by this.
- Every `Feeling` event has a `cause`.
- Other sessions work in this repo: `git fetch` before each merge or push, merge main (never rebase or force-push),
  expect `CLAUDE.md`, `PROGRESS.md`, `format2.rs` and `state.rs` to have moved.

## Review Focus

1. A save whose second flag word has an unknown bit, or whose level is 0 or above 1: refused with a message, no panic. (Task 1)
2. People who appear mid-game (births, migrants, a chartered town's people): they have a mind from their first day. (Task 2)
3. A day with hundreds of deaths (epidemic, eruption): feelings and stress saturate, never wrap, and the day ends. (Task 3)
4. An event with no actors or no town (a new era, island weather), or naming someone already dead: no panic. (Task 3)
5. A memory or an opinion's reason that points at a person now dead, or an event from 150 years ago: the page still reads. (Task 6)

## File structure

| File | Responsibility |
|---|---|
| `data/people/psyche.json` (new) | every weight of this plan |
| `campaign/psyche.rs` (new) | `Psyche` (the layer's state), `Mind`, the enums, the daily and weekly entry points, read API |
| `campaign/psyche/rules.rs` (new) | parse and validate the data |
| `campaign/psyche/character.rs` (new) | character at birth, plasticity, bends, marked changes |
| `campaign/psyche/appraise.rs` (new) | reach, weight, expectation, blame, feeling |
| `campaign/psyche/memory.rs` (new) | keep, displace, fade, formative, wounds, reasons |
| `campaign/psyche/stress.rs` (new) | stress, coping, tilt, crises |
| `campaign/psyche/view.rs` (new) | `MindView`, read-only, for panels and the report |
| `campaign/{state,mod,people}.rs` | option, state field, the two hooks, `EventKind::Feeling`, tone tags at emit sites |
| `replay.rs`, `replay/format2.rs`, `rule_files.rs`, `lab.rs`, `bin/strata-report.rs` | save, data fingerprint, Lab layer, `--psyche` |
| `packages/panels/src/mind.rs` (new), `life.rs`, `lib.rs` | the «Mente» tab |
| `apps/bevy/src/sim.rs` (and where launch flags are read) | `--mente` |
| `packages/sim-rust/tests/psyche.rs` (new) | tests |

All Rust paths below are under `packages/sim-rust/src/` unless they start with `packages/` or `apps/`.

---

### Task 1: The `psyche` layer, saved and off

**Files:** Modify `campaign/state.rs`, `campaign/mod.rs`, `replay.rs`, `replay/format2.rs`, `lab.rs`,
`bin/strata-report.rs`, and every test literal that lists all options (`rg -l 'diet: false' packages/`).
Create `campaign/psyche.rs` (empty `Psyche` with `on: bool`). Test: `tests/psyche.rs`.
Follow every place `diet` appears; it was added the same way.

**Interfaces — Produces:** `CampaignOptions::psyche: bool`; `Campaign::psyche_enabled(&self) -> bool`;
in `format2.rs`: `const MORE: u32 = 1 << 31`, `const PSYCHE: u32 = 1 << 0` (second word), `pub const PSYCHE_LEVEL: u32 = 1`;
Lab layer `"psyche"`, no requirements, text «Mente: carácter, sentimientos y recuerdos de cada vecino, movidos por lo que les pasa»;
`strata-report --psyche`.

- [ ] **Step 1: Write the failing tests** in `tests/psyche.rs` (helpers `game(seed, years, options)` as in `tests/diet.rs`;
  `ON = CampaignOptions { psyche: true, ..GAME }`).

```rust
#[test] fn the_layer_is_off_in_the_game_and_in_all() {
    const { assert!(!CampaignOptions::GAME.psyche && !CampaignOptions::ALL.psyche) };
}
#[test] fn a_save_without_the_layer_keeps_its_bytes() {
    // record 2 years of GAME; bytes equal to the same recording made before this task
    // (compare against a new frozen fixture written from main *before* touching format2.rs).
}
#[test] fn a_save_with_the_layer_round_trips() {
    let w = game(7, 2, ON); let bytes = replay::save(&w).unwrap();
    let back = replay::load(&bytes).unwrap();
    assert!(back.campaign().unwrap().psyche_enabled());
    assert_eq!(replay::digest(&back), replay::digest(&w));
}
#[test] fn a_bad_second_word_or_level_is_refused() {
    // flip an unknown bit of the second word -> Err; set level word to 0 -> Err; to 2 -> Err. None panics.
}
```
  Use the save/load/digest function names `tests/save_format.rs` uses; the bodies above name them loosely.
- [ ] **Step 2: Run** `cargo test -p strata-sim --release --test psyche` — FAIL (no field `psyche`).
- [ ] **Step 3: Implement.** Write the second word directly after the first extra word, only when `MORE` is set; write
  the level word after the game-length word's place, only when `PSYCHE` is set. `KNOWN_EXTRA` gains `MORE`; add
  `KNOWN_EXTRA2 = PSYCHE`. A legacy (layout-1) recording with `psyche` on is refused the way `credit` is.
- [ ] **Step 4: Run** the new tests and `cargo test -p strata-sim --release --test save_fixtures --test save_format` — PASS.
- [ ] **Step 5: Commit** "Add the psyche layer switch and a second word of save flags".

### Task 2: Data, minds and character at birth

**Files:** Create `data/people/psyche.json`, `campaign/psyche/rules.rs`, `campaign/psyche/character.rs`.
Modify `campaign/psyche.rs`, `campaign/mod.rs` (field `psyche: psyche::Psyche`), `campaign/state.rs` (turn on),
`rule_files.rs`, and the places where a `Life` is pushed (`rg 'lives.push' src/campaign`).

**Interfaces — Produces:**
```rust
pub enum Disposition { Ambition, SelfEsteem, Discipline, Empathy, Pride, Trust, Courage, Devotion, Doubt, Resilience, Belonging, Honour } // ALL: [Self; 12]
pub enum Feeling { Joy, Grief, Fear, Anger, Shame, Guilt, Envy, Hope, Gratitude, Loneliness }                                      // ALL: [Self; 10]
pub struct Mind {
    pub born: [u8; 12],        // character at birth
    pub character: [u8; 12],   // now
    pub feelings: [u8; 10],
    pub stress: u16,           // 0..=1000
    pub memories: Vec<Memory>, // Task 4
    // private: expectation counts, reasons, coping, crisis clock
}
impl Campaign { pub fn mind(&self, person: usize) -> Option<&Mind>; }   // None when the layer is off
pub(super) fn birth_character(traits: &[u8; 7], values: &[u8; 10], genes: &[u8; 7]) -> [u8; 12];
pub(super) fn plasticity(age_years: u32) -> u32;   // percent, from data
```
Both enums have `key()` (the JSON id, camelCase) and `name()` (Spanish: ambición, amor propio, disciplina, empatía,
orgullo, confianza, valor, devoción, duda, entereza, pertenencia, honra; alegría, duelo, miedo, rabia, vergüenza, culpa,
envidia, esperanza, gratitud, soledad).

Data, `character.birth`: each disposition is `128 + Σ weight × (source − mid) / 100`, clamped 0-255, where a source
is `trait:<name>` (mid 50), `value:<name>` (mid 50) or `gene:<index>` (mid 128). Starting weights:

| Disposition | Sources (weight) |
|---|---|
| ambition | value:status 120, value:wealth 60, trait:openness 40 |
| selfEsteem | trait:extraversion 60, trait:neuroticism −120 |
| discipline | trait:conscientiousness 140, trait:timePreference 60 |
| empathy | trait:agreeableness 140, value:family 40 |
| pride | value:status 100, trait:extraversion 60, trait:agreeableness −60 |
| trust | trait:agreeableness 100, trait:neuroticism −80 |
| courage | trait:riskAppetite 140, trait:neuroticism −60 |
| devotion | value:faith 180 |
| doubt | value:knowledge 80, trait:openness 80, value:faith −80 |
| resilience | trait:neuroticism −140, gene:2 60 |
| belonging | value:loyalty 100, trait:extraversion 60, value:freedom −60 |
| honour | value:fairness 100, value:order 60, trait:conscientiousness 60 |

`character.plasticity` (percent by age, linear between points): `[[0,200],[6,160],[12,130],[17,110],[29,80],[49,50],[130,30]]`.

- [ ] **Step 1: Write the failing tests.**
```rust
#[test] fn without_the_layer_nobody_has_a_mind() { let w = game(3, 1, GAME); assert!(w.campaign().unwrap().mind(0).is_none()); }
#[test] fn everyone_alive_has_a_mind_from_their_first_day() {
    let w = game(5, 30, ON); let c = w.campaign().unwrap();
    for &id in w.living() { assert!(c.mind(id).is_some(), "person {id}"); }   // includes births, migrants
}
#[test] fn character_follows_temperament() {
    // traits all 50, values all 50, genes all 128 -> every disposition == 128
    // conscientiousness 85, rest mid -> discipline == 128 + 140*35/100 == 177
    // value faith 20 -> devotion == 128 - 180*30/100 == 74 and doubt == 128 + 80*30/100 == 152
}
#[test] fn the_young_bend_more_than_the_old() { assert_eq!(plasticity(0), 200); assert_eq!(plasticity(9), 145); assert_eq!(plasticity(60) < plasticity(20), true); }
#[test] fn the_data_file_is_listed() { /* rule_files contains data/people/psyche.json (the existing listing test covers include_str!) */ }
```
- [ ] **Step 2: Run** — FAIL.
- [ ] **Step 3: Implement.** `Psyche { on, minds: Vec<Mind>, seen: usize, tones: BTreeMap<usize, i8> }`; `minds` grows
  wherever `lives` grows. `rules()` is a `OnceLock` parsed from `include_str!`, as `diet.rs` does; a malformed file panics
  at start with the field's name (data is ours, not the player's).
- [ ] **Step 4: Run** `--test psyche` and `cargo test -p strata-sim --release rule_files` — PASS.
- [ ] **Step 5: Commit** "Give every resident a character built from their temperament".

### Task 3: Appraisal — events become feelings

**Files:** Create `campaign/psyche/appraise.rs`. Modify `campaign/psyche.rs`, `campaign/mod.rs` (call at the end of the
day, after `health`), and the emit sites that need a tone (below). Extend `data/people/psyche.json`.

**Interfaces — Consumes:** `Mind`, `plasticity`. **Produces:**
```rust
pub enum Blame { Myself, Person(usize), Group, Ruler, God, Nobody }
pub enum Role { Subject, Other, Household, Kin, Friend, Rival, Town }
impl Campaign {
    pub(super) fn psyche_day(&mut self, world: &World);                // appraises events[seen..]
    pub(super) fn psyche_tone(&mut self, event: usize, tone: i8);      // no-op when off; +1 good, −1 bad for its subject
}
pub(super) struct Appraised { pub person: usize, pub event: usize, pub feeling: Feeling, pub amount: u8, pub blame: Blame }
```

The four steps, as data (`appraisals`: one entry per `EventKind` name, optional `tone`):

1. **Reach.** `Subject` = `actors[0]`; `Other` = `actors[1..]`; `Household` = the subject's home; `Kin` = parents,
   children and partner outside the home; `Friend` / `Rival` = living people whose opinion of the subject is ≥ 50 / ≤ −50;
   `Town` = everyone else living in `event.town`. A person takes the first role that fits, in that order. An entry
   lists only the roles it reaches.
2. **Weight.** Each role has `{ "feel": <feeling>, "amount": 0-255, "blame": [candidates] }`. Kin, Household and Friend
   amounts are scaled by the opinion of the subject where one exists: `amount × (100 + opinion) / 100`, capped at 2×.
3. **Expectation.** Each mind counts how often it has appraised each (kind, role). Amount × `max(40, 100 − 20 × count)` / 100.
4. **Blame.** Candidates come from the role, replaced by `ifCause[<kind>]` when that kind is found walking `cause`
   links up to 4 steps. `person` means the cause chain's or the event's other actor; without one it is dropped.
   Score each candidate and take the highest (ties: listed order):
   `myself` = 255 − selfEsteem; `person` = pride; `group` = 255 − belonging; `ruler` = 255 − trust (dropped if the town
   has no ruler); `god` = devotion; `nobody` = resilience.
   The blame then replaces the feeling for bad events: myself → guilt; person, group, ruler → anger; nobody → the listed
   feeling; god → the listed feeling if devotion ≥ doubt (and devotion +2), else anger (and doubt +3).
   Good events (`"thanks": true`) keep their feeling and name whom to thank the same way (god: devotion +2).
5. Feeling += amount × `(100 + neuroticism − 50)` / 100, saturating at 255.

Starting table (amounts for Subject / Household / Kin / Friend / Rival / Town; "—" not reached):

| Kind (tone) | Feeling | S | H | K | F | R | T | Blame; ifCause |
|---|---|---|---|---|---|---|---|---|
| Death | grief | — | 160 | 120 | 50 | joy 30 | fear 3 | nobody, god; Hunger→ruler, god, nobody; War→ruler, group; Fire, Flood, Volcano, Epidemic→god, ruler, nobody |
| Birth | joy | 120 | 80 | 40 | 10 | — | — | thanks: god, nobody |
| Marriage | joy | 110 | 40 | 30 | 15 | envy 20 | — | thanks: nobody |
| Hunger | fear | 90 | 60 | 20 | — | — | 2 | ruler, myself, god, nobody |
| Illness | fear | 60 | 40 | 15 | — | — | — | nobody, god |
| Recovery | hope | 70 | 40 | 15 | — | — | — | thanks: god, nobody |
| Crime | (Subject = thief) guilt | 50 | — | — | — | — | fear 4 | myself |
| Crime | (Other = victim) anger | 110 | 60 | 20 | 10 | — | — | person, ruler, nobody |
| Justice (−1) | shame | 130 | 70 | 30 | — | joy 30 | — | myself, ruler, person |
| Rumor | (Other = the accused) shame | 80 | 40 | — | — | — | — | person, myself |
| Career (+1) | joy | 110 | 50 | 20 | 10 | envy 40 | — | thanks: myself, nobody |
| Career (−1) | shame | 120 | 50 | 15 | — | joy 30 | — | myself, person, ruler |
| Bond | (both) joy / anger by the event's direction | 40 | — | — | — | — | — | person |
| Flood, Fire, Volcano, Epidemic | fear | — | — | — | — | — | 60 | god, ruler, nobody |
| Relief, Rations, Granary | gratitude | — | — | — | — | — | 40 | thanks: ruler, god |
| Levy | anger | — | — | — | — | — | 15 | ruler |
| Funeral | (those in `actors`) grief −60 (it eases) | | | | | | | — |

Before writing the table into JSON, open each emit site and confirm who `actors[0]` and `actors[1]` are; where the
order differs from the table, fix the table's role, not the emit site. Add `psyche_tone` calls where one kind covers
good and bad news: `Career` (promotion +1, fall or loss −1), `Justice` (punished −1), `Bond` (friendship +1, rivalry −1).

- [ ] **Step 1: Write the failing tests** (build the situation by hand as `cards.rs` tests do, then advance a day).
```rust
#[test] fn a_death_grieves_the_household_more_than_the_street()   // household grief > kin outside > a stranger's fear; a rival feels joy
#[test] fn the_same_blow_lands_differently()                      // two widows of one flood death: devotion 220/doubt 40 -> grief, devotion up; trust 20/devotion 40 -> anger, blame Ruler
#[test] fn a_death_by_hunger_can_be_laid_at_the_rulers_door()     // cause chain holds Hunger, trust 20 -> Blame::Ruler
#[test] fn the_third_loss_is_duller_than_the_first()              // same event thrice: amounts 100 %, 80 %, 60 % of the first
#[test] fn a_promotion_and_a_fall_feel_opposite()                 // tone +1 -> joy; tone −1 -> shame
#[test] fn a_plague_day_saturates_and_ends() {                    // 300 Death events in one town in one day
    // every feeling <= 255, stress <= 1000, psyche_day returns; run under `cargo test --release` in < 2 s
}
#[test] fn events_without_actors_or_town_do_not_panic()           // Era, Weather with town None; an actor already dead
#[test] fn the_layer_rolls_no_dice()                              // ON and OFF games of 3 years: every campaign.* stream at the same position
```
  If stream positions are not exposed, assert instead that weather, harvest and price events of the two games are
  equal for the first year (they do not depend on activities).
- [ ] **Step 2: Run** — FAIL.
- [ ] **Step 3: Implement** `psyche_day`: for each new event, find its entry, collect reached people in ascending id
  (each once), appraise, apply. Town reach iterates `world.living` once per event, filtered by town.
- [ ] **Step 4: Run** `--test psyche` — PASS.
- [ ] **Step 5: Commit** "Let each resident judge what happens: reach, weight, expectation and blame".

### Task 4: Memories, reasons and a character that bends

**Files:** Create `campaign/psyche/memory.rs`. Modify `campaign/psyche/{character,appraise}.rs`, `campaign/psyche.rs`,
`campaign/mod.rs` (`EventKind::Feeling`, appended last, with its Spanish name where kinds are named),
`campaign/people.rs` (opinion fade), data.

**Interfaces — Produces:**
```rust
pub struct Memory { pub event: usize, pub day: u32, pub feeling: Feeling, pub weight: u8, pub blame: Blame, pub formative: bool }
impl Campaign { pub fn opinion_reason(&self, person: usize, peer: usize) -> Option<usize>; }   // event id
```
Rules, all from data (`memory`, `bends`):
- An appraisal of amount ≥ 40 becomes a memory with that weight. At most 12; a new one displaces the lightest
  non-formative one if it is heavier, else it is dropped.
- Formative: the person is under 13 and the weight ≥ 100. Formative memories never fade and are never displaced.
- Others lose 1 weight every 8 weeks and are forgotten at 0. An appraisal of the same kind and feeling adds half its
  amount to the existing memory instead of making a second one.
- **Wound:** a memory of weight ≥ 150 re-raises half its weight of its feeling when an event of its kind reaches the
  person as `Town`, without creating a memory.
- **Opinion.** Blame or thanks on `Person(p)` changes the opinion of `p` by ∓ amount / 8 through `change_opinion`, and
  records the event as the reason when the change is the largest so far for that pair. While a memory about `p` is
  alive, the weekly fade of that opinion is skipped.
- **Bends**, applied when a memory forms: delta = `per100 × weight / 100 × plasticity(age) / 100`.

| Feeling, blame | Bends (per 100 weight) |
|---|---|
| grief, nobody | resilience +3 |
| grief or fear, god (accepted) | devotion +3 |
| anger, god | doubt +5, devotion −3 |
| anger, ruler | trust −5 |
| anger, person | trust −3, pride +1 |
| guilt | honour +2, selfEsteem −2 |
| shame | selfEsteem −5; pride ≥ 160 → ambition +4 instead of half the loss |
| fear | courage −2; survived three of the kind → courage +3 |
| joy, thanks myself | selfEsteem +4, ambition +1 |
| gratitude, person | trust +4, empathy +1 |
| gratitude, ruler | trust +3 |
| gratitude, god | devotion +4, doubt −2 |
| Hunger before 13 (any) | trust −4, discipline +2 |

- **Marked change.** When a disposition first stands 40 or more from `born`, emit `EventKind::Feeling` for the person,
  cause = the memory's event, text «{nombre} se ha vuelto más/menos {adjetivo}» (adjectives in data, e.g. confiada/desconfiada).
  Emitted once per disposition and direction.

- [ ] **Step 1: Write the failing tests.**
```rust
#[test] fn a_child_who_starved_remembers_it_for_life()    // Hunger at age 8, weight >= 100: formative; still there 60 years on
#[test] fn an_adult_forgets_a_small_thing()               // weight 40 at age 30: gone after 40*8 weeks
#[test] fn twelve_memories_and_the_lightest_goes()        // 13th heavier memory displaces weight-min non-formative
#[test] fn an_opinion_carries_its_reason()                // victim of a known thief: opinion of thief < 0 and opinion_reason == Some(crime event)
#[test] fn a_grudge_does_not_fade_while_remembered()      // opinion unchanged after 20 weeks; fades again once the memory is gone
#[test] fn the_same_shame_breaks_one_and_drives_another() // pride 90: selfEsteem down, ambition same; pride 200: ambition up
#[test] fn every_feeling_event_has_a_cause() {
    let w = game(42, 40, ON); let c = w.campaign().unwrap();
    assert!(c.events().filter(|e| e.kind == EventKind::Feeling).count() > 0);
    assert!(c.events().filter(|e| e.kind == EventKind::Feeling).all(|e| e.cause.is_some()));
}
#[test] fn people_change_in_both_directions()             // over 60 years of seed 42: for at least 8 of 12 dispositions, someone ended >= 40 above born and someone >= 40 below
```
- [ ] **Step 2: Run** — FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `--test psyche` — PASS. If `people_change_in_both_directions` fails, tune `bends` in the data,
  not the test, and note the values in `PROGRESS.md`.
- [ ] **Step 5: Commit** "Keep memories, give opinions their reason and let character bend".

### Task 5: Fading, stress, coping and crises

**Files:** Create `campaign/psyche/stress.rs`. Modify `campaign/psyche.rs`, `campaign/people.rs` (`make_decisions`, `choose`), data.

**Interfaces — Produces:**
```rust
pub enum Coping { Pray, Work, Idle, Withdraw, Quarrel, Lean }
pub enum Crisis { Collapse, TurnToGod, LossOfFaith, Vow, SecondWind }
impl Campaign { pub(super) fn psyche_week(&mut self, world: &World, id: usize) -> [i32; Activity::ALL.len()]; }   // zeros when off
```
`choose` gains a parameter `tilt: &[i32]` added to each activity's score; with the layer off it is all zeros and
`choose` returns what it returns today (a test pins this).

Weekly, on the person's own day, before `choose`:
1. **Fade.** Each feeling loses `fadePerWeek × (100 + resilience − 128) / 100`, at least 1. `fadePerWeek`: joy 12,
   grief 3, fear 8, anger 5, shame 4, guilt 4, envy 3, hope 6, gratitude 5, loneliness 4. Devotion ≥ 160 adds 2 to the
   fade of grief and fear. This fading, with expectation (Task 3), is how people get used to things (spec §17).
2. **Loneliness** rises 6 a week for an adult with no opinion ≥ 30 of anyone living, and nobody else in the home.
3. **Stress** += (grief + fear + anger + shame + guilt + loneliness) / 24, −= `8 + (joy + hope + gratitude) / 16`,
   and −12 more in a week whose last activity was `Rest`, `Socialize` or (devotion ≥ 128) `Pray`. Kept in 0..=1000.
4. **Coping** (recomputed when stress ≥ 300): the highest of Pray = devotion; Work = discipline; Idle = 255 − discipline;
   Withdraw = 255 − belonging; Quarrel = pride + anger / 2 − empathy / 2; Lean = belonging + trust / 2 − pride / 2.
5. **Tilt** = feeling tilts + coping tilt (only when stress ≥ 300), each `weight × level / 64`:

| Source | Tilts (verb id: weight) |
|---|---|
| grief | rest +6, pray +4, work −4, socialize −3 |
| fear | thrift +6, spend −5 |
| anger | quarrel +8, help −4 |
| shame | socialize −6, work +2 |
| guilt | help +6, pray +4 |
| envy | work +3, quarrel +3, help −3 |
| hope | work +4, study +4 |
| joy | socialize +4, spend +3 |
| gratitude | help +6 |
| loneliness | socialize +8 |
| coping Pray / Work / Idle / Withdraw / Quarrel / Lean | pray +10 / work +10 / loaf +10 / rest +6, socialize −8 / quarrel +10 / socialize +10 |

   Use the verb ids of `data/people/verbs.json`; a tilt for a verb the person's stage does not allow is ignored.
6. **Crisis** when stress ≥ `500 + resilience × 2` and none in the last 2 years. Kind, first that fits:
   devotion ≥ 150 and doubt ≥ 150 and the heaviest memory blames God → `LossOfFaith` (devotion −60, doubt +40);
   devotion ≥ 110 and coping Pray → `TurnToGod` (devotion +50, doubt −20);
   the heaviest memory blames a living `Person(p)` and pride ≥ 150 → `Vow` (opinion of `p` to −100, that memory becomes
   formative); resilience ≥ 170 → `SecondWind` (resilience +15, courage +10, stress to 0); else `Collapse` (the tilt
   forces `Rest` for 12 weeks; selfEsteem −15). Every crisis halves stress and emits `EventKind::Feeling` with
   cause = the heaviest memory's event, text from data («{nombre} perdió la fe», «… se vino abajo», «… juró no perdonar a {otro}»,
   «… se volvió hacia Dios», «… salió más fuerte»).

- [ ] **Step 1: Write the failing tests.**
```rust
#[test] fn choose_is_untouched_by_a_zero_tilt()            // same Life, same rng seed: with zeros == today's result, over 500 lives
#[test] fn grief_fades_faster_in_the_resilient()           // resilience 200 vs 60 from grief 200: fewer weeks to reach 0
#[test] fn mourning_changes_the_week()                     // grief 220: over 200 seeded weeks, Rest+Pray chosen more and Work less than the same person with grief 0
#[test] fn people_cope_in_their_own_way()                  // stress 400: devotion 230 -> Coping::Pray; discipline 230 -> Work; pride 230 & anger 200 -> Quarrel
#[test] fn the_devout_doubter_loses_faith_and_the_proud_swears() // each crisis kind from its preconditions; the event has a cause
#[test] fn one_crisis_then_two_quiet_years()               // stress pinned high: second crisis no sooner than 672 days later
#[test] fn no_feeling_rules_everyone() {
    // seed 42, 60 years, adults: for each feeling, share of person-years in which it is that person's strongest <= 40 %
}
```
- [ ] **Step 2: Run** — FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `--test psyche` — PASS. If `no_feeling_rules_everyone` fails, tune amounts and fades in the data.
- [ ] **Step 5: Commit** "Let feelings fade, weigh and tilt the week, and break people who carry too much".

### Task 6: Reading a mind — the view and the report

**Files:** Create `campaign/psyche/view.rs`. Modify `campaign/psyche.rs`, `bin/strata-report.rs`.

**Interfaces — Produces:**
```rust
pub struct MindView {
    pub feelings: Vec<FeelingLine>,          // level >= 40, strongest first, at most 4
    pub load: Load,                          // Low < 300 <= Mid < 500 <= High
    pub coping: Option<Coping>,              // when load is not Low
    pub character: Vec<(Disposition, bool)>, // those >= 40 from 128; true = high
    pub changes: Vec<(Disposition, i16, Option<usize>)>,  // now − born when |..| >= 20, with the event that moved it most
    pub pull: Option<(&'static str, &'static str, bool)>, // a pair pulling apart; true = the first is winning
    pub memories: Vec<MemoryLine>,           // heaviest first
}
pub struct FeelingLine { pub feeling: Feeling, pub level: u8, pub about: String, pub event: Option<usize> }
pub struct MemoryLine { pub text: String, pub year: u32, pub formative: bool, pub event: usize }
pub enum Load { Low, Mid, High }
impl Campaign { pub fn mind_view(&self, world: &World, person: usize) -> Option<MindView>; }
```
- `about` is built from the heaviest live memory of that feeling: «por {nombre}» for a death, «contra {nombre}» or
  «contra quien gobierna» for anger, «de Dios» etc. Names of the dead resolve as the chronicle resolves them.
- `pull` pairs (data): devotion ⟷ doubt, pride ⟷ shame (feeling), anger ⟷ fear, hope ⟷ grief, guilt ⟷ pride. Shown when
  both sides ≥ 150; the higher side is winning.
- `strata-report --psyche` prints, after the usual sections: per town the mean of each disposition and the share of
  adults whose strongest feeling is each; the count of crises by kind; and the full view of the 5 adults with the most
  `Feeling` events (the same text lines the panel shows).

- [ ] **Step 1: Write the failing tests.**
```rust
#[test] fn the_view_names_the_cause()             // widow: feelings[0] == grief, about contains the dead partner's name, event == the death
#[test] fn the_view_survives_the_dead_and_the_old() // game(42, 150 years via use_end_month(LONG_END_MONTH)): mind_view of every living adult returns, no panic
#[test] fn a_calm_person_has_a_short_page()       // feelings empty, load Low, coping None
#[test] fn a_divided_person_shows_the_pull()      // devotion 200, doubt 180 -> Some(("devoción", "duda", true))
```
- [ ] **Step 2: Run** — FAIL. **Step 3: Implement.** **Step 4: Run** — PASS, then
  `cargo run --release -p strata-sim --bin strata-report -- --years 100 --juego --psyche` and read it: five different
  people should read as five different people. If they do not, fix the data before going on.
- [ ] **Step 5: Commit** "Show a mind with its causes in the report".

### Task 7: The «Mente» page in the game

**Files:** Create `packages/panels/src/mind.rs`. Modify `packages/panels/src/{life,lib}.rs`, `apps/bevy/src/sim.rs` and
the file that reads launch flags (`rg -n '"--era"' apps/bevy/src`).

**Interfaces — Consumes:** `Campaign::mind_view`, `Campaign::psyche_enabled`. **Produces:**
`pub fn mind::items(world: &World, person: usize) -> Option<Vec<Item>>`; a tab «Mente» on the followed person's sheet
(`life::sheet`), present only when the layer is on; launch flag `--mente` that starts new games with
`CampaignOptions { psyche: true, ..GAME }`.

The page, in this order, each line with the event behind it openable the way the chronicle opens causes:
```
  Ahora      duelo ████████░░  por Mina Varela
             rabia ████░░░░░░  contra quien gobierna
  Carga      alta · lo lleva rezando
  Carácter   disciplinada · orgullosa · poco confiada · devota, con dudas
             ▲ disciplina   ▼ confianza (la riada del año 9)
  Tira de ella   su devoción ⟷ su duda        gana: la devoción
  Recuerda   «Pasamos hambre» (año 3, no se borra) · «Kerr me defendió» (año 21)
```
Bars are 10 cells, `level × 10 / 255` rounded up. Adjectives agree with the person's sex. A calm person's page says
«En calma.» under Ahora.

- [ ] **Step 1: Write the failing tests** in `packages/panels` beside the existing sheet tests.
```rust
#[test] fn the_mind_tab_exists_only_with_the_layer()   // GAME: no «Mente» in tabs; ON: present
#[test] fn the_mind_tab_reads_a_mourner()              // contains "duelo", the dead name, "Carga"
#[test] fn every_line_fits_the_sheet()                 // no item wider than the sheet's text width used by life.rs
```
- [ ] **Step 2: Run** `cargo test -p strata-panels` — FAIL. **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test -p strata-panels` and `cargo test -p strata-bevy` — PASS. Then
  `cargo strata jugar -- --mente`, follow someone, open their sheet, and capture the tab for a mourner and for a calm person.
- [ ] **Step 5: Commit** "Add the Mente tab to a person's sheet".

### Task 8: Measure it, freeze a save, write it down

**Files:** Create `packages/sim-rust/tests/fixtures/saves/psyche-1-seed42.strata` (name as its neighbours),
`docs/audit/psyche_1_2026-12-27.txt`. Modify `tests/save_fixtures.rs`, `docs/PROGRESS.md`, `docs/REPERCUSIONES.md`, `CLAUDE.md`.

- [ ] **Step 1: Frozen save.** Record 20 years of seed 42 with `ON`, add it to the fixtures list with its digest. Never rewrite it.
- [ ] **Step 2: Determinism.** `cargo run --release -p strata-sim --bin strata-audit -- --seeds 8 --rules game+psyche --verify-determinism --parallel`
  (add `psyche` to what `--rules` accepts beside the game's set if it is not expressible) — exit 0.
  `cargo check -p strata-sim --target wasm32-unknown-unknown` — clean.
- [ ] **Step 3: Balance.** Run the audit over 50 seeds × 100 years on the game's rules, with and without `psyche`.
  Save both tables to the audit file. Compare endings, hunger deaths, riots, thefts, population at year 100.
- [ ] **Step 4: Spread.** Add to `audit/life.rs` (read-only) the share of weeks each adult gives to each activity, and
  report the standard deviation across adults per activity, with and without. Expect it wider with the layer.
- [ ] **Step 5: Speed.** `time` the 100-year `--juego` report with and without `--psyche`, three runs each. Budget: +20 %.
- [ ] **Step 6: Stop and show Diego** the two tables, the spread, the time, five printed minds and the two captures
  of Task 7 **before** tuning any rule outside `psyche.json`. If a number is outside what luck explains (the audit's
  own seed-to-seed range), say which and propose the data change.
- [ ] **Step 7: Write it down.** `PROGRESS.md`: built, decisions, numbers, open questions, next (piece 2). `REPERCUSIONES.md`:
  one row per effect (event → feeling → weekly activity, opinion). `CLAUDE.md`: an entry for the layer in the style of
  its neighbours (files, option, second flag word and level word, off in the game, `--psyche`, `--mente`), and the
  flag-bit paragraph updated: second word bit 5 is `psyche`, with its level word.
- [ ] **Step 8: Full checks**, output pasted into the hand-over:
  `cargo fmt --all --check` · `cargo clippy --workspace --all-targets --locked --exclude strata-bevy -- -D warnings` ·
  `cargo test --workspace --locked --release --exclude strata-bevy` · `cargo test -p strata-bevy` ·
  `cargo run --release -p strata-sim --bin strata-report -- --years 100 --juego --houses --demography --series`.
- [ ] **Step 9: Commit** "Measure the inner core and record it", merge main, push the branch. No pull request unless Diego asks.

## Not in this plan (so nobody builds it early)

Bond strands, love, upbringing, role models, inherited grudges, meaning and deathbeds (piece 2); beliefs, face, secrets,
moral judgement, forgiveness (3); effort, will, ambitions, self-image, honesty, professionality, vice, illnesses of the
mind (4); identities, norms, generations (5); contagion, crowds, rulers, judging orders and laws (6); creeds (7); eras (8).
Until piece 6, a player's order reaches minds only through the events it already causes (Relief, Rations, Granary, Levy).
