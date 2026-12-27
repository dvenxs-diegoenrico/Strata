# Property part 1: fields and houses — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** every field and house has an owner; people work, let, buy, sell, inherit and lose them.

**Architecture:** one rule layer, `holdings`, off by default. A `Holding` is a record with owners, place, condition, users and history. Fields weigh their workers' part of
the day's wages and send a part to the owner; houses charge rent and decide who has a roof. Residents and the player use the same functions. A sheet and a map view show them.

**Tech Stack:** Rust (pinned toolchain), serde_json data, `packages/panels`, Bevy 0.20.

**Spec:** `docs/superpowers/specs/2026-12-27-property-design.md`; this is part 1 of its "Delivery".

## Global Constraints

- All of `CLAUDE.md`: old saves identical, coin conserved, named streams, no unordered iteration, floats only `+ - * /` and `sqrt`, content in `data/`, files under 400
  lines, Spanish UI, no `unwrap` on player input.
- Option `holdings`, second flag word, **bit 3** (0 `psyche`, 1 `hands`, 2 `posts`); check `replay/format2.rs` on main. Turns on `hands`, `building` and `ecology`.
- Command tags: the next four free on main (Govern part 1 ends at 216).
- **Off** in `CampaignOptions::GAME` and `ALL`.
- One dice stream, `campaign.holdings`, used only to seat the founders.
- No holding is ever without an owner. Owners' parts always add up to 1 000.
- Code may not assume that an owner is a person: match on `Owner` everywhere.
- Not in this part: claiming, fencing and taking (part 2), wills, deeds, loans and laws (part 3), workshops, boats and practices (part 4). Everything here is custom.

## Review Focus

1. A founding town with fewer plots than families: the last families get none and work as day labourers, without a panic. (Task 1)
2. An owner dies without heirs, or a co-owner does: the part goes to the town or is shared as the coin is; never lost. (Task 4)
3. A tenant's household merges, moves town or empties: the tenancy ends that day, and the field is free. (Tasks 2, 3)
4. A sale where the buyer spends the coin the same day, or buys their own: refused, nothing moves. (Task 4)
5. A fire destroys a let house: the tenants lose their roof, the owner the house, and the same ruin is seen in the view. (Task 3)

## File structure

| File | Responsibility |
|---|---|
| `data/world/holdings.json` (new) | every number and text |
| `campaign/holdings.rs` (new) | the records, owners, history, queries, founding |
| `campaign/holdings/fields.rs` (new) | who works which field, land weight, the owner's part, condition |
| `campaign/holdings/homes.rs` (new) | roofs, rent, arrears, putting out, building |
| `campaign/holdings/trade.rs` (new) | price, sale, inheritance |
| `campaign/holdings/choices.rs` (new) | what residents decide |
| `campaign/{mod,people,scene,building,state,unrest,council,migration,hamlets,charters}.rs`, `wealth.rs` | the hooks |
| `replay.rs`, `replay/{format2,loading}.rs`, `rule_files.rs`, `lab.rs`, `bin/strata-report.rs` | save, Lab, report |
| `packages/panels/src/holding.rs` (new), `lib.rs`, `sheet.rs`, `command.rs`, `inspector.rs` | the sheets |
| `apps/bevy/src/deeds.rs` (new), `main.rs`, `sim.rs`, `panels.rs` | clicking, map by owner, `--propiedad` |
| `packages/sim-rust/tests/holdings.rs`, `tests/holdings_life.rs` (new) | tests |

---

### Task 1: The holding, and who starts with what

**Files:** Create `data/world/holdings.json`, `campaign/holdings.rs`. Modify `campaign/{mod,state}.rs`, `replay.rs`, `replay/format2.rs`, `rule_files.rs`, `lab.rs`,
`bin/strata-report.rs` (`--holdings`). Test: `tests/holdings.rs`.

