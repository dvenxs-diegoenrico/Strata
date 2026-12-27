# The inner life (layer `psyche`)

Status: **direction agreed with Diego on 2026-12-27; this expanded text waits for his approval.** Nothing is built.

## Intent

Diego, 2026-12-27: "a deep and complex psychology system (ambition, love, doubt, religion, self esteem, discipline, etc.)
for each of the NPCs inside the game that works in correlation with the world, other NPCs and the decision the player takes.
This also needs to affect relationships, work rate, effort, decisions, professionality, empathy, ego, and even religion, make
sure to make it complex." On the first sketch (character, feelings, memories): "It sounds right, but I want it more complex
and expanded."

Why (my reading, stated to Diego and not corrected): people on the island should stop behaving alike, and the stories
should have inner reasons. "He stole because he had been humiliated and had talked himself out of his own honesty" and not
"he stole because the roll fell under 31".

## What exists today

- Each person (`Life` in `campaign/people.rs`) has 7 temperament traits (the Big Five, risk appetite, time preference),
  10 values (faith is one), up to 3 quirks, 7 genes and 5 needs. All are fixed at birth: half chance, half the parents' mean.
- `mood` is the average of the needs. Only the weekly choice of activity reads it, weakly.
- `opinions` is a number per acquaintance with no reason; it fades one point a week.
- Traits and values act in five places: the weekly activity (`choose`), the urge to steal and to hide the levy (`morals`
  in `justice.rs`), skill gain (conscientiousness / 80), who leads a rising, and a ruler's lean to war and to a group.
