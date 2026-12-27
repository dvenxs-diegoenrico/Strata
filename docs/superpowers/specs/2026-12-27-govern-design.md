# Govern: every job has a face

Status: **approved by Diego on 2026-12-27**, with his changes included: 30 minutes for 15 years, iron, and places that matter. Step 2 of `2026-12-27-one-world-many-seats-design.md`, whose rules hold here:
the same causes and effects for everyone, realistic lives, nothing invented to entertain.

## Intent

Diego, 2026-12-27: "Governing needs to follow a ruler, nepotism, governing, corruption, production balancing (similar to the
McDonald's game, Age of Empires and the Life mode in Strata)". He chose approach **C, every job has a face, "with a slight mix
with A"**, the town first; asked what else the game needs to be deeper; and agreed that Govern brings workers, buildings,
materials and secrets, with property as its own step right after.

**Why the island needs it.** 4 islands, 100 years, new-game rules, 111 rulers (2026-12-27):
- Power is too safe: the typical month finds legitimacy at its maximum. 81 rulers died in office, 30 were thrown out.
- There is little to steal: in 49 % of town-months the treasury holds under 100 coins.
- There is nothing to balance: a harvest grows in a straight line with its workers, a fixed part of the workforce fishes, and
  no rule asks who does what. Wood is used but nobody cuts it; stone and tools do not exist.

## Goals, non-goals, anti-goals

**Goals**
1. One decision carries the three themes: who runs what decides what the town makes, who owes you, and who knows about you.
2. Every shortcut works at first, and its bill comes later with a cause the player can trace.
3. A player can rule honestly and do well. Corruption is a temptation, not the winning move, nor a trap for the foolish.
4. The town looks like your rule: what you built stands there, and what you neglected falls down.
5. A rule of 15 years lasts about 30 minutes, or longer for someone who stops more often.

**Not here:** property, private companies, soldiers and conquest, elections, more goods than wood, stone, iron and tools, free
placement tile by tile, ruling several towns.

**It would be a failure if**
- the player ruled by moving sliders without caring who the people are;
- a scandal arrived out of nowhere, or could be avoided by a trick instead of by who you trust;
- resident rulers could not do what the player does;
- the first month asked for twenty decisions.

## Approaches

- **A. The town first:** hands to share out, court as an extra. Clear, but nepotism would be decoration.
- **B. The court first:** loyalty, ambition, secrets. Best drama, but production would fade.
- **C. Every job has a face. Chosen,** with A's hands-on side: you share out hands and put up buildings yourself.

## 1. Hands

A town's workers are shared among five areas:

| Area | Makes | Too few | Too many |
|---|---|---|---|
| **Fields** | grain | hunger | tired soil, each extra hand yields less |
| **Sea** | fish | bread gets dearer | the grounds empty (exists) |
| **Woods and quarry** | wood, stone | works stop, cold homes | bare slopes, floods (exists) |
| **Works** | buildings, repairs | things fall down | hands idle |
| **Watch** | order | theft, evasion | cost, and resentment |

- **Each hand adds less than the one before**, up to what the land gives. The curve passes through today's harvest at today's
  shares, so an island nobody touches eats as it does now.
- **People are not pieces.** Fields and sea are private work: you change them slowly, at most 5 % of the town a month, by what
  the town pays and asks for. Woods, works and watch are public: the treasury **hires**, or you order **forced labour**, which
  is free, resented, and hardest on the poor. An empty treasury is therefore a real dilemma and not a dead end.
- **Who pays.** Today the town firm pays everybody, and the treasury pays the firm for works and watch at the rates the yearly law sets. That
  covers the few public hands every town has by custom. Extra ones are hired with the treasury's coin or forced. No new tax is invented,
  but public buildings that serve people charge a small due (mill, dock, courthouse), which is what makes an honest treasury viable.
- **Where it starts.** Most hands in the fields, those the land gives to the sea as today, and a few in the other three (about 3 %, 2 % and
  2 %). The field curve is raised to make up for them, so the default town feeds itself exactly as well as now.
- Hands moved are real people: those whose trade and skill fit best go first, their week and their wage follow, and it is what
  the player sees them doing.
