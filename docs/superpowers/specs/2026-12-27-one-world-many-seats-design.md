# One world, many seats

Status: **draft, waiting for Diego's approval.** Covers how all modes fit together, and in detail the first
step: shared decisions, with Life and Govern playable on top of them.

## Intent

Diego, 2026-12-27: Life, Govern and Watch are "different game modes, but same mechanics and everything has the
same causes and effects", plus a lab for comparing simulated worlds where you can also see individual lives and
governors. The game "needs to be remembered for the stories that happened to them as an individual, as a
generation, governing, and simply watching after setting the rules and laws of the worlds, scientific and not".
And: "A, but also B, each mode needs to have different gameplay experience."

Why now. Measured on 2026-12-27 with the rules a new game uses:

- 16 islands, 953 years of followed lives, always answering with the first available option: about 390 decisions,
  98 % of them "you are ill" or "you are hungry".
- 4 islands after 40 years, people aged 30 or more: 73 % had married, 76 % appear in a theft (as thief or victim),
  63 % had moved in their trade. The player is asked about none of it.
- Orders have no owner: any player can raise dikes in any town, while laws and wars never reach the player.

## Goals, non-goals, anti-goals

**Goals of step 1**
1. A decision that matters is made *by a person*. The rules answer for everyone, and the player answers for the
   person whose seat they hold.
2. Life and Govern feel like two games: other screens, other rhythm, other ending.
3. About one meaningful choice a year in Life, and no kind of choice above a quarter of them.

**Not in step 1:** ambitions, episodic memory, inherited grudges, biographies (step 2); the camera that finds
stories (step 3); new world laws and comparing lives in the lab (step 4); new disasters, goods or 3D models.

**It would be a failure if**
- the player got events, luck or powers that a resident in the same place would not get;
- a mode had a rule of its own, so that the same act had other effects elsewhere;
- an old save replayed into another history;
- Life and Govern ended up as the same panel with other buttons.

## Approaches

1. **A. One shared set of decisions.** Slower groundwork, one truth. **Chosen by Diego, together with the next.**
2. **B. A separate game per mode.** Distinct, but the rules would drift apart. **Diego takes from it the distinct
   experience**, not the separate rules.
3. **C. Stories first.** Quick, but the player stays a spectator. It comes back as step 3.

The result: **A in the simulation, B on the screen.** Modes differ in who you decide for, what you see, how time
moves, what you aim at and how it ends. They never differ in what an act does.

## The modes as different games

| | Life | Generations | Govern | Watch | Lab |
|---|---|---|---|---|---|
| You are | one person | a family | whoever rules a town | nobody | the scientist |
| You feel | "this is happening to me" | "what do we leave behind?" | "whatever I do, someone pays" | "what will become of them?" | "what if?" |
| Home screen | your person up close, their people | the family tree | the town and its hall | the island and its chronicle | several islands side by side |
| Time | days; stops when life asks something | years; stops at births, weddings, deaths, wills | months; stops for the monthly audience | flows; you set the pace | runs all islands together |
| You act by | answering, choosing a trade and activities | choosing heirs, matches, what to pass on | ruling on the petitions of the month; orders to your town | setting laws before the start; following | asking questions |
| Ends with | your death and your life told | the line dying out | losing power, and your rule told | the end of the island | verdicts |
| Arrives | **step 1** | step 2 | **step 1** | step 3 | step 4 |

**Free play** is today's game unchanged: follow anyone, order any town. Every save made before this work opens in it.

## Step 1: the shared decisions

### How a decision works
1. A rule reaches a point where a person has to choose (*a moment*).
2. The rule works out what that person would do by themselves, as it does today. This is the *usual answer*.
3. If the player does not hold that person's seat, the usual answer happens at once.
4. If they do, the moment waits. The day finishes without it, and the answer takes effect at the start of the next
   day played (in Govern, at the audience). A theft answered today feeds tomorrow's rumors; a war fights its first
   round the month after it is declared. The player picks, or lets their character decide, which gives the usual
   answer. A moment that stops making sense (someone died, the war ended) is withdrawn and the chronicle says so.
   A player can also leave a kind of moment to their character for good: then it never waits and resolves on the
   spot, exactly as for a resident.
5. The outcome is an event. Its cause is what brought the moment about, and later effects point back to the choice.

Every option shows what the current card shows: known cost, risk, the value it serves, the character's hunch and
their partner's advice. An option that cannot be taken says why.

### Fairness of luck
- Other residents' dice must not move because a seat is held: the existing streams take exactly the rolls they take
  today when a moment arises. Extra rolls that only the choice needs come from a new stream, `campaign.choices`.
- Temptation uses the roll that already exists. Today a theft happens when the roll falls under *urge × lack of
  scruples*. The same roll under *urge* alone is the opportunity: a scrupulous resident lets it pass, and a player is
  asked. So the player is tempted exactly as often as anyone in that situation.

