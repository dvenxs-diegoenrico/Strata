# The living day: every resident gets a real day, and one errand sets off the next

Status: **steps 1 and 2 approved by Diego on 2026-12-29** (in the brief that opened this work) and on main since 2026-12-30; **step 3 approved on 2026-12-30** with a change (section 3). Built by two sessions at once: this
one writes the planner, the clock and the walking; another (Sonnet) draws the places, objects, scenes, sound and the panel from the same data.

## Intent

Diego, on 2026-12-29: "The world needs to feel alive and like a big machine and each town its own engine, that works like a ticking clock, there needs to be movement that makes sense with the
game. Example: if Matthew goes to read he goes to the library, the librarian meets him, the librarian leaves for lunch and he stays stuck inside, the librarian goes to the market to buy from
John's stand, John got the fish earlier from Marcus in the other village, and you saw them do that." That is one example: the routines of everyone are wanted, "every trade, age, activity, mode
and era".

**Why the island needs it** (read in the code on 2026-12-29, `19259b60`):
- **Nothing says the hour.** The simulation lives whole days; a person chooses one of 13 activities a week. The sky has had a 3-minute day of its own since the sky was built, unrelated to the calendar.
- **Nobody goes home.** The view gives each shown person one errand and loops it on the wall clock, day and night, paused or not. `Pose::Sleep` exists and is never used.
- **Nobody meets anybody.** Talkers are paired by whether their number is odd or even. All merchants stand at one point. The chapel, school, market hall, mill, bakery, brewery and watchtower are drawn and nobody ever goes to them.
- **A town shows one person in eight, spread by number,** so two people who have to do with each other are almost never both on screen.
- **Real links exist and are not shown:** who works which field, who is hired at which workshop on which days, who heads each area, whose oven a home bakes in, who owes whom since which day, who is ill, who died and is not yet buried, which merchant's cargo sails today.

## Goals, non-goals, anti-goals

**Goals**
1. At a new slow speed one game day lasts three minutes, in step with the sun, and everyone shown lives it: they wake, eat, walk to where the simulation says they work, come home and sleep.
2. Places have keepers, who are real residents chosen by a stated rule. A place is open while its keeper is there, and what happens to the keeper happens to everybody who counted on the place.
3. Causes, not coincidences: every stop carries a reason that points at something the world holds, and a click can read it.
4. Things pass from hand to hand between named people, and each handover can be followed back to where the thing came from.
5. It costs a game nothing: the planner is only read, and a game with every day planned is the same game.

**Not here:** hours inside the simulation (a rule change in every layer), new goods, prices or companies (`2026-12-27-companies-design.md`), interiors, a path-finder for streets, people of every town at once.

**It would be a failure if**
- anybody were shown doing what the simulation says they did not do, or an unseen thief were shown;
- the day were decoration: the same loop for everyone with a clock on top;
- a librarian, a stall or a fish came from nowhere;
- watching a day slowed the faster speeds, or a century in the tools.

## Approaches

- **A. Timetables in the view.** Extend `plans()` in `apps/bevy/src/people.rs` with hours. Quickest; but the panel, the sound and the tests could not read it, it could not be proven harmless to a game, and two sessions would write in one file.
- **B. Hours in the simulation.** People really decide by the hour. The truest, and it changes every saved game, every balance measurement and the cost of every headless century.
- **C. A read-only planner beside the simulation (chosen).** `packages/sim-rust/src/routine/`, like `stories/`: a pure function of the world after a day has been lived, which lays that day out in hours. The view walks it, the panel reads it, a test proves a planned game equals an unplanned one. Where the simulation throws a real fact away the same day (whom a week was spent with), a small onlooker's record keeps it, as `scene.rs` does: no flag, no dice, outside the digest.
- **Step 3 is B, on purpose, for one thing only:** fish becomes something named people catch, sell and carry. That part is a rule, with its own switch.

## What exists today, and what each day should be

The audit (2026-12-29). "Today" is what `people.rs` draws; "Missing" is what a real day needs; "Their day" is what this design gives them, and from which real data.

