# 200-Year Games Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** A game carries its own length; a 200-year game reaches and shows all seven eras; the balance is measured before the game switches.

**Architecture:** `Campaign` stores `end_day`; every rule that asks "is there time left" reads it. Layout 2 gains flag 20, which adds one header word (the last month). A long game reads an alternative era requirement from `discoveries.json`.

**Tech Stack:** Rust 1.97.1, `strata-sim`, Bevy app `strata-bevy`, serde JSON data.

**Spec:** `docs/superpowers/specs/2026-12-26-partidas-de-200-anios-design.md` (parts 1 to 3; the three new looks get their own plan).

## Global Constraints

- Every frozen save stays byte-identical and replays into its recorded digest. Never edit one.
- A save without flag 20 lasts 1 200 months. Only 1 200 and 2 400 are accepted.
- `CampaignOptions::GAME` and the Bevy game stay at 100 years until Diego has seen the 200-year audit.
- No new random stream or roll. Integers only in the sim. UI text in Spanish.
- Tools default to 100 years, and a 100-year run is unchanged.

## Review Focus

- A save forged with flag 20 and length 0, 1 200 or 4 294 967 295: refused, no panic, no overflow (Task 1).
- A 200-year save cut one word short, or with the flag cleared: refused, never read as orders (Task 1).
- A classic save loaded and advanced past year 100: stops at 1 200 as today (Task 1).
- Lengthening a game already under way: refused (Task 1).
- `--load` of a 100-year save with `--years 200`: stops at year 100 (Task 3).

### Task 1: a game knows its last month, and its save remembers it

**Files:** Modify `packages/sim-rust/src/demo_world.rs`, `campaign/{mod,trade,weather,shipping,balance}.rs`, `replay.rs`, `replay/format2.rs`; `tests/save_format.rs`. Create `campaign/length.rs`, `tests/length.rs`.

**Interfaces — Produces:**
- `demo_world::END_MONTH: u32 = 1_200` (classic, also the monthly engine), `demo_world::LONG_END_MONTH: u32 = 2_400`
- `World::end_month(&self) -> u32`
- `World::use_end_month(&mut self, month: u32) -> Result<(), &'static str>` (campaigns only, day 0 only, only the two lengths)
- `Campaign::end_day(&self) -> u32`, `Campaign::long_game(&self) -> bool`

- [x] Write `tests/length.rs`: a new game ends in month 1 200 and a long one in 2 400; `use_end_month` refuses 0, 1 201, `u32::MAX`, a started game and the monthly engine; a classic save has no flag 20 and header length 56; a long save has flag 20, one more word equal to 2 400, and restores `Verified`; forged lengths, a missing word and a cleared flag are refused; both lengths give the same `state_digest` for the first 90 years.
- [x] Run `cargo test -p strata-sim --release --test length`. Expected: does not compile.
- [x] Implement `campaign/length.rs`; replace every `END_DAY`; validate `target_tick` against the save's own length.
- [x] Unowned-bit loop in `tests/save_format.rs` becomes bits 18, 19 and 21..32.
- [x] Run `--test length --test save_format --test save_fixtures`. Expected: all pass. Commit.

### Task 2: the automation era can be lived in

**Files:** Modify `data/world/discoveries.json` (`automated-bio` gains `"longRequires": ["craft.automation", "agriculture.biotech", "medicine.t5"]`), `campaign/discoveries.rs`, `tests/length.rs`.

**Interfaces — Consumes:** `Campaign::long_game()`. **Produces:** `Era::needs(&self, long: bool) -> Option<&[Need]>`.

- [x] Test: in a 200-year game of seed 1 the `Era` events name all seven eras, automation before the horizon.
- [x] Run it. Expected: fails, automation missing.
- [x] Implement; the "Why?" cause of an era reads the same list the era used.
- [x] Run `--test length --test discoveries --test save_fixtures` and `node scripts/extract_registries.mjs`. Commit.

### Task 3: tools play 200 years, and the balance is measured

**Files:** Modify `src/audit/mod.rs`, `src/bin/{strata-audit,strata-report,strata-crisis}.rs`, `src/lab.rs`; `tests/audit.rs`. Create `docs/audit/game_map_200_years_2026-12-26.{json,txt}`.

**Interfaces — Consumes:** `World::use_end_month`. **Produces:** `audit::MAX_YEARS = 200`.

- [x] Test: `run_seed_on` with 200 years reports `months == 2_400`; with 100 it equals today's audit.
- [x] Implement: asking for more than 100 years calls `use_end_month(LONG_END_MONTH)`; `strata-report --load` stops at the save's own end.
- [x] Add one frozen save, `game_long.save`, saved in year 3 of a long game; prove the others are untouched.
- [x] 50 seeds × 200 years with `--verify-determinism`. Measure load time natively and as wasm (done in Node, not in a browser).
- [x] Update `docs/PROGRESS.md`, `docs/REPERCUSIONES.md`, `CLAUDE.md`. Full suite, clippy, fmt, wasm. Commit and push. **Stop: show Diego the audit.**

### Task 4 (only after Diego's yes): the game plays 200 years

**Files:** Modify `apps/bevy/src/sim.rs`, `packages/panels/src/{menu,tutorial}.rs`, `apps/bevy/tests/headless.rs`.

- [x] Test: a new game ends in month 2 400; a loaded classic save still ends in 1 200.
- [x] Call `use_end_month(LONG_END_MONTH)` where a new game starts. Texts: "Guía cinco pueblos durante doscientos años." and "Tu meta al cabo de 200 años".
- [x] Added on Diego's answer: loads go in steps with a progress sheet (`replay/loading.rs`, `tests/loading.rs`), before the switch.
- [x] `cargo test -p strata-bevy`; the browser version only compiled (`cargo check`), not run. Commit and push.