**Produces:**
```rust
pub enum HoldingKind { Field, House }                 // stable order; more kinds are added at the end
pub enum Owner { Person(usize), Town(usize), Common } // Common only for fields
pub struct Part { pub owner: Owner, pub permille: u16 }
pub struct Holding {
    pub kind: HoldingKind, pub town: usize, pub tile: usize, pub place: u8, // place: 0 the town, n its nth hamlet
    pub parts: Vec<Part>,        // 1 to 4, largest first; the first decides
    pub condition: u16,          // permille
    pub rent_permille: u16,      // fields; houses use `rent`
    pub rent: u64,               // houses, coins a month
    pub earned: [u32; 12],       // the owner's gross, by month
    pub history: Vec<usize>,     // event ids, 12 at most, the first always kept
}
impl Campaign {
    pub fn holdings(&self) -> &[Holding];
    pub fn holdings_of(&self, person: usize) -> Vec<usize>;
    pub fn holding_value(&self, person: usize) -> u64; // their parts at today's price (0 until Task 4)
}
```
New event kind `Holding`, after the last one on main.

- **Fields:** two plots for every land tile of a town with food over 0, in tile order, `Common` at first.
- **Founding:** in each town, take the plots nearest the centre, one and a half for each founding household, and shuffle them with `campaign.holdings`. Each household draws one: that
  is the land it stands on. It belongs by halves to the couple, or whole to a lone adult. Its worth is only what `terrain` says of the tile: nothing is evened out.
- **Houses:** one per founding household, owned the same way.
- The first line of each field's history names the family and says what the ground is like (four bands of food in the data).

- [ ] **Step 1: Failing tests**
```rust
#[test] fn it_is_off_in_the_game_and_leaves_no_trace()       // GAME save bytes and digest as before
#[test] fn every_founding_family_has_a_house_and_the_plot_it_stands_on()
#[test] fn the_start_is_as_unequal_as_the_ground()           // seed 1: mean plot food of town 3 is over 60, of town 4 is under 5; seed 6 town 4: some 0-20 and some over 20 in one town
#[test] fn a_town_short_of_plots_leaves_the_last_families_without()   // a terrain with 20 arable tiles
#[test] fn parts_always_add_up()
#[test] fn the_founding_dice_touch_no_other_stream()
#[test] fn a_save_with_holdings_replays_to_the_same_world()
```
- [ ] **Step 2:** `cargo test --release -p strata-sim --test holdings` → fails. **Step 3:** implement. **Step 4:** add `--test save_format --test save_fixtures --test lab` → pass.
- [ ] **Step 5:** Commit "Give every founding family its house and the ground it stands on".

### Task 2: Working the land

**Files:** Create `campaign/holdings/fields.rs`. Modify `campaign/mod.rs` (`feed`), `campaign/hands.rs` (`area_of`, `soil`). Test: `tests/holdings.rs`.

**Produces:** `Campaign::{field_of(person) -> Option<usize>, workers_of(holding) -> Vec<usize>, land_weight(person) -> u32}`; `Standing { Own, Tenant, Common, Labourer }`;
`Campaign::standing_of(person) -> Option<Standing>`.

