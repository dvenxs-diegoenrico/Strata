# Children and the law, stage B, the people around the child: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** a child's small theft becomes a story with several people in it: who sent or dared them, who saw it, how their home answered, who judged it and why, and how they made up for it.

**Architecture:** every theft of a child gets a *case file* (`minors/file.rs`): who knows of it, each step with its event, the judgement and its reasons. Small modules, one per seat (owner, judge, home, sender, placing, playmates),
each decide by character with a sum of named parts and add a step. Everybody answers at once, the followed life too: asking is stage D. Nothing here is a new layer: it is all behind `minors`.

**Tech Stack:** Rust (`packages/sim-rust`), JSON data. No new dependencies.

**Spec:** `docs/superpowers/specs/2026-12-29-minors-and-the-law-design.md`, parts 2, 3, 5, 6, 7, 8, 11, 15 (placing) and 16, and "Settled" 1, 3, 4, 5, 6. Stage A: `2026-12-29-minors-a-thefts-and-ages.md`.

## Global Constraints

- All hard rules of `CLAUDE.md`: pure sim, named streams, integer coins through the ledger, ascending ids, events with `cause`, only `+ - * /` and `sqrt`. UI text Spanish. Files under 400 lines.
- Option `minors`, second flag word, **bit 25**: no new flag, no version. Off in `GAME` and out of `ALL` until stage D. No save with it is frozen, so its rules, data and digest may still change freely.
- With the layer off a game is the same byte for byte, `psyche` included: `every_frozen_save_replays_into_its_recorded_world` passes with no fixture touched, `game_psyche.save` among them.
- Dice only from `campaign.minors`. Decisions of people roll nothing.
- No coin is made: `total_coins()` is constant through every step.
- Opinions move only through `Campaign::move_opinion`; its cause is given with `psyche_opined`, so judging the event moves nothing more.
- No violence against children, in rules or words: a scolding is words, and no text says otherwise. No number or bias of a person is told as if they had confessed it.
- Suspicion alone never brings a sentence. Anybody can be suspected, whatever their age. The law answers by age.
- No text or page names an unseen thief to somebody who cannot know (`Campaign::known`).
- `EventKind` gains nothing and `MOST_KINDS` stays 44: steps are `EventKind::Justice`, told apart by the file, and the new rows of `psyche.json` are more tones of `Justice`.
- Local fame (bit 26) and grudges between towns are another session's: neither read nor rebuilt here.

## Why the inner life can gain rows without a new level

`PSYCHE_LEVEL` is 3 and every new game plays it. A row of `appraisals` is only looked up for an event of its kind **and tone** (`psyche/appraise.rs::entry`). Rows of `Justice` with tones -2, -3, -4 and 1:
- are never looked up without `minors`: today the only tone given to a `Justice` event is -1 (`justice/theft.rs`);
- take no new place: rows without `countedApart` share the place of their kind in `Habits`, and `Justice` has one. Neither the size nor the order of the habits, which are in the digest, changes.
  **Never put `countedApart` or a kind that has no row yet in this stage:** that would be the 45th place, change the size of `Habits` and with it the digest of every game;
- change the fingerprint of the rule files, which only matters when a digest already differs (`format2.rs::judge`).

Tried while writing this plan, with the four rows below: `strata-report --juego --psyche --stories --stats`, 60 years of islands 42 and 7, gives the same text, and the 334 tests of `psyche` and `save_fixtures` (every frozen save, `game_psyche.save` too) pass. Task 1 pins it with tests.
So no level now. From stage D on, when `minors` is on in new games, any change to these rows needs one like any other. Lasting marks on a temperament (part 10) stay in stage C.

## What there is to work with (stage A, measured with `psyche` on for this plan)

`--juego --minors --minors-list`, islands 1 to 12, a century, at `56a10230`:

| | Mean of an island | Range |
|---|---|---|
| Took something before 16 | 6.1 % | 5.6 to 6.6 |
| Thefts: hunger / a small one / example / bad moment / dare / wanting | 106 / 24 / 59 / 30 / 17 / 25 (260) | |
| Judged | 184 (0.093 per 100 people and year) | 142 to 222 |
| Warnings / half fines / work | 116 / 34 / 35 | |
| Children who took something twice | 14 | 7 to 20 |
| Children seen by the guards twice within two years | 3.3 | 1 to 8 |

Against the same twelve islands without the layer: thefts by adults 7 865 without and 7 678 with it (−187, standard error 160), riots 1.4 and 1.2, deaths of hunger 23.5 and 16.9 (−6.6 ± 7.0). With `psyche` on, the rise of
adult thefts that stage A saw does not appear: nothing to correct here.

Two facts shape this stage. **The guards see about 70 % of it**, so an owner who only came after them would hardly ever decide anything: here the owner is asked first. **Few do it twice**, so what depends on repeating
(placing, a judge who has seen this child before) will be rare whatever its numbers.

## Decisions where the spec leaves room (they are rules of this plan)

1. Three throws for each theft, always three: does the owner see it, do the guards, does the home notice. The first that says yes counts.
2. An owner who sees it finds out *after* it: the coins have moved and can come back. Only the guards foil a theft.
3. *Let it go* means the child keeps it. "What was taken always goes back" is for what is reported or told to the home.
4. A judge who is a party (the owner, or of the home or the family of either) stands aside for the next one, and then for the ruler. With nobody left, the table of stage A applies as it is.
5. A sentence goes on being judged the day of the theft; only secrets come out later.
6. Placing replaces the sentence, never adds to it, and moves no coin.
7. Hunger may cause a placing, as the approved spec says (part 8), for as long as the hunger lasts and a year at most (Task 6).
8. Spec 11 does not need new days of the living day: whoever is kept from playing simply plays with others.

