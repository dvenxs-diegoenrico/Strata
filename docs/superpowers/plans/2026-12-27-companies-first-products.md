# Companies part 1: flour, bread and beer — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** a town that starts with every family baking at home gets, as it learns, a neighbour who bakes for others and then its own mill, oven and brewery.

**Architecture:** one rule layer, `goods`, off by default. Each town has a step (home, good hand, workshops) derived from the techniques it holds. A `Workshop` is a till, workers and
orders. Homes order baking by the month and buy beer with what they spend at market today; grain, hunger and relief stay in `feed` as they are. A panel shows the chain.

**Tech Stack:** Rust (pinned toolchain), serde_json data, `packages/panels`, Bevy 0.20.

**Spec:** `docs/superpowers/specs/2026-12-27-companies-design.md`, sections 1 to 3; this is part 1 of its "Delivery".

## Global Constraints

- All of `CLAUDE.md`: old saves identical, coin conserved, named streams, no unordered iteration, floats only `+ - * /` and `sqrt`, content in `data/`, files under 400 lines, Spanish UI, no
  `unwrap` on player input.
- **Start only when Govern part 1 (`hands`) is in main.** Option `goods`, second flag word, **bit 4** (0 `psyche`, 1 `hands`, 2 `posts`, 3 `holdings`); check `replay/format2.rs` on main. It turns on
  `hands`, `discoveries`, `letters`, `ecology` and `economy`.
- Command tags: the next two free on main.
- **Off** in `CampaignOptions::GAME` and `ALL`.
- **It begins with time:** a town still at home behaves, coin for coin and event for event, as one without the layer.
- No dice in this part. Ties are broken by id.
- Tills count in `total_coins`. A till that closes is swept to the treasury.
- Doing without never costs food: nothing here changes who eats grain or at what price, except the grain the brewer buys.
- Not in this part: private owners, hiring by choice, prices set by an owner, trade of products between towns.

## Review Focus

1. A town loses the technique, or everyone who bakes dies in an epidemic: it goes back a step, the till is swept, homes bake again. (Tasks 2, 4)
2. A home that ordered bread runs out of coin in mid-month, moves town or empties: the order ends that day, nothing is owed. (Task 3)
3. Famine with beer in the barrels: brewing has stopped, the grain in the brewery goes back to the market, not lost. (Task 5)
4. A town founded late (`charters`) starts at the step of what it knows, without workshops. (Task 2)
5. Fire on the day the oven opens, or two orders to open the same one: one workshop, one payment. (Tasks 4, 6)

## File structure

| File | Responsibility |
|---|---|
| `data/world/goods_rules.json` (new) | every number and text below (`goods.json` exists and lists goods: add flour, bread, beer there) |
| `campaign/goods.rs` (new) | step of a town, orders of homes, totals, the monthly and daily entry points |
| `campaign/goods/neighbours.rs` (new) | good hands |
| `campaign/goods/workshops.rs` (new) | opening, workers, wages, till, closing |
| `campaign/goods/beer.rs` (new) | brewing, selling, stopping |
| `campaign/{mod,people,hands,years}.rs`, `ecology/forest.rs`, `fire.rs` | the hooks |
| `replay.rs`, `replay/{format2,loading}.rs`, `rule_files.rs`, `lab.rs`, `bin/strata-report.rs` | save, fingerprint, Lab, report |
| `packages/panels/src/goods.rs` (new), `command.rs`, `sheet.rs`, `lib.rs`, `government.rs` | the chain panel |
| `packages/sim-rust/tests/goods.rs` (new) | tests |

---

### Task 1: The layer and its flag

**Files:** Modify `replay/format2.rs`, `replay.rs`, `campaign/state.rs`, `campaign/mod.rs`, `lab.rs`, `bin/strata-report.rs` (`--goods`). Test: `tests/goods.rs`.

**Produces:** `CampaignOptions::goods: bool`; `Campaign::goods_enabled(&self) -> bool`; `GOODS: u32 = 1 << 4` in the second word.

- [ ] **Step 1: Failing tests** `goods_is_off_in_the_game`; `a_save_remembers_goods` (100- and 200-year games, options and digest equal after a round trip); `goods_brings_what_it_needs`.
- [ ] **Step 2:** `cargo test --release -p strata-sim --test goods` → fails. **Step 3:** Implement. **Step 4:** with `--test save_format --test save_fixtures --test lab` → pass.
- [ ] **Step 5:** Commit "Add the goods layer, off, with its save flag".

### Task 2: The step of a town