| Who | Today | Missing | Their day |
|---|---|---|---|
| Baby 0-2 | not told apart | a carer, a place | at home with whoever of the home stays; carried along by the mother when nobody does |
| Small child 3-4 | circles the plaza | home, a playmate | wakes late, plays by the door and on the plaza with the mate the game gave them, naps, early bed |
| Child 5-12, week of Learn | reads on the plaza ring | school, teacher | school hours if the town holds `letters.schools`, kept by the teacher; before that a lesson with a reader of the home, else with the town's eldest reader on the plaza |
| Child, week of Play | circles the plaza | mate, hours | chores at home, then play with their mate (recorded), home before dark |
| Child 8-15, week of Chore | door to well | the parent's work | water in the morning; the weeks spent at a parent's work (recorded) are spent where that parent works |
| Youth 13-17 | as an adult | first trade | as their trade from 16; study or errands before |
| Field hand, farmer (Work, Thrift) | furrows of field `id % n`, day and night | the walk, meals, whose field | leaves in time for the real walk, works the field of its holding beside those who share it, eats there, home by dusk; in harvest months the last walk carries grain to the granary |
| Herder | stands on grass | the herd, milk | out at dawn to the pasture, back at dusk; milk to the home |
| Fisher and sea hands | stands on the shore | boat, catch, landing | out in the dark before dawn, at sea, lands the day's real catch at the dock mid-morning, mends nets; idle shore day in a closed season |
| Forester, miner | stands at wood or rock | what they carry | out, work, back carrying firewood or stone to the works |
| Builder (hands at Works, craft hired to build) | none | the site | at the real site: a house, an oven, a workshop going up |
| Smith and craft ladder | at the forge or own door | hours, keeper | the highest of the craft keeps the smithy; the rest work there; shut if the keeper is ill |
| Miller, baker, brewer | not on the map | everything | there on their own days of the week (`at_shop_today`); the baker starts before dawn; flour goes from mill to bakery and bread to the homes that order it |
| Home with an oven, guests, a good hand | scenes only | when, who comes | bakes late afternoon; guests carry their dough to the host's oven; a good hand's neighbours collect |
| Merchant, stallholder (trade ladder) | all at one point | own stall, stock, closing | each of rank 2+ keeps a stall on the plaza on working weeks; fetches stock, opens, sells the home's bread grain, shuts at dusk; on a sailing day loads at the dock |
| Trade hands (rank 1) | as above | — | carry between granary, stall and dock |
| Sailor | on the shore | a ship | at the dock; aboard when a cargo of the town sails |
| Priest (faith ladder) | preaches on the plaza | chapel, services | the highest keeps the chapel: bell at dawn, service, burials; Pray weeks go there at service time |
| Healer | at own door | patients | morning round of the homes with someone ill, afternoon at own door |
| Scholar (Study) | reads on the plaza | library, keeper | the library once the town holds `letters.archive`, `letters.paper` or `letters.printing`, kept by the town's first reader: waits if early, is locked in over the keeper's lunch; before that, with an elder who reads |
| Clerk, judge, collector, treasury | by the hall | hall hours, rounds | at the hall while it is open; the collector goes door to door on levy days; the treasury holder keeps the granary and hands out the alms |
| Ruler, politician, envoy, spy | by the hall | audience | hall in the morning, plaza at noon; the envoy leaves on the road when the town deals with another |
| Guard, soldier, mercenary, watch hands | circle the plaza | shifts, night | day watch and night watch (the Sereno) on the round; soldiers drill at dawn |
| Banker, moneylender | scenes only | counter | keeps the bank where the town has one; a loan opened today is a visit and coin handed over |
| Area heads (posts) | none | a daily act | start at the hall, then with their people: fields, dock, woods, works, watch |
| Socialize, Help | paired by odd and even | the real other | after work, with the person the game chose that week (recorded); Help carries coin to their door |
| Quarrel | argues on the plaza | with whom | meets the rival it was with; others who think ill of each other cross the street |
| Spend | eats at the stall | seller, thing | to the brewery or a stall after work; carries it home |
| Rest, Loaf | door or bench | — | a slow day: late up, the bench, the well, home |
| Elder 65+ | as adults | — | short days: bench, chapel, grandchildren, a nap |
| Ill, wounded | sits at the door | bed, carer, healer | in bed all day; one of the home stays to nurse; the healer calls |
| Hungry, alms | grieves at the door, carries a sack all day | where from | to the granary at opening for the town's alms (one walk, real ration); else to a neighbour's door when a plea happened |
| Home that cannot pay its bread (added 2026-12-30) | nothing | who goes out, how | each of the home the game sent out that day (`survival`) is seen at it: in the woods, at the shore with a line, carrying loads on the plaza, or asking; when a door gave, the giver hands the coin |
| Day the town keeps for its dead (added 2026-12-30) | nothing | the gathering | at 15:30 whoever has a part (`remembrance`) leaves what they were at and goes to the graves, or to the plaza once it is a feast; one of them tells the story; home from there |
| Mourner, burial | two by the bier | the burial | the home keeps to the house the day of a death, stands by the body, walks to the burial on its day with those the game names, led by the priest |
| Birth, wedding | none | — | the home stays in; friends call in the afternoon; a wedding gathers both homes at the chapel at noon |
| Protest, riot, rising | none on the map | — | on the day of a real event the plaza fills from the group that rises, the watch stands at the hall and doors shut |
| Hamlet dweller | hamlet well and field | the town | lives at the hamlet; a day's walk to the town's stalls when the home needs them |
| Family on the road | walks day and night | nights | walks by day, camps at dusk |
| Night, for everyone | same as day | sleep | home, asleep; only the watch, the bakers and the fishers are out |
| Followed life | not always shown | — | always shown, with its home and whoever its day names |

