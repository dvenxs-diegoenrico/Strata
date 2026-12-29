# People you know — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Status: waiting for Diego's approval. Nothing here is built.**

**Goal:** the player sees who the followed life knows and why they think what they do, picks whom to see, and talks to them; everyone on the
island keeps friends by the same rule.

**Architecture:** a new rule layer, `ties`. It changes whom a weekly visit goes to and how opinions fade, and names what
happens in a visit (an *act*). The player spends free weeks of the year on acts of their choice; residents get theirs by rule. Reasons
are read from `psyche`, never kept here.

**Tech Stack:** Rust (pinned toolchain), serde_json data, `packages/panels` for the screens, Bevy for the game.

**Spec:** `docs/superpowers/specs/2026-12-27-one-world-many-seats-design.md`, part 2 of its "Delivery" and "The people around you".
Memories and reasons: `2026-12-27-psyche-design.md`.

## Decided by Diego (2026-12-27)

- Part 2 comes after part 1 and the first `psyche` piece; reasons for opinions are built only in `psyche`.
- It includes the friendship fix, for residents too. The starting point is the rule already measured below, not spreading visits.

| Average friends per birthday (seeds 1-4, 32 lives, 30 years) | "Siempre la gente" | "Decide su carácter" |
|---|---|---|
| Rule of today | 0.44 | 0.52 |
| Visits spread to new people | 0.15 | 0.09 |
| Warm opinions fade every other week | 0.79 | 0.78 |
| **That, and visit the closest until they think 80 of you, then the next** | **1.61** | **1.72** |

## Global Constraints

- All of `CLAUDE.md`: old saves replay identically; coin conserved; named streams; ascending ids; content in `data/`; Spanish UI; files under 400 lines.
- `ties` is its own option, with its own flag: saves made without it, `choices` ones included, must not change. The residents' part
  (friendships, and what they do in a visit) works alone; what the player orders or is asked also needs `choices`. Works without `psyche`,
  but then shows no reasons.
- It is built off, and Task 8 turns it on in `CampaignOptions::GAME` and `ALL` if the measurements show no harm: Diego wants what is built
  to reach the normal game. `choices` stays off there until part 5, so a normal game gets the residents' part.
- Save numbers are taken when merging, from main: second flag word, next free bit (3, 8 and 10 are spoken for, so expect 11 or later);
  tags after 222 (childhood says it takes 220-222), here called TALK, SEE and DELEGATE_VISIT. Tag 217 has room for 8 kinds and they are used.
- One act costs what a resident pays for a visit: **one weekly turn** (7 free days).
- New dice only from `campaign.ties`; what only a card needs, from `campaign.seat`.
- Do not touch `data/people/surprises.json` or `moments/{levy,plea,accusation}.rs` until their session says they are in main.
  Children's play belongs to `childhood`; who rises in a trade belongs to `careers`.
- The player may know what someone thinks of them only as a phrase, never as a number.

## Left out, and who has it

| Act of the spec | Where |
|---|---|
| Apologize, confess, give back, part | `psyche` builds them as rules for all; one more row here when they exist |
| Teach | Life part 4 (work) |
| Play | `childhood`, task 2 |
| Confront a suspicion | exists: the accusation moment |

## Review Focus

1. The person you are about to talk to dies, moves away or joins your home: the act is refused with a reason and costs nothing. (Task 3)
2. Illness or hunger takes the week an act is owed: it is still owed, and the page's days add up. (Task 3)
3. Talking to everybody on one day: never more than 4 weeks owed, and the same person once in 7 days. (Task 3)
4. Being robbed by someone you know: your page never names the thief as a reason. (Task 5)
5. Someone with nobody left in town: the page says so, and visits still find a stranger. (Tasks 2 and 6)

## File structure

