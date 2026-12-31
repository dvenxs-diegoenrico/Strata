# The inner life (layer `psyche`)

Status: **direction and first expansion agreed with Diego on 2026-12-27; the second expansion (§13-22) waits for his approval.** Nothing is built.

## Intent

Diego, 2026-12-27: "a deep and complex psychology system (ambition, love, doubt, religion, self esteem, discipline, etc.)
for each of the NPCs inside the game that works in correlation with the world, other NPCs and the decision the player takes.
This also needs to affect relationships, work rate, effort, decisions, professionality, empathy, ego, and even religion, make
sure to make it complex." On the first sketch (character, feelings, memories): "It sounds right, but I want it more complex
and expanded." On the expanded text: "I like what you propose, but let's make it even more complex", and "Life should use
yours, tell it" (told on 2026-12-27). Sections 13 to 22 are that second expansion.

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
- a century took much longer to simulate (budget: at most +20 % time on `strata-report --juego --years 100` after
  piece 4 and +35 % after piece 8; if a piece cannot fit, that goes to Diego before it is cut down).
- it became unreadable: a state the Mente page cannot explain in one line and trace to events does not go in.

## Approaches

1. **Tables of effects.** Each kind of event adds fixed amounts to fixed feelings (`"death of child": grief +80`).
   Simple and easy to tune; everyone reacts alike and the complexity Diego asks for is not there.
2. **Appraisal.** Each person *judges* each event that reaches them: how close it is to them, whether it helps or blocks
   what they want, whether they expected it, and whom they blame. The feeling comes out of the judgement, so the same
   flood makes one neighbour pray, one hate the ruler and one despair. The weights live in data. **Chosen** (my call;
   Diego spoke of outcomes and left the how to me).
3. **A planner per person** (beliefs, desires, intentions, plans several steps ahead). Richest on paper; too slow for
   2 000 people, opaque to the "¿Por qué?", and it would replace the weekly choice every other layer is balanced on.

Delivery: one large layer landed whole would be unmeasurable. **Eight pieces, each merged and measured on its own**, each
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

**Built in piece 1:** collapse, turn to God, loss of faith, vow (never to forgive somebody alive who wronged them, while it
still angers them), reconciliation (with family or an old friend whose wrong had
turned them against that one), giving up an ambition (from the
age of 30, after a failure of their own) and second wind. The first that fits, in the order of the data, and not the same
twice in a row if another fits. Two more end a story of collapses in place of the third: **coming to terms** and, for the
distrustful and the frail, **hardening**. From then on the old burdens never break them; a new heavy blow can. The page says
beside the cause what weighed on them that year. **Not yet:** a vocation and running away, which need other pieces.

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
  *As built (tasks 8g and 8h):* each loss takes a course from who they were born, whom they lost and whom they have
  left. Most hold up, some recover, one in ten carries it for years. Of what they go through only coming to terms ends
  a long one, or leaving that very death behind (never another matter, even when their story of collapses has ended);
  so do, after its first year, a birth or a wedding at home, a new friend and company, and years, from the third on. A few come to an extreme (blame, toil, shutting themselves away), and it is told how each ends. The
  rarest end asks for all of it at once and is only for adults: their page says it twelve weeks before, and family in
  town, a friend or whoever keeps coming in those weeks prevents it. It has an upper limit (0.2 % of the deaths of
  adults) and no lower one.
  *Days of remembrance (task 8i):* the day a town keeps for a calamity (`remembrance`) is felt as what it was to each.
  Whoever lost somebody grieves again for that day, a third of what the death of a parent stirs and less each year, and
  is less alone; whoever only lived it is thankful; the children who hear of it for the first time are a little afraid.
  At a feast whoever lost somebody feels alone among the others' joy, and the last time leaves alone whoever lived it.
  Whoever only knows it from being told feels nothing. It is felt and not remembered: what people carry is the calamity,
  so the day is never a loss, a comfort, a blow to break over nor a reason to blame somebody else. What wears off is each
  solemn day by itself, by the times its town has kept it, and not a habit of such days: another calamity starts whole,
  and so are always a story heard for the first time, a feast and a last time.
  *Work under a boss (task 8j):* who works in a family's workshop is angry with a boss who gives their place away while
  they are ill, more while they mourn, and betrayed if the boss was dear; sent home in a bad month, they fear for the
  living and only the proud hold it against the boss, who feels some guilt. Whichever way the place is lost, their home
  worries. A place kept, for which their home is grateful too, and wages paid out of the owner's purse are thanked; leaving a hard boss is a relief, and stings
  the boss; learning a trade begins in hope and ends in joy. None of it weighs as an illness, but for one exception that
  the owner wants, since betrayals weigh the most: a place given away by a boss who was dear weighs more, and still less
  than a plea refused by a partner. Good news of work, and having left a boss, are counted apart, so they never make a
  lost place forgettable. Workshops never read the inner life.
  *A town's table for the hungry (task 8k):* whoever begins one is proud, and eased of some of the fear that hunger left;
  whoever had gone hungry, if it was somebody else, thanks them. Whoever eats at it is grateful to its keeper and less
  afraid, whole each year, for so is hunger; its keeper is glad, and the grown of the homes that pay a little, less each
  year that it is laid. Taking it on is a joy of one's own merit and touches no mourning. A year without bread shames the
  keeper a little, and leaving it for want of bread more, with some sorrow for whoever had paid; when nobody goes on with
  it nobody feels anything. Each feels one thing of a table: who eats, then who keeps it, then who pays. Customs move the
  opinion of whoever eats, and the table is the reason; they never read the inner life. Nothing of it is for life by
  itself. The exception is a child fed year after year by the same person: the memory renews and may come to mark them for
  life, by the ordinary rule of childhood, for that is what people do. One table alone never does, nor any number to an adult.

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
  The accused lose standing and bonds, and may be driven out. With creeds (piece 7) this becomes persecution.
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