- There are no memories, feelings, ambitions, self-image, bonds of different kinds, or religion beyond the value `faith`
  (it makes people pray and sorts them into the council's faithful group).
- The Life design (`2026-12-27-one-world-many-seats-design.md`) plans, in parts 2 to 4, remembered reasons for opinions,
  temperament from upbringing and ambitions; its Lab step plans minds, beliefs and religion that spreads. A session is
  building part 1 (`choices`, save bit 30) now.

## Goals, non-goals, anti-goals

**Goals**
1. Every person has an inner state that real events move, by rules a player can read ("¿Por qué?" on every number).
2. That state changes what people do: work, learn, love, marry, steal, help, pray, rise, rule, leave.
3. People differ more than today, and one person changes over a life: arcs, not fixed stat blocks.
4. The world, other people and the player's orders all reach the mind by the same road: events, judged by each person.
5. Religion is first personal (faith and doubt) and then social (creeds that are founded, spread, split and clash).
6. Residents and the player's own person follow the same rules. The Life mode's planned memories, upbringing and
   ambitions are built here once and used there.

**Not here:** new goods, disasters or 3D models; the Govern, Generations and Watch screens; lies told on purpose and
price beliefs (DESIGN §4.4); the T1/T2/T3 levels of detail (the island has about 2 000 people; all get the full mind).

**It would be a failure if**
- feelings were decoration: numbers on a page that no rule reads;
- it were hidden dice: an effect nobody can trace to an event and a trait;
- everyone ended in the same state (all grieving on an island where 23 of 100 children die before five);
- the player's person were taken from them, or the player got feelings or luck a resident would not;
- an old save replayed into another history, or a coin were created or lost;
- a century took much longer to simulate (budget: at most +20 % time on `strata-report --juego --years 100`).

## Approaches

1. **Tables of effects.** Each kind of event adds fixed amounts to fixed feelings (`"death of child": grief +80`).
   Simple and easy to tune; everyone reacts alike and the complexity Diego asks for is not there.
2. **Appraisal.** Each person *judges* each event that reaches them: how close it is to them, whether it helps or blocks
   what they want, whether they expected it, and whom they blame. The feeling comes out of the judgement, so the same
   flood makes one neighbour pray, one hate the ruler and one despair. The weights live in data. **Chosen** (my call;
   Diego spoke of outcomes and left the how to me).
3. **A planner per person** (beliefs, desires, intentions, plans several steps ahead). Richest on paper; too slow for
   2 000 people, opaque to the "¿Por qué?", and it would replace the weekly choice every other layer is balanced on.

Delivery: one large layer landed whole would be unmeasurable. **Five pieces, each merged and measured on its own**, each
readable in the game when it lands (below).

## The model

All state is integer. Unless noted a quantity is 0-255 with 128 as "ordinary". Nothing of it is stored in a save: a save
is seed and commands, and the mind is recomputed by replay like everything else.

### 1. Three depths

| Depth | What | Moves over | Examples |
|---|---|---|---|
| **Temperament** | what exists today: 7 traits, 10 values, quirks | fixed at birth today; piece 2 lets upbringing set the part that is chance | neuroticism, faith, "vengeful" |
| **Character** | 12 dispositions built on temperament | years | ambition, self-esteem, discipline, empathy, pride, trust, courage, devotion, doubt, resilience, belonging, honour |
| **Feelings** | 10 states raised by events | days to seasons | joy, grief, fear, anger, shame, guilt, envy, hope, gratitude, loneliness |

Plus **stress**, the load that feelings leave behind, and three things a person holds: **memories**, **bonds** and
**ambitions**.

Character at birth is a function of temperament and genes (no dice): for example discipline starts from
conscientiousness and time preference, pride from extraversion and the value status, devotion from the value faith.
Founders get theirs the same way, as if they had lived an ordinary life up to their age.

How strongly an event moves a feeling, and how fast it fades, depend on the person: neuroticism amplifies, resilience
shortens, age hardens (character moves fast in a child and slowly at fifty: a `plasticity` curve by age in the data).

### 2. Appraisal: how an event becomes a feeling

When an event happens, each person it reaches judges it in four steps.

1. **Reach.** It reaches the people in it, their household, those with a bond to them (scaled by the bond), and for
   public events (flood, law, war, a hanging) the whole town. Witnessing is weaker than suffering.
2. **Weight.** Does it help or block what this person wants? Wants are their needs, their values, their ambitions and
   the people they are bound to. A rival's fall is good news in proportion to the rivalry and against the person's
   empathy.
3. **Expectation.** Surprise multiplies; the expected is dulled. A third child's death grieves, but less sharply than
   the first where children often die; a promotion long owed pleases less than one out of nowhere, and being passed
   over when it was expected turns into anger. Expectation is learned from the person's own past and their town's.
4. **Blame or thanks.** Who did this? One of: **myself, a named person, a group** (the rich, the faithful, the
   strangers, another town), **the ruler, God, nobody**. The event offers candidates (the thief if known, the ruler for
   a levy, God and the ruler for a flood without dikes); character picks among them: low self-esteem turns blame
   inward, pride outward, low trust towards the ruler, devotion towards God's will (accepted) and devotion with doubt
   towards God's fault. Rumors (`rumors.rs`) can supply a false name.

Blame decides the feeling and where it goes:

| Blamed | Feeling | It flows into |
|---|---|---|
| myself | guilt, shame, lower self-esteem | atonement, effort or collapse |
| a person | anger, a memory with their name | the opinion of them, with the reason; grudges |
| a group | anger, envy | council groups, scapegoats, risings |
| the ruler | anger, lower trust | a personal grievance that feeds unrest and legitimacy |
| God | doubt, or fear and fervour | prayer, conversion, loss of faith |
| nobody | grief, acceptance | mourning, resilience |

Thanks work the same way in the other direction (gratitude, trust, devotion, a debt of gratitude to a person).

The table of what each kind of event offers is data (`data/people/psyche.json`, `appraisals`), keyed by the existing
`EventKind`s and by the role of the person in the event (victim, author, kin, witness).

### 3. Memories

Each person keeps up to 12 memories: the event, the feeling, the weight, and who was blamed or thanked. A new one
displaces the lightest. They fade unless something like them happens again. The heaviest from before the age of 13 are
**formative** and never fade.

- Every opinion gets its reason: the memory behind its largest change ("te defendió cuando te acusaron").
- Memories bend character slowly: hungry years in childhood raise thrift and fear and lower trust; being helped by a
  stranger raises trust; being shamed in public lowers self-esteem or, in the proud, raises ambition and a grudge.
- **Inheritance.** A child grows up hearing its parents' heaviest memories about people and families and takes a
  share: a grudge or a debt of gratitude can pass down, weaker each generation unless renewed.
- **Wounds.** Some memories do not fade and act when their trigger returns: a survivor of a fire fears every dry
  summer; someone who starved hoards; a veteran flinches or hardens. Repeated exposure hardens: empathy wears down
  in those who see much death or commit much harm.

### 4. Self-image, pride and inner conflict

- **Aspiration.** Each person carries what they expect of their own life: set by their parents' rank and home, raised
  by ambition, compared with a **reference group** (siblings, neighbours, people of their age and trade).
  **Self-esteem** follows the gap between where they are and where they expected to be, and how they stand against
  that group. So the same wage satisfies one and humiliates another.
- **Envy** is relative: it rises with the distance to the visibly richer among the people one knows, not with poverty
  alone.
- **Pride (ego)** is how hard the self-image resists the evidence. The proud blame others, do not apologise, hold
  grudges longer, refuse alms, a kin's help or a lower post even when hungry, and overreach. The humble bend, ask,
  and are passed over.
- **Self-doubt** (low self-esteem with neuroticism) is the opposite failure: such a person keeps to habit and lets an
  opening pass (a promotion, a match, a move).
- **Dissonance.** Doing what one's own values forbid (the honest who steals, the devout who stops praying, the loyal
  who leaves kin hungry) leaves **guilt**. Over the following weeks the person resolves it in one of three ways, by
  character: **atone** (give back, confess, pray, help), **rationalise** (the value itself wears down: honour drops,
  the next theft is easier, a slide), or **turn on the victim** ("he had it coming": the opinion of them falls). This
  is what makes character change direction over a life.