**By era.** The island's era sets the frame and the town's techniques fill it: daylight rules the day at first (up at dawn, home at dusk, longer in summer); with a chapel its bell opens and shuts the
working day; with clocks (era 3 of 7) hours are fixed; steam brings two shifts and electricity a night shift, lit evenings and later beds; the last eras shorten the working day. All of it is data in `routines.json`.

## 1. The slow day (step 1)

- **One more speed, "Vivir el día":** a day in 180 real seconds, the length the sky's day already has. The faster speeds are untouched.
- **One clock for what is seen.** The hour lives in `SimClock`; the sky reads it. At the slow speed the calendar follows it: at midnight exactly one day is lived. At faster speeds the days run as before and
  people are seen where their plan puts them at the sky's hour: glimpses of the day.
- **Which day is shown.** At midnight the simulation lives the whole next day at once; the three minutes that follow show that day. So the planner knows what really happened in it (a birth, a death, a loan, a
  cargo) and can give each thing its hour.
- **Cards.** A waiting page or moment still stops the days before the next one is lived. At the slow speed it is shown in the morning, not at midnight.
- **The hour is not saved**: a loaded game starts at dawn.

## 2. The planner (steps 1 and 2)

`routine::town_day(world, town) -> TownDay`: for each resident a list of `Stop { from, until, place, doing, with, carrying, because }`, and for the town its `Opening`s, the doors that are `Closed` and why, and
its `Handover`s. The types are in `routine/mod.rs` and stay stable for the other session.

- **Keepers** are residents picked by rules written in the code and the data: trade and rank first, then skill, then the lowest number. A stall per trade-ladder resident of rank 2 or more; the smithy, the chapel,
  the library, the school, the bank, the hall and the granary each to the first of their ladder or post; mill, bakery and brewery to the staff the game already names.
- **Open means the keeper is there.** Early visitors wait at the door. Whoever is inside a building when its keeper leaves for the midday meal is locked in until they return. An ill or mourning keeper means a shut
  door, and everyone who counted on it has another plan with the shut door as its reason.
- **The gap someone leaves.** For some days after a keeper dies the place stays shut in their name before the next in line opens it.
- **Walking fits the clock.** A plan is laid on real distances given by the view (88.9 game minutes for each map unit at the walking pace): people leave in time, and a far field means a short working day.
- **Handovers** (step 2) only for things with a real figure in the game that day: the catch landed, flour and bread of the workshops, bread grain bought, the town's alms, beer, a loan opened, coin given in a week
  of Help, a cargo loaded or landed, harvest carried in. The view chooses which resident handed which part; the parts add up to the game's figure.
- **Follow the thing.** A handover names the one it came from. `TownDay::trace` walks from the plate back to the boat.
- **What it never does:** show an unseen theft or its thief, show coin for something the game gives free (fish, until step 3), bring anything from another town that the game did not move.

**What an onlooker saw** (`campaign/onlooker.rs`, like `scene.rs`: no flag, never read by a rule, outside the digest): whom each person's week was spent with and how, who played with whom, who told whom a tale,
and what trade and post the recently dead held. These are facts the game decides and forgets the same day.

## 3. Fish with an owner (step 3)

**Approved by Diego on 2026-12-30**, with a change: "yes, but this develops later on in the game, with businesses, shipping, etc. right now they can fish it
themselves, buy from a fisherman, steal, etc." So nothing here starts as a trade between towns. It begins on the shore and grows with what a town knows, as
`2026-12-27-companies-design.md` asks of everything that is made ("It begins with time").

**Today.** The catch is one number per town. Everybody eats from it in turn, free, and what is not eaten that day is gone. Nobody caught it and nobody sold it.

**The rule** (option `fish_trade`, `campaign/fish_trade.rs`, `data/world/fish_trade.json`, event `Fish`, no dice, no new coin):

| Step | What people do | Opens with |
|---|---|---|
| **The shore** | The catch belongs to whoever landed it. A boat's home eats its own fish first, for nothing. What it will not eat it sells at the landing to whoever comes, cheaper than bread: coin goes from the buyer's home to the fisher's. What does not sell keeps one night and is given away at the landing next morning, to those who cannot pay their bread first; then it is lost | the founding |
| **The stalls** | The traders who keep a stall buy the boats' fish at the landing, below its price, and sell it on the plaza. They buy what their home can pay and no more than they sold the day before and a little over | the town holds `trade.weights` and has a working trader of the second rank |
| **The road** (option `fish_road`, built 2026-12-31, off) | A stallholder of a town where fish is dear walks to the landing of a town of the same island where it is cheaper, buys of its boats before its stalls do, and sells it at their own stall the next day: a day on the road. What does not sell that day is lost | the town at the stalls, `trade.bookkeeping`; the other town only needs boats |
| **The ship** *(next part)* | Salted fish goes as cargo with the merchants' grain | `trade.charts`, a merchant of the third rank |