- **Tired soil:** fields worked above what they stand lose fertility over years and recover with rest. The unmerged
  `strata/land` branch has a version; its idea is reused, not its code.

## 2. Posts

Each area has someone in charge, and so do the **treasury** (coffers, granary and levy) and the **court**. Seven posts, all of them residents.

- **What they bring.** A capable head gets up to 15 % more from the same hands; a poor one up to 12 % less; an empty post 5 % less.
  A post is a title, not a trade: whoever holds it keeps theirs, and is as good at the post as their trade and years in it suggest.
  It works with the trades of today, and better with the land and office trades that Life part 4 may switch on.
- **What they want.** A wage, and standing. In an empty treasury the wage is owed, and the unpaid help themselves. Some take a share for themselves; how much depends on their scruples, their need and
  how likely they are to be caught.
- **Whose side they are on.** Family, friends and people you helped cover for you. Strangers owe you nothing, and those you
  dismissed remember it.
- **You never see the numbers.** You see what a ruler would: their trade, their name in town, how they are related to you, and
  what people say, which can be wrong. The takings of their area tell you the rest, months later.
- **Nepotism has a price in the open:** when a better candidate was passed over for a relative, that candidate and their friends
  think less of you, and others hear of it.

## 3. Buildings

Thirteen, chosen by you; where place matters, you also choose among real sites. Each takes hands, materials and months; needs a little upkeep; and does nothing without
someone in charge of its area. A town opens those it knows how to build (discoveries) and starts with the few it plausibly has.

| | Building | What it does (rule it moves) | Model |
|---|---|---|---|
| Food | granary | holds more, spoils less | exists |
| | mill | more bread from the same grain | exists |
| | fishing dock | bigger catch per hand, and faster overfishing | exists |
| Materials | sawmill | more wood per tree | new |
| | quarry | stone and iron ore, where the ground has them | new |
| | smithy | tools: every area yields more while they last | exists |
| People | school | more readers, faster trades | exists |
| | infirmary | the sick recover more | new |
| | temple | eases unrest and grief | exists |
| Order | guardhouse | the watch notices more | exists |
| | courthouse | catches evaders, clears the falsely accused, looks into secrets | exists |
| Protection | dikes | floods hit less, for as long as they stand | new |
| | wells | drought and flux hit less | exists |

- **No double counting.** Some of this exists without a building. With this layer, the mill and school techniques act only in a town that
  has the building, and a resident ruler who learns the technique builds it first. The granary adds to today's store. The view already draws
  a granary, mill, school, chapel, tower, smithy and court by its own signs: with the layer it draws the real ones and no others.
- **Where it goes** (Diego: these decisions "should also affect how the people react, ecology, distribution, and have various effects"). The
  town places a granary by itself. For the quarry, sawmill, smithy, dock, mill, dikes, wells, school, infirmary and temple you are shown two or
  three sites the land really offers, in the town, at a hamlet or on open ground, and what each would mean:
  - *People.* Those nearby gain most (a school at the hamlet teaches the hamlet) or suffer most (smoke, noise, dust, a river that runs dirty).
    They like you more or less for it, by name, and the ones left out notice. Taking a family's fields or moving a home is remembered for a generation.
  - *Ecology.* A quarry eats woods or fields and leaves a scar; a sawmill thins the slope it stands on, and that is the slope that floods; a smithy
    burns wood; a dock presses its own grounds; dikes save one bank and send the water to the other.
  - *Distribution.* New houses rise near what serves them, so a well or a school moves where the town grows, who lives beside it, and who is far
    from everything. Hamlets served grow; hamlets forgotten empty.
- **Contracts.** You choose who builds: the cheapest, the best, or yours. A contractor may use bad material. Nobody knows until an
  inspection, or until the day it is needed. The flood that breaks the dike in year 30 has the contract as its cause.
- **Neglect shows.** Without upkeep a building works worse, then closes, then is a ruin.
- Today's one-off emergency dikes stay as they are, for towns without permanent ones.
- New models follow the look-per-era rule of `kit/forms.rs`; each building needs its seven looks before it is switched on.

