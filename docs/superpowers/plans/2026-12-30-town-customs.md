# Customs: implementation plan

**Goal:** a resident who saw hunger close by begins a table laid every year; homes that think well of them pay for it, and the hungry really eat.

**Architecture:** one layer, `customs`, in `campaign/customs.rs` + `customs/{rules,begin,table,view}.rs`. A town has at most two `Custom`s, each with a
keeper, the homes that keep it and a date. What a table will be is worked out first without touching anything (`next_table`), and laid exactly so, as `will_keep` does.

**Spec:** `docs/superpowers/specs/2026-12-29-town-memory-design.md`, step 2.

## Global constraints

- Its own flag: the next free bit of the second word on main when it is built (21 today). Off means the same bytes. Needs nothing; the table of the day
  only comes with `remembrance`, the first catch only with a town that fishes. Independent of `psyche`.
- No dice. Coins go from the homes that keep it to the town's market and nowhere else; grain leaves the store. Both add up before and after.
- Opinions only through `move_opinion`. Ascending ids; no unordered collections. Numbers in `data/world/customs.json`, listed in `rule_files.rs`. Texts in Spanish.
- A home pays only from what it has above some weeks of its own bread (`purse`, never `coins`, so that a levy waiting for its answer is left out).

## Interfaces

```rust
pub enum CustomKind { FirstCatch, LastLoaves, TableOfTheDay }
pub struct Custom { pub town: usize, pub kind: CustomKind, pub founder: usize, pub keeper: usize, pub event: usize /*its beginning*/,
                    pub since: u32, pub about: Option<usize> /*the kept day*/, pub times: u32, pub missed: u32, pub last: Option<usize>,
                    pub homes: Vec<(usize /*home*/, u32 /*years joined*/)> }
pub struct Table { pub custom: Custom, pub pays: Vec<(usize, u64)>, pub eats: Vec<usize>, pub rations: u32, pub price: u64 }
impl Campaign {
  pub fn customs_enabled(&self) -> bool;
  pub fn customs(&self, town: usize) -> impl Iterator<Item = &Custom>;
  pub fn table_today(&self, town: usize) -> Option<&Table>;
  pub fn next_table(&self, world: &World, town: usize) -> Option<(Table, u32)>;   // and the days to it
}
```

## Review focus (each gets a test in the task that owns it)

1. The keeper dies, moves away or is left with no bread the evening before: the next one or no table, never a dead keeper. (Task 3)
2. A home that pays has a levy waiting for the player's answer, or would drop under its own weeks of bread: it does not pay. (Task 3)
3. No grain on sale, or nobody hungry: no coin moves, and a year when nobody needed it is not a missed one. (Task 3)
4. The day of remembrance behind a table is forgotten or taken by a worse one: the table goes to the new day of that kind, or ends. (Task 3)
5. A save made the day before a table, loaded: same digest after it. (Task 1, 3)

## Tasks

- [x] **1. The layer, off.** Option, flag, `Lab` row and `tool`, rule file, empty state, `EventKind::Custom` after the last and its matches. Tests in
  `tests/customs.rs`: `a_save_remembers_the_layer`, `off_nothing_changes`.
- [x] **2. Who begins one.** Once a month per town, from the hunger events of the last year: `may_begin(world, town, kind) -> Option<(usize, usize)>` (who,
  and the event behind it). Tests: only someone of the home of who went hungry, or who thinks well of them; never a home without bread to spare, a child
  or an unkind character; one of a kind and two a town; the first catch only by the sea; the event points at the hunger.
- [x] **3. The table.** `lay_tables` in the daily order after everybody has eaten and before `keep_days`. Tests: hungriest first; each ration at the day's
  price; coins and grain add up; more homes join a keeper who is liked; who ate thinks better of the keeper up to the limit; succession by years joined,
  then opinion, then id; three missed years end it; and the five of the review focus.
- [x] **4. The followed life.** A card to begin one and one to take one on (`MomentKind`, at the end of `ALL`), leaving either to character with tag 217.
  Tests: the same act has the same effect for both; with everything left to character the history equals one without a seat; the card tells the cost in days of bread and never the outcome.
- [x] **5. What can be asked and seen.** `view.rs`, «Memoria», chronicle (beginning, who takes it on, no table, end), `strata-report --customs`, a capture.
- [x] **6. Measure, judge, switch on.** 24 islands for a century with and without: customs begun and ended, by kind; years they last; how many rations and who
  pays (by fifth of wealth); keepers' homes hungry within the month; hunger deaths, riots, bread price; time at most +2 %. Then `GAME` and `ALL`, tests bound to
  one island, CLAUDE.md, PROGRESS, REPERCUSIONES, DESARROLLO, full checks, a fresh reader's review, push.
