# Five more surprises of a life — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** the followed life is asked what to do when it is suspected of a theft, could hide the levy, a hungry neighbour comes to the door, its home is about to leave town, or its town rises.

**Architecture:** five new kinds of *moment* on the machinery of `campaign/moments.rs`, behind a new option, `surprises`, that needs
`choices`. Each rule works out what character would do; residents do it at once, the followed life is asked. Games saved with
`choices` alone replay as before.

**Tech Stack:** Rust (pinned toolchain), serde_json data, `packages/panels`, Bevy 0.20 (only `--decisiones`).

**Spec:** `docs/superpowers/specs/2026-12-27-one-world-many-seats-design.md`, "How a decision works" and "Eight surprises of a life".
This is a slice of its Delivery part 4. **Not here:** promotion (the session that owns `careers.rs`), ambitions and trades,
conversations (Life part 2), childhood moments (part 3), switching anything on in the game (part 5).

## Global Constraints

- All of `CLAUDE.md`: old saves replay identically; coin conserved; named streams; no unordered iteration; integers; content in
  `data/`; files under 400 lines; Spanish UI; no `unwrap` on player input.
- `surprises` is **off** in `CampaignOptions::GAME` and `ALL`. `--decisiones` turns on `choices` and `surprises`.
- Save: second flag word, **bit 7**. Bits 1, 2 and 6 are main's (`hands`, `posts`, `promotions`), 3-4 spoken for by approved plans and 5 by `psyche`; saves with 3, 4 or 5 stay
  refused until they land. Check `replay/format2.rs` on main before starting.
- Command tags: 217 for the kinds from the third on (`person << 4 | kind << 1 | on`), shared with the promotions branch
  (`claude/hopeful-bell-mecdvz`), which built it first. Tag 212 stays as it is for the first two. 213-216 belong to Govern.
- What residents do rolls a new stream, `campaign.surprises`; what only a card needs, `campaign.seat`. Existing streams take exactly
  the rolls they take today, so temptation and matches do not move.
- `MomentKind` is saved by position: `Temptation, Match, Promotion, Accusation, Levy, Plea, Leaving, Rising`. Promotion is
  main's since 2026-12-28 and can be left to character in any game with `choices`, as main allows.
- A card never says how it would end, or anything its person could not know.
- Other sessions edit `justice.rs`, `rumors.rs` and `rebellion.rs`: keep hooks to a few lines and the logic in `moments/`.
- `git fetch` and merge main before starting and before pushing; never force-push.

## Decisions this plan takes (correct any of them)

1. **You are accused only when the watch did not catch the thief.** A caught thief is already fined: there is nothing to deny.
2. **Hiding the levy can still be found out**, with today's odds and fine. The levy of the month you are asked is paid a day late.
3. **A neighbour may ask only someone who thinks well of them**, in the same town, whose home has at least twice the amount. They
   ask for a week of bread.
4. **Staying in a town in crisis** keeps the question away for a year.
5. **In a rising, whoever leads it and whoever rules are not asked**: they have chosen already.
6. The first rates for residents are low and live in the data. Task 7 measures them, and nothing is tuned without Diego.

## Review Focus