**Files:** Create `data/world/goods_rules.json`, `campaign/goods.rs`. Modify `campaign/mod.rs` (`monthly_goods`, last of the monthly steps before `monthly_careers`), `rule_files.rs`. Test: `tests/goods.rs`.

**Produces:**
```rust
#[derive(PartialOrd, Ord)] pub enum GoodsStep { Home, GoodHand, Workshops }   // stable order
impl Campaign {
    pub fn goods_step(&self, town: usize) -> GoodsStep;
    pub fn grain_days(&self, world: &World, town: usize) -> u32;  // grain in store / a day's need of the town
}
```
- `steps` in the data: good hand needs `agriculture.rotation`; workshops need `trade.weights` and `craft.iron_tools`, and the good hand's step. Ids are checked against `technique_ids()` when the data loads.
- The step is looked at on the first of each month and kept for the month. It rises one at a time, after the town has held what it needs for 12 months in a row; it falls as soon as something is missing.
- Rising emits one event for the town (new kind `Goods`, appended last), with the discovery's event as cause. Falling emits one too.

- [ ] **Step 1: Failing tests**
```rust
#[test] fn nobody_sells_anything_at_the_start()   // seeds 1..=4: all towns Home for the first 10 years
#[test] fn a_step_never_comes_before_its_knowledge() // 4 seeds, 100 years, every month: step implies techniques()
#[test] fn a_town_at_home_lives_as_without_the_layer() // seeds 1..=4: until the first rise, coins, grain, events and digest-relevant state equal a twin with goods off
#[test] fn towns_get_there_at_different_times()   // on each seed, the first and last rise to Workshops are over 5 years apart
#[test] fn losing_the_knowledge_goes_back_a_step() // remove a technique through a test-only setter
#[test] fn unknown_techniques_in_the_data_are_refused()
```
- [ ] **Step 2–4:** fail, implement, pass. **Step 5:** Commit "Let each town reach making and selling in its own time".

### Task 3: The good hand, and homes that order

**Files:** Create `campaign/goods/neighbours.rs`. Modify `campaign/goods.rs`, `campaign/people.rs` (weekly needs), `campaign/years.rs` (free weeks). Test: `tests/goods.rs`.

**Produces:**
```rust
pub enum Order { None, Flour, Bread }
impl Campaign {
    pub fn order(&self, household: usize) -> Order;
    pub fn good_hands(&self, town: usize) -> &[usize];       // people, ascending id
    pub fn making_price(&self, town: usize, order: Order) -> u64; // coins per person and month, 1 at least
    pub fn goods_totals(&self) -> GoodsTotals;  // person-months ordered, coins paid, per town and product; workshops opened and closed; beer brewed, sold, spoiled
}
```
- **Who:** from `GoodHand` on, one per 100 residents: adults 25 to 65, not the ruler, craft rank 3 or more first, then highest craft skill, then lowest id. They stay until death, 65, moving away or the town falling to `Home`.
- **What:** bread for up to 15 people outside their home, at `making_price`, paid home to home on the first of the month. They keep working where they worked.
- **Price** at this step: a day of an average worker's wage in the town for every 10 person-months, rounded up.
- **Homes** decide on the first of each month, in rotation (`(i + month) % count`), while there is room: a home orders bread if after paying it keeps 60 days of its bread; flour if it keeps 30 and a mill
  exists (Task 4). A relative or a friend of the maker (opinion ≥ 50) goes first; whoever has them at −20 or less never orders.
- **What it gives:** each week, members aged 12 or more get energy +6 and comfort +6 with bread, energy +3 with flour. The followed life gets 2 more free weeks in a year whose birthday finds its home with bread, 1 with flour.
- One event when a good hand begins, naming them. One when they stop, with the death or the move as cause.

- [ ] **Step 1: Failing tests** `the_best_craftsperson_bakes_for_the_neighbours`; `baking_is_paid_from_home_to_home` (total and each side); `the_poor_bake_at_home_and_eat_the_same` (rations and hunger against a twin with
  ordering disabled by a test-only switch, one month); `an_order_ends_with_the_home` (empties, moves); `enemies_do_not_buy`; `an_ordered_year_has_two_more_free_weeks`; `a_good_hand_is_replaced_when_they_die`.
- [ ] **Step 2–4:** fail, implement, `--test goods --test years` → pass. **Step 5:** Commit "Let the neighbour who bakes best do it for others".

### Task 4: The town's mill and oven