- **Inner conflict is shown.** When two strong wants pull apart (ambition and family, faith and doubt, pride and
  hunger), the Mente page names the pair and which is winning.

### 5. Stress, coping and crises

Stress builds from strong feelings that do not resolve and drains with rest, company, ritual and success. Under stress
each person **copes** in their own way, a mix set by character: pray, bury themselves in work, idle and drink, withdraw,
quarrel, lean on someone, or leave. Coping tilts the weekly activity the simulation already chooses.

Past a person's breaking point a **crisis** happens: a visible event with its cause. Kinds in the data, to start:
collapse (a season without work), a turn to God or the loss of faith, a vocation, a vow of revenge, a reconciliation,
running away, giving up an ambition, and a second wind after surviving. Crises are thresholds, not dice.

### 6. Bonds

The opinion number stays (other rules read it). On top, each person holds up to 8 **bonds** with the people who matter
most, each with separate strands: **affection, respect, fear, rivalry, desire, debt** (gratitude owed or due).
A master can be respected and feared without affection; a brother loved and envied.

- **Love.** Attraction comes from nearness, likeness in values, standing and temperament. A couple forms from
  attraction (a match for love) or from the families' interest (an ambitious parent arranges it); the gap between the
  two is where unhappy marriages come from. Warmth in a marriage then moves with shared hardship, children, deaths,
  hunger, absence and betrayal: closeness, coldness, quarrels, jealousy, parting where the rules allow it.
- **Parents and children.** Attachment forms in the first years from presence, food and the parents' own state; an
  overwhelmed or grieving parent bonds less. Favourites and sibling rivalry follow, and sharpen at inheritances.
- **Friends, mentors, rivals, role models.** At 13 to 17 a person takes part of their values from the adult they
  admire most, who need not be a parent. This is how ways of thinking pass along and drift between towns.
- **Loss.** Grief is proportional to the bond. Loneliness rises with few or broken bonds. Long grief with loneliness
  becomes melancholy: less effort and more illness (a multiplier on the existing risk, no new dice).

### 7. Life stages

| Age | What forms | From |
|---|---|---|
| 0-6 | trust, security, resilience | presence and state of the parents, food, deaths in the home |
| 7-12 | discipline, self-esteem, courage | learning, play, praise and blame, hunger, bullies and friends |
| 13-17 | identity: belonging against independence, first ambitions, first love | role model, defiance of parents (more in the proud), friends |
| 18-29 | striving | work, courtship, first failures |
| 30-49 | the reckoning: aspiration against the life actually lived | acceptance, a new aim, or a crisis |
| 50 on | legacy: teaching, making peace, who inherits; devotion tends to rise as death nears | losses, standing, children |

### 8. Work and conduct

- **Effort** is a percentage around 100, from discipline, self-esteem, ambition, health and the feelings of the
  moment (grief, fear and melancholy lower it; hope and a goal in sight raise it; burying oneself in work is a way
  of coping). It also reads **whether the pay feels fair**: wage against the reference group and against the master's
  visible wealth. Effort scales skill gain and the person's share of wages and output. It is built around a neutral
  middle, as `diet` is, so that an ordinary town produces what it produces today.
- **Discipline is a habit.** It grows by doing the same thing through many weeks and through hardship overcome; it
  wears down with idleness, grief and repeated failure. Sustained overwork without rest ends in exhaustion.
