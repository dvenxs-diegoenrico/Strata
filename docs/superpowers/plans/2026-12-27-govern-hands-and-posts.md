# Govern part 1: hands and posts — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** a town's workers are shared among fields, sea, woods, works and watch, and a named person runs each.

**Architecture:** two rule layers, `hands` and `posts` (needs `hands`), off by default. `hands` keeps each town's shares and turns them into
multipliers on rules that exist (harvest, catch, wood cut, works relief, watch). `posts` multiplies those by how good the person in charge
is. Resident rulers and the player give the same orders. The Gobierno panel shows and changes both.

**Tech Stack:** Rust (pinned toolchain), serde_json data, `packages/panels`, Bevy 0.20.

**Spec:** `docs/superpowers/specs/2026-12-27-govern-design.md`, sections 1 and 2; this is part 1 of its "Delivery".

## Global Constraints

- All of `CLAUDE.md`: old saves identical, coin conserved, named streams, no unordered iteration, floats only `+ - * /` and `sqrt`, content in
  `data/`, files under 400 lines, Spanish UI, no `unwrap` on player input.
- Both layers stay **off** in `CampaignOptions::GAME` and `ALL`.
- Start only when Life part 1 (`choices`, extra flag bit 30) is in main. Bit 31 of the extra word then means "one more flag word follows the
  header, after the game length if there is one". Bit 0 of that word belongs to `psyche` (the inner life plan, another session); `hands` takes bit 1 and
  `posts` bit 2. If `psyche` reached main first, the word exists already: reuse it and its tests instead of opening it again.
- Command tags 213 to 216; check that they are free on main.
- **Nobody notices by default:** with `hands` on and the default shares, every day's harvest, catch, watch and coin equal those without it.
- Shares are permille of a town's working weight and always add up to 1 000.
- Not in this part: materials, buildings, the court post (it opens with the courthouse), skimming and secrets.

## Review Focus

1. A town without sea or without workers: no division by zero, no hands sent to a sea that is not there. (Task 2)
2. The head of a post dies, moves or grows old: the post is empty the same day and says why. (Task 4)
3. A town is founded (`charters`) or empties: it gets default shares, or stops acting. (Task 2)
4. An order to shares that cannot add up, or naming a child, a stranger or the ruler: refused with a reason, nothing recorded. (Tasks 3, 4)
5. The treasury runs dry in the middle of a hired month: extra hands go home, no debt appears from nowhere. (Task 3)

## File structure

| File | Responsibility |
|---|---|
| `data/world/hands.json`, `data/world/posts.json` (new) | every number and text below |
| `campaign/hands.rs` (new) | shares, targets, curve, soil, hiring and forced labour, `area_of` |
| `campaign/posts.rs` (new) | who holds what, how good they are, what is said of them, naming and dismissing |
| `campaign/govern_ai.rs` (new) | what resident rulers order |
| `campaign/{mod,state,justice,ecology,ecology/forest,unrest}.rs` | the hooks |
| `replay.rs`, `replay/{format2,loading}.rs`, `rule_files.rs`, `lab.rs`, `bin/strata-report.rs` | save, fingerprint, Lab, report |
| `packages/panels/src/rule.rs` (new), `command.rs`, `sheet.rs`, `lib.rs`, `government.rs` | the panel |
| `apps/bevy/src/main.rs`, `sim.rs` | `--gobierno` |
| `packages/sim-rust/tests/{hands,posts}.rs` (new) | tests |

---

### Task 1: The second flag word

**Files:** Modify `replay/format2.rs`, `replay.rs`, `campaign/state.rs`, `campaign/mod.rs`, `lab.rs`, `bin/strata-report.rs` (`--hands`, `--posts`). Test: `tests/hands.rs`.

**Produces:** `CampaignOptions::{hands, posts}`; `Campaign::{hands_enabled, posts_enabled}(&self) -> bool`; `const MORE_FLAGS: u32 = 1 << 31`; in the second
word `HANDS = 1 << 1`, `POSTS = 1 << 2`. `hands` turns on `state`, `justice`, `polity` and `ecology`; `posts` turns on `hands`.

- [ ] **Step 1: Failing tests**
```rust
#[test] fn both_layers_are_off_in_the_game() { const { assert!(!CampaignOptions::GAME.hands && !CampaignOptions::GAME.posts) }; }
#[test] fn a_save_remembers_both_layers()          // each on/off pair, short and 200-year games: options and digest equal after a round trip
#[test] fn a_save_without_them_has_no_second_word() // the bytes of a GAME save are as long as before, bit 31 clear
#[test] fn an_unknown_bit_in_the_second_word_is_refused() // re-hash after setting bit 20: Err, not a panic
#[test] fn a_second_word_cut_short_is_refused()
```
- [ ] **Step 2:** `cargo test --release -p strata-sim --test hands` → fails. **Step 3:** Implement; the word is written only when it is not zero.
- [ ] **Step 4:** add `--test save_format --test save_fixtures --test lab` → pass. **Step 5:** Commit "Open a second flag word for the hands and posts layers".