**Personal (pieces 1 to 6).** Devotion and doubt are separate, and a person can hold both. Devotion grows with ritual,
with belonging, with rescue read as providence, with age and with fear; it gives comfort (grief and fear fade faster)
and a conscience (guilt is stronger). Doubt grows when prayers go unanswered through a famine, with reading and the
later eras' techniques, with the scandal of the devout caught stealing, and with injustice suffered by the good.
A person can lose their faith, find it, or keep it in anguish; each is a crisis with a cause.

**Creeds (piece 7).** A creed is a set of **tenets** from a list in the data (about 24 to start), each of which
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

### 13. What people believe, and what they hide

People act on what they believe, not on what is true (DESIGN §4.4).

- **Beliefs about people.** Each person holds a view of the character of those they know: honest or not, generous,
  dangerous, devout. It is built from what they saw, what they were told and by whom, and it can be wrong. Opinions
  and trust follow the belief, not the truth. This widens the suspicions that `rumors.rs` keeps today.
- **Beliefs about causes.** Why the flood came, why the child died, why the neighbour prospers: punishment, the ruler's
  neglect, bad luck, a curse, someone's theft. A person's usual explanations are part of who they are and are learned
  at home.
- **Bent judgement.** People believe more easily what agrees with what they already think, what comes from someone they
  trust, and what flatters their own group; bad news weighs more than good. The strength of each bend follows
  character (openness, pride, belonging), with weights in the data.
- **How I think they see me.** Each person carries their own guess of their standing, which can differ from their real
  standing (`standing` exists). **Shame** follows what they think others know; **guilt** follows what they know
  themselves. The proud overrate their standing; the self-doubting underrate it.
- **The face and the self.** What a person shows and what they are can differ: the doubter in a devout town who still
  goes to prayer, the envious friend, the thief with a good name. Keeping the difference costs stress in proportion
  to honour.
- **Secrets.** A hidden act (a theft not found out, a levy hidden, an unfaithfulness, lost faith) is a secret: a
  weight carried, a fear of being found out, and a hold for whoever knows it. It ends in confession, discovery or
  the grave. Discovery of a respected person's secret is a scandal that reaches everyone who looked up to them.

### 14. Who I am: identities and loyalties

- A person is several things at once: of a **family**, a **trade**, a **town**, a **class** (by home and rank), a
  **creed**, a **generation**. Each has a weight that events raise and lower: a war raises the town, a rising the
  class, a persecution the creed, an inheritance fight the branch of the family.