| File | Responsibility |
|---|---|
| `data/people/ties.json` (new) | friendship numbers, acts, who may do them, texts |
| `campaign/ties.rs`, `ties/{rules,friends,acts,view}.rs` (new) | the layer; whom to visit; the acts; the page |
| `campaign/moments/visit.rs` (new) | someone comes to you |
| `campaign/{people,years,moments,state,mod}.rs`, `years/page.rs`, `moments/about.rs` | hooks |
| `replay*`, `rule_files.rs`, `lab.rs`, `lives.rs`, `bin/strata-report.rs` | save, data, Lab, measures |
| `packages/panels/src/people.rs` (new), `life.rs`, `command.rs`, `sheet.rs`, `moment.rs` | screens |
| `packages/sim-rust/tests/ties.rs` (new) | tests |

---

### Task 1: The `ties` layer, saved and off

**Files:** as `drive` was added (`rg -n drive packages/sim-rust/src`). Create `ties.rs`, `ties/rules.rs`, `ties.json`. Test: `tests/ties.rs`.

**Produces:** `CampaignOptions::ties: bool`; `Campaign::ties_enabled(&self) -> bool`; report flag `--ties`; Lab layer `"ties"`:
"Lazos: a quién se visita, qué se hace con esa persona y cuánto dura una amistad".

- [ ] **Step 1: Failing tests** `a_save_remembers_the_layer` (with and without, digests equal after
  `restore(encode)`); `without_choices_no_order_is_taken`
  (`talk` and `see` return `Err`, nothing recorded).
- [ ] **Step 2:** `cargo test --release -p strata-sim --test ties` → does not compile.
- [ ] **Step 3:** Implement. **Step 4:** the same plus `--test save_fixtures --test save_format --test lab` → pass, no fixture touched.
- [ ] **Step 5:** Commit "Add the ties layer, off, with its save flag".

### Task 2: Friendships that hold

**Files:** Create `ties/friends.rs`. Modify `people.rs` (`neighbour`, the weekly fading). Test: `tests/ties.rs`.

**Produces:** `fn closest(&self, people: &[Person], id: usize, activity: Activity) -> Option<usize>`.
Data: `enough: 80`, `familiarPercent: 70`, `warmFadeWeeks: 2`, `rivalOpinion: -50`.

Rules, with the layer on:
- The 70 % roll stays where it is and takes the same dice. When it says "someone familiar", a visit or a help goes to: first, whoever the
  player chose to see (Task 4); then, among those known in town, whoever thinks best of `id` but less than 80; if all think 80 or more, the
  one who thinks least. Ties go to the lowest id. Nobody they or `id` hold at −50 or worse.
- A quarrel goes to whoever `id` thinks worst of, if below 0; else as today.
- Opinions above 0 fade only every other weekly turn of their holder; those below fade as today. `psyche`'s rule still comes first: what is
  remembered does not fade.
- When nobody is reached, the visit is spent with an adult of the home, if there is one. This gives the need its due and moves both opinions.
- In `families`, a groom takes first the bride with whom both think 50 or more; without one, as today. Same rolls, same number of couples tried.
- Each person still remembers 8 people: the measured rule works with 8, and more would slow every visit.

- [ ] **Step 1: Failing tests** `a_visit_goes_to_the_closest_until_they_are_a_friend`; `then_to_the_next`; `nobody_visits_a_rival`;
  `warmth_fades_at_half_the_pace`; `a_grudge_fades_as_before`; `what_is_remembered_does_not_fade` (`psyche` on);
  `friends_marry_first`; `without_the_layer_nothing_changes` (10 years, digest equal to the one before this task).
- [ ] **Step 2:** Run → fail. **Step 3:** Implement. **Step 4:** `--test ties --test campaign --test save_fixtures` → pass.
- [ ] **Step 5:** `strata-report --juego --choices --ties --live 8` on seeds 1 to 4. Expect 1.2 friends or more for "Decide su carácter".
  **If it is below 1, or above 5, stop and show Diego.** Commit "Let friendships last, by visiting whoever is closest first".