### Task 2: Shares and what they yield

**Files:** Create `data/world/hands.json`, `campaign/hands.rs`. Modify `campaign/mod.rs` (`feed`), `justice.rs` (`monthly_watch_town`), `state.rs` (works relief),
`ecology/forest.rs` (`monthly_forest`), `rule_files.rs`. Test: `tests/hands.rs`.

**Produces:**
```rust
pub enum Area { Fields, Sea, Woods, Works, Watch }            // stable order
impl Campaign {
    pub fn shares(&self, town: usize) -> [u32; 5];
    pub fn default_shares(&self, town: usize) -> [u32; 5];
    pub fn soil(&self, town: usize) -> u32;                   // permille, 1000 = rested
    pub fn area_yield(&self, town: usize, area: Area) -> u64; // permille of what the default would give
    pub fn area_of(&self, world: &World, person: usize) -> Option<Area>;
}
```
**Default shares:** sea `(grounds / 45).min(15) * 10`, as `feed` works it out today; woods 30, works 20, watch 20 (data); fields the rest.

**The curve** (each hand adds less than the last), with `r = share * 1000 / default`:
```text
yield(r) = r * (3000 - r) / 2000      for r <= 1500;   1125 above it.   yield(1000) = 1000, yield(500) = 625, yield(0) = 0
```
An area whose default is 0 always yields 0.

| Area | What `area_yield` multiplies |
|---|---|
| Fields | the day's `potential` harvest, then `soil / 1000`. The harvest's worker count stays today's `available - fishing_workers` at default shares |
| Sea | `fishing_workers`, before today's caps on grounds and effort |
| Woods | wood cut in the month. Below the need: `comfort` −2 a week for each 100 ‰ missing, and houses that would start wait |
| Works | the `relief` that works spending gives, not the coin |
| Watch | `extra` over the base watch level; at 0 the base stays |

**Soil:** each month, `r > 1000` in the fields takes `(r - 1000) / 50` permille; otherwise it gains 3, up to 1 000. Never under 600. One `Ecology` event when it
falls under 850 and one when it is back over 950.

`area_of`: on the first of the month, the town's working adults are sorted by how well their trade fits each area (table in `posts.json`; ids break
ties) and fill watch, works, woods, sea, then fields by headcount. Read-only: for the panel and the view.

- [ ] **Step 1: Failing tests**
```rust
#[test] fn default_shares_change_nothing()           // hands on, no orders, no AI: 5 years, seeds 1..=4: same harvest, fish, watch, coins every day as off
#[test] fn shares_always_add_up()
#[test] fn each_hand_adds_less_than_the_last()       // yield over 0..=2000 step 50: rising, with falling steps, 1125 at most
#[test] fn overworked_fields_tire_and_rest()         // r = 1400 for 10 years: soil falls, never under 600; back to default: recovers
#[test] fn a_town_without_sea_sends_nobody_there()   // seed 2, town 0 has no fish
#[test] fn everyone_works_somewhere()                // area_of counts match the shares within one person
#[test] fn a_chartered_town_starts_with_default_shares()
```
  The first needs a test-only way to silence Task 5's rulers; add `pub fn quiet_rulers(&mut self)` under `#[doc(hidden)]`.
- [ ] **Step 2–4:** fail, implement, `--test hands --test ecology --test justice --test state` → pass.
- [ ] **Step 5:** Commit "Share a town's workers among five areas".

### Task 3: Moving hands, hiring and forced labour

**Files:** Modify `campaign/hands.rs`, `campaign/unrest.rs`, `campaign/mod.rs` (`Input`), `replay.rs`, `replay/loading.rs`. Test: `tests/hands.rs`.

**Produces:**
```rust
impl World {
    pub fn set_hands(&mut self, town: usize, targets: [u32; 5]) -> Result<(), &'static str>;
    pub fn force_labour(&mut self, town: usize, on: bool) -> Result<(), &'static str>;
}
impl Campaign { pub fn hand_orders(&self, town: usize) -> HandOrders; } // targets, forced, extra public hands, their monthly cost
```
Records: tag 213, five per order, `town << 13 | area << 10 | share / 2` (shares are even; an order whose five records do not add up is refused on load);
tag 214 `town << 1 | on`.