**Files:** Create `campaign/goods/workshops.rs`. Modify `campaign/mod.rs` (`feed`: `workers`, `pay_workers`; `total_coins`), `campaign/hands.rs`, `ecology/forest.rs` (`monthly_forest`), `fire.rs`. Test: `tests/goods.rs`.

**Produces:**
```rust
pub enum WorkshopKind { Mill, Bakery, Brewery }
pub struct Workshop { pub kind: WorkshopKind, pub since: u32, pub till: u64, pub workers: Vec<usize>, pub closed_until: u32, pub bad_months: u8 }
impl Campaign { pub fn workshops(&self, town: usize) -> &[Workshop]; pub fn workplace(&self, person: usize) -> Option<WorkshopKind>; }
```
- **Opening,** one per town and month at most, in the order bakery, mill, brewery: step `Workshops`, 120 days of grain, and at least 60 person-months ordered or asked for last month (bakery and mill).
- **Cost** 300 coins, indexed: 200 to the town firm for the works, 100 into the till. The treasury pays what it has above its works reserve; the rest is asked in equal parts of the richest fifth of homes, never over 2 % of what one has. If it does not reach, it
  waits and nobody pays. The event names the town's good hand, who is the first worker and stops working from home.
- **Workers:** one baker for each 100 people served; one miller for each 200, or 800 while the town holds `agriculture.watermill`; without a mill the bakery grinds by hand and needs half as many again. All workshops together never take over 50 ‰
  of the town's workers. Chosen as good hands are, among those who hold no post and do not follow medicine. Looked at monthly.
