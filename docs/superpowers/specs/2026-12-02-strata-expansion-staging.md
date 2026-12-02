# Strata Expansion: audit and staged plan (prepared for later)

Status: PROPOSAL, awaiting approval (CLAUDE.md: plan first, one milestone per branch, do not start the next milestone's work).
Goal stated by the owner: **a playable demo**, without breaking the existing plans. Anything that would interfere with Milestone 5 is
prepared here and built later.

## 1. Audit (read-only, 2026-12-02)

Branches on `origin`:

| Branch                                  | What it holds                                                                                                                                                                                                                                                                                                                                          |
| --------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `claude/eager-bell-i2dk8m`              | simulation line: `packages/sim`, `packages/cli`, `tests/`, `data/{economy,world,people}`, docs. Milestones 1 to 4 done, Milestone 5 in progress. **No art tools.**                                                                                                                                                                                     |
| `hd2d-viewer`                           | art line (latest): `tools/art-pipeline/*.py`, `tools/viewer-3d/` (three.js HD-2D viewer, tasks t1 to t8), `data/art/` (palette, recipes, layers), `assets/` (420 raw, 18 packed, empty `assets/hand_refined/.gitkeep`), `tests/art/test_pipeline.py`, `tools/viewer-3d/check/smoke.cjs`, `docs/ART_BIBLE.md` with a new section 21 (viewer contracts). |
| `claude/practical-lovelace-hmpmwu`      | the same art line one step behind `hd2d-viewer`.                                                                                                                                                                                                                                                                                                       |
| `claude/charming-faraday-veuh9l`        | a **parallel Milestone 5 build**: it has merged our commits (tasks 1 to 7) and added `tests/lineage` acceptance scaffolding. Not touched here; ownership unclear (see section 6).                                                                                                                                                                      |
| `claude/amazing-hypatia-vo2jxx`, `main` | only the original design document.                                                                                                                                                                                                                                                                                                                     |

Discrepancies and risks found:

1. The names in the request (`ART_PIPELINE_HANDOFF.md`, `tools/art-pipeline`, `tools/viewer-3d`, `data/art`, `assets/hand_refined`, `test_pipeline.py`, `smoke.cjs`) **do not exist on the sim branch**; they exist only on `hd2d-viewer`. `ART_PIPELINE_HANDOFF.md` exists on neither (the hand-off is section 21 of `docs/ART_BIBLE.md` on `hd2d-viewer`).
2. `docs/ART_BIBLE.md` differs between the two lines only by that appended section 21 (+69 lines), so merging is clean.
3. The art direction in the request (3D elevation, 2D effects, 8-bit accents, painted textures, 45-degree diorama) matches what `hd2d-viewer` already implements (HD-2D, palette-locked, 45/38 degree lattice). It conflicts only with the older wording in section 02 of the bible (isometric pixel art), which section 21 supersedes in practice.
4. Counts disagree across documents: the request asks for **70 careers (10 per era, 7 eras)**; `docs/DESIGN.md` section 10 specifies **42 tracks in 8 families**; the art bible has **8 visual era stages**; Milestone 6 is scoped to **3 tracks**.
5. `docs/DESIGN.md` section 9.4 says eras are emergent labels, not gates. The request wants advancement-driven transitions with crisis friction. These are compatible if the era is a **computed state** (a resource derived from metrics and breakthroughs) rather than a calendar gate.
6. Determinism guards that must stay green: `tests/determinism/{determinism,replay,rngIndependence}.test.ts`, `tests/purity`, the golden tests (`m3` `4119cfb4841231d5`, `m4` `e53611a2990eacbd`), and on the art line `tests/art/test_pipeline.py` and `tools/viewer-3d/check/smoke.cjs`.

## 2. Where each part of the request goes

| Request item                                                   | Home                                                                                               | Prepared now (docs only)                               | Built when                                                                                     |
| -------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- | ------------------------------------------------------ | ---------------------------------------------------------------------------------------------- |
| 1 Repo consolidation and guardrails                            | this audit                                                                                         | section 1 above                                        | merge `hd2d-viewer` into the main line when the demo bridge starts (section 3, step D)         |
| 2 Seven eras, advancement-driven                               | new `era` resource in sim, fed by economy, lifecycle, mind, world metrics; transitions emit events | rules below                                            | after Milestone 6 (needs careers and technology tiers); the Milestone 5 `techTier` is the seed |
| 3 70 careers                                                   | Milestone 6 data schema (`data/careers/*.json`, Zod first)                                         | schema fields listed below so 70 careers are data-only | 3 tracks in Milestone 6; the rest as data without code                                         |
| 4 Political layer                                              | Milestone 9 (household and lineage already exist from Milestone 5)                                 | kinship, estates and opinions are the base tier        | Milestone 9                                                                                    |
| 5 Discoveries, breakthroughs, achievements, modifiers, endings | Milestone 10 (event graph) and Milestone 11 (modifiers = mutators)                                 | naming and data shape below                            | Milestones 10 and 11                                                                           |
| 6 Art pipeline and viewer upgrades                             | `hd2d-viewer` line (separately owned)                                                              | contracts already in bible section 21                  | continues on its own branch; merged at step D                                                  |

### Schema fields to reserve (so later work is data, not rework)

- **Careers (Milestone 6):** `id`, `era` (1 to 7), `family`, `tiers[]` (ladder, `career-ladder` compatible), `gates`, `effects` on economy
  (goods, wages, production), lifecycle (genes, hazards, medicine, kinship, estates), mind (needs, opinions), and `costs[]`
  (burnout, hazard, illness, social backlash, estate strain, obsolescence, meaning shift), each cost with a rate or hazard.
- **Eras:** `era` resource (index 1 to 7 plus per-town offset), `thresholds` as data over named metrics, `friction` computed from
  stability and crisis, events `era.advance`, `era.crisis`; surfaces as a decision card and a chronicle line.
- **Laws:** `id`, `effects`, `frictions[]` (evasion, unrest, price distortion, health or stability trade-offs).
- **Discoveries, breakthroughs, achievements:** three data files with `id`, `trigger` (a query over events and metrics), `unlocks`.
- **Modifiers and endings:** modifiers are mutators (Milestone 11); endings are data rules over seed, laws, era and metrics.

## 3. Staged plan toward a playable demo

A. **Finish Milestone 5** exactly as planned (tasks 9 to 18). No change.
B. **Milestone 6, Careers v1** (3 tracks). Its design doc includes the reserved fields above and the first six professions.
C. **Era v1** (small): a computed `era` state with the transition events, using Milestone 5's `techTier`, careers and economy metrics.
D. **Demo bridge** (the shortest path to something playable): `packages/cli` gains a view-export (map, towns, people, selected
person's ledger, chronicle) in the format `tools/viewer-3d` already reads (`assets/packed/island_layout.json` style); merge
`hd2d-viewer` at this point; the viewer shows real simulation state with a minimal decision card. This replaces the idea of
building a separate client from scratch for the demo.
E. **Milestone 7, Playable slice** hardens D (person panel, decision cards, one full life).
F. Politics, discoveries and achievements, modifiers and endings follow Milestones 9 to 11; art upgrades continue in parallel on the art line.

## 4. Guardrails for every phase

New RNG streams are named and independent; no change to snapshot or pipeline signatures of existing worlds (new worlds get their own
definition, as `life` and `lineage` do); goldens untouched; data validated by Zod before use; art assets go through
`assets/hand_refined/` first, then generated fallback, tested in `test_pipeline.py`.

## 5. What was NOT done

No code changed, no branches merged, no art tools copied. The request's section 6 (hand-refined overrides, texture layers, FX) lives
on the art branch and is its owner's work stream.

## 6. Decisions (owner, 2026-12-02)

1. `claude/charming-faraday-veuh9l` is the owner's own branch (a deliberate parallel build that merges from this line). This line keeps going as planned and never pushes to it. Which line is canonical for Milestone 5 was not stated and does not block anything: the other branch already pulls our commits, so nothing is duplicated on our side. (Open, low priority.)
2. The 70 careers sit **inside** the 42-track families (10 era-specific careers per era), they do not replace the tracks. Settled.
3. The art bible's 8th visual stage maps into "Strata Horizon" (era 7). Settled.
4. The goal is **a playable demo**; step D (view-export plus merging `hd2d-viewer`) is the route to it. Settled. Consequence: after Milestone 5 the demo bridge is prioritised ahead of the long tail of the expansion (politics, discoveries, modifiers), and Milestone 6 stays as small as its design allows (3 tracks, reserved fields).

## 7. Consolidation done early (2026-12-02, at the owner's request)

All branches were merged into one line, `claude/amazing-gates-wh8qjj`, ahead of step D:

- `claude/charming-faraday-veuh9l` (Milestone 5 tasks 1 to 15 and 17, `tests/lineage`) plus the two later commits of
  `claude/eager-bell-i2dk8m` (small-town practitioner minimum, 30-minute playable-slice target). The two lines had
  already converged; the merge was clean.
- `hd2d-viewer` (which contains `claude/practical-lovelace-hmpmwu`). Only `docs/ART_BIBLE.md` (art line is a superset:
  section 21) and `.gitignore` (union) conflicted. `main` and `claude/amazing-hypatia-vo2jxx` hold only the original
  design document, already present as `docs/DESIGN.md`.

Section 1's statement that `ART_PIPELINE_HANDOFF.md` exists on neither line was wrong: it is at the root of the art line
and is now at the root of the consolidated branch. Step D is still the next art/sim integration step: the code is in one
place, but the sim and the viewer are not wired together yet.