Rules:
- Shares move towards the targets by at most 50 permille of the town a month in total.
- Refused: sum other than 1 000, odd shares, sea over 0 where there is none, fields under 300.
- Public hands (woods, works, watch) above the default are **hired**: `hirePay` coins per worker and month (data, indexed; start at 12 days of bread
  for one), from the treasury to the town firm, paid when the month opens. If it cannot pay them all, as many as it can pay stay; the rest go back to the fields.
- With **forced labour** they are free. Unrest gains 1 ‰ a month for each 5 ‰ of the town forced, the ruler's legitimacy −1 for each 10 ‰, and the
  poorest households of the town give the hands: `comfort` −10 a week for those people.
- Each change is a `Politics` event by the ruler; hands sent home for lack of coin name the empty treasury in the text.

- [ ] **Step 1: Failing tests** `hands_move_slowly` (300 permille away: 6 months); `hired_hands_cost_the_treasury_and_coin_is_conserved`;
  `an_empty_treasury_sends_them_home`; `forced_labour_is_free_and_resented` (unrest against a twin world); `bad_orders_are_refused_and_not_recorded`;
  `orders_replay_to_the_same_world`.
- [ ] **Step 2–4:** fail, implement, `--test hands --test unrest --test orders` → pass. **Step 5:** Commit "Let a ruler move hands, hire them or force them".

### Task 4: Posts

**Files:** Create `data/world/posts.json`, `campaign/posts.rs`. Modify `campaign/hands.rs` (`area_yield`), `campaign/justice.rs` (`office_catch` call), `campaign/mod.rs`,
`replay.rs`, `replay/loading.rs`, `rule_files.rs`. Test: `tests/posts.rs`.

**Produces:**
```rust
pub enum Post { Fields, Sea, Woods, Works, Watch, Treasury }  // Court joins with its building
pub struct Holder { pub person: usize, pub since: u32, pub owed: u64 }
pub struct Candidate { pub person: usize, pub tie: Option<&'static str>, pub trade: String, pub said: String }
impl Campaign {
    pub fn holder(&self, town: usize, post: Post) -> Option<Holder>;
    pub fn candidates(&self, world: &World, town: usize, post: Post) -> Vec<Candidate>; // 6 at most: 3 most able by repute, 3 closest to the ruler
}
impl World {
    pub fn name_to_post(&mut self, town: usize, post: Post, person: usize) -> Result<(), &'static str>;
    pub fn dismiss(&mut self, town: usize, post: Post) -> Result<(), &'static str>;
}
```
Records: tag 215 `person << 7 | town << 3 | post`, tag 216 `town << 3 | post`.

- **Ability** 0 to 1 000 = the person's skill in their trade × how well that trade fits the post (data), plus 10 for each year held up to 100. Fit starts as:

| Post | Fits |
|---|---|
| Fields | Labranza 1000, Pastoreo 700, Artesanía 400 |
| Sea | Pesca 1000, Marinería 700, Comercio 400 |
| Woods | Bosque 1000, Minería 900, Artesanía 500 |
| Works | Artesanía 1000, Minería 500 |
| Watch | Guardia 1000, Milicia 800, Fe 300 |
| Treasury | Recaudación 1000, Administración 900, Comercio 800 |

  Any other trade 200. The trades that are off in a game simply never appear.