- **They leave the fields:** their weight is out of `workers` and `pay_workers`; the till pays them each day what an average worker of the town got the day before, times their rank's wage. A till that cannot pay owes nothing: they are paid what there is.
- **Price:** (last month's wages) × 110 / 100 / person-months served, rounded up; the bakery's price includes the miller's. Never above the good hand's price of the same town. Paid by homes to the till on the first of the month.
- **Good hands** keep the customers the oven has no room for, and those who prefer them (friends and relatives).
- **Firewood:** `population served / 4` units a month added to the town's need. With the woods `Spent` the bakery serves half.
- **End of the month:** till over 100 indexed plus a month of wages → the rest to the treasury. Under zero margin → `bad_months + 1` and the treasury covers up to 100 indexed; three in a row, or fewer than 30 person-months, or under 60 days of
  grain → it closes: till to the treasury, workers back to the fields, one event with its cause.
- **Fire** in the town closes them for 2 months, with the fire as cause.

- [ ] **Step 1: Failing tests** `the_first_oven_opens_when_the_town_can_feed_itself`; `the_baker_leaves_the_fields_and_is_paid_by_the_till`; `coins_are_conserved_with_tills` (4 seeds, 100 years, every month);
  `a_water_mill_needs_fewer_millers`; `workshops_never_take_more_than_one_hand_in_twenty`; `the_oven_takes_the_good_hands_customers`; `a_failing_oven_closes_and_leaves_nothing_behind`; `a_hungry_town_sends_its_bakers_to_the_fields`;
  `a_fire_shuts_the_oven_for_two_months`; `ovens_burn_the_towns_woods`.
- [ ] **Step 2–4:** fail, implement, `--test goods --test hands --test ecology --test fire --test state` → pass. **Step 5:** Commit "Open the town's mill and oven when it can afford the hands".

### Task 5: Beer

**Files:** Create `campaign/goods/beer.rs`. Modify `campaign/people.rs` (`Activity::Spend`). Test: `tests/goods.rs`.

- **The brewery** opens like the others, with 180 days of grain. One brewer for each 150 adults. A week of beer for one adult takes 14 units of the town's grain, bought at the market price from the till to the firm; it is kept as beer and spoils after 28 days.
- **Brews** each week what was sold the week before plus a tenth, and stops by itself under 60 days of grain. On stopping, grain not yet brewed returns to the market, and the firm pays the till for it.
- **Buying:** whoever does `Spend` in a town with beer first buys a week of it if it costs no more than half of what they were going to spend; the coin goes to the till and the rest to the firm as today. On top of today's comfort: social +15. No beer: exactly as today.
- **Price:** grain plus wages, × 110 / 100.
- One event a year at most when brewing stops for lack of grain, with the drought or the blight as cause if there is one.

- [ ] **Step 1: Failing tests** `spending_buys_beer_first_and_the_rest_as_today`; `without_beer_spending_is_unchanged`; `brewing_stops_before_hunger`; `beer_spoils`; `every_unit_of_grain_in_the_barrel_is_accounted_for`.
- [ ] **Step 2–4:** fail, implement, `--test goods --test campaign` → pass. **Step 5:** Commit "Brew the grain a town can spare".

### Task 6: Orders of whoever rules

**Files:** Modify `campaign/goods/workshops.rs`, `campaign/mod.rs` (`Input`), `replay.rs`, `replay/loading.rs`. Test: `tests/goods.rs`.

**Produces:**
```rust
impl World {
    pub fn order_workshop(&mut self, town: usize, kind: WorkshopKind, open: bool) -> Result<(), &'static str>;
    pub fn ban_brewing(&mut self, town: usize, on: bool) -> Result<(), &'static str>;
}
impl Campaign { pub fn can_open(&self, world: &World, town: usize, kind: WorkshopKind) -> Result<u64, &'static str>; } // its cost, or why not
```
Records: first free tag `town << 3 | kind << 1 | open`; second `town << 1 | on`.
- An order to open skips the demand and the days of grain, never the step or the cost. An order to close keeps it closed for 12 months.
- A ban stops brewing at once; unrest +20 the first month and legitimacy −10; none of it under 60 days of grain. Resident rulers ban under 45 days and lift it over 120.
- Residents without a player in the seat go on as in Tasks 4 and 5.

- [ ] **Step 1: Failing tests** `an_order_cannot_skip_what_the_town_does_not_know`; `opening_twice_pays_once`; `a_ban_in_plenty_is_resented_and_in_dearth_is_not`; `orders_replay_to_the_same_world`; `bad_orders_are_refused_and_not_recorded`.
- [ ] **Step 2–4:** fail, implement, `--test goods --test orders` → pass. **Step 5:** Commit "Let a ruler open, close and forbid".

### Task 7: The chain on screen

**Files:** Create `packages/panels/src/goods.rs`. Modify `lib.rs`, `sheet.rs`, `command.rs`, `government.rs` (a button "Del campo a la mesa"), and in `apps/bevy` the panel wiring and `streets.rs`. Tests in `goods.rs`.

**Produces:** `goods::sheet(&World, town) -> Option<Sheet>`, `None` while the town is at home; `Command::{Workshop(usize, WorkshopKind, bool), BanBrewing(usize, bool)}`.
- One line per link, field to table: who works there by name, people served, price, what is left at the end of the month, and what holds it back ("falta leña", "sin molinero", "poco grano").
- Below, how many homes bake for themselves, use a good hand or buy; and the next step with what is missing for it, in words.
- At home, the button does not exist. The first good hand and the first oven are shown as a notice with the person's name.
- In the view, each open workshop turns one existing `building_workshop` or `building_mill` of the town into its own, with smoke while it works. No new model in this part.
- [ ] **Step 1: Failing tests** `there_is_no_panel_before_there_is_anything_to_show`; `the_chain_names_its_people`; `the_next_step_says_what_is_missing`; `no_technique_id_reaches_the_screen`.
- [ ] **Step 2–4:** `cargo test -p strata-panels` and `-p strata-bevy` fail, implement, pass. **Step 5:** Commit "Show the way from the field to the table".

### Task 8: In the game, measured and written down

**Files:** Modify `apps/bevy/src/{main,sim}.rs` (`--talleres`), `bin/strata-report.rs`, `docs/{PROGRESS,DESARROLLO,REPERCUSIONES}.md`, `CLAUDE.md`. Test: `apps/bevy/tests/headless.rs`.

- [ ] **Step 1:** `--talleres` starts a new game with `goods`; a loaded save keeps its own. Test `talleres_turns_on_goods`, seen to fail first.
- [ ] **Step 2:** `strata-report --goods` prints, per town: year of each step, workshops with people served and till, share of homes by order, and per 25 years the share of what homes spend beyond grain that bought a product.
- [ ] **Step 3:** Audits in parallel, 50 seeds × 100 years each: `hands` alone (two sets of seeds, for the spread) and `hands` with `goods`. Population, hunger deaths, riots, coin of the poorest tenth, wages, bread price, endings. All within
  the spread. Middle town's first workshop between years 15 and 35, none in the first ten. **If not, tune the data once; if that is not enough, show Diego.**
- [ ] **Step 4:** Time a century with and without: at most 10 % slower.
- [ ] **Step 5:** Every check in `CLAUDE.md`, with `cargo test -p strata-bevy` and the wasm check; paste the real output. Capture the panel at years 5, 15, 30 and 90 and look at them.
- [ ] **Step 6:** Write it down in the documents. Commit "Measure the first products and record them".