- **Divided loyalty.** When two of them pull apart (the guard whose brother stole, the believer whose ruler bans
  the creed, the wife from the enemy town), the heavier one wins and the other leaves guilt. These are moments.
- **Us and them.** People judge strangers by group before they know them: other towns, the rich, the newcomers,
  other creeds. The prejudice grows with wars and scarcity and wears off with trade, marriages and shared work.
  Migrants (`migration.rs`) arrive as "them" and become "us" over years, or do not.
- **Honour of the name.** A family has a name to keep (`funerals.rs` already gives families renown). A relative's
  disgrace shames the rest; some families answer with silence, some with revenge.

### 15. Custom: what a town holds to be right

- Each town has **norms**: how shameful theft, idleness, unbelief, lending at interest, showing wealth, breaking a
  betrothal or leaving one's parents are held to be. Norms are not written by a designer: each is the weighted mind
  of the town's adults, slow to move, and it differs from town to town from the first generation.
- **Pressure.** Shame for an act is scaled by the town's norm, and by the person's need to belong. The same theft
  disgraces in one town and is shrugged at in another.
- **Deviants and reformers.** A person far from the norm lives under strain: they hide (a face, §13), leave, bend,
  or, if proud and able to draw people, pull the norm towards themselves.
- **Custom against law.** A law far from the town's norms (from the council, an era bundle or the player) is obeyed
  less, enforced less by guards who share the norm, and resented more. A law that matches custom costs nothing.
- **Generations.** People who were 10 to 25 during a great event carry its mark together: the children of the famine
  hoard and distrust, the children of a long peace take risks and spend. A town's mood and votes shift as one
  generation replaces another, and parents and children quarrel across the line.

### 16. Will, temptation and vice

- **Will is a reserve.** Resisting a temptation, working while grieving and keeping a face all draw on it; rest,
  food, company and prayer refill it. Discipline is its size. A person is most likely to give way when hungry,
  exhausted, in mourning or newly shamed: wrongdoing follows state, not only character.
- **Impulse and deliberation.** The impulsive answer the moment; the deliberate weigh next year. Under high stress
  everyone narrows towards impulse and habit.
- **Vices.** Drink, dice and idleness begin as ways of coping and can harden into a habit that costs coin, work,
  health and standing, and that a household suffers together. Getting out takes a reason (a child, a vow, a faith,
  a friend who stays) and often several tries. The quirk "gambler" becomes one starting point for this.
- **Virtue is trained too.** Courage grows by acting while afraid, generosity by giving, honesty by resisting; each
  time is a little easier, and each failure a little harder to come back from.

### 17. Time: getting used to things, hope, regret

- **Getting used to things.** Fortune and misfortune both fade into the ordinary. A raise pleases for a season; a
  poor home stops hurting until a neighbour builds a better one. Each person has a resting level they return to,
  which only lasting changes in bonds, health and meaning move. This is what keeps an island with many deaths from
  being an island in permanent mourning.
- **Looking ahead.** Hope and dread act before the event: a thin granary in autumn frightens before anyone is
  hungry (hoarding, leaving, praying), a child on the way gives hope, a rumor of war dread. The feared thing that
  does not come is relief; the hoped thing that fails hurts double.
- **Regret.** After a real choice (a match refused, a move not made, a theft, a promotion given up), the road not
  taken stays as a memory. If things go badly, regret grows; the person learns from it, or is eaten by it.
- **Looking back.** The old weigh their life: pride in what stands, regret for what was broken, and the wish to
  mend it while there is time.

### 18. The moral sense

- People do not only feel for themselves: they **judge** what they see others do, against their own values and the
  town's norms. Judging gives its own feelings: admiration, contempt, indignation, and disgust at what the creed or
  custom holds unclean.
- **Admiration** makes role models and followers. **Contempt** cuts bonds. **Indignation** at a wrong done to someone
  else is what turns a private injury into a public cause.
- **Hypocrisy** (the preacher who steals, the ruler who taxes and feasts) is judged worse than the same act by
  anyone else.