- **Effect:** ability 0 → 880 ‰, 500 → 1 000 ‰, 1 000 → 1 150 ‰, straight lines between; empty → 950 ‰. It multiplies `area_yield`; for the treasury, the chance to catch evaders.
- **Wage:** `wage` coins a month (data, indexed; start at twice a labourer's month) from the treasury to their household; unpaid months add to `owed`, paid when there is coin.
- **Feelings:** named +20 towards the ruler; dismissed −30; when a relative of the ruler is named over someone at least 200 more able, that person −15 and
  each of their friends (opinion ≥ 50) −5, and an event names them. Relative means partner, parent, child, sibling, or a partner's.
- **Ends** on death, at 70, on moving town, or on becoming the ruler, with an event whose cause is what ended it.
- **What is said** never gives a number. The true band of ability (three bands) and of honesty (`morals`, three bands) picks a line from the data; for one person
  in five it is the line of a neighbouring band. The one in five is a pure function of `(seed, person, post)` through its own stream name `campaign.posts`.
- Refused: under 16 or over 69, another town, dead, the ruler, someone who holds another post.

- [ ] **Step 1: Failing tests** `a_good_head_yields_more_and_a_bad_one_less`; `an_empty_post_costs_five_percent`; `naming_a_cousin_over_a_better_one_is_noticed`;
  `a_post_ends_with_its_holder` (death, move, age); `wages_are_owed_when_the_treasury_is_empty_and_coin_is_conserved`; `gossip_is_stable_and_sometimes_wrong`
  (between 10 % and 30 % of 1 000 people; same after a load); `no_number_leaks` (no digit in `said`); `refusals_are_not_recorded`; `names_replay_to_the_same_world`.
- [ ] **Step 2–4:** fail, implement, `--test posts --test hands --test justice` → pass. **Step 5:** Commit "Put a named person in charge of each area".

### Task 5: Resident rulers

**Files:** Create `campaign/govern_ai.rs`. Modify `campaign/mod.rs` (monthly step, right after `monthly_council`). Test: `tests/posts.rs`, `tests/hands.rs`.

One decision a month per town, and none in a town where the player holds the ruler's seat (`choices` on and `followed()` is the ruler). They use the functions of Tasks 3 and 4, without recording commands.
1. An empty post is filled: highest `ability + kin`, where `kin` for a relative is `family value × 3` (0 to 300). They know abilities only through the band that is said.
2. A new ruler dismisses holders whose opinion of them is ≤ −20, one a month.
3. Hands, the first that applies: under 60 days of grain, fields +50 from works; three thefts unseen in the month, watch +20 from fields; treasury over the works
   reserve twice over, works +20; none, 20 back towards the default.
4. Forced labour only if hungry and broke, by rulers with `order` value over 60 and `fairness` under 40; it ends when either passes.

- [ ] **Step 1: Failing tests** `posts_get_filled_within_a_year`; `family_minded_rulers_name_more_relatives` (24 rulers each side); `hungry_towns_send_hands_to_the_fields`;
  `a_player_ruler_is_left_alone`; `rulers_roll_no_dice` (every existing stream has the same position as in a twin with quiet rulers after one day).
- [ ] **Step 2–4:** fail, implement, pass. **Step 5:** Commit "Let resident rulers share out hands and name people".

### Task 6: The panel

**Files:** Create `packages/panels/src/rule.rs`. Modify `lib.rs`, `sheet.rs`, `command.rs`, `government.rs` (a button "Quién lleva qué", only with the layer). Tests in `rule.rs`.

**Produces:** `rule::sheet(&World, town, &Draft) -> Sheet`; `Action::{Hand(Area, i32), Pick(Post)}`; `Command::{Hands(usize, [u32; 5]), Force(usize, bool), Name(usize, Post, usize), Dismiss(usize, Post)}`.

- The table of the spec's audience: area, bar, workers as people and not permille, holder with their tie to the ruler, the month's result against the default, and one line of what is said.
- `+` and `−` move 2 % of the town from or to the fields; the sheet says what it will cost a month, how long it will take, and the soil's state. "Ordenar" sends it.
- A row opens the post's candidates: name, tie, trade, what is said. No numbers for people.
- [ ] **Step 1: Failing tests** `hands_are_counted_in_people`; `the_draft_never_leaves_a_sum_other_than_a_thousand`; `the_cost_is_shown_before_ordering`; `a_candidate_shows_no_numbers`;
  `without_the_layer_the_panel_is_unchanged`.
- [ ] **Step 2–4:** `cargo test -p strata-panels` fails, implement, passes. **Step 5:** Commit "Show who runs what and let the player change it".

### Task 7: In the game, measured and written down

**Files:** Modify `apps/bevy/src/{main,sim}.rs`, `bin/strata-report.rs`, `docs/PROGRESS.md`, `CLAUDE.md`, `docs/DESARROLLO.md`, `docs/REPERCUSIONES.md`. Test: `apps/bevy/tests/headless.rs`.

- [ ] **Step 1:** `--gobierno` starts a new game with `hands` and `posts`; a loaded save keeps its own. Test `gobierno_turns_on_both_layers`, seen to fail first.
- [ ] **Step 2:** `strata-report --hands --posts` prints, per town at the end, shares, soil, holders with tie and ability, and over the game the share of posts held by relatives.
- [ ] **Step 3:** Audits in parallel, 50 seeds × 100 years each: neither layer, `hands`, both. Population, hunger deaths, riots, bread price and endings side by side.
  They should stay within the spread between two sets of 50 seeds without the layers. **If not, tune the numbers in the data once; if that is not enough, show Diego.**
- [ ] **Step 4:** Time a century with and without: at most 8 % slower (the whole of Govern has 15 %).
- [ ] **Step 5:** Every check in `CLAUDE.md`, with `cargo test -p strata-bevy` and the wasm check; paste the real output. Capture the panel and look at it.
- [ ] **Step 6:** Write it down in the four documents. Commit "Measure hands and posts and record them".