### Eight moments of a life

| Moment | Rule it comes from | Options |
|---|---|---|
| **A match** | monthly couples (`people.rs`) | marry · wait · refuse (their opinion of you falls) |
| **Temptation** | weekly theft (`justice.rs`) | take it · leave it · warn the owner (they think better of you) |
| **An accusation** | a victim's suspicion (`rumors.rs`), true or false | keep quiet · deny it to their face · pay it back (ends the tale, looks like guilt) |
| **A promotion** | a free seat you qualify for (`careers.rs`) | take it · give it up to the next in line (who owes you) |
| **The levy** | monthly tax filing (`justice.rs`) | pay · hide it when there is a chance. Asked once a year and the answer stands. The chance is the monthly roll of today without scruples, as with temptation, so nobody can hide every month |
| **A hungry neighbour** | new, for everyone: once a month a home that could not pay its bread turns to the acquaintance with coin who likes it best | give · lend · send them away. Nobody is asked more than once a season |
| **Leaving town** | the household chosen to emigrate (`migration.rs`) | go · stay |
| **The rising** | a rebellion in your town (`rebellion.rs`) | join it · defend the government · keep out (details below) |

The three cards of today (hunger, illness, a fall in rank) stay. Illness asks once per illness and hunger once per
spell of hunger, instead of every two weeks.

### Four moments of a ruler