- **Forgiveness** is a process with steps: time, an apology, restitution, a shared loss, a go-between. Empathy and
  devotion make it likelier, pride and a vengeful nature slower. Some things are not forgiven in one lifetime and
  are left to the children (§3).
- **Fairness is watched.** Favours and wrongs between two people are kept in a rough balance (the debt strand of a
  bond). Someone who takes and never returns is dropped; someone who gives beyond return gains standing and
  dependents. This is what the `favor` stage of credit rests on.

### 19. Following, leading and the crowd

- **Drawing people.** Some people gather others: the gift comes from extraversion, courage, self-esteem and being
  seen to succeed or to suffer rightly. Followers bind to a leader with respect or devotion: a master of a trade,
  the head of a family, a prophet, an organiser, a ruler. Following gives belonging and borrowed courage.
- **Leaders fall.** A leader exposed, defeated or dead leaves followers in grief or rage, and a place others fight for.
- **Crowds by threshold.** Each person has a point at which they will join what others are doing, set by courage,
  anger and need to belong: a few will act alone, most need to see some neighbours move, the cautious need nearly
  all. A riot, a panic, a flight from a town or a mass conversion happens when the first movers are enough to pull
  the next group. So two towns with the same anger can differ: one has its few bold people and burns, the other
  has none and only mutters. Removing or winning over the bold stops it. (This replaces "unrest above a number"
  as the way a rising starts, when the layer is on; DESIGN §8.)
- **In the moment of danger** (fire, flood, the rising at the door) character shows: who runs in, who runs away,
  who freezes, who loots. Each is an event with a name, and people remember who did what.

### 20. Meaning, and the end of a life

- Each person draws **meaning** from a few sources, in their own mix: family, work well done, standing, faith,
  knowledge, the town. (The need `meaning` exists; today only prayer fills it.) Losing one's main source is the
  deepest crisis: the craftsman who can no longer work, the mother who buried her children, the believer who
  stopped believing. Finding another is recovery.
- **Fear of death** rises with age and illness and is met by faith, by children, by a name left behind or by nothing.
- **Dying.** A person who sees death coming settles accounts by character: reconciles or refuses to, confesses a
  secret, asks forgiveness, and may change who inherits (`people.rs` inheritance), to reward care or punish neglect.
  The manner of a death (peaceful, bitter, sudden) marks those left behind.
- **Mourning** has a length that custom sets; marrying again inside it is judged. The dead stay as memories that
  can still be honoured, or wronged.

### 21. The mind's illnesses, and care

Lasting states with a beginning, a course and sometimes an end, each born of the rules above and not rolled:
**melancholy** (long grief, loneliness, lost meaning), **dread** (a wound that will not close), **obsession** (revenge,
a rival, a lost love), **scruples** (devotion and guilt feeding each other), **suspicion** (low trust after
betrayals, common in rulers) and **vice** (§16). Each lowers effort and strains bonds in its own way. People recover
through time, a bond that holds, faith, work, or leaving the place. How a town treats them follows its norms and
its era: as a sin, a weakness, a possession, or, with the later tiers of medicine, an illness that healers attend.

### 22. The era changes the mind

The discovery layer already moves the island through seven eras. Each technique also changes inner life:

| With | The mind changes |
|---|---|
| writing and reading | an inner voice: readers examine themselves more (stronger guilt, more doubt, more ambition); memories kept in writing do not fade for a family |
| written law and courts | wrongs can be taken to a judge: fewer feuds, more trust in strangers |
| printing, gazettes | the reference group widens beyond the street (envy of other towns), sects and ideas spread without bonds, shared outrage |
| banking, markets | standing counted in coin; debt as shame; ambition for wealth over land and name |
| steam, factories | work without craft: less meaning from work, new loyalty to class |
| broadcast, networks | everyone compared with everyone; leaders followed from afar; crowds that form without a street |
| late medicine | children stop dying: each death is rarer and heavier; old age is long, and loneliness with it |

So a person of year 150 is not a person of year 10 in other clothes: they doubt, compare, belong and grieve differently.

## How it meets the rules

- **Purity and determinism.** Integer state, updated on each person's weekly day in ascending id, in the fixed daily
  order (after decisions). Events are appraised from the event log. Thresholds decide crises; where chance is truly
  needed it comes from one new stream, `campaign.psyche`. No existing stream takes one roll more or less.
