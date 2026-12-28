# Self-knowledge on the «Mente» page: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task-by-task.

**Goal:** what the «Mente» page tells depends on how well the person knows themselves.

**Architecture:** `Campaign::mind_view` stays the truth and is what rules, Life and the report read. A new read-only step turns that
view into the page as the person would tell it. The panel shows the second one.

**Spec:** `docs/superpowers/specs/2026-12-27-psyche-design.md`, "Knowing oneself". Approved by Diego on 2026-12-28.

## Global Constraints

- Read-only: no state, no dice, no event, no change to any digest or save, with the layer on or off.
- `mind_view`, `mind_lines` and `strata-report --psyche` go on telling the truth; the report adds one line with the self-knowledge.
- Every word and weight in `data/people/psyche.json` (`self`), checked when read, errors naming the field. Spanish.
- Memories are the same for everyone. Under `view.characterFrom` the page is as today.
- A line that is not the whole truth never carries an event, and is always marked; a true line is never marked.
- Files under 400 lines; no test loosened.

## Review Focus

1. A masked line whose link or note gives the truth away: none does.
2. Two feelings that would mask as the same one: shown once, at the stronger level.
3. The dead: judged as they were when they died.
4. Everybody alike: if nearly all adults fall in one grade the rule says nothing. Measured on seeds 1, 7 and 42.
5. Flicker: a person on a boundary should not change grade every day the page is open.

### Task 9: How well someone knows themselves

**Files:** create `campaign/psyche/insight.rs`, `campaign/psyche/rules/insight.rs`, `campaign/psyche/tests/insight.rs`; modify
`psyche.rs`, `rules.rs`, `data/people/psyche.json`, `src/minds.rs`.

**Produces:** `enum Insight { Blind, Hazy, Clear }`; `Campaign::self_knowledge(&World, person) -> Option<u8>`;
`Campaign::insight(&World, person) -> Option<Insight>`;
`Campaign::mind_seen(&World, person) -> Option<MindView>` (the page as they would tell it);
`FeelingLine.masked: bool`, and `MindView.unowned: bool` (something of the character or the changes was left out).

- Self-knowledge: a base, plus or minus weight × distance from ordinary for age (up to a cap), openness, doubt, pride, plus fixed
  amounts for reading and for each past crisis, minus stress and the strongest feeling over a threshold. For the day-to-day part use the
  value rounded to steps of 16, against flicker.
- Grades by two thresholds in the data. Aim, not a test to tune one seed to: each grade holds 15 to 60 % of adults on seeds 1, 7, 42.
- Clear: the view unchanged. Hazy: feelings in `self.hard` (shame, guilt, envy, fear) and changes for the worse lose cause and event and
  say «no sabe bien por qué». Blind: a feeling in `self.masks` is shown as its mask with the mask's words; unflattering character and
  changes are left out and `unowned` is set.
- Masks (data): shame → anger, at whoever governs; guilt → anger, at fortune; fear → anger, at whoever governs; envy → anger, at
  fortune. Grief is never masked. `unflattering` (data) says which side of each disposition one would rather not own.

Tests: age, reading, doubt and a past crisis raise it and pride, stress and strong feeling lower it, one at a time; a child has little;
each grade shows what the spec says; no masked line has an event; two masks merge; memories equal in every grade; asking for a page
changes no digest and no stream; the grade shares on the three seeds (printed, and asserted only as: no grade empty, none above 80 %).

### Task 10: The page

**Files:** `packages/panels/src/mind.rs`, `apps/bevy/src/entries.rs`, their tests, docs.

- The panel shows `mind_seen`. Marked lines have a small sign and, once on the page, its meaning in the data's words («Algo no cuadra
  en lo que se cuenta»). Under the character, one quiet line for how well they know themselves («Se conoce bien», «No siempre sabe lo que
  le pasa», «Se engaña a sí mismo»), agreeing in gender.
- Captures of one person of each grade; `strata-report --juego` without the layer byte-identical; PROGRESS and CLAUDE.md.

Tests: a proud, ashamed, unread young person's page says «rabia», marks it, links nowhere and still lists the memory of the shame; a
page of someone who knows themselves has no mark; «Historial personal» is unchanged.