- **Ambitions.** At 16 and at each large change of life a person takes up to two ambitions from a list in the data
  (about 20 to start: master a trade, own a boat, a house of one's own, raise five children, hold office, rule the
  town, never be hungry again, be respected, serve God, see a rival fall), filtered by values and by what their town
  and era offer. Progress gives hope and pride. A blocked ambition gives frustration, which goes to envy, to a change
  of trade or town, or to politics: the ambitious who find every seat taken are the ones who organise risings.
  An ambition met is replaced or leaves contentment. Residents choose by character; the player chooses their own.
- **Honesty.** The fixed `morals` of today becomes a live quantity: honour, shame, fear of the watch, devotion and
  what the creed says, against need, envy, anger at the victim and how often the person has already rationalised.
- **Professionality.** How well someone does a post that others depend on: care (discipline, empathy, self-esteem,
  not being exhausted) and integrity (honour against temptation and against pressure from kin and friends). A healer's
  care moves how illnesses end; a guard's moves the watch; a collector's moves what is caught and what sticks to the
  hand; a ruler's moves everything below. Negligence and small corruption become events with a person's name. The
  office ladders (`offices.rs`, off today) give it the most to act on; with them off it acts on healers, the watch and
  rulers.

### 9. The town's mind

- **Contagion.** Feelings pass within a home each week, between bonded people more slowly, and through a town as a
  faint climate: **fear, mourning, anger, fervour, hope, envy** per town.
- The climate enters rules that exist: unrest gets parts for anger and envy (`UnrestParts`), legitimacy follows trust
  in the ruler, hope and fear move births and who emigrates, anger by group moves council votes and the taste for war.
- **Scapegoats.** When a town's anger has no clear author it settles on someone the rumors name, or on a group.
  The accused lose standing and bonds, and may be driven out. With creeds (piece 5) this becomes persecution.
- **Release.** Funerals (which exist), weddings, harvests and victories discharge feelings in those who attend;
  a town that cannot bury its dead keeps its fear.

### 10. Those who rule

A ruler is a person with a mind, and the town lives under it. Pride pushes to war and against giving in to a rising;
fear to a larger watch; empathy to alms and an open granary; ambition to works; affection for kin to favouring them.
Power changes them: pride grows with the years in the seat, trust falls with each plot survived, and a ruler in
mourning or in a crisis governs worse. This is the ground the Govern mode's court, nepotism and corruption will stand on.

### 11. The player's decisions

- **Orders and laws are events that every affected person judges** like any other: who gains, who pays, against their
  values (order against freedom, fairness, family), and thanks or blame go to whoever gave the order. Opening the
  granary is remembered by the hungry for years and resented by those whose grain it was; a quarantine saves lives
  and is hated by the merchants; a levy angers by what it takes from *that* home.
- **Acts no human could do** (blessing a harvest, stopping the rain, in Free play) are judged as God's: they raise
  devotion in the devout and pass unremarked by the doubting. Disasters after a town has prayed raise doubt.
- **Rulers are remembered.** Gratitude and grievance towards a ruler outlive the event and pass in part to children
  and to the ruler's heir.
- **In Life**, the player's person has this same mind. Their hunch on each card comes from it. "Que decida Tilda"
  follows it. Acting against their character costs what it costs anyone: guilt, then atonement or a changed
  character. In a collapse, planned weeks are lost as they are to illness. The player always decides; the mind is
  never used to refuse them an option a resident in that state could take.

### 12. Faith and creeds

**Personal (pieces 1 to 4).** Devotion and doubt are separate, and a person can hold both. Devotion grows with ritual,
with belonging, with rescue read as providence, with age and with fear; it gives comfort (grief and fear fade faster)
and a conscience (guilt is stronger). Doubt grows when prayers go unanswered through a famine, with reading and the
later eras' techniques, with the scandal of the devout caught stealing, and with injustice suffered by the good.
A person can lose their faith, find it, or keep it in anguish; each is a crisis with a cause.

**Creeds (piece 5).** A creed is a set of **tenets** from a list in the data (about 24 to start), each of which
touches a rule that exists: lending at interest (credit), wealth and alms, violence and war, letters and new
knowledge, fasts and forbidden food (diet), marriage outside the creed, burial (funerals), and whether the ruler
stands under God or beside Him. The island starts with one creed and local differences in observance.
- Believers follow tenets in proportion to their devotion; the faithful group presses the council to write them into law.
- **Prophets.** A person with high devotion, the gift of drawing people, a formative wound and a crisis of their own
  can found a sect that changes one or two tenets, chosen to answer the grievance of the moment (a sect against usury
  in a town drowning in debt).