1. The accuser, the neighbour or the followed person dies, or moves away, with the card open: it is withdrawn, no coin moves, nothing panics. (Tasks 2, 4)
2. The player's coin runs out between the question and the answer: paying back, giving and lending are blocked with the reason, and ordering them anyway is refused. (Tasks 2, 4)
3. The rising ends or its leader dies before the answer: it is withdrawn and leaves no side behind for the next rising. (Task 6)
4. Two or more moments wait on the same day (month's end makes this likely): each is asked in turn, oldest first, also after a save. (Task 4)
5. The player follows another life after answering about the levy: the new life is asked afresh. (Task 3)

## How often each would come (8 islands × 100 years, today's rules)

The last column was a guess; what Task 7 measured (252 lives of 16 islands) follows it.

| Moment | Seen on the islands | For one adult life, roughly |
|---|---|---|
| Accusation | 1,100 to 1,900 suspicions (of 2,300 to 3,800 thefts nobody saw) | about one life in three, or fewer. Measured: 35 lives in 100 |
| Levy | 10,500 to 15,400 evasions, and about as many chances let pass | the most common, for homes with savings. Measured: 42 lives in 100, 3.4 cards a life |
| Hungry neighbour | new; not known until built | measured: 37 lives in 100, 1.4 cards a life |
| Leaving town | 10 to 87 homes | a few lives in a hundred. Measured: 2 cards in 252 lives |
| Rising | 0 to 12, about four on average | about one life in three, and none on some islands. Measured: 7 lives in 100, for few islands have most of them |

So only the levy and perhaps the neighbour will be common. The spec wants a median of one surprise a year and no kind above 25 %:
the levy may pass that share. The number goes to Diego; no event is invented to reach it.
Measured: the median year brings none (`docs/PROGRESS.md`, 2026-12-28).

## File structure

| File | Responsibility |
|---|---|
| `packages/sim-rust/src/campaign/moments.rs` | five more kinds; cards with two or three options, blocked options |
| `campaign/moments/{accusation,levy,plea,leaving,rising}.rs` (new) | one each: who is asked, usual answer, what each answer does, card |
| `campaign/moments/rules.rs`, `data/people/surprises.json` (new) | rates, points and texts |
| `campaign/{rumors,justice,state,migration,rebellion,mod}.rs` | one hook each |
| `replay.rs`, `replay/{format2,loading}.rs`, `rule_files.rs`, `lab.rs`, `bin/strata-report.rs`, `lives.rs` | save, fingerprint, Lab layer, `--surprises`, counts |
| `packages/panels/src/moment.rs`, `apps/bevy/src/sim.rs` | names of the kinds; `--decisiones` |
| `packages/sim-rust/tests/surprises.rs` (new) | public tests; unit tests beside each moment |

---

### Task 1: The `surprises` layer, and moments that can hold any kind

**Files:** Modify `campaign/{state,mod,moments}.rs`, `moments/rules.rs`, `replay.rs`, `replay/{format2,loading}.rs`, `lab.rs`,
`rule_files.rs`, `bin/strata-report.rs`, `panels/src/moment.rs`, `apps/bevy/src/sim.rs`. Create `data/people/surprises.json`,
`tests/surprises.rs`. Follow every place `necessity` appears.

**Produces:**
- `CampaignOptions::surprises: bool`; `Campaign::surprises_enabled(&self) -> bool`; `const SURPRISES: u32 = 1 << 7`; Lab layer
  `"surprises"`, requires `choices`, text "Sorpresas: sospechas, gravamen, vecinos con hambre, marcharse y alzamientos se deciden persona a persona".
- `MomentKind` with eight kinds and `ALL: [Self; 8]`; `delegated: [bool; MomentKind::ALL.len()]`.
- `Face { choices: &'static [Choice], costs: Vec<String>, blocked: Vec<Option<&'static str>>, situation, risk }`.
- `fn seat_in(&self, world: &World, home: usize) -> Option<usize>`: the followed person when they are 16 or older and are the first
  member of that home or that member's partner living there.
- `ChoiceTotals::asked: [u32; 8]`, by kind, counted whether the player is asked or left it to character.

A kind whose layer is off is an `Err`, also from a save. `answer` refuses an option past the card's last ("Opción desconocida.")
and a blocked one, with its reason. Names in the panel: acusaciones, gravamen, vecinos, marcharse, alzamientos.
"Volver a decidir" lists only kinds left to character, as now.

- [ ] **Step 1: Failing tests** in `tests/surprises.rs`: `the_layer_is_off_in_the_game` (`GAME` and `ALL`);
  `a_save_remembers_the_layer` (encode, restore, same flag and digest); `it_needs_choices` (`surprises` without `choices` gives
  `surprises_enabled() == false`); `leaving_each_kind_to_character_replays` (delegate every kind on and one off, restore, the same
  `delegated` for each); `a_save_with_a_kind_it_lacks_is_refused` (a surprise without the layer);
  `a_save_with_choices_alone_keeps_its_digest` (record a digest before touching code, compare after).
- [ ] **Step 2:** `cargo test --release -p strata-sim --test surprises` → does not compile.
- [ ] **Step 3: Implement.** No moment of a new kind arises yet.
- [ ] **Step 4:** the same, plus `--test moments --test years --test save_format --test save_fixtures --test rule_lists` → pass.
- [ ] **Step 5:** Commit "Add the surprises layer and let moments hold any kind".

### Task 2: An accusation

**Files:** Create `moments/accusation.rs`. Modify `rumors.rs` (`weekly_rumors`, for each tale born that day, after its gossip and fading, so an answer given the next day does the same as a resident's; `Offence` gains
`taken: u64`), `justice.rs` (fills it).

**Interfaces:** `About::Accusation { tale: usize, taken: u64, believed: bool }` (`Debug` hides `believed`); `fn accused(&mut self, world: &mut World, tale: usize, taken: u64)`,
called for each tale born of a theft that was not noticed, when the suspect is 16 or older and has a home. Options: `QUIET`, `DENY`, `PAY_BACK`.

- Quiet: exactly today.
- Deny: the victim believes it with chance `400 + 4 × opinion` permille, less 200 if it is true, between 50 and 900. It is rolled for
  everyone when the tale is born, so an answer rolls nothing. Believed: the
  victim forgets the tale. Not believed: their opinion falls 5. Whoever else heard it keeps it.
- Pay back: `taken` coins go to the victim's home, everyone forgets the tale, and the suspect's town standing falls 3. Blocked:
  "En casa no hay tantas monedas."
- Residents: one roll; deny under `150 × traits[2] / 255` permille (the outgoing), pay back in the next `60 × morals / 255`, and only if guilty.
- Card: names the accuser and says which it is to the one who knows: "Fuiste tú." or "No fuiste tú.". Risk medium.
- Stands while the accuser lives in the same town and still holds the tale.

- [ ] **Step 1: Failing tests:** `a_caught_thief_is_not_asked`; `keeping_quiet_equals_today` (same digest as the usual answer);
  `paying_back_ends_the_tale_for_everyone` (belief 0 for all, `total_coins` equal); `paying_back_without_coin_is_refused` (card shows
  the reason, `answer` is `Err`, nothing moves); `a_believed_denial_clears_only_the_accuser`; `the_accuser_dies_and_it_is_withdrawn`;
  `a_resident_and_a_player_leave_the_same_state` (each option).
- [ ] **Step 2:** run → fail. **Step 3:** implement. **Step 4:** run with `rumors` and `justice` tests → pass.
- [ ] **Step 5:** Commit "Ask the followed life what it says when it is suspected".

### Task 3: The levy

**Files:** Create `moments/levy.rs`. Modify `justice.rs` (`file_levy`), `state.rs` (`monthly_state`).

**Interfaces:** `About::Levy { home: usize, due: u64, noticed: bool }`; `Filing::Asked` (nothing collected now);
`levy_word: Option<(u32, bool)>` in `Moments` (day it lapses, hide); `late_levy: [u64; MAX_TOWNS]` on `Campaign`. Options: `PAY`, `HIDE`.

- The first roll does not change. Below `attempt_permille` it is a *chance*; below today's scruples line character hides. Only a chance asks.
- `noticed` is today's second roll when character would hide, and one of `campaign.seat` when it would not. `Debug` hides it, as for theft.
- Without a word given, a chance asks `seat_in(home)`. The answer acts at once and stands `answerDays: 336`: later chances follow it without asking.
  Months with no chance pay. Following someone else forgets it.
- An answer left to character stands too, as "character decides": no question for the year, and character chooses each month as for
  a resident. Moving home or following another person clears the word (ruled during the build, 2026-12-28).
- Paying: `min(due, coins)` goes to the treasury and to `wealth_levy`, and to `late_levy`, which the next month's `levied` takes in, so
  the town resents it once. Hiding: the totals and fine of today.
- Card: due, the fine if caught, and risk by the watch with the bounds of temptation.

- [ ] **Step 1: Failing tests:** `asked_once_a_year_and_the_word_stands`; `no_chance_no_question`; `hiding_caught_pays_levy_and_fine`
  and `paying_late_reaches_the_treasury` (both with `total_coins` equal); `either_of_the_couple_is_asked` (follow the partner of the
  first member); `another_life_is_asked_afresh`; `printing_does_not_say_whether_it_is_found_out`;
  `with_the_levy_left_to_character_history_is_the_same_as_without_a_seat` (10 years, equal digests).
- [ ] **Steps 2-4:** fail, implement, pass (with `state` and `justice` tests).
- [ ] **Step 5:** Commit "Ask the followed home whether it pays the levy".

### Task 4: A hungry neighbour

**Files:** Create `moments/plea.rs`. Modify `mod.rs` (at the end of a month's last day: `self.monthly_pleas(world)`; all ask before any is answered, so an answer
given the next day does the same as a resident's), `cards.rs` (the loan's
constructor becomes `pub(super) fn owe(&mut self, debtor, creditor, amount, event)`, used by both).

**Interfaces:** `About::Plea { asker: usize, amount: u64 }`; `asked_until: BTreeMap<usize, u32>` by home. Options: `GIVE`, `LEND`, `REFUSE`.

- Who asks: homes in ascending id where someone is hungry now and went unfed because the home could not pay (`unfed_unaffordable > 0`).
  Their oldest adult asks. A home with a loan of the credit layer does not.
- Who is asked: the living adult of the same town, another home, with the highest positive opinion of the asker; ties to the lowest id;
  their home holds at least `2 × amount` and was not asked in the last `seasonDays: 84`. Nobody: no plea. `amount` is 7 × the asker's `day_cost`.
- Give: coins move; the asker's opinion +20, the giver's standing [2, 2]. Lend: coins move; the obligation of today's neighbour loan
  (term, interest and consequences from `cards.json`); blocked when anyone in the asker's home already owes: "Ya tiene una deuda.". Refuse: opinion −8.
- Residents: one roll; give under `200 × traits[3] / 255` permille, lend in the next `200`, otherwise refuse. If lending is blocked, refuse.
- Card: who, how many at home, how many days without bread, and what they think of you.
- Every outcome is an event caused by the asker's hunger.

- [ ] **Step 1: Failing tests:** `the_one_who_likes_them_best_is_asked`; `nobody_is_asked_twice_in_a_season`;
  `every_answer_keeps_the_coin`; `a_loan_comes_due_like_any_other`; `coin_spent_since_blocks_giving`; `the_asker_dies_and_no_coin_moves`;
  `two_moments_wait_and_are_asked_in_turn` (a plea and a levy on one day, saved and restored between them);
  `a_resident_and_a_player_leave_the_same_state`; `without_the_layer_nobody_pleads` (digest).
- [ ] **Steps 2-4:** fail, implement, pass (with `cards` and `credit` tests).
- [ ] **Step 5:** Commit "Let a hungry home turn to whoever likes it best".

### Task 5: Leaving town

**Files:** Create `moments/leaving.rs`. Modify `migration.rs` (`monthly_migration`, where it calls `migrate`).

**Interfaces:** `About::Leaving { home: usize, destination: usize }`; `stays: BTreeMap<usize, u32>` (home, month until which it is
passed over). Options: `GO`, `STAY`.

- The home is chosen as today and counts against the month's quota whatever it answers. Residents: one roll; stay under `50` permille.
- Go: `migrate`, as today. Stay: passed over for `stayMonths: 12`; an event tells it.
- Asks `seat_in(home)`. Card: months of crisis, where to, friends already there, what each town lacks. Stands while the destination still
  takes the home (`pull` is `Some`) and the home has not moved.

- [ ] **Step 1: Failing tests:** `going_equals_today`; `staying_gives_a_year_of_peace`; `a_destination_that_fills_up_withdraws_it`;
  `either_of_the_couple_is_asked`; `a_card_with_two_options_refuses_a_third`; `a_resident_and_a_player_leave_the_same_state`.
- [ ] **Steps 2-4:** fail, implement, pass (with `migration` tests). **Step 5:** Commit "Ask the followed home before it leaves town".

### Task 6: The rising

**Files:** Create `moments/rising.rs`. Modify `rebellion.rs` (start, round, end).

**Interfaces:** `About::Rising { town: usize, event: usize }`; `enum Stance { Rebels, Government, Out }`;
`stances: [BTreeMap<usize, Stance>; MAX_TOWNS]`, emptied when that war ends any way; `fn sides(&self, world, town, groups) -> [Vec<usize>; 2]`,
rebels and government in ascending id. Options: `JOIN`, `DEFEND`, `KEEP_OUT`.

- When a rising starts, every adult of the town except its leader and the ruler takes one roll in ascending id: `15` permille cross to the other side, the
  next `30` declare for their own, the next `100` keep out; the rest stand with their group undeclared, as today. The followed one is asked.
- In a round, `sides` gives who can die: groups, moved by stance. Each declared person adds 2 to their side's power, up to 60 a side.
- At the end, for each declared person, the acquaintances on the winning side change their opinion by +8 or −8. A stalemate changes nothing.
- Those who died, left town or grew up since do not count. A stance is an event only for the followed person.
- Card: who leads it, the ruler, which side their group is on, and that those who take a side can die. Risk: high for the first two, low for the last.

- [ ] **Step 1: Failing tests:** `with_nobody_declared_a_round_equals_today`; `whoever_keeps_out_cannot_fall` (12 rounds);
  `declaring_adds_strength_up_to_the_cap`; `winners_remember_who_stood_where`; `a_rising_that_ends_withdraws_the_question_and_clears_the_sides`;
  `neither_leader_nor_ruler_is_asked`; `a_resident_and_a_player_leave_the_same_state`; `without_the_layer_risings_are_as_before` (digest).
- [ ] **Steps 2-4:** fail, implement, pass (with `rebellion` tests). **Step 5:** Commit "Let people choose their side in a rising".

### Task 7: Measure, show and document. Stop before changing any rate

**Files:** Modify `lives.rs` (moments by kind), `tests/surprises.rs`, `docs/PROGRESS.md`, `docs/REPERCUSIONES.md`, `CLAUDE.md`. Create
`tests/fixtures/saves/game_surprises.save` (and its line in `expected.txt`).

- [ ] **Step 1: Tests over the whole layer:** `with_every_kind_left_to_character_history_is_the_same_as_without_a_seat` (seeds 1-3, 20 years);
  `answers_of_every_kind_replay_and_keep_the_coin` (tries islands until each kind has been answered once; for a kind that never comes, sets the state by hand).
- [ ] **Step 2: Rate** (`strata-report --juego --choices --surprises --live N`): 16 islands, 60 years: surprises a year between 16 and 60, and each kind's share.
  Report against a median of 1 and a top of 25 %.
- [ ] **Step 3: Balance** with and without `surprises`, `choices` on in both: `strata-audit` 50 islands × 100 years and 24 × 200. Endings, hunger deaths,
  risings, population, thefts. Differences inside what luck explains, or shown to Diego.
- [ ] **Step 4: By eye:** a full-size capture of each of the five cards, read for text that does not fit and for the Spanish.
- [ ] **Step 5: Documents**, with the numbers as they came out, the new stream and bit 7, and what stays pending.
- [ ] **Step 6:** every check of `CLAUDE.md`, plus `cargo clippy -p strata-bevy --all-targets --locked -- -D warnings` and
  `cargo test -p strata-bevy --locked`. Merge main, repeat them, commit "Measure and document the surprises of a life".
- [ ] **Step 7:** show Diego the captures and the numbers. **No rate is changed and nothing is switched on before their answer.**