- **Off means untouched.** Option `psyche` on `CampaignOptions`. Every hook into another rule (activity scores,
  `morals`, skill gain, couples, unrest, legitimacy, births, migration, votes, war, illness outcomes) returns its input
  unchanged when the layer is off, as the discovery hooks do. Frozen saves keep their digests.
- **Save.** Main's layout: extra-flag bit 30 is `choices`, bit 31 (`MORE`) says a second word of flags follows the
  header, after the game length. In that word bit 0 is `necessity`, 1 to 4 are spoken for by approved plans (`hands`,
  `posts`, `holdings`, `goods`) and **`psyche` is bit 5** (2026-12-27, after `necessity` reached main first). One more
  header word, written last, holds the **piece level** (1 to 8), so a save replays under the rules of the piece it
  was made with (see "What the level word guarantees").
- **Coin.** The layer moves no coin by itself. It changes who chooses to give, lend, steal or work, through the rules
  that already move coin through the ledger.
- **Events.** New kinds appended in stable order: `Feeling` (a crisis or a marked change of character) in piece 1;
  later pieces add what they need (`Creed` in piece 7). Each has a cause.
- **Content in data.** `data/people/psyche.json` (dispositions, feelings, appraisals, plasticity, coping, crises),
  `data/people/ambitions.json`, `data/world/creeds.json`; each listed in `rule_files.rs`.
- **Off in the game and out of `all`** until piece 6 has been measured; each piece is measured when it lands.

## Rulings a builder needs

- **Temperament is never rewritten in place.** The 7 traits and 10 values stay as they are born. The layer keeps its
  own dispositions and a small signed **drift** per trait and value (from upbringing, role models, rationalising).
  Rules that read `traits[..]` or `values[..]` today move to one accessor that returns the born value when the layer
  is off and born value plus drift when it is on. Each reader is moved in the piece that needs it, not all at once.
  The council's faithful group and the `pray` verb keep reading the value `faith` until piece 7, which moves them
  to devotion and creed (piece 7).
- **The layer may add small rules, each named in its piece's plan and measured.** Piece 1 only tilts what exists.
  Known new rules: refusing help out of pride (4), a couple parting and arranged matches (2), named negligence and
  petty corruption (4), secrets and their discovery (3), vices that cost coin (4), a will changed on the deathbed (2),
  risings that start by threshold and a scapegoat driven out (6), everything about creeds (7). The acts part, apologise, confess
  and give back are built here as rules for everyone; the Life screens offer them to the player.
- **Effort moves what a town produces.** It is centred so that a town of ordinary people in ordinary times produces
  what it does today, but a town in mourning or in fear harvests less and a hopeful one more. Piece 4 is therefore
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
| 1 | **The inner core.** Character, feelings, appraisal with blame, memories, reasons on opinions, getting used to things, stress and coping, crises (§1-5, 17). Effects only on the weekly activity and on opinions. | A "Mente" page on every person: what they feel, why, what they remember, what pulls at them. Crises in the chronicle. |
| 2 | **Bonds and growing up.** Strands of a bond, love and how couples form, marriages that warm or cool, upbringing and life stages, role models, inherited grudges, grief, meaning and the end of a life (§6, 7, 20). | Who loves, fears and envies whom, and why; families with a history; deathbeds. |
| 3 | **Belief, face and secrets.** Beliefs about people and causes, bent judgement, perceived standing, shame against guilt, the face and the self, secrets and scandal, the moral sense and forgiveness (§13, 18). | What each person thinks of the others, rightly or wrongly; what they hide; scandals. |
| 4 | **Work, will and vice.** Effort, discipline and will, ambitions, self-image and envy, live honesty with dissonance, professionality, vices, the mind's illnesses (§4, 8, 16, 21). | People who strive, slack, slide into crime or drink and pull themselves out; ambitions with their next step. |
| 5 | **Identity, custom and generations.** Identities and divided loyalty, us and them, town norms, custom against law, generations (§14, 15). | Towns with their own ways; laws that take or do not; the famine's children against their own. |
| 6 | **The town's mind and power.** Contagion and climates into unrest, legitimacy, births, migration and votes; leaders and followers; crowds by threshold; scapegoats; rulers' minds; how each person judges orders and laws (§9, 10, 11, 19). | A town in mourning or in fervour; why this riot started and who started it; a ruler remembered. |
| 7 | **Creeds.** Tenets, prophets, sects, conversion, schism, tolerance and persecution, creed in law, war and marriage (§12). | Religions born on the island, with founders and histories. |
| 8 | **The mind of each era.** What reading, printing, markets, factories, networks and medicine do to inner life (§22). | People of a late era who think differently from the founders. |