### Task 3: Acts

**Files:** Create `ties/acts.rs`. Modify `mod.rs` (`Input::Talk`, `EventKind::Talk` at the end), `years.rs`, `replay*`. Test: `tests/ties.rs`.

**Produces:**
```rust
pub enum Act { Talk, Confide, Comfort, Gift, AskCoin, Court, Propose, Argue, Gossip } // stable order, saved by position
impl Act { pub const ALL: [Self; 9]; }
impl World { pub fn talk(&mut self, person: usize, peer: usize, act: Act) -> Result<(), &'static str>; }
impl Campaign { fn perform(&mut self, world: &mut World, person: usize, peer: usize, act: Act); } // one body for player and residents
```
Record: TALK, `peer << 4 | act` (the person is the followed one).

| Act | Can be done when | What it does (their opinion / yours) |
|---|---|---|
| Hablar | 5 or older | +6 / +3 |
| Confiarle algo | 13 or older, they think 30+ of you | +9 / +6, company |
| Consolar | they lost someone of their home or close kin in 90 days, are ill or go hungry; once per person and 90 days | +12 / +4, meaning |
| Hacer un regalo | the home can pay it, as in "Echar una mano" | +12 / +6, the coins of `help` |
| Pedir dinero | your home cannot pay its bread, by the test of a plea | gives, lends or refuses, by the rule and dice a plea has |
| Cortejar | both 18 to 53, single, 12 years apart at most, not kin | +8 / +6 |
| Pedir matrimonio | the same, they think 50+ of you, courted 3 times | the rates of a match: they accept, wait 6 months, or refuse |
| Discutir | always | −14 / −7 |
| Contar lo que se dice | you believe a tale of the town, not about them | they believe it as in weekly gossip; nothing can be made up |

Rules:
- Same town. In your own home only talk, comfort and argue. Someone at −50 or worse with you takes only "Discutir": "No quiere verte."
- An act happens at once and owes one weekly turn. The next free turn of that person pays it: no activity, no wage, no second effect. A turn
  lost to hunger, illness or an order pays nothing. `weeks_left` counts what is owed and paid. Refused when no days are left, with
  4 weeks owed, or with the same person within 7 days ("Ya os visteis esta semana.").
- Owed weeks end with the seat; the birthday page tells the two people most seen: "Viste sobre todo a Kerr y a Mina."
- Residents: a `socialize` becomes Consolar if it can, else Confiar if they trust each other (both 50+), else Hablar. `help` is a gift,
  `quarrel` an argument. They ask for coin, marry and gossip through the rules they have, with the same numbers.
- Consolar, a refused proposal and being refused coin emit `EventKind::Talk`, for anyone, with the loss or the hunger as cause. The player's
  other acts emit `Decision`, as an ordered activity does. A plain visit of a resident emits nothing, as today.

- [ ] **Step 1: Failing tests** one per row of the table for when it can be done and what it moves, and:
```rust
#[test] fn the_same_act_leaves_the_same_state()        // `perform` for a resident and through `talk`: opinions, needs, coins
#[test] fn an_act_takes_the_next_free_week()           // that turn earns nothing and moves no opinion
#[test] fn a_sick_week_does_not_pay_for_a_visit()
#[test] fn four_weeks_can_be_owed_and_no_more()
#[test] fn the_same_person_tires_of_you()              // Err within 7 days, nothing recorded
#[test] fn the_dead_and_the_gone_cannot_be_visited()   // Err, no day spent
#[test] fn a_tale_never_heard_cannot_be_told()
#[test] fn acts_replay_and_keep_every_coin()           // 5 years of all nine, digest equal, total_coins monthly
```
- [ ] **Step 2:** Run → fail. **Step 3:** Implement; `Propose` ends in `marry`, `AskCoin` calls the plea's functions without editing that file.
- [ ] **Step 4:** `--test ties --test years --test moments --test surprises --test save_fixtures` → pass.
- [ ] **Step 5:** Commit "Let the followed life do something with the people it knows".