## 4. Materials

**Wood** from the woods that already grow and burn, **stone** and **iron** from the quarry of a town that has them, **tools** from a smithy with
wood and iron. A town holds stocks of each. They go to buildings, repairs, new houses and firewood, in the order you set. They travel between
towns by the routes grain uses, and have a price that moves with the stock, so a shipowner can want something from you.

Iron was first left for later. It is in because a smithy without iron is not believable, the technique of iron tools already exists, and the
land is unequal: on the island of seed 1, one town has 1 830 points of metal, no wood and hardly any fields, and another 2 167 of
fields and 90 of metal. They need each other, which is a reason to trade, to marry, and to fight. Weapons, jewels and other metals
stay out until soldiers and companies need them.

## 5. Secrets and favours

Corruption is a set of things done by people who know each other, not a meter.

**What a ruler, or anyone in a post, can do**

| Shortcut | Now | Who knows |
|---|---|---|
| Take from the coffers | coin | the treasurer |
| Skim the granary | grain to sell in a dear month | the treasurer |
| Sell a post | coin, and a debtor | the buyer |
| Favour a contractor | a share of the contract | contractor, head of works |
| Forget a fine or a levy | a friend who owes you | treasurer or captain, the friend |
| Accept a gift from a shipowner | coin; the tariff looks away | the shipowner |
| Give out grain before a vote | support | everyone |

- **A secret** is a record: what was done, by whom, when, what it cost, and the few who know. Those who know can keep quiet, ask
  for something, or talk, according to loyalty, fear, need and what they are owed. Each answer is a moment, for you or for them.
- **Once told, it is a rumor**, and travels as rumors do today, with the difference that this one is true. False ones about rulers
  exist too, and an honest ruler with a bad courthouse can fall to one.
- **Proof** comes from an inquiry: by an honest head of the court, by the council if a rival asks and it agrees (so putting your cousin in the
  court helps, but does not make you safe), or by a successor. Proven, it is a **scandal**: legitimacy, the
  post, coins returned, and perhaps the seat.
- **Favours** are owed between two people, both ways, and can be called in once. They pass to heirs, weaker.
- **Being honest pays slowly:** people in posts steal less under a ruler known to be clean, and legitimacy recovers faster.
- Residents do all of it by the same rules. The player may discover the previous ruler's secrets, and what to do with them is a choice.

## 6. Power that can be lost

With this layer, legitimacy moves towards how the town is doing (bread, order, promises, scandals) instead of drifting to its
maximum. And there is a new, peaceful way to lose the seat: **the challenge**.

- Once a year at most, when legitimacy is under half, a rival with standing may ask the council to choose between the two of you. The rival is a
  real person: someone you passed over, the head of a strong house, or a dismissed official.
- The three groups of today's council vote with their weight. You can answer before the vote: promise something, call in favours, buy a voice
  (a secret), or stand on your record. The rival rules if they win, and may offer you a post, or an inquiry.
- What exists stays: deposition when support collapses, and rebellion as the last resort. The thresholds for decrees and rebellions do not move.

Losing the seat should be common enough to fear and never sudden: between 40 % and 60 % of resident rulers ending otherwise than by
death, against 27 % today, **without more riots than today**. Earlier attempts to make politics bite raised riots by more than half and were dropped;
here the challenge comes before the street does.

## The experience

**The month.** Days run with the camera on your town, about four seconds a month. When a month brings something that needs you, the audience: what
happened, then at most five petitions, the most pressing first. The rest is handled by whoever is in the post, as they see fit. Expect about
four audiences a year; you can also call one whenever you like. A rising and disaster warnings interrupt at once.