## Review Focus

1. The coins are already spent when the case comes out weeks later: the home gives back only what is past its bread of the day, nobody goes hungry for it and no coin is made (Task 4).
2. The judge is the one robbed, the child's mother, or a child who inherited the seat: somebody else judges (Task 2).
3. A secret kept at home: the owner's page, the gossip and the psyche of a neighbour never name the child (Tasks 1 and 4).
4. While a child is placed, their family leaves town, the host dies, or the player is living that child: they are not left behind and nothing waits (Task 6).
5. The only grown person of the home is the one who sent them, or nobody is grown: the case still ends and nobody unwraps a missing parent (Tasks 4 and 5).

## Files

| File in `packages/sim-rust/src/campaign/minors/` | What it does | Task |
|---|---|---|
| `file.rs` | case files, steps, who knows | 1 |
| `weighing.rs` | a decision as a sum of named parts | 2 |
| `judge.rs` | who judges, how hard, unjust sentences | 2 |
| `owner.rs`, `amends.rs` | the owner's answer; giving back and making up | 3 |
| `home.rs`, `lessons.rs` | the home's answer and its secrets; what makes a child steal less | 4 |
| `sender.rs` | an adult who sends a child | 5 |
| `placing.rs` | a year in another home | 6 |
| `playmates.rs` | kept from playing, owning up to a dare, suspected first | 7 |

Tests go beside them in `minors/tests/<same name>.rs`, on the `Case` of `minors/tests.rs`. Run them with `cargo test --release -p strata-sim --lib minors`.

---

### Task 1: The file of a case, and what each person may know of it

**Files:** Create `minors/file.rs`, `minors/tests/file.rs`. Modify `minors.rs` (`thefts: BTreeMap<usize, Reason>` becomes `files: BTreeMap<usize, CaseFile>`, by the event of the theft, plus `steps: BTreeMap<usize, usize>`, event of a step to its theft),
`minors/{thefts,record}.rs`, `justice.rs` (`was_foiled`), `justice/theft.rs`, `psyche/about.rs` (`unseen`), `reports/minors.rs`, `data/people/psyche.json`, `minors/tests/tales.rs` (it writes `thefts` by hand).

**Interfaces, produces:**
```rust
pub enum Step { Owner(OwnerAnswer), Judged, Unjust, Home(HomeAnswer), Named(usize), OwnedUp(usize), CameOut, Placed(usize), Back }
pub enum OwnerAnswer { LetGo, Speak, Report }
pub enum HomeAnswer { Talk, Scold, Apologise, Cover, Deny }
pub struct CaseFile {
    pub child: usize, pub owner: usize, pub town: usize,
    pub reason: Reason,
    /// Coins still out of the owner's home.
    pub missing: u64,
    pub foiled: bool,
    /// The whole town may know.
    pub public: bool,
    /// Whoever else knows, ascending.
    pub knows: Vec<usize>,
    pub steps: Vec<(usize, Step)>,
}
impl Campaign {
    pub fn case_file(&self, theft: usize) -> Option<&CaseFile>;
    pub fn case_files(&self) -> impl Iterator<Item = (usize, &CaseFile)> + '_;
    /// The theft an event is of: the theft itself, or a step of it.
    pub fn case_of(&self, event: usize) -> Option<usize>;
    /// Whether this person may be told of an event of a case; true for any other event.
    pub fn may_know(&self, person: usize, event: usize) -> bool;
    pub(super) fn add_step(&mut self, theft: usize, step: Step, actors: &[usize], cause: usize, text: String) -> usize; // a `Justice` event
    pub(super) fn tell_of_case(&mut self, theft: usize, people: &[usize]);
}
```
Rules:
- `foiled` files are public at once; the others start with the child alone in `knows`. A sentence makes any file public.
- `was_foiled(crime)`: with a file, its `foiled`; else as today (the event after it).
- `is_sentence(event)`: a step is one only if it is `Step::Judged`; else as today. `is_young_case`: anything `case_of` knows, and what stage A tells of a sentence (work done, clean start).
- `unseen(person, event)`: for an event of a case, the words of `Crime` («Un robo en casa de los suyos») when `!may_know`, and `None` when they may; any other event as today. `known` follows.
- In `commit`, the end of a child's unseen theft is ` La guardia no lo vio.` instead of ` Nadie lo vio.`, which an owner or a parent could make false.
- `reports::minors::Case::sentence` comes from the file, not from `event + 1`. `what_is_on_record` writes every field of a file, taken apart without `..`.

`psyche.json`, four rows after the `Justice` one of tone -1, and their words in `view.about.Justice.tones`. The reason of each number: 40 is what is remembered (`keepFrom`) and 100 before the age of 13 is for life (`formativeFrom`); a grown thief's fine is 130.