- A sect **spreads** along bonds, to people in crisis and by preaching; faster with reading once there are letters.
- **Schism, tolerance, persecution.** Rulers adopt, tolerate or forbid; mixed marriages strain families; difference
  of creed cools relations between towns and gives wars a reason; in the late eras doubt grows into unbelief as a
  stance of its own.
- Cults arise after disasters that the old creed could not explain.

## How it meets the rules

- **Purity and determinism.** Integer state, updated on each person's weekly day in ascending id, in the fixed daily
  order (after decisions). Events are appraised from the event log. Thresholds decide crises; where chance is truly
  needed it comes from one new stream, `campaign.psyche`. No existing stream takes one roll more or less.
- **Off means untouched.** Option `psyche` on `CampaignOptions`. Every hook into another rule (activity scores,
  `morals`, skill gain, couples, unrest, legitimacy, births, migration, votes, war, illness outcomes) returns its input
  unchanged when the layer is off, as the discovery hooks do. Frozen saves keep their digests.
- **Save.** The Life session takes extra-flag bit 30 and reserves 31 for "another word of flags follows". `psyche`
  takes the first bit of that second word, after `choices` reaches main (or builds the second word exactly as that
  plan describes, if it lands first, and tells that session). One more header word holds the **piece level** (1 to 5),
  so a save made when only piece 1 existed replays under piece 1's rules for ever, as the game-length word does.
- **Coin.** The layer moves no coin by itself. It changes who chooses to give, lend, steal or work, through the rules
  that already move coin through the ledger.
- **Events.** New kinds appended in stable order: `Feeling` (a crisis or a marked change of character) in piece 1;
  later pieces add what they need (`Creed` in piece 5). Each has a cause.
- **Content in data.** `data/people/psyche.json` (dispositions, feelings, appraisals, plasticity, coping, crises),
  `data/people/ambitions.json`, `data/world/creeds.json`; each listed in `rule_files.rs`.
- **Off in the game and out of `all`** until piece 4 has been measured; each piece is measured when it lands.

## Rulings a builder needs

- **Temperament is never rewritten in place.** The 7 traits and 10 values stay as they are born. The layer keeps its
  own dispositions and a small signed **drift** per trait and value (from upbringing, role models, rationalising).
  Rules that read `traits[..]` or `values[..]` today move to one accessor that returns the born value when the layer
  is off and born value plus drift when it is on. Each reader is moved in the piece that needs it, not all at once.
  The council's faithful group and the `pray` verb keep reading the value `faith` until piece 5, which moves them
  to devotion and creed.
- **The layer may add small rules, each named in its piece's plan and measured.** Piece 1 only tilts what exists.
  Known new rules: refusing help out of pride (3), a couple parting and arranged matches (2), named negligence and
  petty corruption (3), a scapegoat driven out (4), everything about creeds (5). The acts part, apologise, confess
  and give back are built here as rules for everyone; the Life screens offer them to the player.
- **Effort moves what a town produces.** It is centred so that a town of ordinary people in ordinary times produces
  what it does today, but a town in mourning or in fear harvests less and a hopeful one more. Piece 3 is therefore
  measured as a balance change, not only a redistribution.
- **Orders in Free play.** An order a human ruler could give (dikes, quarantine, evacuation, firebreak, opening the
  granary, rations) is credited or blamed to the town's ruler, in whose name it is carried out. Anything paid with
  providence is God's. With `choices` on, the simulation already knows who gave an order and that person is used.
- **What the level word guarantees.** Saves with `psyche` made before a level is switched on in the game are
  laboratory saves: a change to its data refuses them, as the rules fingerprint does today. From the first level
  that new games use, that level's rules and data are kept for ever (data archived as the first era bundle is).
  So intermediate levels cost no permanent code path unless they shipped.

## The pieces

Each gets its own plan, lands behind the level word, and can be seen in the game and in `strata-report --psyche`.

| # | Piece | What a player sees when it lands |
|---|---|---|
| 1 | **The inner core.** Character, feelings, appraisal with blame, memories, reasons on opinions, stress and coping, crises. Effects only on the weekly activity and on opinions. | A "Mente" page on every person: what they feel, why, what they remember, what pulls at them. Crises in the chronicle. |
| 2 | **Bonds and growing up.** Strands of a bond, love and how couples form, marriages that warm or cool, upbringing and life stages, role models, inherited grudges, grief and melancholy. | Who loves, fears and envies whom, and why; families with a history. |
| 3 | **Work and conduct.** Effort, discipline as habit, ambitions, self-image and envy, live honesty with dissonance, professionality. | People who strive, slack, slide into crime or pull themselves out; ambitions with their next step. |
| 4 | **The town's mind and power.** Contagion, town climates into unrest, legitimacy, births, migration and votes; scapegoats; rulers' minds; how each person judges orders and laws. | A town in mourning or in fervour; a ruler remembered; why this riot, with names. |
| 5 | **Creeds.** Tenets, prophets, sects, conversion, schism, tolerance and persecution, creed in law, war and marriage. | Religions born on the island, with founders and histories. |