```
  RIBERA · Año 14, mes 9        apoyo 540 · grano 96 días · tesorería 420 · madera 60 · piedra 12

  QUIÉN LLEVA QUÉ                                       este mes
   Campos    ███████████░  120   Bran, tu primo          −12 %   «reza más que ara»
   Mar       ████░░░░░░░░   40   Kerr                     +9 %
   Bosque    ██░░░░░░░░░░   25   sin nombrar              −5 %
   Obras     █░░░░░░░░░░░   15   Mina                    el dique va por la mitad
   Guardia   █░░░░░░░░░░░   10   Holt, tu cuñado          3 hurtos sin culpable
   Tesorería                     Osric                    cuadra
   Juzgado                       sin juzgado

  PETICIONES
   1  El naviero Dag quiere que no se mire su bodega. Deja 300 monedas en la mesa.
   2  Mina pide piedra para el dique. Queda para medio.
   3  Tu hija quiere casarse con Kerr.

  [Decidir]      [Construir]      [Que decidan ellos]
```

- **The first year teaches one thing at a time:** hands, then a post, then a building, then the first temptation, as they really come up.
- **The seat you take** decides how hard it is: a founder's town, an heir with a famine, someone put there after a fall.
- **"¿Por qué?"** on any figure shows the people and decisions behind it.
- **Losing power** opens the page of your rule: how you came, what you built and what still stands, who prospered, what never came
  out, who brought you down. Then go on as the fallen ruler, take your successor's seat, continue as your heir, or stop.
- The ruler's decisions in the parent design belong here too: the yearly law, war and pacts, a rising against you, and the first day in power.
- Your private life is in the audience, in small: weddings, children, illness and quarrels, which are also politics. It holds
  whatever parts of Life have been built by then.

## Constraints

- Hard rules of `CLAUDE.md`. Off by default behind options, old saves untouched. The spare flag bits run out with Life's layer, so
  this step opens the second flag word that Life's plan reserves.
- Resident rulers use everything here (they already raise dikes before floods). Their choices follow temperament, needs and advice.
- With the layers on and nobody governing differently, population, hunger and prices stay within today's range (50 islands × 100 years).
- Coin is conserved: every bribe, wage, theft and contract is a transfer.
- Speed: secrets and favours are capped per person and per town. A century must not take over 15 % longer to simulate.

## Needs from the other steps

Life part 1 (moments) and part 2 (people remembering why) come first; secrets are built on them. Hands, posts, buildings and
materials do not need them and can start as soon as Life part 1 is merged.

## Delivery

Each part is playable, measured and merged on its own:
1. **Hands and posts**, in Free play. The Gobierno panel shows them.
2. **Materials and buildings**, with the nine that have models. New stone and wood are cut from the open until part 5 brings the quarry and sawmill.
3. **The Govern mode:** menu, audience, the ruler's decisions, the challenge, the first year, losing power. Playable without corruption.
4. **Secrets and favours**, inquiries and scandals.
5. **The other four buildings, balance, and switching it on** for new games.

Until part 5, parts 1 and 2 are reached with a launch option and from the Lab's rules. From part 3 the menu shows **Gobernar (en pruebas)**, which
starts a new island with every finished piece on. Vivir and Juego libre do not change.

## Checks

1. Old saves replay the same; a century with these options replays from its save to the same world.
2. Player and resident take the same shortcut: same coins, same secret, same risk.
3. **No best way to rule:** a program plays 200 rules with fixed styles (honest, nepotist, thief, builder, miser). None is best at
   both staying in power and how the town lives, and the honest one is not the worst at either.
4. Every scandal has a chain of causes back to an act and a person who talked.
5. Rulers' endings, riots, hunger and population as in "Power that can be lost" and "Constraints". If they cannot all be met, Diego sees the
   numbers before anything is switched on.
6. By eye: captures of the audience, a town well ruled and one neglected, and three whole rules played through.

The simulation knows which houses stand in the town and which in each hamlet, but not which household lives in each. Part 2 gives every
household a place, kept stable and with no effect on games without the layer.

## Left to the builder

Exact curves, costs, months and texts, the file layout, how hands are matched to people, how gossip picks its listener, and the layout of
the panels.

## Calls made while writing, not by Diego

A reviewer read this as a builder would; its questions are settled above.

Seven posts and thirteen buildings; about four audiences a year, five petitions each at most; the yearly challenge before the council; small dues at public
buildings; forced labour as the way out of an empty treasury; iron but no
other metal; which buildings let you choose the site; you see what people say of someone, never their true numbers; the target of 40 to 60 % of rulers losing the seat.