- **Who the boats are:** the residents of the fisher ladder whose week is work and who are not ill. Each lands a share of the town's catch by skill. The town's catch itself is not changed: same formula, same stock.
  A town with no such resident shares its catch as today.
- **Fishing for oneself and stealing** are not new: a home that cannot pay goes out for food with the `survival` rules, and thefts are the `justice` rules'.
- **A step can be lost** as any technique can, and the town goes back to the shore.
- **The road as built** differs from the row first approved: there the cheap town's stallholder carried the fish to the dear one and both towns needed stalls and
  accounts. Built the other way round, as in Diego's example ("John got the fish earlier from Marcus in the other village"): the buyer travels. Same coins, same fish.
  On screen the stallholder leaves by the road early and is back in the afternoon; in the other town they are a visitor of the day (`TownDay::visitors`) seen buying at the landing.
- **On screen** (added 2026-12-31): homes buy at the landing while the boats are in; when the landing is over the boat carries up to the plaza what the stalls bought of it, and
  homes buy at a stall only once it has come. The stallholder never leaves the stall for it.
- **What is kept for the onlooker:** each sale of the day (who sold, which home bought, how much, for how many coins, at the landing or at whose stall), so the living day shows the real hands.
- **Checks:** coin is only moved (the island's total never changes); every fish landed is eaten, given, kept for tomorrow or lost, and the books add up every day; a save replays
  to the same world; with the rule off nothing changes; a century on 24 islands with and without it, read before it is switched on.

**Calls made while writing, not by Diego:** fish is cheaper than bread (it does not keep); unsold fish keeps one night and is given to the poor first; no dice, so no stream of its own;
the boats are the fisher ladder, not the day's count of hands at sea (which no one is named in).

## The experience

```
 Vivir el día · 12:10 · martes 3 de la siega, año 14
 [clic en Mateo]
 Mateo L212 · en la biblioteca, encerrado
   Vino a estudiar: es su semana de estudio.
   Idalia L88, que guarda la biblioteca, salió a comer a las 12:00 y cerró. Vuelve a las 13:00.
 [clic en Idalia]
 Idalia L88 · camino del puesto de Juan
   Va a por el pan de su casa.
```

In each mode the day is the same one: the Life seat shows it from the followed person, the lineage and government panels from a family or a town, and the Lab plans nothing.

## Constraints

- `strata-sim` rules hold inside `routine/`: no clock, no file, no unordered iteration, no `sin`; daylight is a table by month.
- Read-only: `tests/routine.rs` plans every day of a year and compares digests with an unplanned twin.
- Budget: only towns near the camera are planned, once a day, and never more than twice a second at high speeds. Measured with `medir` before and after.
- Text on screen is Spanish and comes from `Because::told`.

## Checks

1. A planned game has the digest of an unplanned one, over a year of the new-game rules.
2. Nobody is in two places; every stop leaves time for the walk the view measures.
3. Every opening has a living keeper who is there for all of it; nobody is inside a shut place except locked in.
4. Every handover has both people at that place at that minute, and the parts of a good add up to no more than the game's figure for the day.
5. Every `because` points at something that exists: the event, the person, the keeper, the place.
6. Same world, same plan.
7. `medir` shows the cost of people per drawing within a tenth of today's at the faster speeds.

## Delivery

1. Types (pushed first), then the clock and the slow speed.
2. Timetables, keepers, openings, waits and lock-ins; the view walks the stops.
3. Handovers and the trace.
4. Step 3 only after Diego's OK.
Each part ends with captures of one chain through one day and a plain account of what works and what does not.

## Calls made while writing, not by Diego

- The planner lays out the day the simulation has just lived, so that real events get an hour. The alternative (planning a day not yet lived) could not show a death or a loan on its day.
- An onlooker's record inside the simulation, so that "with whom" is what the game did and not a guess. It follows the precedent of `scene.rs`.
- Earlier precedent (goods, 2026-12-28) was to name nobody when the game does not record a sale. Diego's truth rule for this work allows choosing which real person handed over which part of a real total;
  it is applied only to totals of that day, and never to coin the game did not move.
- Bells, shifts and night work by era are new: no earlier design sets them.
- A library needs `letters.archive`, `letters.paper` or `letters.printing`; a school needs `letters.schools`, which is when the view already draws one.
- The slow speed is reached with its own key and button, and keeps keys 1 to 4 as they are.