| Moment | Rule it comes from | Options |
|---|---|---|
| **The yearly law** | the ruler's proposal month (`council.rs`) | any single step up or down in the four statutes, or none. Shows which path it would take (decree, council, referendum) and who is against |
| **War** | today's conditions except the ruler's temperament, which only sets the usual answer (`diplomacy.rs`) | declare it · hold back · offer a pact. Asked at most once a year about the same town |
| **A rising against you** | a rebellion starting (`rebellion.rs`) | fight · give in on public works · step down (the organizer rules with the people's laws, as if the rebels had won, and nobody else dies) |
| **The first day in power** | accession gifts (`largesse.rs`) | open the granary and forgive the levy · keep the coffers full |

A ruler is also a person: in Govern their own eight moments still come, inside the audience.

**Choosing a side.** By default people stand with their group, as today. Joining or defending adds a little to that
side's strength and puts you among those who can die for it. Keeping out takes you off both lists. When it ends, the
winners think better of those who stood with them and worse of those who stood against.

**Deciding for a home.** The levy, a neighbour's plea and leaving town belong to the household. Either adult of the
couple is asked if the player holds their seat, not only the first name on the list, which today is nearly always the
husband. The partner's opinion is always shown.

### Everybody gets the same options
Options no resident has today (warn, deny, pay back, give up a promotion, lend, choose a side, offer a pact, give in,
step down) are open to residents too. How often they take each depends on their traits and values, with the rates in
`data/people/moments.json`, starting low. This changes the island, so it is measured (see Checks).

Resident rulers also begin to use the emergency orders only players give today: dikes, quarantine, evacuation and
firebreaks, according to their temperament and what their treasury can pay.

One exception is left standing in step 1: the hunger, illness and fall cards of today are still answered only by the
player. Giving residents loans is what the credit branch is doing; the exception closes when that work lands.

### Who may order what
The simulation enforces it, not the screen, so that a save proves it.
- **Life:** your own person only. No town orders, unless you come to rule; then your town's orders open.
- **Govern:** your person, and the orders a human ruler could give in their own town: dikes, quarantine, evacuation,
  firebreaks, opening the granary, and minting or charters where those rules are on. Grain can be sent out, not taken.
- **Watch:** none. **Free play:** everything, as today.
- Powers no human has, and anything paid with "providence" (blessing the harvest, stopping the rain, emergency
  rations), stay in Free play. They are a natural seed for the impossible world laws of step 4.

You can change mode from the menu during a game. The change is an order in the save like any other.

## Step 1: the two experiences

### Life
Camera close on your person, who stays on screen. No full panel is open by default: a narrow strip shows who they are,
who they live with, and what is coming. A moment stops time and appears beside them:

```
  Año 14 · otoño · Ribera                                        [▶ hasta la próxima decisión]

                                        ┌──────────────────────────────────────┐
        (la calle, tu persona           │ La despensa de Bran está abierta      │
         y su casa, de cerca)           │ Hace tres días que en casa no hay pan.│
                                        │                                       │
                                        │ Llevártelo   +300 monedas · riesgo alto│
                                        │ Dejarlo      sigues con hambre         │
                                        │ Avisar a Bran   te lo agradecerá       │
                                        │                                       │
  Tilda, 34 · portera                   │ «Nadie lo sabría.»                     │
  con Holt y dos hijos                  │ Holt aconseja dejarlo.                 │
                                        │              [Que decida Tilda]        │
                                        └──────────────────────────────────────┘
```

- **"Hasta la próxima decisión"** runs days quickly until a moment, a death in the household or the end. It never
  answers for you.
- The activity list of today moves behind a button; it is no longer the first thing you see.
- After a choice with a delayed effect, the strip says so when it lands and names the choice.
- At death: today's farewell, plus the choices that marked the life. You go on as an heir, or stop there.

### Govern
Camera over your town. Time runs by months. Moments do not interrupt: they wait for **the audience**, once a month
and only when there is something to hear, where the petitions of the month are on the table together:

```
  AUDIENCIA DE RIBERA · Año 14, mes 9
  Tesorería 4 200 · Descontento 310 ‰ · Legitimidad 540 ‰ · Grano para 96 días

  1  La ley del año      Subir las obras    pasa por votación · los propietarios se oponen
  2  Guerra con Cenizal  La gente la pide    «su grano es más barato»
  3  Tu casa             Tu hija quiere casarse con Kerr

  Lo que pasó desde la última: dos hurtos, un incendio, el pan subió a 34.
  [Decidir una a una]     [Que decida mi carácter]
```

- **Urgent things do interrupt:** a rising, and warnings of flood, fire, epidemic or eruption in your town.
- The numbers at the top are the ones people will judge you by. Each opens "¿Por qué?" with what moves it.
- You start by choosing a town, and you become the person who rules it. Today the towns have no ruler until the end of
  the first month; with `choices` on they have one from the first day.
- **Losing power is an ending, not a game over.** A page tells your rule: how long, what you passed, who lived and
  died. Then you choose: go on as the fallen ruler (Life), take the seat of whoever replaced you (Govern), or stop.
  If you die and your heir inherits, you go on as the heir.

### Starting a game
The menu asks how you want to play before the island: **Vivir · Gobernar · Juego libre**. Generations and Watch
appear when their steps arrive, not greyed out before.

## Constraints

- The hard rules of `CLAUDE.md`: pure simulation, named streams, conserved coin, fixed daily order, no floats beyond
  `+ - * /`, UI text in Spanish, content in `data/`.
- A new option, `choices`, with its own bit in the save. Bit 29 is taken by the credit branch, so this expects 30;
  the free bit is checked on main at the time. Only one would then be left, so step 1 also reserves the last bit to
  mean "one more word of flags follows".
- Saves without the bit behave exactly as today.
- Other sessions are at work: the lab branch edits the menu and lists "live, govern, watch" as its next step, and the
  credit branch adds loans. The lab should merge first and its session be told this step is taken. "Lend" to a
  neighbour uses the loans of the current cards, not the credit branch.

## Checks

1. **Nothing moves by itself:** with `choices` on, a held seat that leaves every kind of moment to its character gives the
   same history as no seat. Old frozen saves load with the same digest.
2. **Same act, same effect:** for each moment, the same option applied on the same day for a resident and for a player
   leaves the same state. Waiting for the player's answer moves *when* it happens, never *what* happens.
3. **Coin is conserved** through every option, and a save with choices of every kind replays to the same digest.
4. **No powers by accident:** each order is refused in each mode that does not own it.
5. **Rate of decisions**, measured over 16 islands and 60 years of a followed line: a median of at least one a year for
   people aged 16 to 60, and no kind above 25 %. If the island does not offer that many, the number goes to Diego;
   the player is not given extra events to reach it.
6. **Balance:** 50 islands × 100 years and 24 × 200, with and without `choices`. Endings, hunger, riots and population
   must stay within what luck explains; otherwise the rates in the data are tuned, or the result is shown to Diego
   before it is switched on in the game.
7. **By eye:** captures of a moment, an audience and both endings, and one whole life and one whole rule played through.

## Delivery

Four parts, each playable and merged on its own: (1) shared decisions and four life moments in Free play; (2) the Life
screen and the other four; (3) ruler moments and Govern; (4) balance and switching it on for new games.

## Left to the builder

How moments are stored and numbered in the save, exact costs and texts, file layout, transitions and
layout details, and how the camera follows a person.

## Calls made while writing, not by Diego

A reviewer read the draft as a builder would. These answers are mine and open to correction: answers take effect the
next day; either adult answers for a home; what choosing a side in a rising does; stepping down hands power to the
organizer; a mild ruler is also asked about war; the neighbour's plea is a new event for everyone; divine powers stay
in Free play; resident rulers use emergency orders; towns have rulers from the first day; the three old cards stay
player-only for now.

## Later steps, each with its own design

2. **Memory and generations:** ambitions, remembered choices, inherited grudges, a written biography, and Generations.
3. **Watching:** the game finds the most interesting person alive and tells you why; more kinds of story; Watch.
4. **World laws and lives in the lab:** realistic and impossible laws with numbers, not just on and off; the same founder
   or ruler followed across islands; sitting in any seat inside the lab.