**Weights** (permille; they multiply a field worker's `pay_workers` share, never the pool or `workers`):
```text
day labourer                750
on a field                  750 + 6 * food * condition / 1000        rock 1 → 756, poor 24 → 894, good 71 → 1176
other areas and trades      1000
```
Of a tenant's wage, `rent_permille` (250 by custom) goes to the owners by their parts, in the same daily payment; `credit_earned` sees what is left. Town fields pay the treasury.

**Who works where** (first of the month, ids ascending within each step; three workers a field):
1. Those already on a field stay while the household owns it, rents it or it is common, and they still work and live in that town.
2. Members of the owner's household take their own free places.
3. The rest choose the free place that leaves them most: a let field after its rent, or common land. If none beats 750, they stay day labourers. So nobody rents rock.
4. If Govern's hands leave fewer field workers than that, labourers leave first, then the newest on common land, then tenants.
`area_of` counts these people in the fields first.

**Condition:** each month a worked field loses 2 for each worker, one more if let and three more if common; it gains 6, plus 4 more if the owner's household works it, and 8 when nobody does.
Between 400 and 1 000. The owner's household pays `fieldUpkeep` (data, indexed) a month to the town firm; unpaid, the field gains nothing that month.
The town's harvest is multiplied by the average condition of worked fields, by workers, over 1 000 (starting condition). With `holdings` on, this replaces the `soil` of hands; hands over the default add
their monthly loss to every worked field.

- [ ] **Step 1: Failing tests** `the_pool_is_the_same_and_only_its_split_changes`; `good_ground_pays_better`; `an_owner_gets_a_quarter_and_coin_is_conserved`; `nobody_rents_rock`;
  `a_tenant_stays_for_years`; `common_land_tires_first`; `the_first_month_harvests_as_without_the_layer`; `an_absent_owner_is_paid_from_the_field's_town`;
  `moving_hands_away_sends_labourers_first`.
- [ ] **Step 2–4:** fail, implement, `--test holdings --test hands --test ecology --test diet` → pass. **Step 5:** Commit "Let the ground and its owner decide what a day in the fields pays".

### Task 3: Roofs

**Files:** Create `campaign/holdings/homes.rs`. Modify `campaign/{scene,building,people,hamlets,charters,migration}.rs`. Test: `tests/holdings_life.rs`.

**Produces:** `Roof { Own(usize), Rented(usize), Lodging(usize), Rough }` (holding, or the household lodging them); `Campaign::roof(household) -> Roof`; `Campaign::owed(household) -> u64`;
`Dwelling::holding: Option<u32>`, set only with the layer on, so the view and the record are the same house.

- With the layer on, `weekly_houses` no longer starts, repairs or abandons houses to match households. It keeps the works, disasters and ruins it draws; each change of a `Dwelling` updates its holding.
- **A household without a roof** (new couple, newcomers, burnt out, put out) tries weekly, in this order: a house of its own that is empty; to let, if a month's rent is under a
  quarter of what the household earned last month; to buy; to build, with `building`'s cost and down payment; to lodge with the household of a parent, child or sibling in town, two households a house at most; an empty house of the
  town, free; rough.
- **Rough:** `comfort` −15 a week, health risk +20 % in autumn and winter, first in line to migrate. **Lodging:** `comfort` −4 for both.
- **Rent:** by custom, a fifteenth of the median household's month; paid on the first, from the household to the owners. What is missing is `owed`.
- **After three months owed** the owner decides once a month: wait, forgive or put out. Residents: forgive if tenant is kin or `fairness` is over 65; put out if `wealth` is over 65 or they are in need; never in the first
  winter month by an owner with faith over 60. Being put out: opinion −40 of the owner by each adult, event with the unpaid months as cause; in winter, their friends −10.
- **Empty houses** lose 10 of condition a month and are ruins at 200. Upkeep is `houseUpkeep`, by the owner.
- **Who builds to let:** an owner with coin over the cost and a year of bread, when the town has more households without a roof than empty houses.

- [ ] **Step 1: Failing tests** `every_household_has_exactly_one_roof` (30 years, 4 seeds, checked monthly); `a_couple_that_cannot_pay_lodges`; `rent_moves_coin_and_makes_none`; `three_months_owed_ask_the_owner`;
  `being_put_out_is_remembered_and_has_a_cause`; `a_fire_leaves_tenants_without_roof_and_owner_without_house`; `the_view_and_the_record_agree`; `without_the_layer_houses_are_as_before`.
- [ ] **Step 2–4:** fail, implement, `--test holdings_life --test hamlets --test scene --test charters` → pass. **Step 5:** Commit "Make a roof something one owns, rents or lacks".

### Task 4: Price, sale, death and wealth

**Files:** Create `campaign/holdings/trade.rs`. Modify `campaign/people.rs` (death, `move_home`), `state.rs` (levies), `unrest.rs` (gap, riots), `council.rs` (owners), `wealth.rs`, `replay.rs`,
`replay/loading.rs`. Test: `tests/holdings.rs`, `tests/holdings_life.rs`.

**Produces:**
```rust
impl Campaign { pub fn price(&self, holding: usize) -> u64; pub fn wealth_of_home(&self, home: usize) -> u64; pub fn buyers(&self, world: &World, holding: usize) -> Vec<(usize, u64)>; } // 5 at most
impl World {
    pub fn sell_holding(&mut self, holding: usize, buyer: usize) -> Result<(), &'static str>;
    pub fn buy_holding(&mut self, holding: usize, buyer: usize) -> Result<(), &'static str>;
    pub fn set_rent(&mut self, holding: usize, rent: u16) -> Result<(), &'static str>;   // fields 100 to 500 permille; houses, permille of the custom
    pub fn answer_arrears(&mut self, holding: usize, answer: Arrears) -> Result<(), &'static str>; // Wait, Forgive, PutOut
}
```
- **Price:** eight years of what the owner's part gave, or for one's own use what custom would give, × condition, then between half and double by buyers against sellers in the last year. Never under 1.
  Scale it in the data so that at founding a plot of median ground costs about half of the median household's coin.
- **A sale** needs an owner who agrees, a buyer over 16 whose household keeps 30 days of bread after paying. Coin goes to the owners' households by parts, and the buyer's couple owns by halves.
  Players propose; residents agree if the price is at least theirs, need it less than the coin, and their opinion of the buyer is over −30.
- **Death:** each part follows the split of the coin: a third to the partner, the rest among living children, or all to whichever exists, else the town. Over four owners, the smallest parts
  are bought out at price by the largest if they can pay, or else go to them as a debt `owed` between households. A field whose heirs live elsewhere is let.
- **Marriage and moving out** move no holdings. **Children** own; the household's oldest adult decides.
- **Estate levy** counts holdings: what the coin cannot pay is owed to the treasury; after two years the town takes the cheapest holding that covers it and returns the rest in coin if it has it.
- **Wealth** = coin + holdings at price, for the wealth levy, unrest's gap, riot loot thresholds (coin is what is taken), the council's owners and `wealth.rs`. Without the layer the same functions
  return coin alone.
- **Riots** also put a tenth of the town's hardest let holdings back to custom rent, those who put people out that year first.

- [ ] **Step 1: Failing tests** `price_follows_ground_and_condition`; `a_sale_moves_coin_and_owner_once`; `bad_sales_are_refused_and_not_recorded` (own, dead, child, broke, not the owner);
  `heirs_get_parts_like_coin`; `no_heirs_no_orphan_holding`; `an_unpaid_levy_ends_in_a_seizure`; `a_landlord_without_coin_counts_as_rich`; `orders_replay_to_the_same_world`;
  `ten_thousand_random_turns_lose_nothing` (sales, deaths, weddings, moves, fires: coin total constant, every holding owned, parts 1 000).
- [ ] **Step 2–4:** fail, implement, `--test holdings --test holdings_life --test state --test unrest --test council` → pass. **Step 5:** Commit "Let holdings be sold, inherited and counted as wealth".

### Task 5: Residents decide

**Files:** Create `campaign/holdings/choices.rs`. Modify `campaign/mod.rs` (monthly step, after `families`). Test: `tests/holdings_life.rs`.

Each household gets one look a quarter, in the month `household % 3`, none for the household of the followed person when `choices` is on (they get a moment instead: an offer, arrears, a chance to buy).
1. **Need:** under 15 days of bread and no wage that covers it → sell: a house to let first, then a field to let, then its own field, then its own house. Asks 100 %, and 15 % less for each month still unsold, to 40 %.
2. **Old age:** over 65 with no heir in the house → sells what it does not use.
3. **Plenty:** coin over a year of bread and the price → buys the holding on sale that pays best for its price; a high `status` value raises what it will pay by up to 20 %. Kin first at equal terms.
4. **Rent:** a new tenant pays custom; owners with a `wealth` value over 60 add 20 permille a year while the tenant still beats day labour; those with `fairness` over 65 never do.

- [ ] **Step 1: Failing tests** `a_hungry_family_sells_and_eats`; `a_dear_year_moves_land_to_those_with_coin`; `a_followed_household_is_asked_not_decided_for`; `greedy_owners_ask_more_and_fair_ones_do_not`;
  `no_dice_are_rolled`.
- [ ] **Step 2–4:** fail, implement, pass. **Step 5:** Commit "Let residents buy, sell and set rents by need and temper".

### Task 6: Seeing it and using it

**Files:** Create `packages/panels/src/holding.rs`, `apps/bevy/src/deeds.rs`. Modify the panel and app files above. Tests in `holding.rs` and `apps/bevy/tests/headless.rs`.

**Produces:** `holding::sheet(&World, holding) -> Sheet`, `holding::estate(&World, person) -> Sheet`; `Command::{Sell, Buy, Rent, Arrears}` with the arguments of Task 4; `deeds::MapBy::Owner`.

- The two sheets of the spec's "The experience", without the wills button and co-owner lines, which arrive later. Buttons only on what the followed person owns, or may buy.
- A click on a house opens it; a click on the ground near a town opens the plot there. A person's sheet lists what is theirs, in one line, and opens the estate.
- `M` cycles a map view: off, by owner (yours, town, common, others). It tints the ground through `chunks.rs`'s repaint; it builds no new meshes. If `M` is taken, use the next free key and say so in the guide.
- [ ] **Step 1: Failing tests** `the_sheet_says_who_works_it_and_what_it_leaves`; `others_property_has_no_owner_buttons`; `the_history_reads_in_order`; `without_the_layer_nothing_is_added`;
  headless: `the_map_by_owner_adds_no_meshes`.
- [ ] **Step 2–4:** `cargo test -p strata-panels`, `cargo test -p strata-bevy` fail, implement, pass. **Step 5:** Commit "Show whose everything is".

### Task 7: Measured and written down

**Files:** Modify `apps/bevy/src/{main,sim}.rs` (`--propiedad`), `bin/strata-report.rs`, `docs/PROGRESS.md`, `CLAUDE.md`, `docs/DESARROLLO.md`, `docs/REPERCUSIONES.md`.

- [ ] **Step 1:** `strata-report --holdings` prints per town: holdings by kind and owner (private, town, common), tenants, roofs by type, sales, evictions, the largest estate and its history; and for the island, at
  years 50, 75 and 100, the share of the richest tenth who, or whose parent, was in it 25 years before, and the share whose parents were in the poorer half.
- [ ] **Step 2:** Audits in parallel, 50 seeds × 100 years: `hands` alone, and with `holdings`. Put side by side population, hunger deaths, deaths by cold and sickness, riots, wealth spread, the two shares above, and results by town ground
  (rock, poor, good).
- [ ] **Step 3:** Compare with the spec's Checks 3 and 4: 35 to 55 % kept, at least 20 % risen, hunger and riots within the spread of two sets of 50. **Tune the data once. If it is still outside, stop and show Diego both numbers.**
  A town on rock must not empty more often than without the layer.
- [ ] **Step 4:** Time a century with and without: at most 10 % slower.
- [ ] **Step 5:** Every check in `CLAUDE.md`, with `cargo test -p strata-bevy` and the wasm check; paste the real output. Captures of both sheets and the map; look at them.
- [ ] **Step 6:** Write it down in the four documents. Commit "Measure property and record it".
