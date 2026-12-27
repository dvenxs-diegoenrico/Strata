# Prompts for new sessions

Paste one per session. Order: 1, then 2, 3, 4 and 5 one after another (each builds on the last, and all touch the same files).
The design prompts (A to F) only write documents, so they can run at any time, also in parallel.

## Building step 1: Life

**1. The adult year**
> Build `docs/superpowers/plans/2026-12-27-shared-decisions-and-the-adult-year.md`, from the branch
> `claude/trusting-thompson-k0l9aw` unless it is already in main. Read its spec first. Follow the plan task by task, tests first. Merge
> main before you start and before you push. If the numbers of task 8 look bad, stop and show me before changing rules. When it is
> done, show me captures of the birthday page and a moment, and tell me how to play it.

**2 to 5. The other parts** (replace the part)
> Read `docs/superpowers/specs/2026-12-27-one-world-many-seats-design.md` and the earlier plans in `docs/superpowers/plans/`. Write the plan
> for part **2, people: conversations and remembered reasons** of its "Delivery", show it to me in plain words, and build it once I approve.

Part 3 is childhood from birth. Part 4 is work, ambitions and the other six surprises. Part 5 is the Life screen, balance, and
switching it on for new games.

## Designing the later steps

Start each with: *Read `docs/superpowers/specs/2026-12-27-one-world-many-seats-design.md`, above all "Realistic, not a wish list" and the
step you are given. Look at what the island already has. Talk it through with me, then write its design. Do not build anything yet.* Then add:

- **A. Govern:** Design step 2: following a ruler, sharing out the town's hands, the court and nepotism, corruption, and the monthly audience.
- **B. Companies:** Design the first piece of step 3: private businesses that a family owns, from a workshop to a corporation. Build on the credit layer (`campaign/credit.rs`, off in the game).
- **C. Crime families:** Design the second piece of step 3: smuggling, protection, bought guards, and the law's answer.
- **D. Empires:** Design the third piece of step 3: a house ruling several towns by marriage, debt or war, and how it falls.
- **E. Watch:** Design step 4: finding the most interesting people alive, and taking one decision of theirs.
- **F. The Lab:** Design step 5: shaping biology, minds, beliefs, growth and the world on several islands, and religion that spreads. Build on
  `strata/laboratorio`, and check with me whether that session is still working.