### Task 4: Whom to see

**Files:** Modify `ties/friends.rs`, `mod.rs` (`Input::See`), `replay*`. Test: `tests/ties.rs`.

**Produces:** `World::see(&mut self, person: usize, peer: usize, on: bool) -> Result<(), &'static str>`; `Campaign::seeing(&self) -> &[usize]`, at most 3, in the order picked.
Record: SEE, `peer << 1 | on`.

They come first in every `socialize` or `help` of the followed life, planned or by character, in turns, whatever the 70 % says, and do not
stop at 80. Someone who died, left or fell to −50 is dropped from the list. The list ends with the seat.

- [ ] **Step 1: Failing tests** `planned_weeks_go_to_who_was_picked`; `three_are_seen_in_turns`; `a_fourth_is_refused`;
  `the_gone_leave_the_list`; `picking_someone_moves_no_other_life_s_dice`.
- [ ] **Step 2–4:** fail, implement, pass. **Step 5:** Commit "Let the player pick whom their life sees".

### Task 5: Why they think so

**Files:** Create `ties/view.rs`. Modify `psyche/told.rs` (one public reader). Modify `data/people/psyche.json` (an entry for `Talk`). Test: `tests/ties.rs`.

**Produces:**
```rust
pub struct Acquaintance { pub id: usize, pub bond: &'static str, pub regard: &'static str, pub mine: i8,
    pub why_theirs: Option<String>, pub why_mine: Option<String>, pub seen_days: Option<u32>,
    pub picked: bool, pub acts: Vec<(Act, Option<&'static str>)> }
impl World { pub fn people_known(&self, person: usize) -> Vec<Acquaintance>; }
impl Campaign { pub fn reason_told(&self, of: usize, about: usize) -> Option<(String, u32)>; } // text and year, no more than `of` knows
```
- Who is listed: the home, living parents, children and siblings in town, then those of `opinions` either way, by how strong the opinion is; 16 at most.
- `bond`: pareja, madre, hijo, vecino, amigo, rival… `regard`: the four phrases of a match, plus "No quiere ni verte."
- Reasons come from `opinion_reason` through `recalled`, so an unseen thief stays unnamed. `why_theirs` is given only when the event has the
  followed life among its actors: people do not know the reasons of others otherwise. Without one, the page says "Os habéis ido tratando".
- An act that is close to possible shows its reason; one that is absurd (courting kin, a child) is not listed.
- `psyche.json`: `Talk` with tone 1 gives gratitude to the one comforted; with tone −1, hurt to the one refused. Agree the entry with the psyche session first.

- [ ] **Step 1: Failing tests** `being_comforted_is_the_reason_they_like_you`; `an_unseen_thief_is_not_a_reason`; `without_the_mind_there_are_no_reasons`;
  `the_page_is_read_only` (digest); `absurd_acts_are_not_offered`.
- [ ] **Step 2–4:** fail, implement, pass (`--test ties --test psyche --test psyche_view`). **Step 5:** Commit "Say why people think what they do of you".

### Task 6: The screen

**Files:** Create `packages/panels/src/people.rs`. Modify `life.rs`, `sheet.rs`, `command.rs`, `moment.rs`. Tests: in the new file.

**Produces:** `people::sheet(&World, usize, Option<usize>) -> Sheet`; `Action::{People, Person(usize)}`; `Command::{Talk(usize, usize, Act), See(usize, usize, bool)}`.