```json
{ "kind": "Justice", "tone": -2, "reach": {
    "subject": { "feel": "shame", "amount": 60, "blame": ["myself", "ruler"] },
    "household": { "feel": "shame", "amount": 35, "blame": ["myself"] } } },
{ "kind": "Justice", "tone": -3, "reach": {
    "subject": { "feel": "anger", "amount": 40, "blame": ["person"], "betrays": true },
    "other": { "feel": "shame", "amount": 60, "blame": ["myself"] } } },
{ "kind": "Justice", "tone": -4, "reach": {
    "subject": { "feel": "anger", "amount": 45, "blame": ["person"] },
    "household": { "feel": "anger", "amount": 40, "blame": ["person"] } } },
{ "kind": "Justice", "tone": 1, "thanks": true, "reach": {
    "subject": { "feel": "gratitude", "amount": 45, "blame": ["person"] } } }
```
```json
"tones": {
  "-2": { "own": "por lo que mandó el pueblo tras un hurto", "other": "por lo que mandó el pueblo a {nombre} tras un hurto" },
  "-3": { "own": "por haberle mandado robar", "other": "por quien mandó robar a {nombre}", "wronged": "por haber mandado robar a un menor" },
  "-4": { "own": "por un castigo más duro que otros", "other": "por un castigo a {nombre} más duro que otros" },
  "1": { "own": "por haberle dado otra oportunidad", "other": "por la oportunidad que dieron a {nombre}" } }
```
-2: a sentence of somebody young (remembered, never for life: this closes the pending note of stage A about the age of 12). -3: who sent them comes out; from a parent it is a betrayal (175 % felt, 140 % remembered: 98, just under for life).
-4: an unjust sentence, blamed on the judge. 1: somebody gave them another chance. In this task the half fine and the work of stage A pass from -1 to -2.

- [ ] **Step 1:** failing tests.
```rust
// tests/file.rs
fn a_secret_is_known_only_to_who_was_told()      // unseen theft: may_know(child) true; owner, grown, a neighbour false;
                                                 // after tell_of_case(theft, &[grown]): grown true, owner still false; known() says the same
fn whoever_cannot_know_reads_no_name()           // `recalled(owner, theft)` == "Un robo en casa de los suyos" (it becomes `pub(in super::super)`)
fn a_step_is_no_sentence_and_no_news_of_the_island() // add_step(.., Step::Owner(LetGo), ..): !is_sentence, is_young_case, !was_foiled(theft)
fn the_guards_still_foil_what_they_see()         // case.caught(40, 10_000): file.foiled && file.public, was_foiled
fn half_a_fine_at_twelve_is_remembered_and_not_for_life() // with psyche: the memory of the child exists, kind Justice, weight in 40..100, !formative
```
```rust
// tests/minors.rs
fn without_the_layer_the_law_has_one_tone()      // GAME, island 9, 20 years: no mind holds a Justice memory whose latest tone is not -1
```
and in `psyche/rules/tests.rs`: `the_rows_for_the_young_take_no_place` (parse the file with and without the four rows: `Entry::wears` of all the others is equal, and `kinds.len() == 44`; return the count from `entries` under `#[cfg(test)]`).
- [ ] **Step 2:** `cargo test --release -p strata-sim --lib minors`: does not compile, no `case_file`.
- [ ] **Step 3:** write it. The rules of stage A do not change.
- [ ] **Step 4:** they pass, and `--lib psyche`, `--test rumors --test justice --test story_lives --test save_fixtures`, `cargo test -p strata-panels chronicle`; `cargo fmt --all --check` and clippy.
- [ ] **Step 5:** commit "Keep a file of each case: its steps and who may know of them".

### Task 2: Somebody judges

**Files:** Create `minors/weighing.rs`, `minors/judge.rs`, their tests. Modify `minors/{sentence,rules,record}.rs`, `justice/theft.rs`, `routine/events.rs`, `data/world/minors.json`, `reports/minors.rs`.

**Interfaces**
- Consumes: Task 1.
- Produces:
```rust
pub enum Weighed { Usual, Character, Need, Small, Truth, Again, Denied, Family, Poor }
pub struct Weighing { pub parts: Vec<(Weighed, i32)> }       // `total(&self) -> i32`: the sum and nothing else, like `Odds` of survival
pub struct Hearing { pub theft: usize, pub denied: bool, pub helped: bool }  // `helped`: a friend owned up (Task 7)
pub struct Judgement { pub sentence: Sentence, pub judge: Option<usize>, pub weighing: Weighing, pub event: usize, pub unjust: bool }
pub enum Sentence { Pardon, Warning, Public, Return, Half { fine: u64 }, Work { weeks: u32 }, Placed { host: usize }, Full { fine: u64 } }
impl Campaign {
    pub fn judge_for(&self, world: &World, child: usize, owner: usize) -> Option<usize>;
    pub(super) fn weigh_case(&self, world: &World, judge: usize, hearing: &Hearing) -> Weighing;
    pub(super) fn judge_case(&mut self, world: &World, hearing: Hearing) -> usize; // tells the sentence, collects the fine, keeps the record
}
```
`CaseFile` gains `pub judged: Option<Judgement>`. `sentence_for(world, thief, take)` stays as the table of stage A and is what applies when `judge_for` is `None`; its tests stay as they are.

**Who:** of the town's living adults on the ladder `judge` with rank 4 or more (`Juez de paz`), the highest rank, then the lowest id; else `seat(town).ruler`. Each must be 16 or more and no party: not the owner, not of the home of either, no `kinship` with either.

**How hard** (positive is hard). Data `"judge"`; traits and values run 0 to 100 around 50:

| Part | Points | Why this number |
|---|---|---|
| `Usual` | +10 | a first theft for no need sits near the line, so character decides it |
| `Character` | (order − 50)/2 − (agreeableness − 50)/2 | about ±13 for most judges, ±35 at the ends |
| `Need` | −30 when `Reason` is hunger or a small one's | outweighs almost any character: need is never judged hard the first time |
| `Truth` | −10 if the child owns up: (conscientiousness + fairness)/2 ≥ 50; −10 more if a friend did | owning up tips a doubtful case, no more |
| `Again` | +20 for each earlier sentence in 96 weeks, 40 at most | a second one crosses the line for most judges |
| `Denied` | +15 when the home denied it | |
| `Family` | −(opinion of the child, or of the parent they think most of, if stronger)/2 × (100 − fairness)/100 | a friend's child fares better, an enemy's worse, with an unfair judge |