Pieces 1 to 4 make a person; 5 to 8 make a people. Life's parts 2, 3 and 4 need pieces 1, 2 and 4 (reasons, upbringing,
ambitions); piece 3 can come after them if Life is waiting.

After piece 6, and again after pieces 7 and 8: the full audit, and the decision to switch it on for new games goes to Diego.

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

## Knowing oneself (piece 1; Diego, 2026-12-28)

Asked whether the player should know more than the person they follow, Diego answered: "Yes, depending on how conscious and
aware of itself is the NPC", and approved this form of it.

- **Self-knowledge** (0-255) is worked out when the page is asked for, from what already exists. It rises with age, openness,
  doubt, reading and having come through a crisis; it falls with pride, heavy stress and very strong feelings now. Small
  children have almost none. Weights in the data. Nothing is stored and, in piece 1, no rule reads it.
- **Who knows themselves** reads the truth, with its causes. **Who half knows** reads what they feel but, for what does not
  flatter them, not why («rabia, no sabe bien por qué»). **Who does not** reads what they tell themselves: a feeling hard to
  own is shown as another easier to carry (shame as anger at whoever governs), and what does not flatter them is left out.
- **The player is warned, not told.** A line that is not the truth carries a small mark that something does not add up. The
  truth is worked out from the memories, which are never altered, and from the person's history, which goes on showing
  everything, unseen thieves included: who robbed them is a fact of the world, not of themselves.
- A mask never invents a person: it blames those who govern, God or fortune, or nobody.
- From piece 4, not seeing oneself has consequences: who does not own a fault does not mend it, and blames others.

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
8. **Speed:** at most +20 % on a 100-year report run after piece 4, +35 % after piece 8.
9. **Stories:** the sifter (`stories.rs`) gains patterns that only this layer makes possible (a slide and a redemption,
   a grudge inherited, a prophet), and they appear in a 100-year report.
10. **By eye:** the Mente page of five very different people of one island, read by Diego.

## Working with the other sessions

- **Life (`choices`, being built):** its parts 2 (remembered reasons), 3 (upbringing) and 4 (ambitions) use this
  layer's memories, upbringing and ambitions and do not build their own (Diego, 2026-12-27; that session was told the
  same day). Its part 1 does not collide.
- **The Lab:** its "minds and beliefs" dials become values of `psyche.json` and `creeds.json` that a lab island can
  override. Religion that spreads is piece 7 here, for every mode.
- **Credit, era rules, offices:** read by this layer where they are on; none is required.
- Flag bits, `CLAUDE.md` and `PROGRESS.md` are edited by several sessions: fetch before every merge and push, merge,
  never overwrite.

## Left to the builder

Exact formulas and weights (kept in data and tuned by measurement); how appraisal finds the events of the week
without scanning the whole log; the layout of the state in memory; how many memories and bonds if 12 and 8 prove
wrong; texts; file layout under `campaign/psyche/`; the order of small steps inside each piece.

## Calls made while writing, not by Diego

Appraisal over tables; eight pieces in this order; creeds included as piece 7 instead of a separate later project
(he asked for more, and for religion twice); 12 dispositions and 10 feelings as listed; crises by threshold, not dice;
the layer stays off in the game until measured; a level word in the save; the mind never refuses the player an option;
all residents get the full mind, with no cheaper tiers.
After the reviewer's read: drift instead of rewriting temperament; new small rules allowed and listed; effort moves
town output; Free play orders belong to the ruler; compatibility starts at the first level the game switches on.
In the second expansion: which eight pieces and their order; risings by threshold replacing the unrest number when the
layer is on; the era table; the speed budget of +35 %.