```
  La gente de Tilda                                  días libres: 56

  Holt · pareja       Te quiere bien             |  KERR · amigo · 36 años · pescador
  Mina · madre        Te quiere bien             |  Os une una buena amistad.
 >Kerr · amigo   ★    Os une una buena amistad   |  Te aprecia: «Tilda consoló a Kerr» (año 21)
  Bran · vecino       No acaba de fiarse de ti   |  Os visteis hace 12 días.
  Odo · rival         No quiere ni verte         |  Hablar · Confiarle algo · Hacer un regalo · Discutir
                                                 |  Consolar: no le hace falta
                                                 |  [Verle a menudo]    cada cosa: 7 días
```
- Opened from the Life panel ("Su gente") and from the page of the year. Doing something answers with what came of it, in one line.
- [ ] **Step 1: Failing tests** `everyone_known_is_listed`; `a_blocked_act_says_why`; `the_days_go_down_after_a_talk`; `a_lonely_life_reads_well`;
  `the_life_panel_is_unchanged_without_the_layer`.
- [ ] **Step 2–4:** `cargo test -p strata-panels`: fail, implement, pass. **Step 5:** Commit "Draw the people of a life".

### Task 7: They come to you

**Files:** Create `moments/visit.rs`. Modify `moments.rs` (`MomentKind::Visit`, after every kind on main, childhood's `YOUNG` list included if it is there), `about.rs`, `replay*`, `moment.rs` of the panels. Test: `tests/ties.rs`.

When a resident's own week brings them to someone, two visits need an answer: a friend (30+) with a loss, illness or hunger **looks for
comfort**, and someone at −50 or worse **comes to argue**. Everyone answers by character; the followed life is asked, once per person and 90 days.

| Comes for | Answers |
|---|---|
| Comfort | escucharle (+12, owes a week) · darle unas monedas (a gift) · otro día (−6) |
| A quarrel | plantar cara (−14 both ways) · dejarle hablar (+4, energy) · marcharte (nothing; they may come back) |

Residents: agreeableness decides between the first and the last answer, with dice of `campaign.ties`.

- [ ] **Step 1: Failing tests** `a_grieving_friend_comes`; `the_same_answer_leaves_the_same_state`; `left_to_character_history_is_the_same_as_without_a_seat`
  (10 years, seeds 1 to 4); `a_visitor_who_dies_withdraws_it`; `a_waiting_visit_survives_a_save`; `it_can_be_left_to_character_for_good`.
- [ ] **Step 2–4:** fail, implement, pass. **Step 5:** Commit "Let people come to the followed life with their troubles".

### Task 8: Measure, freeze, show

**Files:** Modify `lives.rs`, `bin/strata-report.rs`, `apps/bevy/src/sim.rs` (`--decisiones` also turns on `ties` and `psyche`), `tests/fixtures/saves`,
`docs/{PROGRESS,DESARROLLO,REPERCUSIONES}.md`, `CLAUDE.md`.

- [ ] **Step 1:** Add the plan "Ver siempre a los mismos tres" to `--live`, and friends, rivals, weddings between friends and visits per year to its tables.
- [ ] **Step 2:** 16 lives, seeds 1 to 4. Report friends per plan, moments a year and the share of `Visit` (25 % at most).
  **If picking whom to see gives no more friends than leaving it to character, or one plan wins everything, stop and show Diego.**
- [ ] **Step 3:** `strata-audit --seeds 50 --parallel` at 100 years and 24 at 200, with and without `ties`: population, hunger, riots, endings,
  weddings, births, thefts and rises in a trade, which all read opinions. Time of a 100-year run: +5 % at most.
- [ ] **Step 4:** Freeze `game_ties.save`. Run every check of `CLAUDE.md`, `cargo test -p strata-bevy` and the wasm check; paste the real output.
- [ ] **Step 5:** Captures of the page of people, a talk and a visit; look at them and send them to Diego. Update the documents. Commit
  "Measure ties and write them down".
- [ ] **Step 6:** If Step 3 shows no harm, turn `ties` on in `GAME` and `ALL` in its own commit, rerun every check, and report what changed in
  a normal game. **If it shows harm, leave it off and show Diego.**
