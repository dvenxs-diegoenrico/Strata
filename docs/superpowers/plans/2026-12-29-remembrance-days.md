# Remembrance days: implementation plan

**Goal:** a town keeps the day of its worst calamities every year, carried by the people who lived them and told to their children, until it
becomes a feast or is forgotten.

**Architecture:** one layer, `remembrance`, in `campaign/remembrance.rs` + `remembrance/{rules,toll,day,view}.rs`. Deaths and wrecked homes feed
open *spells* per town and kind; a closed spell heavy enough becomes a `Kept` day; each person has a bounded list of what they hold.

**Spec:** `docs/superpowers/specs/2026-12-29-town-memory-design.md`, step 1.

## Global constraints

- Second flag word, bit 18. No dice, no coin, no grain. Off means the same bytes. Independent of `psyche`.
- Numbers in `data/world/remembrance.json`, listed in `rule_files.rs`. Texts in Spanish.
- New `EventKind::Remembrance`, after `Talk`. Ascending ids everywhere; no unordered collections.
- `Mind`, `remember`, `psyche_day` are not touched. Opinions only through `move_opinion`.

## Interfaces

```rust
pub enum Calamity { Hunger, Epidemic, War, Fire, Eruption, Flood }
pub struct KeptDay { pub town, pub kind, pub event: usize, pub since: u32 /*day*/, pub of_year: u32 /*0..336*/,
                     pub dead: u32, pub homes: u32, pub feast: bool, pub times: u32 }
pub struct Held { pub event: usize, pub lived: bool, pub loss: bool, pub from: Option<usize>, pub strength: u8 }
pub enum DayPart { Mourns, Attends, Hears }
impl Campaign {
  pub fn remembrance_enabled(&self) -> bool;
  pub fn days_kept(&self, town: usize) -> impl Iterator<Item = &KeptDay>;
  pub fn special_day(&self, town: usize) -> Option<&KeptDay>;          // today
  pub fn next_kept(&self, town: usize) -> Option<(&KeptDay, u32)>;      // and the days to it
  pub fn holds_of(&self, person: usize) -> &[Held];
  pub fn part_in(&self, world: &World, person: usize, day: &KeptDay) -> Option<DayPart>;
  pub fn who_remember(&self, world: &World, day: &KeptDay) -> Remembering; // { of, hold, lived }
}
```

## Review focus (each gets a test in the task that owns it)

1. A town that empties, or a holder who dies or moves away: no panic, not counted. (Task 3)
2. Two calamities on one date, and a day that falls on the spell's own closing day: held once each, first a year later. (Task 2, 3)
3. A calamity in the last months of a game, and one with nobody left alive. (Task 2)
4. A person dead in an epidemic that a famine fed: counted under one kind only. (Task 2)
5. An old save, and a new one saved the day before a kept day: same digest after loading. (Task 1, 3)

## Tasks

- [ ] **1. The layer, off.** Option, flag bit 18, `Lab` row and `tool`, rule file, empty state, event kind and its matches. Tests
  (`tests/remembrance.rs`): `a_save_remembers_the_layer`; `off_nothing_changes` (three years, digest against `NONE` of the field).
- [ ] **2. The toll.** `note_toll(world, person, cause)` from `die`; `note_homes(town, homes, event)` from the flood; `close_spells` monthly. Tests in
  the module: a spell too small leaves nothing; the worst week gives the date; one kind once per town, the heavier wins; the fourth
  enters only by weight; who lost somebody holds it firmly, a child under five does not hold it.
- [ ] **3. The day.** `keep_day` in the daily order after `scene_day` and before `turn_year`. Tests: children hear it at home from the firmest and
  keep who told them; told is weaker than lived and fades; mourners of one calamity grow closer up to the limit; feast; end; coin kept.
- [ ] **4. What can be asked and seen.** `view.rs`, «Memoria» on the town page, chronicle, `strata-report --remembrance`.
- [ ] **5. Measure, judge, switch on.** `examples` outside the repo: 24 islands with and without. Then `GAME` and `ALL`, tests bound to one island,
  CLAUDE.md, PROGRESS, REPERCUSIONES, DESARROLLO, full checks, review by a fresh reader, push.
