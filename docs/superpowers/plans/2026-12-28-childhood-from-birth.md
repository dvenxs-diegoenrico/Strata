# Childhood from birth — Plan

**Status: waiting for Diego's approval. Nothing here is built.**

**Goal:** a followed life can begin at birth, survive or not, grow up among other children, learn, and take its first trade.

**Spec:** `docs/superpowers/specs/2026-12-27-one-world-many-seats-design.md`, part 3 of its Delivery ("From the cradle").
Psyche's design (`2026-12-27-psyche-design.md`, §7) owns what upbringing does to character.

## What is built now, and what waits

| Now | Waits for `psyche` piece 2 (not in main) |
|---|---|
| Being born; dying small and going on | Upbringing shaping temperament (Diego, 2026-12-27: Life uses psyche's, builds none) |
| Playmates: play makes and breaks friendships | The choices of ages 0-4 (cling or explore), which only act on temperament |
| Learning counts towards reading; following a parent at work counts towards a trade | How a dare or a bully marks someone for life |
| Choosing the first trade | Standing up to one's parents |
| Five surprises of childhood | |

Until then a baby's years begin on their own, as they do today, and the page says who looks after them.

## What the island says today (4 islands, 70 years, rules of the game)

- 22 to 27 of every 100 children born die before five. When one does, the family has a younger child in 19 of 100 cases, and in
  another 43 of 100 one is born within two years. The rest go on as the youngest living relative.
- A town has a birth about every month (median 1, nine in ten within 4), so waiting to be born is short.
- **No child of 5 to 12 has a friend near their age, and none has a rival.** `play` has no bond. A bully, or a friend who moves
  away, cannot come from anything real until that changes, so Task 2 comes before the surprises.
- A child aged 5 to 12 sees a parent fall ill about once in five years, and 78 of 100 have a brother or sister of 5 to 17.
- Whether a child reads is one roll at 12 from the town's schooling and the parents. Years spent on "Aprender" change nothing.
- At 16 everyone gets a trade by character. A child who followed a parent to work for years starts where everybody does.

## Constraints

- New option `childhood`, off in `GAME` and `ALL`. It needs `choices`, `careers` and `letters`. Second flag word, the next free bit
  on main when it is merged (8 if `surprises` has taken 7). Saves without it replay as before.
- `MomentKind` positions 3-7 belong to `surprises`, and tag 217 holds no more than 8 kinds: the kinds of childhood go after them,
  with a new delegation tag. Command tags start at 218.
- Rules are for every child, not for the player. Extra dice come from a new stream, `campaign.childhood`.
- No event is invented. If a surprise turns out too rare, its number goes to Diego.
- It touches `moments.rs` after `surprises`, so that branch merges first. The friendship fix of Life part 2 is about adults'
  visits and is another session's: this plan changes only children's play.

## Tasks

**1. Being born.** `World::cradles(town)`: the homes expecting a child, with parents, siblings, coin and the due date.
`World::expect(mother)`: the seat waits for that birth and passes to the newborn. If the birth never comes, the player chooses again.
The menu and the Life panel offer "Nacer", a youth or an adult. When someone followed dies under 16: a short farewell, then on as
the next child of the family born within two years; else the youngest living relative; else another newborn of the town. One
order, so it replays. *Tests:* each of the three ways on; twins; a mother who dies; save and load while waiting.

**2. Playmates.** Play is done with someone: the children of the same town within 3 years of age, siblings and known ones first.
It raises opinion between both, and sometimes ends in a fight, more often between those of low agreeableness. *Tests:* only
children; both opinions move; no adult's dice change. *Measured:* friends and rivals at 12, and whether they last to 30.

**3. Learning and following.** Weeks of learning since five move the chance of reading at 12, around a neutral middle so the
island's readers stay about the same. A new leaning from eight, "Acompañar a {padre o madre} al trabajo", for everyone: it builds a
head start in that parent's trade, kept only if they take it. *Tests:* no chance above the town's cap; nothing without a school or
a reader at home. *Measured:* readers per town, share of children who take a parent's trade, skill at 20.

**4. The first trade.** At 16, a moment: what their character suggests, a parent's trade, and one more that the town offers. Each says
what it pays at first, who would teach them and how full it is. Residents take what the rules give them today.

**5. Five surprises of childhood,** each from something that happened: a parent falls ill (care for them, or carry on), blamed for
what a sibling did (tell, keep quiet, take the blame), a dare from a playmate (accept, laugh it off), someone who bullies them (face
them, tell at home, stay away), a friend whose family leaves (say goodbye, promise to write if both can). Options move only
what exists: opinions, needs, wounds, days.

**6. Screens.** The page of the year for children, the card of birth and the farewell, "Esperando a nacer" on the status line, and
captures of all of them. The Life scenes already draw children.

**7. Measure, and stop.** 24 islands × 100 years with and without it: endings, population, readers, trades, friends. Rate of each
surprise per childhood. Three whole lives from birth, read. Diego sees it before any number is tuned or anything is switched on.

## Risks

- More friendships from childhood change who votes, helps, marries and is trusted. That is the largest effect and the reason
  Task 2 is measured alone before the rest is built.
- A game that starts as a baby can feel empty until psyche piece 2. That is why "a youth" and "an adult" stay on the menu, and an
  adult stays the default.