After piece 4, and again after piece 5: the full audit, and the decision to switch it on for new games goes to Diego.

## The Mente page (piece 1; grows with each piece)

```
  Tilda Varela, 34 · portera · Ribera                                    MENTE

  Ahora      duelo ████████░░  por Mina, su madre (hace 3 semanas)
             rabia ████░░░░░░  contra el alcalde: «no levantó los diques»
             esperanza ███░░░  un barco propio (falta 1 rango)
  Carga      alta · lo lleva rezando y trabajando de más

  Carácter   ambiciosa · disciplinada · orgullosa · poco confiada · devota, con dudas
             ▲ disciplina (dos años sin faltar al puerto)   ▼ confianza (la riada del año 9)

  Tira de ella   su ambición  ⟷  su familia        gana: la familia
  Recuerda   «Kerr me defendió cuando me acusaron» (año 21) · «Pasamos hambre de niños» (año 3, no se borra)
  Quiere     un barco propio · que sus hijos lean
  [¿Por qué?] en cada línea abre los sucesos que la movieron
```

## Checks

1. **Nothing moves by itself:** every frozen save and every options set without `psyche` gives the digest it gives today.
2. **Determinism and replay:** same seed and commands, same digest, natively and in wasm; `--parallel` audit bytes equal.
3. **Coin is conserved** with the layer on, through every piece.
4. **Every state has a cause:** a test walks each crisis and each marked change of character back to an event.
5. **People differ more:** over 24 seeds the spread of weekly activity mixes between people is wider than without the
   layer, and no single feeling is the strongest in more than 40 % of adult person-years. (Thresholds are first
   guesses; measured values go to Diego.)
6. **People change:** a stated share of adults end with at least one disposition far from where they began, and both
   directions occur for each disposition.
7. **Balance:** 50 islands × 100 years and 24 × 200, with and without. Endings, hunger, riots and population within
   what luck explains, or the data is tuned, or the result is shown to Diego before anything is switched on.
8. **Speed:** at most +20 % on a 100-year report run.
9. **Stories:** the sifter (`stories.rs`) gains patterns that only this layer makes possible (a slide and a redemption,
   a grudge inherited, a prophet), and they appear in a 100-year report.
10. **By eye:** the Mente page of five very different people of one island, read by Diego.

## Working with the other sessions

- **Life (`choices`, being built):** its parts 2 (remembered reasons), 3 (upbringing) and 4 (ambitions) should use
  this layer's memories, upbringing and ambitions and not build their own. Its part 1 does not collide. Diego is asked
  to tell that session, or to let this one write to it.
- **The Lab:** its "minds and beliefs" dials become values of `psyche.json` and `creeds.json` that a lab island can
  override. Religion that spreads is piece 5 here, for every mode.
- **Credit, era rules, offices:** read by this layer where they are on; none is required.
- Flag bits, `CLAUDE.md` and `PROGRESS.md` are edited by several sessions: fetch before every merge and push, merge,
  never overwrite.

## Left to the builder

Exact formulas and weights (kept in data and tuned by measurement); how appraisal finds the events of the week
without scanning the whole log; the layout of the state in memory; how many memories and bonds if 12 and 8 prove
wrong; texts; file layout under `campaign/psyche/`; the order of small steps inside each piece.

## Calls made while writing, not by Diego

Appraisal over tables; five pieces in this order; creeds included as piece 5 instead of a separate later project
(he asked for more, and for religion twice); 12 dispositions and 10 feelings as listed; crises by threshold, not dice;
the layer stays off in the game until measured; a level word in the save; the mind never refuses the player an option;
all residents get the full mind, with no cheaper tiers.
After the reviewer's read: drift instead of rewriting temperament; new small rules allowed and listed; effort moves
town output; Free play orders belong to the ruler; compatibility starts at the first level the game switches on.
How this fits the Life session in time is Diego's to say (asked on 2026-12-27).