Pardon at −40 or under; the hard end from +15; the mild one between. 7 to 11: `Warning` or `Public`. 12 to full age: `Return`, or `Half` if the home can pay as in stage A, else `Work`. `coinsPerWeek` goes from 20 to **10**, so that 12 years (48 coins) is 4 weeks and
15 (60) is 6: at 20 nobody ever worked more than 3 of the 6 the spec allows. Standing, family and town: `Pardon` 0, 0; `Warning` −2, −2; `Return` −2, −4; `Public` −3, −6; `Half` and `Work` −5, −10. Tone −2 for `Public`, `Return`, `Half` and `Work`; none for `Warning` and `Pardon`.
After a pardon the child thinks better of the judge by 10.

**Unjust:** against each file of the same town judged in the last 336 days, on the same side of 12 years, with the same need (yes or no) and the same `Again` (none or some): order `Pardon` 0; `Warning` and `Return` 1; `Public`, `Half`, `Work` 2. The harder of two different ones is marked `unjust`, once, whichever came last.
Step `Unjust`, actors `[child, judge]`, tone −4, caused by its sentence. The grown of the child's home think worse of the judge by 12; other adults of the town who already have an opinion of 20 or more of the child or a parent, by 6 (nobody else: a list of opinions holds eight, and a stranger's would push a friend out).

Texts (`{n}` child, `{a}` age, `{o}` owner, `{j}` judge). With no judge, those of stage A. Else `La guardia de {town} sorprendió a {n}, de {a} años.` or, when it was reported, `{o} contó a la guardia de {town} lo que hizo {n}, de {a} años.`, then:
- Pardon ` {j} no le pone castigo{why}.` · Warning ` {j} avisa a los suyos y nada más{why}.` (nobody grown at home: `le hace una advertencia y nada más`) · Public ` {j} le hace una advertencia ante el pueblo{why}.`
- Return ` {j} le manda pedir perdón y nada más{why}.` if it was foiled, ` … devolver lo que se llevó y nada más{why}.` if not · Half ` {j} manda que su hogar pague {f} monedas, la mitad de la multa{why}.` · Work ` {j} le manda trabajar {w} semanas para {o}{why}.`
- `{why}` is the strongest part on the side of the sentence: Need ` porque en su casa se pasa hambre`, Truth ` porque dijo la verdad`, Again ` porque ya había pasado antes`, Denied ` porque en su casa lo negaron`. Character and Family say nothing: the file keeps them and nobody confesses them.
- Unjust: `En {town} se comenta que a {n} le tocó un castigo más duro que a {m} por algo parecido.`

The living day shows before the judge whoever was judged but for a `Warning`, as now.

- [ ] **Step 1:** failing tests (`polity: true`, the seat set by hand; `stern`: order 80, agreeableness 20; `kind`: the reverse).
```rust
fn need_weighs_more_than_a_stern_judge()        // stern, hunger, 13: Return. wanting: Half. The same with 9: Warning and Public
fn a_kind_judge_pardons_the_hungry()            // kind, hunger: Pardon; standing and coins unchanged
fn the_second_time_is_judged_harder()           // a middling judge, wanting, 13: Return, then Work or Half; parts hold (Again, 20)
fn an_unfair_judge_favours_a_friends_child()    // opinion +80, fairness 0: Family == -40; fairness 100: 0; opinion -80: +40
fn nobody_judges_their_own()                    // ruler is the owner; the mother; a child of 12: judge_for gives the next one, or None
fn with_nobody_to_judge_the_table_applies()     // polity off: ages 7, 11, 12, 15, 16 as in stage A
fn the_harder_of_two_alike_is_unjust()          // two girls of 13, wanting, the judge replaced between: unjust on the harder one in both orders;
                                                // an uncle with opinion 30 thinks 6 less of the judge, a stranger the same as before; nothing after 337 days
fn the_parts_add_up_to_the_sentence()           // 200 random judges and cases: `weighing.total()` and the thresholds give the sentence told
```
- [ ] **Step 2:** they fail: no `judge_for`.
- [ ] **Step 3:** write it; `kinship` and `Bond` of `refuge.rs` (not the `kinship` of `posts.rs`) become `pub(super)`; `judge_for` counts as family whatever is not `Bond::None`, and also a partner.
- [ ] **Step 4:** they pass, with `--lib minors --test justice --test routine --test save_fixtures`, fmt, clippy. The tests of stage A that read `weeks` change only by `coinsPerWeek`: say so in the commit.
- [ ] **Step 5:** commit "Let somebody judge the young, by who they are and what they know".

### Task 3: The owner sees it, and making amends

**Files:** Create `minors/owner.rs`, `minors/amends.rs`, their tests. Modify `minors/{thefts,rules,record}.rs`, `childhood/upbringing.rs`, `data/world/minors.json`.

**Interfaces**
- Consumes: `add_step`, `judge_case`.
- Produces: `Campaign::owner_answer(&self, world, theft: usize) -> (OwnerAnswer, Weighing)`; `Campaign::give_back(&mut self, world, theft: usize, most: u64) -> u64` (what really moved; `missing` falls by it);
  `Campaign::begin_amends(&mut self, child: usize, owner: usize)`; `Minors::amends: BTreeMap<usize, (usize, u32)>` (child to owner and weeks left); `Campaign::learn_beside(&mut self, people: &[Person], child: usize, master: usize)`;
  `Campaign::spoken_to(&mut self, world, theft)`, empty until Task 4.

Data: `"finds": { "ownerPermille": 350, "homePermille": 600 }`: a third in front of the owner gives some 85 cases an island in a century to owners, 110 to the guards and 25 to parents, and leaves some 20 that nobody ever learns. `"owner"`, positive is hard:

| Part | Points |
|---|---|
| `Usual` | +15 |
| `Character` | as the judge's |
| `Need` | −25 if the child, or one under 7 at home, has hunger of 10 or more: what an owner can see, not the secret reason |
| `Poor` | −10 if that home has under 600 coins (`poorBelowCoins`) |
| `Small` | −15 under 12 |
| `Again` | +15 for each earlier case of this child the owner may know, 30 at most |
| `Family` | −(the owner's opinion of the child, or of a parent if stronger)/3 |

Under −20 they let it go; from +20 they report it; else they speak to the home. By these a hungry child of 9 is let go most times, one of 13 who wanted it is reported one time in three.
The owner is the first of the home of 16 or more; without one, the throw is made and nobody sees.

- Whoever learns that a child took from them thinks 20 less of them, 10 if the reason they see is need. It is the first thing that costs the child something with the owner; amends win part of it back.
- *LetGo*: the child keeps it and thinks 15 better of the owner; tone 1. *Speak*: the grown of the home are told (`tell_of_case`), then `spoken_to`. *Report*: `judge_case`, and the coins go back.
- A theft an owner saw has tone −1 for `Crime` (a scare), and starts no tale: they know who it was. One that was reported starts a true tale, as those the guards see (`noticed: true`, `taken: 0`).
- `give_back`: from the child's home to the owner's, at most `missing`. If nobody grown lives with the child, the treasury pays what is left, as far as it goes (part 15).
- Amends: a child who gave back, or did no more than ask forgiveness, wins 3 a week for 3 weeks on their weekly turn (9 of the 20 lost: part of it). A week of work already gives 4. It ends if either dies or leaves the town.
- `learn_beside`: a week of work for an owner of agreeableness 50 or more, with a trade and no worse opinion of the child than −20, counts as a week of practice in that trade, with the ages and the limit of `childhood.json`.

Texts: `{o} vio a {n} llevarse {t} monedas y lo dejó pasar{: en esa casa se pasa hambre}.` · `… y fue a hablar con su casa.` · `… y lo contó a la guardia.`

- [ ] **Step 1:** failing tests.
```rust
fn a_kind_owner_lets_a_hungry_child_go()     // LetGo, coins stay, child -> owner +15, no tale, may_know: owner and child only
fn a_stern_owner_reports_the_second_time()   // Report; public; coins back; exactly one Judged step whose event is caused by the owner's step
fn a_judge_never_hears_of_what_was_let_go()  // `record_of(child)` is None after LetGo and Speak
fn amends_win_back_part_of_it()              // from 0: -20, then after 3 weekly turns -11 before the fade of opinions; then no more
fn an_owner_with_a_trade_teaches_it()        // 4 weeks of work for a kind baker: practice(child) == [(track, 4)]; for a harsh one, []
fn nobody_grown_at_home_and_the_town_pays()  // home of children with 10 coins, 40 missing: owner gets 40, treasury -30, total constant
fn a_childs_theft_always_takes_three_throws()// the stream stands at the same place whoever saw it
```
- [ ] **Step 2:** they fail. **Step 3:** write it. **Step 4:** they pass, with `--lib minors --test rumors --test childhood`, fmt, clippy.
- [ ] **Step 5:** commit "Let the owner decide what to do about a child they saw, and the child make up for it".

### Task 4: The home answers, and what a child learns

**Files:** Create `minors/home.rs`, `minors/lessons.rs`, their tests. Modify `minors/{thefts,owner,rules}.rs`, `data/world/minors.json`.

**Interfaces**
- Consumes: Tasks 1 to 3. Fills `spoken_to(world, theft)` and is called after every sentence of somebody who lives with somebody grown.
- Produces: `Campaign::home_answer(&self, parent: usize, known: Learnt) -> HomeAnswer`; `enum Learnt { Noticed, Told, Judged }`; `Campaign::who_answers(&self, world, child: usize) -> Vec<usize>` (whoever answers first, then the other parent; the oldest grown at home without parents; empty with nobody);
  `Campaign::reason_percent(&self, world, child: usize, reason: Reason) -> u32`; `Minors::secrets: BTreeMap<usize, Secret>` with `Secret { theft: usize, by: usize, weeks: u32 }`, one for each child, the latest;
  `Minors::lessons: BTreeMap<usize, (HomeAnswer, u32)>` (what they were told, and until which day it counts).

First among two parents is the one the child thinks best of, then the lowest id. Each answer is the sum of two traits or values, and the highest wins (ties, in this order). Some mean 100; a penalty keeps the dishonest ones to about one in six:

| Answer | From | When | What it does |
|---|---|---|---|
| Talk | agreeableness + timePreference | always | child → parent +5, tone 1 |
| Scold | order + neuroticism | always | child → parent −4 |
| Apologise | fairness + conscientiousness | always | owner → child +5, owner → parent +5 |
| Cover | status + (100 − fairness) − 20 | `Noticed` | nothing goes back; a secret begins |
| Deny | status + (100 − fairness) − 25 | `Told` | owner → parent −15, and the owner reports it: `Hearing { denied: true }` |

- With any of the first three, what was taken goes back, the owner is told and thinks less of the child as in Task 3, and amends begin.
- The other parent at home would have done what they would have done: if one hides it and the other would not, each thinks 8 less of the other; if one scolds and the other would not, 3.
- A secret lasts 24 weeks: on the child's weekly turn, one throw of 1 000 under 20 brings it out (four in ten do). The home gives back at most what is past its bread of the day (`over_the_bread`) and the rest is forgiven; owner → parent −15, owner → child −20; the parent loses 6 of family standing and 6 of the town's; step `CameOut`. Nobody is judged.
  It ends unseen if the owner or the child dies or leaves.
- What makes them steal less, in percent of the chance of the reason; they multiply:
  - Whoever has learnt it (reads, or has 24 weeks of learning, or lives with parents whose mean `morals` is 55 or more and none sentenced in 96 weeks): 50 for example, bad moment, dare and wanting. Hunger is not taught away.
  - Talked to between 7 and 11: 30 for two years (96 weeks), 60 for hunger and a small one's. Scolded: 70 for 24 weeks, so that a scolding is worth something, though less and for less time.

Texts: `{p} habló con {n} de lo que había hecho, y devolvieron {t} monedas a {o}.` · `{p} riñó a {n} y le hizo devolver {t} monedas a {o}.` · `{p} fue con {n} a pedir perdón a {o} y a devolverle {t} monedas.` · `{p} supo de dónde habían salido {t} monedas y se calló.`
· `{p} dijo a {o} que {n} no se había llevado nada.` · `Se supo que {p} había callado lo que hizo {n}: {t} monedas vuelven a {o}.` With nothing to give back (foiled, or judged already): `… de lo que había intentado hacer.`, `… riñó a {n} por lo que había intentado hacer.`, `… a pedir perdón a {o}.` («había hecho» if it was not foiled).

- [ ] **Step 1:** failing tests.
```rust
fn each_home_answers_as_who_it_is()             // five parents by hand, one for each answer, in the situations of the table
fn a_covered_theft_stays_at_home()              // may_know: the grown of the home yes, the owner and a neighbour no; no tale names the child as `noticed`
fn a_secret_comes_out_and_no_bread_goes_with_it() // permille 1000, home with bread + 10 coins, 40 missing: 10 go back, home keeps its bread, total constant
fn a_denial_ends_before_the_judge()             // steps: Owner(Speak), Home(Deny), Judged; parts hold (Denied, 15)
fn parents_who_differ_think_worse_of_each_other() // -8 each when one hides it; one parent alone: nobody loses anything
fn a_home_of_children_answers_nothing()         // who_answers is empty; the case ends; no panic for an orphan alone
fn talked_to_young_they_seldom_repeat()         // reason_percent: 30 for Wanting at 8 after Talk, 15 if taught too, 60 for Hunger, 100 after 97 weeks; at 13, 100
```
- [ ] **Step 2:** they fail. **Step 3:** write it. **Step 4:** they pass, with `--lib minors --test childhood --test save_format`, fmt, clippy.
- [ ] **Step 5:** commit "Let each home answer for its child in its own way".

### Task 5: Who sent them

**Files:** Create `minors/sender.rs`, its tests. Modify `minors/{thefts,judge,home,rules}.rs`, `justice/theft.rs`, `reports/minors.rs`, `data/world/minors.json`.

**Interfaces, produces:** `Reason::Sent(usize)` at place 6 (`by_reason` and `chances` become `[u32; 7]`); `Campaign::sender(&self, world, child: usize) -> Option<usize>`; `Campaign::name_sender(&mut self, world, theft: usize, cause: usize)`; `CaseFile::sender_out: bool`.

- `sender`: of the grown of the home who are `desperate` with `morals` under 40 (about one adult in six), the least scrupulous. `"send": 40` in `chances`: some 15 thefts an island in a century if a quarter of the needy homes have such an adult, enough to be seen and far from hunger's 106.
  It has its own throw, made for every child and week before the usual one, against the *adult's* scruples and not the child's; if it is a yes, the usual one is not made.
- The theft says ` y no quiso decir por qué`: neither the guards nor the player read more until it comes out.
- Before the sentence the child names them, unless they think 40 or more of them and value loyalty 50 or more. If they do: the child is pardoned whatever the weighing; the adult pays the fine doubled (`adult_fine(take) * 2`, as far as `over_the_bread` goes) and loses an adult's standing; the child thinks 25 less of them;
  step `Named(adult)`, actors `[child, adult]`, tone −3. The adult's sentence is theirs: `is_adult_sentence` is true and it is an example at home for two years, as any other.
- If they keep quiet they are judged as anybody and a `Secret` begins with the same throw as in Task 4. If it comes out, what the law took is given back: the standing, the weeks still owed for that sentence, and the half fine is taken off the adult's; `judged.unjust` is set, with no blame for a judge who could not know.
- Whoever sent them never answers for the home while somebody else grown can. If nobody can: `Cover` when it was noticed (they have nothing to notice, so there is no throw), `Deny` when told.
- `CaseFile::sender_out` is what Task 6 asks when it says that a home sent the child.

Texts: `{n} contó que {x} se lo había mandado hacer.` · sentence of the adult `La guardia de {town} pone a {x} {f} monedas de multa, el doble de lo normal, por mandar a robar a {n}.` · `Se supo que {x} había mandado robar a {n}: {town} levanta el castigo.`

- [ ] **Step 1:** failing tests.
```rust
fn only_the_needy_and_unscrupulous_send_a_child() // rich home, or morals 40: None; two who would: the least scrupulous
fn the_child_is_cleared_and_the_adult_pays_double() // take 40: fine 160 with 500 coins; with bread + 30: 30. Child Pardon, standing unchanged, total constant
fn a_loyal_child_keeps_quiet_until_it_comes_out() // Judged without Named; no text or page of a neighbour names the adult; then CameOut: work and standing given back, unjust
fn whoever_sent_them_does_not_answer_for_them()   // two parents: the other one; one parent: Deny, and the case ends before the judge
fn being_sent_by_a_mother_is_a_betrayal()         // with psyche: memory of anger, dear == Some(parent), weight in 40..100
fn hunger_is_still_the_first_reason()             // `unequal()` with everybody hungry: by_reason[0] is the largest
```
- [ ] **Step 2:** they fail. **Step 3:** write it. **Step 4:** they pass, with `--lib minors --test justice`, fmt, clippy.
- [ ] **Step 5:** commit "Let an adult in need send a child, and answer for it".

### Task 6: A year in another home

**Files:** Create `minors/placing.rs`, its tests. Modify `minors/{judge,record,rules}.rs`, `people.rs` (`move_home`), `relocation.rs`, `migration.rs`, `data/world/minors.json`.

**Interfaces, produces:** `struct Placement { child: usize, host: usize, home: usize, until: u32, theft: usize }` in `Minors::placements: BTreeMap<usize, Placement>`; `Campaign::placement_of(&self, child: usize) -> Option<&Placement>`; `Campaign::host_for(&self, world, child: usize) -> Option<usize>`;
`Campaign::bring_back(&mut self, world, child: usize)`; `Campaign::children_of_leaving_home(&mut self, world, home: usize) -> bool`; `move_home_with(&mut self, id, destination, coins: bool)`, which `move_home` calls with `true`.

- When: the judge does not pardon, and either it is the second sentence in 96 weeks and the home is hungry (somebody at `hungerFrom`, or fewer coins than a week of bread) or sent them, or nobody grown lives with the child, the first time too. It takes the place of the sentence. Without a host, the usual one.
- Host: grown family under another roof of the town, by the willingness of `refuge` (`kinNear` 40, `kinFar` 25, `kinFrom` 60); else a master, rank 3 or more of any trade or the boss of a workshop, with `neighbourFrom` 65; both with bread for 25 days for everybody (`keepDays`). Never the owner, the judge or whoever sent them. The most willing, then the lowest id.
- They move with no coin, unless their home is left empty: then its coins go with them, as always, for nobody would be left to hold them. Each week counts as practice beside the host (`learn_beside`), whoever they are.
- A child placed for the hunger of their home, and not because it sent them, goes back sooner: from 84 days on (`soonestDays`), on their weekly turn, if somebody grown at home would have them and the home has bread for 25 days for everybody, the child counted. A year is the most, never a punishment for being poor.
- It ends after 336 days, or that same evening if the host dies, thinks −30 or less of the child, or the child reaches the full age. They go back to a living parent in town, else to the home they left if somebody still lives there, else they stay, and `guardians` looks after them as after anyone.
- A family that leaves town takes its child: `children_of_leaving_home` runs before the members of the home are counted (`migrate`) and right after `relocation_plan` is accepted, which is worked out again if it moved somebody, for its number of people. A host who leaves gives them back first.
- Family stays family: no opinion between them moves, and whoever is placed and goes hungry at the host's is no example of anything.

Texts: ` {j} decide que viva un año en casa de {h}, que es de su familia{why}.` · ` … con {h}, que le enseñará su oficio{why}.` with `{why}` ` porque en su casa se pasa hambre`, ` porque en su casa lo mandaron a robar` or ` porque no tiene a nadie mayor en casa` · `{n} vuelve a casa con {p}.` · `{n} se queda en casa de {h}.`

- [ ] **Step 1:** failing tests.
```rust
fn the_second_time_in_a_hungry_home_is_a_year_elsewhere() // Placed; an aunt before a master; coins of both homes unchanged; 48 weeks of practice; back after 336 days
fn a_home_that_has_bread_again_gets_its_child_back()     // hunger: day 83 still away, on the first weekly turn from day 84 with bread for 25 days, home; sent by them: stays the year
fn a_home_with_bread_keeps_its_child()                    // the same without hunger: Work or Half
fn nobody_willing_and_the_sentence_stands()               // greedy hosts, or none with bread for 25 days
fn it_ends_with_the_host()                                // dies; thinks -30; each: the same evening at home
fn a_family_that_leaves_takes_its_child()                 // migrate and relocate_household: child's town is the new one, populations add up, no placement left
fn a_placed_child_can_be_the_followed_life()              // with choices: `waiting()` is None, a year is lived to the end, save and load give the same digest
fn an_orphan_is_placed_the_first_time()
```
- [ ] **Step 2:** they fail. **Step 3:** write it. **Step 4:** they pass, with `--lib minors --test refuge --test migration --test relocation --test save_fixtures`, fmt, clippy.
- [ ] **Step 5:** commit "Let a judge give a child a year with somebody who can keep them".

### Task 7: The other children

**Files:** Create `minors/playmates.rs`, its tests. Modify `childhood/play.rs` (`playmate`), `rumors.rs` (`retell`, the mistaken pick), `minors/{judge,owner,rules}.rs`, `data/world/minors.json`.

**Interfaces, produces:** `Campaign::hears_of_child(&mut self, people: &[Person], adult: usize, child: usize)`; `Campaign::may_play(&self, people: &[Person], child: usize, mate: usize) -> bool` (true without the layer, before anything is read);
`Campaign::kept_from(&self, child: usize) -> Vec<(usize, u32)>` (the parents who keep theirs away, and until when, for stage D); `Campaign::suspected_first(&mut self, world: &mut World, offence: &Offence) -> Option<usize>`.

- An adult who comes to believe a tale about a child, true or not, or to whom a public sentence is told as the owner, keeps their own away for 112 days (four months) if they value order 55 or more and have at home somebody who plays (3 to 12). Stored by adult and child, because a belief about a child fades in some five weeks.
- `may_play`: false if a parent at home of either keeps them from the other, unless their own child thinks 50 or more of the other and values loyalty 50 or more: they go on in secret. It takes no throw and nobody is told: a child with nobody left does not play with anybody that week.
- The friend who dared them owns up when (conscientiousness + fairness)/2 is 50 or more and they think 20 or more of the child: `Hearing::helped`, also if an owner only speaks to the home; child → friend +10, step `OwnedUp`. Else child → friend −8.
- Suspected first: only in the branch of `weekly_rumors` where the one robbed suspects the wrong person, and only if no more was taken than a child takes (60). Of the young of the town with a sentence in the last 48 weeks whom nobody suspected in 24, the latest judged; a throw of 1 000 of `campaign.minors` under 300. The throws of `campaign.rumor` are made all the same.
  The limits keep one bad day from drawing every theft of the town: there are some 80 thefts by adults a year. Being suspected brings gossip, never a sentence.

Text: `{f} contó que el reto había sido idea suya.`

- [ ] **Step 1:** failing tests.
```rust
fn a_careful_parent_keeps_theirs_away()         // after retell: may_play false for 112 days both ways, then true; with order 40, true
fn a_loyal_friend_goes_on_in_secret()           // opinion 50 and loyalty 50: true; 49: false
fn without_the_layer_children_play_with_whom_they_did() // GAME, island 7, 5 years: digest equal to the one before this task
fn whoever_dared_them_owns_up()                 // parts hold (Truth, -20) when both own up
fn the_last_one_judged_is_suspected_first_once()// permille 1000, mistakes certain: the first small theft names them, the second within 24 weeks does not
fn a_suspected_child_is_never_sentenced()       // 3 years with permille 1000: every Judged step is of the file's own thief, and `record_of` of whoever was only suspected is None
```
- [ ] **Step 2:** they fail. **Step 3:** write it. **Step 4:** they pass, with `--lib minors --test rumors --test childhood --test childhood_surprises`, fmt, clippy.
- [ ] **Step 5:** commit "Let other children and their parents have a say".

### Task 8: Whole islands, the measure and the words

**Files:** Modify `reports/minors.rs` (each case with its steps, and the counts below), `tests/minors.rs`, `docs/PROGRESS.md`, `docs/REPERCUSIONES.md`, `CLAUDE.md` (entry «Children and the law»; in «Inner life», that a row only `minors` can reach needs no level while the layer is off in new games).

**Interfaces, produces:** `reports::minors::Counts { owners: [u32; 3], homes: [u32; 5], sentences: [u32; 7], by_reason: [u32; 7], came_out: u32, unjust: u32, placed: u32, never_known: u32 }` and `reports::minors::counts(&World) -> Counts`.

- [ ] **Step 1:** failing tests in `tests/minors.rs`, on `GAME` with `minors` and so with `psyche`.
```rust
fn every_case_ends_the_day_it_begins_or_is_a_secret() // islands 5 and 7, 30 years: each file is public, or let go, or answered at home, or unknown to all but the child
fn every_step_points_back_to_the_theft()              // following `cause` from any step reaches the theft, with ids going down
fn no_coin_is_made_in_thirty_years()                  // total_coins constant but for what `mint`, off in GAME, would add
fn a_save_in_the_middle_of_everything()               // saved with a secret, a placement, amends and a lesson alive: Verified, same digest and bytes
fn the_law_of_the_young_tells_the_mind_its_own_tones()// the closed list: Justice steps give -2, -3, -4, 1 or none, by step; -1 is only an adult's
```
- [ ] **Step 2:** they pass, or the rule they found broken is fixed.
- [ ] **Step 3:** measure with `psyche` **on**, islands 1 to 12, 100 years, `--juego --minors-list` against `--juego --minors --minors-list` (some 12 minutes in all with four at a time). Against the table of stage A above and these aims:

| | Aim | Expected |
|---|---|---|
| Took something before 16 | 3 to 10 % (spec) | about 5.5 % |
| Reasons | hunger first (spec) | hunger near 105, sent 10 to 20 |
| Judged per 100 people and year | at most 1 (spec) | about 0.06 |
| Same age and reason, different sentence between towns | yes (spec) | mild and hard ends each over 15 % of the judged of 12 or more |
| Owners: let go, speak, report | none under 10 % | 45 / 40 / 15 |
| Homes: each of the five answers | none under 3 %, none over 60 % | |
| Thefts by adults, riots, deaths of hunger, per island | no worse than chance (two standard errors) | |
| Collapses and longest grief of whoever is under 16 (`strata-audit --rules game` and `game,minors`, 12 seeds) | no worse than chance | |
| Time of a century | under +3 % (spec) | `user` time, islands 1, 4 and 7, three turns, with every chance at 0 in a local copy of the data, which is not committed |

  If an aim is missed, move the number whose meaning is wrong, never for one island, and measure again. Report what is rare as it is: some two placements an island in a century are expected.
- [ ] **Step 4:** read 30 cases of two islands as a player would (`--minors-list`), and fix what reads badly, repeats itself or blames a hungry child.
- [ ] **Step 5:** byte check without the layer: `strata-report --juego --psyche --stories --stats --years 60`, islands 42 and 7, against the binary of the commit before Task 1.
- [ ] **Step 6:** documents. Full checks of `CLAUDE.md` (Workflow) on GitHub: push the branch and read the result; here only fmt, clippy and the tests named above. Commit "Measure the people around a child who steals, with the inner life on".

---

## Left for later, on purpose

- Stage C: lasting marks (part 10), hunger that points upwards (13), the law of each town (14), and what somebody of 16 or 17 does first when they owe work and their home is starving.
- Stage D: every card, the panels, what the island's chronicle tells, whom a judge is on the living day, and taking the blame for somebody else ("Settled" 4), which needs somebody to choose it.
- Freezing a save: when `minors` goes on in new games.
