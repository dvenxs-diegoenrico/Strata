# Between towns: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:executing-plans, task by task. Steps use checkboxes (`- [ ]`).

**Goal:** what one town did to another (a war, grain in a famine, a door shut, a debt never paid) stays with the people who lived it, passes to their children, and moves how the two towns regard each other.

**Architecture:** a new layer beside `remembrance` and `fame`, with its own state, data and flag. It reads what `diplomacy` and `provision` already do through small hooks where their events are told, and acts in one place: the value towards which a relation fades.

**Spec:** `docs/superpowers/specs/2026-12-29-town-memory-design.md`, "Rules for every step" and "Step 4 in detail".

## Global constraints

- Option `grudges`, second flag word, **bit 28** (27 is local fame; look at main before taking it), needs `diplomacy`; `provision` only adds more to remember. No dice. No coin or grain moves. Off: the same bytes.
- `Mind`, opinions, unrest, `psyche.json` and `Grief::blame` are not touched.
- Numbers in `data/world/grudges.json`. Texts in Spanish. A file under 400 lines.
- What is held never moves a relation past `limit`: `limit` < 300 (`war.relationAtMost` is -300), and a warm trade can still pass the 60 of a pact with a full grudge behind it. Both are asserted when the data is read.
- An island has up to twelve towns (`charters`). Towns of one district (`Campaign::district`) hold nothing against each other: they never go to war and share what they know. Everything runs over `town_count()`.
- Whoever leaves with a new town takes what they bear along: a mark names the town that did it and the one it was done to, and counts where the person lives now, so the new town is cold or warm to others from its first day.
- A town pair is ordered: what A holds towards B is not what B holds towards A.

## Review focus

- A town whose ruler has just died: the ruler's part is nothing, and nothing panics.
- Somebody who moves to the very town they hold a grudge against: it counts for neither, and eases.
- A war between towns that already hold a grudge: the worse one stays, once.
- A sale paid in full and at once, in plenty: leaves nothing.
- A town born from the very one the grudge is against: its people do not bear it for their own district.
- A debt lost years after the grain came: thanks and a grudge between the same two towns, each on its own side.

## Tasks

### 1. The layer, off

Files: create `campaign/grudges.rs`, `campaign/grudges/{rules,view}.rs`, `data/world/grudges.json`; modify `state.rs`, `lab.rs`, `replay.rs`, `replay/format2.rs`, `rule_files.rs`, `apps/bevy/src/lab/workshop.rs` (`tool`: an object **that is in the kit**), `strata-report.rs` (`--grudges`).

```rust
pub enum Deed { War, Bread, Refusal, Unpaid }            // Bread is the only good one
pub struct Mark { pub town: usize, pub towards: usize, pub deed: Deed, pub event: usize, pub day: u32, pub number: u32 }
pub struct Bears { pub event: usize, pub lived: bool, pub from: Option<usize>, pub strength: u8, pub firm: bool } // firm: never forgives
pub fn grudges_enabled(&self) -> bool;
pub(crate) fn what_is_borne(&self) -> Vec<u32>;          // for the digest, structs taken apart without `..`
```

- [ ] Tests: a save keeps the flag and an unknown bit is refused; off, an island of ten years has the same digest as before; the data refuses a `limit` of 300. Run, see them fail, build, see them pass, commit.

### 2. What leaves a mark

Files: `campaign/grudges/marks.rs`; hooks in `diplomacy.rs::fight` (peace), `provision/deals.rs` (`buy_grain` after `deliver`; the refusal; `repay_towns`). `GrainTransfer`, war and debt events are the causes: a refusal has no event today, so the mark's own event is its cause.

```rust
pub(super) fn mark_peace(&mut self, world: &World, war: &War, loser: Option<usize>, event: usize);
pub(super) fn mark_bread(&mut self, world: &World, eater: usize, giver: usize, grain: u32, event: usize);
pub(super) fn mark_refusal(&mut self, world: &World, hungry: usize, shut: usize);
pub(super) fn mark_unpaid(&mut self, world: &World, lender: usize, debtor: usize, coins: u64, event: usize);
```

- [ ] Tests, one for each line: under the floor nothing; over it, everybody of five or more in that town bears it; a worse one takes the place of the same deed between the same two; a lesser one only renews; both towns after a war, more the one that was attacked or lost; whoever lost a parent, partner, child or sibling in it bears it `firm`.

### 3. Handing on, softening, ending

File: `campaign/grudges/time.rs`, called once a year right after `tell_fames`.

```rust
pub(super) fn year_of_grudges(&mut self, world: &World);
fn softened(strength: u8, by: u8, temper: i8, firm: bool) -> u8;   // firm: unchanged
```

- [ ] Tests: a child hears it once, from whoever at home bears it most, weaker by birth temper as in `remembrance::who_hears`; what was lived does not fade with years; bread from the same town, a debt repaid and a year of pact soften it, and a wrong softens thanks; the town ends it when fewer than `heldBelow` bear it even if one is `firm`; the end is told and points at the mark.

### 4. What it moves

`diplomacy.rs::monthly_diplomacy`: `held` becomes `relation * (100 - fade) / 100 + leaning * fade / 100`.

```rust
pub fn leaning(&self, world: &World, of: usize, towards: usize) -> Leaning;  // Leaning { total: i32, people: i32, ruler: i32 }
```

- [ ] Tests: `total == people + ruler` clamped to `limit`; with nobody bearing anything the relation is the one of today, number by number; with a full grudge and no trade a relation settles at `-limit` and no war is declared for it alone; with trade a pact is signed. A war declared with a grudge behind it says so and its cause chain reaches the mark.

### 5. The page

Files: create `packages/panels/src/neighbours.rs`; modify `memory.rs`, `rule.rs` (why the town is cold or warm, with the ruler's part). `strata-report --grudges`.

- [ ] Tests: the lines name both towns, the year, how many lived it and how many were told; the reasons add up to the total; no braces and no "de el". Capture `--panel gobierno`.

### 6. Measure, switch on, write

- [ ] Twelve islands for a century with and without it, in about a minute each: marks of each deed, how many pairs have one, how many end, wars, pacts, hunger deaths, riots, time. It fails as the spec says. If it does, change the data and measure again.
- [ ] Frozen save, `GAME` and `ALL`, `CLAUDE.md`, `PROGRESS`, `REPERCUSIONES`, `DESARROLLO`. Lists of the old save format leave it out. Run the Bevy tests here too, not only the simulation's.
- [ ] A fresh reader's review, GitHub, main.
