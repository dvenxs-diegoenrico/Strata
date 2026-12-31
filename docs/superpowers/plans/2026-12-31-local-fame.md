# Local fame: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task.

**Goal:** a town tells its children of its best master, its giver, whoever led its watch, and its good and bad rulers; the story drifts as it is handed on and can be compared with what happened.

**Architecture:** one layer, `fame`, in `campaign/fame.rs` + `fame/{rules,weigh,telling,effects,view}.rs`. Counts are kept as things happen, fames are settled once a year per
town, and children are told at home that same day. What a year will change is worked out first without touching anything, as `will_keep` does.

**Tech stack:** Rust, `strata-sim`; JSON data; panel in `strata-panels`.

**Spec:** `docs/superpowers/specs/2026-12-29-town-memory-design.md`, step 3. (This plan replaces an earlier one that was lost before it was pushed.)

## Global constraints

- Its own flag: the next free bit of the second word on main when built (25 is spoken for by `minors`, so 26 today). Off means the same bytes. It works with `psyche`,
  `customs` or `posts` off: that kind of fame is then never earned.
- No dice, no coin, no grain. Opinions only through `move_opinion`. Ascending ids; no unordered collections. Integers only.
- Numbers and texts in `data/world/fame.json` (Spanish), listed in `rule_files.rs`. Every piece of state is in `state_digest`.
- A tale names only what an event says. Never an unseen thief, never a motive. A death by one's own hand is never told as a fame, nor mentioned in one.
- Paid by events and once a year, never every week over everybody. At most +2 % of a century's time.
- Never change a test's limit; a test tied to one island leaves the layer out by name, with the reason.

## Interfaces

```rust
pub enum FameKind { Master, Giver, Watch, GoodRuler, BadRuler }          // COUNT 5, in the order of the data
pub struct Fame { pub town: usize, pub kind: FameKind, pub person: usize, pub event: usize /* its beginning */,
                  pub earned: usize /* the event behind it */, pub fact: u32, pub since: u32 }
pub struct Heard { pub event: usize, pub lived: bool, pub from: Option<usize>, pub told: u16 /* permille of the fact */, pub strength: u8 }
impl Campaign {
  pub fn fame_enabled(&self) -> bool;
  pub fn fames(&self, town: usize) -> impl Iterator<Item = &Fame>;
  pub fn fame_told(&self, person: usize) -> impl Iterator<Item = &Heard>;
  pub fn fame_of(&self, person: usize) -> Option<&Fame>;
  pub fn fame_said(&self, world: &World, fame: &Fame) -> FameSaid;        // figure most say, how many tell it, how many knew them
  pub fn fame_totals(&self) -> FameTotals;                                // begun, passed on and forgotten by kind; told
}
```

## Review focus (each gets a test in the task that owns it)

1. The famous person dies, moves to another town or loses their post: the tale stays with the town that tells it and does not go on growing. (Task 2)
2. A ruler deposed and seated again: the time in the seat is added up once, with no hunger death counted twice. (Task 2)
3. A child with no family at home, or in a home where nobody holds it: hears nothing, and may hear it another year. (Task 3)
4. A long chain of tellers: the number stays between half and three times the fact and never overflows. (Task 3)
5. A save made the day before the yearly telling, loaded: same digest after it. (Tasks 1 and 3)

## Tasks

- [x] **1. The layer, off.** Option `fame`, its flag, `lab.rs` row and `workshop.rs` tool, rule file, empty state in the digest, `EventKind::Fame` after the last kind, with its matches in
  panels and view. Tests in `tests/fame.rs`: `a_save_remembers_the_layer`, `off_nothing_changes` (same digest and bytes over two years).
- [x] **2. Who earns one** (`weigh.rs`). Counts by person: years at the top ranks of a trade, thieves stopped while they led the watch, hunger deaths and years while they ruled, people
  fed at their tables. `earns(world, town, kind) -> Option<(usize, u32, usize)>` (who, the fact, the event behind it). Settled on the first day of each year; a challenger needs `passes`
  per mille of the fact. Tests: each kind from a made-up town; the floor; a tie goes to whoever has it, then to the lower id; an unseen theft counts for nobody; review focus 1 and 2.
- [x] **3. The telling** (`telling.rs`). Who knew it, who hears it, from whom, with which figure: `hand_on(told, status, opinion, kind) -> u16`. Fading and the end. Tests: heard
  once and at home; the proud and the fond make it bigger; whoever dislikes them the opposite; the fact never moves; over two hundred tellings it stays inside the limits; review focus 3, 4 and 5.
- [x] **4. What it does** (`effects.rs`). Opinion of whoever lives, up to a limit; the pull of a master's trade on a first trade, with room only. Tests: nothing past the limit; no pull with the trade
  full; the followed life gets the same pull, and its card says where it comes from; with nobody followed or all left to character the history is the same.
- [x] **5. What is seen.** `view.rs`, «Memoria» (what is told beside what happened), chronicle, `strata-report --fame`. Tests: no text with braces; every number shown is
  the fact or a figure somebody holds; the island's chronicle tells beginnings, changes and ends only.
- [x] **6. Measure, judge, switch on.** 24 islands for a century with and without: fames by kind, years they last, times they pass on, figure over fact, first trades by ladder, hunger deaths, riots,
  protests, time. Judged by the design's "it fails" list. Then `GAME` and `ALL`, tests tied to one island, CLAUDE.md, PROGRESS, REPERCUSIONES, a frozen save, a fresh reader's review,
  GitHub green, main.
