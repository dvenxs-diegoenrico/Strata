# STRATA — Game Design Bible (World & Life Simulator)

Dec 1, 2026 · @Diego Enrico

## 0. Verdict on the Gemini blueprint

The Gemini document gets the direction right but describes a simulation, not a game. Its three layers, its multi-speed clock and its warning to make causes visible are worth keeping. It has no moment-to-moment play, no sense of feel, no answer to "what do I do in minute 5", and several engineering choices that won't scale.

### What holds (kept in this bible)

- **Rules first, story second.** Nothing is scripted; drama comes from state colliding. This stays the core law.
- **Three layers (World / Society / Individual)** that push on each other in both directions.
- **Multi-speed ticking** (hour / month / year). Expanded below into five clocks plus event-driven updates.
- **Rules live in data, not code.** Kept, upgraded into a real rule language (Section 15).
- **Every outcome keeps its cause chain.** Kept and made the backbone of the narrative system.
- **Seeded determinism plus batch runs.** Kept; this is what makes the Experiment Lab and shareable seeds possible.

### What is missing (the gap this bible fills)

| Gap | Why it matters | Where fixed |
| --- | --- | --- |
| No player loop | A sim you only watch is a screensaver. The doc never defines a turn, a decision or a fail state. | §2, §11 |
| Agents have stats but no mind | "Utility AI" alone makes everyone behave the same. No memory, beliefs, grudges, lies or misinformation. | §4 |
| No life arc | Childhood, school, love, kids, aging and inheritance are absent, yet they drive the BitLife-style hook. | §5 |
| One career example | "10 ranks" is stated once with a business track. No exams, patrons, rivals, office politics or track switching. | §10 |
| Economy is one sentence | "Closed loop" with no goods, recipes, prices, banks, credit or black market. | §7 |
| No culture or belief | Religion, language, fashion, rumor and taboo produce the best emergent stories and are missing. | §6 |
| No story detection | It logs events but never finds which ones form a story worth showing the player. | §12 |
| Scale is waved away | It says 10,000+ agents but gives no plan for simulating them at different levels of detail. | §4.6, §15 |
| No creator tooling | The source channels are videos. The game should help players make that kind of video. | §13 |
| No audio, art, UI feel | "Pixel art" is the whole art direction. | §14 |

### What is wrong or risky

1. **Unverified claims about the channels.** Agent counts, the "100x Monte Carlo" claim and the exact Mr. Ranks car-dealer steps are written as fact without sources. Treat them as inspiration, not specs.
2. **The war formula is too thin.** A single weighted sum fires wars like a light switch. Wars need build-up, leaders who decide, propaganda, a casus belli and a way back out (§8).
3. **"Agents calculate utility and migrate"** ignores that real agents lack full information. The interesting behavior comes from people acting on wrong beliefs (§4.4).
4. **React + Canvas + plain objects** will stall past a few thousand full agents. The core needs flat typed arrays in a Web Worker, and Rust/WASM later if needed (§15).
5. **A strict double-entry ledger for every coin, every hour** is correct but costly. Use it for named agents and firms; aggregate pools for background population.
6. **Five milestones jump from 500 agents to a full game.** Milestone 4 alone (renderer + UI + spotlight) is months of work. §17 replaces it with 14 smaller, testable milestones.
7. **Formatting debris.** A stray closing code fence and a summary naming a file that doesn't match the upload. Minor, but a sign the doc was not reviewed against itself.

## 1. Vision and design pillars

**STRATA** (working title) is a living world of thousands of simulated people. You live one life inside it, then your children's, while history happens around you and because of you. Pitch line: *"Every life is a career ladder. Every world is an experiment. Every story actually happened."*

### The fantasy, in one paragraph

You are born a fisherman's daughter on a volcanic island in year 212. The game rolls your parents, your town's laws and a drought already in progress. You learn to read because a monk happens to live next door. At 19 you are a Rank 2 clerk at a grain house. At 34 you own it. At 41 a plague kills your partner and the grain price triples, and you choose between hoarding and feeding the town. Your choice is logged. Forty years later your grandson leads a revolt using the hatred your hoarding left behind. You can watch every step of that cause chain.

### Six pillars (every feature must serve at least one)

1. **Truthful causality.** Every event can answer "why?" with a chain the player can click through. No hidden dice that feel like cheating.
2. **One life matters, a million lives exist.** The camera zooms smoothly from planet to person. A single choice by one person can ripple to the macro level.
3. **Ladders with real mechanics.** Each career exposes how its domain actually works (financing, licensing, patronage, leverage), Mr. Ranks style.
4. **Rules are toys.** Any law of the world (money, death, religion, gravity of taxes) can be switched off or bent, then compared, Simulated style.
5. **Long time, deep memory.** Families, grudges, debts, ruins and legends persist for centuries, Petri Planet style.
6. **Every run is a video.** The game records, charts and narrates itself so players can share runs as content.

### What "100x" means in practice

| Axis | Gemini blueprint | STRATA target |
| --- | --- | --- |
| Immersion | Stats and charts | People with memory, beliefs, faces, voices (barks), homes you can enter, a newspaper, rumors, songs about real events |
| Playability | Possess an agent, make rank decisions | 5 modes, a 3-speed loop, 120+ verbs, schemes, negotiation, life goals, lineage, fail states and comebacks |
| Elements | \~40 named mechanics | \~600 data-defined elements: 40 career tracks × 10 ranks, 60+ goods, 80+ mutators, 150+ event types, 40 story patterns, 100+ codex entries |
| Readability | A cause-chain string array | A clickable causal graph, a story detector, auto-spotlight on dramatic people, end-of-life biographies |
| Replay | Monte Carlo win rates | A/B worlds, shareable seeds, scenario challenges, legacy perks, a video export pipeline |

### Who it is for

- **Life-sim players** (BitLife, The Sims, Crusader Kings) who want consequences with depth.
- **Systems nerds** (Dwarf Fortress, Victoria, RimWorld) who want to break rules on purpose.
- **Creators** who watch Petri Planet or Simulated and want to make their own runs into videos.

## 2. Player modes and core loops

STRATA runs one simulation and offers five ways to touch it. All five share the same save file, so a player can switch mid-run.

### 2.1 The five modes

| Mode | You control | You cannot | Fail state | Inspired by |
| --- | --- | --- | --- | --- |
| **Life** | One person's choices at decision points | Other people's minds | Death (then pick an heir or end) | BitLife, Mr. Ranks |
| **Dynasty** | A family line across generations; you hop to an heir at death | Direct control of non-heirs | Line extinct or disowned | Crusader Kings |
| **Patron** | A faction, firm or church as an institution (budget, laws, hires) | Individual members' private choices | Institution dissolves | Victoria, Suzerain |
| **Observer** | Camera, time, spotlight, charts only | Anything in the world | None | Petri Planet videos |
| **Lab** | World rules before and during a run; A/B splits; batch runs | Story outcomes directly | None, or custom win conditions | Simulated videos |

Scenario mode wraps any of these with a fixed seed, a goal and a par score (for example: "Reach Rank 8 Banker before age 45 in a world with no inheritance").

### 2.2 Three loops at three speeds

**Moment loop (seconds to minutes, Life mode).** The world runs at a chosen speed. A **decision card** pauses it when something needs you: a job offer, a bribe, a fight, a proposal. You pick from 2–6 options, each showing known costs, a risk band and your character's gut feeling. You can also act freely from the verb wheel (§11) at any time.

**Season loop (in-game months).** You set a **plan**: where you work, what you study, who you court, what you save. Each month a short ledger reports cash flow, skill gain, relationship shifts and rumors heard. Goals tick forward or slip.

**Life loop (in-game decades).** Ambitions you picked at 16 and revise at life stages: "own a ship", "become bishop", "avenge my father". Ranks, marriage, children and reputation accumulate. At death you get a biography, a legacy score and the choice of heir.

### 2.3 Time control

- Speeds: pause, 1 day/s, 1 week/s, 1 month/s, 1 year/s, plus **Skip to next decision** and **Skip to milestone**.
- **Auto-pilot with guardrails**: your character follows your plan and only interrupts for decisions above a threshold you set ("interrupt me only for life-changing events").
- **Rewind is off by default.** In Lab and Observer modes, seeds can be replayed and forked at any date.

### 2.4 Goals, so there is always something to do

Goals come from four sources, never from hand-written quests:

1. **Needs** (hunger, shelter, debt due) create urgent short goals.
2. **Ambitions** chosen by the player create long goals with milestone steps generated from the career data.
3. **Opportunities** spotted by the simulation (an empty shop, a dying master without an heir, a war contract) appear as optional leads.
4. **Threats** (a rival's scheme, a creditor, a rising flood) appear as warnings with a countdown.

A side panel shows at most 3 active goals and 3 leads so the player is never lost.

## 3. World layer: the Petri dish

The world is a hex map of 64–256 × 64–256 tiles (default 128 × 128, about 16,000 tiles), generated from a seed. Every tile is a small record of terrain, climate and resources. People, buildings and borders sit on top of it.

### 3.1 Generation pipeline (all seeded)

1. Tectonic plates → height map → mountains, volcano hotspots, fault lines.
2. Sea level → coasts, islands, harbors (harbor quality from coast shape).
3. Wind + latitude → temperature and rainfall → rivers flow downhill into lakes and seas.
4. Biomes (14 types) from temperature × rainfall × height.
5. Resource deposits by geology: iron near old mountains, salt on dry coasts, clay on river bends, oil in sediment basins.
6. Wildlife and disease reservoirs by biome (malaria in wet lowlands, plague rodents near grain stores).
7. Starting bands of people placed where water and food overlap.

Map presets: **Island** (Petri Planet classic), **Twin Valleys** (two factions, one river), **Archipelago**, **Continent**, **Ring World** (no edges), **Custom painter**.

### 3.2 Tile state (per tile, updated on the slow clock)

| Field | Range | Changes when |
| --- | --- | --- |
| elevation, terrain | fixed (except quakes, eruptions, sea rise) | disasters |
| soilFertility | 0–100 | over-farming lowers, fallow and manure raise, floods reset |
| water (surface, ground) | 0–100 | rain, drought, wells, dams upstream |
| forest | 0–100 | logging, fire, regrowth (decades) |
| resource stocks | per deposit, finite or renewable | mining, fishing, regrowth |
| pollution | 0–100 | industry, mining, cities; lowers health and yield |
| owner, claimant | ids | purchase, conquest, inheritance |
| improvements | list | farms, roads, walls, mines, ports |
| diseaseLoad | 0–100 | density, sanitation, climate |

### 3.3 Climate and seasons

- Four seasons with planting and harvest windows per biome. A late frost or dry spring changes harvest by ±40%.
- Multi-year cycles (an El Niño-like oscillation) shift rain bands every 3–7 years, so famines cluster and people remember them.
- Long-term drift: optional climate change driven by total industry emissions, raising sea level tile by tile.

### 3.4 Ecology (kept simple on purpose)

Fish stocks, game animals and forests follow a logistic regrowth curve. Over-harvest past the curve's peak collapses them for decades. This produces "tragedy of the commons" stories without scripting: a fishing town booms, over-fishes, then empties out.

### 3.5 Disasters (each with build-up and warning signs)

| Disaster | Warning signs | Effects | Long tail |
| --- | --- | --- | --- |
| Volcano | tremors, smoke, wells warming (months ahead) | tiles destroyed, ash lowers yield in a radius | very fertile soil after 20 years |
| Earthquake | none, or small foreshocks | buildings fall by quality, fires | rebuilding boom, builder demand |
| Flood | heavy rain upstream, deforestation | crops and stores lost, disease rises | silt raises fertility |
| Drought | low rain 2+ seasons | yield falls, wells dry | migration, banditry |
| Wildfire | dry season + forest + wind | forests and towns burn | regrowth, timber shortage |
| Epidemic | trade from infected regions, crowding, rats | SIR spread on the contact network | orphans, labor shortage, wage rise |
| Locusts / blight | warm wet spring, monoculture | one crop type fails | diet shift, price shock |
| Storm / tsunami | season, coast | ports and fleets lost | insurance and guild collapse |
| Meteor (mutator only) | astronomers notice years ahead | crater, winter for 2–5 years | cults, new religions |

Every disaster has a rumor phase before it hits. Educated or superstitious people react to signs differently, which is drama in itself.

### 3.6 Built world

Buildings are real objects with owner, condition, capacity and upkeep. A house decays if unmaintained; an abandoned city becomes ruins that later players can dig into (artifacts, lost knowledge scrolls, §9). Roads lower travel cost and spread both trade and disease.

## 4. Agents: minds, not stat blocks

Each person has a body, a mind, a wallet, a social web and a memory. They act on what they believe, not on the true state of the world. That gap between belief and truth is the main source of drama.

### 4.1 Body

- Age, sex, genetics (height, base health, 6 heritable aptitude seeds), appearance traits used for portraits.
- Health 0–100, plus named conditions (injury, chronic illness, pregnancy, addiction, disability) each with its own effects and treatment.
- Energy, hunger, thirst, sleep debt, stress, pain.
- Fertility curve by age; mortality from a base curve times conditions, diet, danger and medicine level.

### 4.2 Personality and values

- **Big Five** traits (openness, conscientiousness, extraversion, agreeableness, neuroticism), 0–100, partly inherited, partly shaped by childhood events.
- **Values** (10 weights): wealth, status, family, faith, freedom, order, fairness, loyalty, knowledge, pleasure. They decide what "winning" means to each person.
- **Quirks** (pick 0–3 from \~80): greedy, pious, coward, gambler, honest-to-a-fault, vengeful, charismatic stutterer, night owl, hoarder...
- **Risk appetite** and **time preference** (spend now vs save) as separate numbers; they drive economic behavior.

### 4.3 Skills

\~45 skills in 7 families (Labor, Craft, Trade, Mind, Social, Martial, Dark). Each grows with practice and teaching, decays with disuse, and has a ceiling set by aptitude. Teaching is a real action between two agents, so knowledge spreads along social ties (§9).

### 4.4 Beliefs and knowledge (the key upgrade)

Each agent holds a small **belief store**: a list of facts with confidence and source.

- "Grain price in Portsmere ≈ 14" (source: trader, 2 months old, confidence 0.6)
- "Ines stole from me" (source: rumor from Paolo, confidence 0.4)
- "The volcano is angry" (source: priest, confidence 0.9)

People decide from beliefs. Beliefs come from seeing, being told, reading and the news. They go stale and can be false. Lies, propaganda, rumors and fake news are simply false beliefs spread on purpose. This makes information a resource: spies, newspapers and gossip all matter mechanically.

**Implementation note (v1).** Beliefs are only suspicions about who committed a theft, with a strength and a registry of tales; they spread by weekly retelling along opinion links and change opinions and standing. Price beliefs and lies on purpose do not exist yet. See `docs/PROGRESS.md`, milestone 10.

### 4.5 Memory and emotion

- **Episodic memories**: up to \~40 salient events per person ("was beaten by Marco", "saved by a stranger in the flood"), each with emotional weight that fades unless reinforced.
- **Opinions** of other people, from −100 to +100, built from shared memories, kinship, faction and attraction.
- **Mood** = weighted sum of needs met, recent memories and stress. Low mood raises chances of quitting, crime, drinking, conversion or revolt.
- **Grudges and debts of honor** persist and can be inherited by children ("your grandfather ruined mine").

### 4.6 Decision-making

Agents use **utility AI with personality weights**, constrained by beliefs:

1. Generate candidate actions from location, role and needs (usually 5–20).
2. Score each: expected benefit to their values − cost − risk × (1 − risk appetite) + habit bonus + social pressure.
3. Add a small seeded noise so twins differ.
4. Pick the best, or the second best if a "blind spot" quirk applies.

Big life choices (marry, migrate, convert, join a rebellion, start a business) use a slower **deliberation** check, once a season, with a threshold so people don't flip-flop.

### 4.7 Level of detail: how 50,000 people stay fast

| Tier | Who | Sim depth | Clock | Typical count |
| --- | --- | --- | --- | --- |
| **T0 Protagonist** | the player's character | everything, every hour | hourly | 1 |
| **T1 Named** | family, rivals, coworkers, leaders, anyone the player met | full mind, memory, beliefs | daily | 200–2,000 |
| **T2 Local** | people in active towns | needs, job, opinions, light memory | weekly | 5,000–20,000 |
| **T3 Statistical** | everyone else | counted as cohorts (age × class × job × place) | monthly | 100,000+ equivalent |

**Promotion:** when the camera, a story or the player touches a T3 cohort, one member is "materialized" with plausible history generated from the cohort's stats. **Demotion:** when nobody looks for years, a T2 agent is folded back into a cohort while keeping their record. This is how the Spotlight can zoom into any dot and find a real person.

## 5. Life engine: cradle to grave to legacy

A life is split into eight stages. Each stage changes which verbs, risks and goals are available, so a single run feels like several games in sequence.

| Stage | Ages | Player controls | Key systems | Signature moments |
| --- | --- | --- | --- | --- |
| Infancy | 0–4 | nothing (summary card) | parents' care, nutrition, disease | survives a famine or not |
| Childhood | 5–12 | small choices (play, obey, sneak, study) | aptitude shaping, first friends and bullies | finds a mentor, witnesses an event |
| Youth | 13–17 | school track, apprenticeship, first job, first crush | exams, guild intake, gang recruitment | chosen or rejected by a master |
| Young adult | 18–29 | career entry, housing, partner, migration | Rank 1–3, credit history starts | first big risk |
| Prime | 30–49 | full verb set, family, business | Rank 4–7, children, debt leverage | the defining gamble |
| Elder | 50–64 | power and patronage, succession planning | Rank 7–10, health decline | passing the torch, or refusing to |
| Twilight | 65+ | will, memoirs, last favors | dementia risk, inheritance law | deathbed confession or reconciliation |
| Legacy | after death | choose heir, read biography | estate split, reputation carries over | the family's name rises or falls |

### 5.1 Family and household

- Households share a budget, a home and chores. Parents choose how much to invest in each child (school, dowry, apprenticeship).
- Kinship is a full family tree with in-laws, adoption, step-families and illegitimate children (hidden until revealed).
- Family **reputation** and **feuds** are inherited and can be changed by marriage alliances.

### 5.2 Relationships and romance

- Relationship types: acquaintance, friend, best friend, rival, enemy, mentor, protégé, lover, spouse, ex, co-conspirator.
- Attraction uses traits, status, proximity and shared values. Courtship is a short sequence of interactions with chances of rejection and gossip.
- Marriage rules come from culture: arranged vs free choice, dowry or bride-price, monogamy or not, divorce allowed or not. These are mutators too.
- Affairs, secrets and blackmail live on top of the belief system (§4.4).

### 5.3 Education

Schools, temples, guild apprenticeships, universities and self-study (books) all exist as places with capacity and cost. Literacy changes what beliefs a person can access. Exams are real events with pass thresholds and possible cheating.

### 5.4 Health and death

Causes of death are tracked and charted: old age, famine, plague, war, murder, accident, childbirth, execution. Medicine level (§9) shifts every curve. Funerals are social events where opinions, alliances and inheritances get settled.

### 5.5 Inheritance and legacy

- Estate splits follow law: primogeniture, equal split, gavelkind, state seizure, or by will. Contested wills go to court.
- **Legacy points** come from wealth left, children raised, rank reached, institutions founded, lives saved, and how you are remembered (the chronicle's tone about you).
- Legacy unlocks small **heirloom perks** for the next life: a family trade secret, a library, a name that opens doors, a curse that closes them.

### 5.6 Life goals (ambitions)

At 16 and at each stage change, pick up to 2 ambitions from a list filtered by values (around 60 total). Examples: *Own land*, *Master a craft*, *Reach Rank 10 in any track*, *Found a religion*, *Never be poor again*, *Raise five children*, *Destroy the Varela family*. Ambitions give clear long goals and score the life at the end.

## 6. Society: culture, belief, institutions, law

Culture is a bundle of norms that spreads, mutates and clashes like a living thing. Institutions are organizations with budgets, members and rules. Together they turn a crowd into a civilization.

### 6.1 Culture as data

Each culture has \~25 norm sliders that agents inherit and can drift from: attitude to debt, honor vs law, family size, women's work, alcohol, outsiders, violence, merit vs birth, cleanliness, display of wealth. Cultures also carry a **language** (mutual intelligibility affects trade and rumor spread), naming patterns, cuisine (diet shapes health) and architecture style (shapes the renderer).

- **Drift:** isolated groups drift apart over generations; this is how new cultures and dialects split.
- **Mixing:** cities and marriages blend cultures; frontier towns produce hybrid norms.
- **Fashion:** a fast layer of trends (clothes, names, music) copied from high-status people. Pure flavor, but it makes eras look different.

### 6.2 Religion and ideology

- Religions are generated with tenets (5–8 from \~60): sacred animal, forbidden food, holy day, afterlife type, clergy celibacy, attitude to usury, to science, to violence.
- Belief strength per agent rises with ritual, community and miracles (any coincidence the agent's belief system reads as divine). It falls with education, hardship blamed on gods, and scandal.
- Prophets emerge: a charismatic agent with high faith and a traumatic memory can found a sect. Schisms happen when tenets clash with a new reality (for example, a ban on lending during a credit boom).
- Secular ideologies (mercantilism, egalitarianism, nationalism, technocracy, anarchism) use the same engine.

### 6.3 Institutions

Guilds, churches, banks, universities, armies, police, courts, newspapers, gangs, secret societies, charities, trade companies, political parties. Each one is a mini-agent with:

- members and a rank ladder (this is where most career tracks live, §10),
- a treasury, assets, debts,
- a charter of rules (entry requirements, dues, privileges),
- goals and a leader who decides,
- reputation with each faction and class.

Institutions can be founded, captured, corrupted, reformed, merged or dissolved by agents, including the player.

### 6.4 Law, crime and justice

- **Laws** are concrete rules with a penalty, an enforcement level and a corruption level. Example: *Smuggling salt: fine 3× value, enforcement 40%, bribable*.
- **Crime** is chosen by agents when need + opportunity + low risk + low morals outweigh the law. Crimes create witnesses, evidence and **heat** (how hard police look for you).
- **Justice pipeline:** report → investigation (police skill vs your concealment) → arrest → trial (judge bias, lawyer skill, evidence, bribes) → sentence → prison (with its own social life and career track) → release with a record.
- **Organized crime** grows where the state is weak or prohibits something people want. Prohibition mutators (alcohol, gambling, a drug) reliably spawn black markets and gangs.

**Implementation note (v1).** Two crimes exist, theft and tax evasion, chosen weekly or monthly from need and morals; a watch paid from the town treasury sets the chance a crime is noticed, and fines refill the treasury. No witnesses, trial stages, prison or organized crime yet. See `docs/PROGRESS.md`, milestone 9.

### 6.5 Class and mobility

Class is calculated, not assigned: wealth, occupation, education, family name and culture's view of birth vs merit. A caste mutator can lock it. Mobility statistics are charted per generation so the Lab can answer "does this rule set let the poor rise?"

### 6.6 Rumor and media

Rumors are beliefs that spread along social ties with mutation (each retelling can distort numbers or names). Newspapers, once invented, broadcast beliefs to all literate readers, with an owner whose bias colors them. Later tech brings radio and an internet-like feed with viral spread and filter bubbles.

## 7. Economy: things, prices, money, debt

The economy is built from physical goods made by recipes, traded in local markets, paid for with money that someone created, often on credit. Prices are never set by designers; they come out of supply, demand and belief.

### 7.1 Goods and production chains

\~60 goods in 6 tiers. A recipe = inputs + labor-hours + skill + tool + building → outputs, with quality depending on skill and tool.

| Tier | Examples | Typical recipe |
| --- | --- | --- |
| Raw | grain, fish, timber, ore, clay, wool, salt, oil | tile + labor + season |
| Basic | flour, planks, bricks, iron, cloth, salt fish | raw + workshop |
| Goods | bread, tools, furniture, clothing, pottery, beer | basic + craftsman |
| Complex | ships, guns, books, clocks, medicine, machines | goods + specialist + tech |
| Luxury | jewelry, art, spices, fine wine | rare inputs + master + status demand |
| Services | healthcare, schooling, transport, legal, entertainment, insurance | labor + license + building |

Goods spoil (fish in days, grain in years), wear out (tools) and can be stored, stolen, taxed or smuggled.

### 7.2 Markets and prices

- Each town has a market with a simple **order book**: buyers post max prices, sellers post min prices, trades clear daily. Named agents trade individually; cohorts trade as aggregated orders.
- Price signals travel only as fast as traders and news (§4.4). Arbitrage between towns is real gameplay for merchant tracks.
- **Implementation note (v1).** The campaign keeps one grain price per town, not an order book. Merchants of rank 3 or more arbitrage that price across islands with the price the port opened the month with, so a voyage can lose money. See `docs/PROGRESS.md`, milestone 7.
- Price controls, monopolies, cartels, hoarding and speculation are all agent actions with clear effects.

### 7.3 Money and banking

| Era or mutator | Money form | Who creates it | Typical crisis |
| --- | --- | --- | --- |
| No money | barter + reputation ledger | nobody | coordination failure, gift-debt feuds |
| Commodity | grain, salt, shells | producers | harvest shocks change money supply |
| Coin | gold and silver | mints, the state | debasement, coin clipping |
| Bank notes | paper backed by reserves | private banks | bank runs |
| Fiat | state paper | central bank | inflation, hyperinflation |
| Digital / time | balances, lifespan units | protocol or mutator | hacks, bubbles, "time theft" |

Banks hold deposits, keep a reserve ratio and lend. Lending creates money; defaults destroy it. This is how booms and crashes emerge from agent behavior instead of a scripted event. The double-entry ledger tracks every balance so money is always explainable.

### 7.4 Credit, debt and risk

- Loans have principal, rate, term, collateral and covenants. Credit score comes from repayment history and collateral.
- Interest rates float with the central bank (if any), bank reserves and default rates.
- **Leverage** is the core mid-career mechanic: borrowing to buy stock (Floor Plan), land or a ship multiplies gains and losses. Margin calls and repossessions are decision cards.
- Insurance, futures contracts and joint-stock companies appear with technology, each opening new careers and new crashes.

### 7.5 Firms

A firm is an institution (§6.3) with a P&L statement updated monthly: revenue, wages, inputs, rent, interest, tax, profit. Firms hire from the labor market, set wages, choose what to produce, expand, merge and go bankrupt. Bankruptcy liquidates assets to creditors in law-defined order.

### 7.6 Labor

Jobs are slots with requirements (skill, license, guild membership, class). Agents search by belief about wages. Unions, strikes, lockouts, child labor laws, slavery (as a historically real mutator that the game frames critically), automation and unemployment are all modeled.

### 7.7 Taxes and the state budget

Tax types: head, land, income, sales, trade tariff, wealth, inheritance, tithe. Evasion rises with rate and falls with enforcement. Spending: army, police, courts, roads, schools, welfare, debt service, the ruler's palace. When the treasury runs dry, the state prints, borrows, defaults or raises taxes, each with known consequences.

**Implementation note (v1).** Each town has a treasury, filled by a wealth levy, an estate levy and a merchant tariff, and spent on alms and on works that pay wages. No ruler or debt yet; evasion and enforcement arrive with milestone 9. See `docs/PROGRESS.md`, milestone 8.

### 7.8 Shadow economy

Smuggling, counterfeit, loan sharks, protection rackets, fencing stolen goods and black markets for banned goods. They grow with prohibition, high tariffs and weak enforcement, and they have their own careers (§10).

## 8. Politics, factions, diplomacy, war

Power is held by people inside institutions, not by abstract nations. A war starts because a specific ruler, pushed by specific interest groups, believes it will pay. That makes every war explainable and every war stoppable.

### 8.1 Polities and government

Government forms (each a preset of rules, all editable): band, chiefdom, monarchy, theocracy, oligarchy, merchant republic, democracy, one-party state, military junta, anarchist commune, corporate state.

Each polity has:

- **Offices** (ruler, council seats, ministers, judges, governors, generals), each a Rank 7–10 slot in a career track.
- **Succession rules** (heredity, election, appointment, combat, lottery) with legitimacy scores.
- **Laws** from a catalog of \~120 (taxes, property, speech, religion, labor, borders, marriage, weapons, drugs).
- **Interest groups** (landowners, merchants, clergy, soldiers, workers, peasants, intellectuals, criminals) with clout = wealth + numbers + organization + guns.

### 8.2 How laws change

A law change needs a proposer, a path (decree, vote, referendum, revolution) and enough clout behind it. Every law change redistributes winners and losers, who remember it. Legitimacy drops when promises break or results disappoint.

**Implementation note (v1).** One ruler per town (heir or richest head), legitimacy that unrest and riots wear down, deposition below a floor, and a single law, the wealth-levy rate, set by the ruler's values. No interest groups, vote or referendum yet. See `docs/PROGRESS.md`, milestone 12.

**Implementation note (v2).** Three interest groups (owners, people, faithful) with clout, four statutes, and the three paths decree, council vote and referendum chosen by the ruler's legitimacy. See `docs/PROGRESS.md`, milestone 13.

### 8.3 Stability, unrest, revolution

**Unrest** per region rises with hunger, unemployment, tax burden, religious and ethnic tension, injustice memories, and rumors. It falls with welfare, bread and circuses, repression (short term) and legitimacy. Above thresholds: protests → strikes → riots → rebellion → civil war. Each step needs **organizers**, real agents with grievances and charisma. Remove or co-opt them and it can fizzle.

**Implementation note (v1).** Unrest is a per-town number driven by hunger, levies, inequality and relief, with protests and riots that redistribute coins. No organizers, factions, rulers or legitimacy yet. See `docs/PROGRESS.md`, milestone 11.

**Implementation note (v2).** A seething town under an illegitimate ruler gets a real organizer; monthly rounds with casualties end in rebel victory, government victory or a stalemate with concessions. See `docs/PROGRESS.md`, milestone 14.

### 8.4 Diplomacy

Relations between polities: trade deals, alliances, marriages between ruling families, tribute, vassalage, embassies, spies, hostages. Opinion is built from shared history, trade dependence, ideology and the personal opinions of the leaders. Treaties are contracts with terms and break costs.

**Implementation note (v1).** Each pair of towns has a relation (-1000..1000) warmed by sea trade and cooled by covetousness and scapegoating; warm pairs sign a trade pact that waives the merchant tariff. See `docs/PROGRESS.md`, milestone 15.

### 8.5 War (replacing the single WarScore formula)

1. **Grievance builds:** resource pressure, border incidents, insults, religious duty, a claimant's rights.
2. **Hawks and doves argue:** interest groups lobby the ruler; the ruler's personality and beliefs about enemy strength (possibly wrong) decide.
3. **Casus belli and propaganda:** war needs a stated reason; propaganda shifts public belief and recruits.
4. **Mobilization:** men leave jobs (labor shortage), the treasury borrows, prices rise.
5. **Campaigns:** armies move on the map with supply lines, morale, generals' skill, terrain, season and disease (which kills more than battles).
6. **Battles:** resolved by a fast auto-battle with a visible breakdown (numbers, morale, terrain, tactics, luck). Optional watchable mode.
7. **Peace:** war exhaustion on both sides leads to negotiation: land, reparations, hostages, religious terms. Or collapse.
8. **Aftermath:** veterans with trauma and skills, widows, debt, borders that become new grievances, heroes and war songs.

**Implementation note (v1).** Steps 1, 2, 3 (as a stated reason), 4 (paid mobilisation only), 5 (monthly rounds, no map) and 7 exist; battles are one momentum counter, no aftermath yet. See `docs/PROGRESS.md`, milestone 15.

### 8.6 Espionage and intrigue

Spies plant and steal beliefs: forge documents, spread rumors, recruit insiders, sabotage, assassinate. Counter-intelligence has its own career. Schemes (§11.3) use the same machinery at personal scale: a disinherited son plotting against his brother is a tiny war.

## 9. Knowledge and technology: alive, so it can die

Technology is not a tree you buy with points. It is knowledge held in people's heads, books and institutions. If those die, burn or are banned, the knowledge goes with them.

### 9.1 How knowledge exists

- Each **technique** (\~150, from "pottery" to "steam engine" to "vaccines" to "networked computers") has prerequisites, a difficulty and an upkeep: how many active practitioners and what infrastructure it needs to survive.
- A region "has" a technique if enough living practitioners or readable books exist there. Below the upkeep threshold, it decays over years, then is lost.
- Practitioners teach apprentices (one-to-one, slow), schools teach classes (faster, needs literacy), books store it (needs literacy and survives the author, but can burn).

### 9.2 How discoveries happen

Each year, every skilled agent rolls for insight in their field. Odds rise with skill, curiosity, free time, funding, contact with other experts (cities, universities, letters) and problems that need solving (famine pushes agronomy, war pushes metallurgy). Discoveries can be kept secret (a guild's edge), patented (if the law exists) or published.

### 9.3 Diffusion and loss

- Knowledge spreads along trade routes, migration, conquest and books.
- It is lost through plague killing experts, war burning libraries, religious bans, guild secrecy dying with the last master, and brain drain.
- Ruins can hold **lost knowledge** that a later scholar can rediscover: a strong "Renaissance" story generator.

### 9.4 Eras (emergent labels, not gates)

The chronicle names eras after the fact by what spread: Stone, Bronze, Iron, Sail, Print, Steam, Electric, Information. A world can skip, mix or fall back. A printing press in a world without paper does nothing; a mutator can give gunpowder to a stone-age world to see what happens.

### 9.5 Technology changes careers

Every technique adds, removes or changes jobs and ranks. Printing creates journalists and censors. Railways ruin canal boatmen. Banking tech unlocks Rank 6+ finance. This keeps career ladders tied to history, so a player's planned life can be wrecked or saved by an invention.

## 10. Career and rank engine: the Mr. Ranks layer

Every way to rise in this world is a ladder of 10 ranks, and every rank teaches one real mechanic of how that domain works. Climbing changes your verbs: you go from selling your time, to selling skill, to controlling people, to controlling capital, to writing the rules.

### 10.1 The universal shape of a ladder

| Rank band | What you trade | New verbs | Typical gate |
| --- | --- | --- | --- |
| 1–2 Labor | time and energy | work, learn, network | age, health, a vacancy |
| 3–4 Skill | expertise and information | negotiate, specialize, moonlight | exam, license, mentor's word |
| 5–6 People | other people's time | hire, fire, delegate, set wages | capital or credit, reputation |
| 7–8 Capital | leverage and risk | borrow big, acquire, lobby, monopolize | net worth, patron, connections |
| 9–10 Rules | laws, markets, beliefs | write regulation, crash or bail out, start eras | office, institution capture, legend status |

### 10.2 Gate types (data-defined)

Gates combine any of: **minimum stat** (skill, age, health), **credential** (exam, license, degree, ordination), **capital** (cash, collateral, credit score), **reputation** (per audience: street, guild, court, public), **sponsor** (a higher-rank agent who vouches for you and expects favors), **vacancy** (someone must leave, retire, die or be pushed out), **membership** (guild, party, family, church), **secret** (you must know a hidden mechanic), **law** (must be legal for your class, sex, religion, unless a mutator changes it).

Competition is real: other agents want the same slot. Promotions go to the best candidate as judged by the decision-maker, whose biases you can learn and exploit.

### 10.3 Worked example: Trade track (merchant → magnate)

| Rank | Title | Hidden mechanic unlocked (codex card) | Main risk |
| --- | --- | --- | --- |
| 1 | Porter | Where goods actually go and who skims | injury, being cheated on wages |
| 2 | Stall hand | Customers pay for trust, not price | theft, bad days |
| 3 | Peddler | Price gaps between towns (arbitrage) | bandits, stale price beliefs |
| 4 | Shopkeeper | Inventory turns: margin × speed beats margin alone | spoilage, rent |
| 5 | Wholesaler | **Trade credit**: buy now, pay in 90 days, sell in 30 | buyer default chain |
| 6 | Merchant house | **Floor-plan financing**: the bank owns your stock until it sells | rate spikes, margin calls |
| 7 | Trading company | Shares and insurance spread risk to others | fraud, fleet loss |
| 8 | Magnate | Monopoly and vertical integration: own the road, not the cart | antitrust, rivals' sabotage |
| 9 | Banker-patron | Credit is power: who you lend to wins elections | bank run |
| 10 | Shadow architect | Write tariffs and charters that favor your house | revolution, history's judgment |

### 10.4 Track catalog (42 tracks in 8 families)

| Family | Tracks | Rank 1 → Rank 10 example |
| --- | --- | --- |
| Land | Farmer, Herder, Fisher, Forester, Miner | Day laborer → Land baron controlling grain prices |
| Craft | Smith, Builder, Tailor, Brewer, Artisan, Engineer | Apprentice → Industrialist owning a factory town |
| Trade | Merchant, Shipper, Banker, Insurer, Real estate | Porter → Shadow architect (above) |
| State | Bureaucrat, Tax collector, Diplomat, Politician, Judge | Scribe → Chancellor writing the constitution |
| Force | Soldier, Sailor, Police, Mercenary, Spy | Recruit → Marshal who can stage a coup |
| Mind | Healer, Scholar, Teacher, Inventor, Lawyer | Herb gatherer → Royal physician or Nobel-level founder |
| Faith & Culture | Priest, Monk, Prophet, Artist, Entertainer, Journalist | Acolyte → Pontiff, or Street singer → Voice of the age |
| Shadow | Thief, Smuggler, Loan shark, Gang boss, Fixer | Pickpocket → Kingpin who owns the police chief |

Tracks connect. A Rank 6 smuggler can go straight into the State family at Rank 4 if he buys a pardon and an office. A Rank 8 soldier can switch to politics with "war hero" reputation. **Track switching** is shown as bridges on the career map.

### 10.5 Inside a rank: what you actually do

Each rank has 3–6 **rank actions** with outcomes driven by stats and the world. Examples for Rank 6 Merchant house:

- *Take a floor-plan line* (choose size; monthly interest shows live).
- *Bid for the army supply contract* (sealed bid vs rivals; bribes optional).
- *Hedge the grain harvest* (forward contract with a farmer).
- *Poach a rival's best clerk* (offer wage; rival may retaliate).
- *Open a branch in another town* (needs a trusted manager: family or loyal hire).

### 10.6 The Hidden Mechanics Codex

Each rank reveals 1–3 codex cards explaining a real mechanic in plain words with a small diagram from your own run's data ("Your shop turned inventory 9 times this year; your rival 4 times. That's why he's poorer despite higher prices"). There are 400+ cards across tracks. Collecting them across lives is meta-progression and the main teaching hook, exactly what makes Mr. Ranks videos addictive.

### 10.7 Office politics and rivals

Every workplace has a boss, peers and juniors with opinions of you. Rivals scheme (steal credit, spread rumors, sabotage). Allies cover for you. Mentors sponsor you but expect loyalty. A promotion can be lost to the boss's nephew. All of it is the same opinion and belief machinery from §4.

### 10.8 Falling down

Demotion, firing, scandal, bankruptcy, prison and disability drop you ranks. Each fall leaves you something: skills, contacts, secrets, a story. Comebacks are designed in: "Rank 9 to prison to Rank 7 in the shadow track" is a great life.

## 11. Player verbs, decisions and consequences

The player acts through the same action system as every agent, with better information and a UI. Nothing the player does is a special case in code; that guarantees AI agents can do the same things to the player.

### 11.1 The verb wheel (\~120 verbs in 10 groups)

| Group | Sample verbs |
| --- | --- |
| Body | eat, rest, train, seek doctor, drink, flee, fight |
| Work | apply, work shift, ask raise, quit, strike, moonlight, slack off |
| Learn | study, apprentice, read, experiment, teach, cheat on exam |
| Social | chat, befriend, flirt, propose, gossip, insult, apologize, gift, host feast |
| Family | have child, adopt, educate, arrange marriage, disown, write will |
| Money | buy, sell, save, lend, borrow, invest, insure, hide cash, gamble |
| Business | found firm, hire, fire, set price, expand, merge, declare bankruptcy |
| Civic | vote, petition, join party, run for office, protest, donate, inform police |
| Faith | pray, convert, preach, tithe, pilgrimage, found sect |
| Shadow | steal, smuggle, bribe, blackmail, forge, threaten, hire thug, poison, flee country |

Verbs appear only when possible (location, rank, skill, law, tech), so the wheel always shows a small, relevant set.

### 11.2 Decision cards

When the world needs the player, it pauses with a card:

- **Situation** in 1–2 sentences, with the people involved (portraits, opinion of you).
- **Options** 2–6, each showing known cost, a risk band (low / medium / high / unknown) and which values it serves.
- **Gut feeling**: a hint from your character's own beliefs, which may be wrong.
- **Advisors**: if you have a spouse, mentor or lawyer, each gives a short opinion colored by their own interests.

Example: *"The inspector found 40 sacks of untaxed salt in your warehouse. He hints that 'paperwork gets lost.'"* Options: pay the bribe (cash −60, heat −10, corruption memory +1), refuse and pay the fine (cash −180, honest reputation +5), threaten him (requires gang ally), blame your clerk (clerk's opinion −80, he may testify later).

### 11.3 Schemes (multi-step plans)

Long plans like *ruin a rival*, *seduce for a secret*, *take over the guild*, *rig the election*. A scheme has stages, needs agents (accomplices), accumulates **exposure** each step and can be discovered. Agents run schemes against the player too, and you see them only as rumors and odd behavior until they land.

### 11.4 Negotiation

A short exchange for deals, wages, loans, peace terms and marriages. Each side has a hidden reservation point drawn from beliefs and needs. Moves: offer, counter, add sweetener, threaten, appeal to values, walk away. Charisma, information and leverage shift the zone of agreement. Lies are allowed and remembered.

### 11.5 Contracts

Employment, loans, leases, partnerships, marriage terms and treaties are contract objects with clauses, durations and break penalties. Courts enforce them only as well as the local justice system works.

### 11.6 Consequence design rules

1. Every choice changes at least one number the player can see and one memory someone holds.
2. Delayed consequences are flagged in the chronicle when they finally land: *"This is because of the bribe in 1243."*
3. No choice is free of trade-offs; no option is a trap without a visible risk band.
4. Reputation is per audience: what helps on the street can hurt at court.

## 12. Emergent narrative: finding the story in the noise

A simulation produces millions of events; a game must show the 20 that matter. STRATA does this with three systems: a causal event graph, a story sifter that matches patterns in it, and a director that points the camera and writes the text.

### 12.1 The causal event graph

Every event is a record: id, time, place, type, actors, values changed, and **causes** (links to earlier events or state conditions that made it happen). Example chain the player can click backward:

> Bakery closed ← owner bankrupt ← flour price ×3 ← harvest −55% ← drought year 2 ← oscillation shifted rain south.

Only significant events keep full cause links (filtered by an importance score); routine events are aggregated into daily counters to save memory.

### 12.2 The story sifter

About 40 **story patterns** are written as queries over the event graph, inspired by research on story sifting in simulation games. Each pattern has roles, a sequence and a drama score.

| Pattern | Shape | Example match |
| --- | --- | --- |
| Rags to riches | low class at 20, top 1% wealth by 50 | the orphan who became a shipping magnate |
| Fall from grace | Rank 8+ then prison or ruin within 5 years | the bishop caught embezzling |
| Revenge | A harms B's kin; B or heir harms A decades later | the grandson's revolt |
| Forbidden love | marriage across feuding families or faiths | the Capulet run |
| Prophet | low-status agent founds a faith that reaches 10% | the fisherman's sect |
| Last of their kind | final practitioner of a technique dies | the last shipwright |
| Hubris | leveraged bet fails after repeated wins | the 3rd margin call |
| Rivalry | two agents trade blows 5+ times | merchants feuding 30 years |
| Betrayal | ally with opinion > 60 harms the other | the partner who sold you out |
| Prodigal return | emigrant returns rich or famous | the son back from the colonies |
| Unlikely hero | low-skill agent decisive in a battle or disaster | the baker who held the bridge |
| Dynasty | one family holds an office 3+ generations | the Varela chancellors |

Matches become **Stories**: bookmarks with a title, cast, timeline and a one-paragraph summary. Players can follow a story like a TV series.

### 12.3 The spotlight director

In Observer and Life modes, a director picks what to show next by drama score, novelty, player interest (what they clicked before) and variety. It can auto-zoom to "the most interesting person alive right now", with a caption: *"Meet Ilse, 34. Seven years ago she swore she'd buy her father's farm back."* This is the Simulated channel's signature move, built into the game.

### 12.4 Text generation

- **Chronicle**: a year-by-year history written from event templates with variation, tone by the narrator's culture (a priest's chronicle praises faith, a merchant's counts coin).
- **Biographies** at death, **obituaries** in the in-world newspaper, **epitaphs**.
- **Barks**: one-line speech bubbles from agents reacting to the world ("Bread at 9 coins? Thieves!").
- **Legends**: after 100+ years, retold stories drift and exaggerate (the rumor system applied to history). Players can compare legend vs record.
- Optional **LLM narrator** (local or API) that rewrites template text into richer prose. It must only describe facts from the event graph, never invent them; the template text is the fallback and the truth.

### 12.5 Player-facing history tools

Timeline scrubber, family tree browser, "who is this person?" card on any dot, a **Why?** button on every number, and a **Story journal** of followed stories.

## 13. Experiment Lab: the Simulated and Petri Planet layer

The Lab turns STRATA into a tool for "what if?" questions. You change a rule, run the world, and compare it against a control world with the same seed. Then you export the result as a ready-to-edit video package.

### 13.1 Mutator catalog (80+, grouped)

| Group | Example mutators |
| --- | --- |
| Economy | no money; money expires monthly; universal basic income X%; 100% inheritance tax; no interest allowed; land cannot be sold; wealth cap |
| Life & death | lifespan as currency (time-trading); fixed death date known at birth; no aging after 30; twins always; fertility ×2 |
| Society | no religion; one global language; no marriage; caste locked at birth; women rule; children raised communally |
| Knowledge | no writing; knowledge never decays; inventions spread instantly; one random tech given at start |
| Law & politics | no laws; lottery government (sortition); voting weighted by wealth; open borders everywhere; death penalty for any crime |
| Mind | everyone honest (no lies); perfect information; no memory beyond 1 year; all agents risk-loving |
| World | no winter; sea rises 1 tile per decade; meteor in year 300; two suns (double harvest); resource X does not exist |
| Absurd (fun) | gravity of gossip ×10 (rumors spread instantly); cats rule; everyone is named Bob |

Mutators can apply to the whole world or to one faction, which gives the classic Petri Planet split: same island, two rule sets.

### 13.2 Experiment types

1. **A/B split world**: one map, left half rule set A, right half rule set B, border open or closed.
2. **Twin worlds**: two full runs side by side, same seed, one rule differs. Divergence chart shows when and why history split.
3. **Batch (Monte Carlo)**: run 10–1,000 headless copies with varied seeds and report distributions: survival rate, Gini, average lifespan, war count, tech reached, revolutions.
4. **Sweep**: vary one number (tax 0% → 100% in 10 steps), chart outcomes.
5. **Challenge**: player sets win conditions ("keep Gini under 0.35 for 200 years").

### 13.3 Reports

Auto-generated dashboards: population, GDP, Gini, literacy, life expectancy, crime, faith, happiness, tech level, borders over time. Plus a **headline finder** that ranks the most surprising differences between A and B with their cause chains ("Under no-inheritance, average age of business founders fell from 41 to 27, because...").

### 13.4 Creator pipeline (video export)

This is rare in the genre, and it maps directly to the channels that inspired the game.

- **Replay recorder**: deterministic replays from seed + inputs, so any moment can be re-rendered at any camera angle and resolution.
- **Shot list builder**: drag stories, charts and spotlights onto a timeline; the director suggests a 10-minute cut from the top story patterns.
- **Overlays**: year counter, population ticker, faction colors, chart insets, "Level 1 → Level 10" rank cards in Mr. Ranks style.
- **Script draft**: narration text generated from the chronicle and stories, ready for voice-over (human or TTS).
- **Export**: 16:9 and 9:16 video, image sequences, chart PNG/SVG, CSV data, and a shareable seed code so viewers can load the same world.

### 13.5 Sharing

World seeds + mutator sets compress into a short code (for example `STRATA-7F3K-NOMONEY-ISLAND`). Players can publish experiments to a gallery with their findings, and others can rerun them to verify. Because the sim is deterministic, the same code gives the same history.

## 14. Presentation: how it looks, sounds and feels

The look is clean, readable pixel art with a strong data overlay, so a screenshot reads like a frame from a simulation video. Immersion comes from continuous zoom, living detail and sound that reacts to the simulation's state.

### 14.1 Seven zoom levels, one continuous camera

| Level | Shows | Data overlay |
| --- | --- | --- |
| Planet | continents, borders, climate bands | faction colors, war arrows, trade flows |
| Region | towns, roads, rivers, armies | population dots, unrest heat, prices |
| Town | districts, markets, walls | building types, wealth by block, crime |
| Street | buildings, crowds, carts | named agents, jobs, rumors in the air |
| Building | interior cutaway (home, shop, guild hall) | who lives or works here, inventory, P&L |
| Person | portrait, mood, thoughts | needs, beliefs, opinions, ladder progress |
| Mind | belief web, memories, relationships graph | why they do what they do |

The player's character always has a soft outline and can be found with one key.

### 14.2 Art direction

- 16×16 or 24×24 tiles; limited palette per culture so regions look different; seasons recolor the map.
- Procedural portraits from layered sprites: genetics drive faces, so children visibly resemble parents. Portraits age.
- Buildings evolve with era and wealth: hut → house → townhouse → tenement → tower.
- Weather, day-night, smoke from industry, ruins overgrown with forest.

### 14.3 UI principles

- Every number is clickable and answers "why?" (§12.1).
- Three panels max on screen; everything else folds into tabs.
- The **Life Ledger** (your stats, money, goals, ladder) is always one key away.
- Notifications are graded: whisper (log only), nudge (toast), knock (decision card), alarm (pause).
- Charts follow one consistent style so they read well when exported to video.

### 14.4 Audio

- **Adaptive music** layered by state: peace/war, prosperity/famine, era, culture. A plague year sounds different from a golden age.
- **Ambient beds** per zoom level and place: market chatter density follows real crowd size; the forge rings only if a smith is working.
- **Stingers** for life events (birth, promotion, death, betrayal) so the player feels them even at high speed.
- Gibberish voice syllables per language for barks (Sims-style), so cultures sound different.

### 14.5 Feel and accessibility

Smooth camera, satisfying "ladder climb" animation on promotion, ledger "ka-ching" on profit. Colorblind-safe faction palettes, scalable text, full keyboard control, a pause-anywhere design (the game never demands reflexes), and a plain-language mode for codex cards.

## 15. Architecture for Claude Code

Build a headless, deterministic TypeScript simulation core that runs in a Web Worker and in Node, with a separate renderer and UI. Rules are data checked by schemas. Every system is tested against invariants before it gets a screen.

### 15.1 Stack decision

| Layer | Choice | Why |
| --- | --- | --- |
| Sim core | TypeScript, strict mode, no DOM imports | Claude Code is strong here; same code runs in browser worker and Node for batch runs |
| Data layout | Structure-of-arrays (typed arrays) per component, integer ids | 10–50× faster than object graphs at 10k+ agents; trivial snapshots |
| Hot paths later | Rust → WASM for pathfinding, markets, LOD cohorts (only if profiling demands) | keep the option, don't start there |
| Rendering | PixiJS (WebGL) for map and sprites | fast 2D, good for pixel art |
| UI | React + Zustand for panels, charts with a small chart lib | panels are forms and tables; React fits |
| Desktop shell | Tauri | small binaries, file access for saves and video export |
| Schemas | Zod (or TypeBox) for every JSON data file | catches bad rules at load time, gives types |
| Tests | Vitest + fast-check (property tests) | invariants and determinism |
| Video export | deterministic replay → frame capture → ffmpeg (desktop build) | creator pipeline §13.4 |

### 15.2 Directory layout

```text
strata/
├─ CLAUDE.md                 # rules for Claude Code (see §17.4)
├─ data/                     # ALL content lives here, never in code
│  ├─ world/  biomes.json resources.json disasters.json
│  ├─ people/ traits.json quirks.json skills.json values.json
│  ├─ society/ cultures.json religions.tenets.json laws.json institutions.json
│  ├─ economy/ goods.json recipes.json money_regimes.json
│  ├─ careers/ trade.json craft.json state.json ... (one file per family)
│  ├─ tech/   techniques.json
│  ├─ rules/  *.rules.json     # condition → effect rules (DSL below)
│  ├─ stories/ patterns.json   # story sifter queries
│  ├─ mutators/ *.json
│  └─ text/   templates.*.json  # chronicle, barks, cards (localizable)
├─ packages/
│  ├─ sim/            # pure core: no DOM, no Date.now, no Math.random
│  │  ├─ kernel/      # world state, ECS stores, clock, rng, event bus, snapshot
│  │  ├─ systems/     # one folder per system, each with tests
│  │  ├─ rules/       # DSL loader + evaluator
│  │  └─ lod/         # cohorts, promotion, demotion
│  ├─ narrative/      # causal graph, sifter, director, text gen
│  ├─ lab/            # mutators, batch runner, reports, sweeps
│  ├─ render/         # PixiJS world view
│  ├─ ui/             # React panels
│  └─ cli/            # headless runs: `strata run --seed 42 --years 500`
└─ tests/ invariants/ determinism/ balance/ golden/
```

### 15.3 Tick pipeline (fixed order, every system declares reads and writes)

1. **Clock** advances; decides which cadence groups run (hour, day, week, month, year).
2. **Perception** updates beliefs from what agents see and hear.
3. **Decision** (utility AI) picks actions for agents whose turn it is.
4. **Action resolution** applies actions, emits events with causes.
5. **Economy** clears markets, pays wages, posts ledger entries.
6. **Society** updates opinions, rumors, institutions, law enforcement.
7. **Politics** updates unrest, laws, diplomacy, war.
8. **World** updates tiles, ecology, disasters (slow cadence).
9. **Lifecycle** births, aging, illness, deaths, inheritance.
10. **LOD** promotes and demotes agents.
11. **Narrative** sifts new events for stories, updates director queue.
12. **Snapshot** (every N ticks) and invariant checks in debug builds.

### 15.4 The rule DSL (how "A LOT OF RULES" stays manageable)

Most behavior that designers want to tweak is written as data rules: a trigger, conditions, a probability and effects, each effect tagged with a cause label for the chronicle.

```json
{
  "id": "famine_bread_riot",
  "cadence": "week",
  "scope": "town",
  "when": [
    { "stat": "town.foodSecurity", "lt": 0.35 },
    { "stat": "town.price.bread", "gt": "town.price.bread.avg5y * 2.5" },
    { "exists": "agent in town where role=organizer and grievance.food > 60" }
  ],
  "chance": "0.05 + town.unrest * 0.4",
  "effects": [
    { "spawn_event": "bread_riot", "actors": "organizer + 5..40 hungry agents" },
    { "add": "town.unrest", "value": 0.15 },
    { "damage": "buildings where type=granary", "value": "0.2..0.6" }
  ],
  "cause": "Bread cost {price.bread} while families went hungry",
  "tags": ["unrest", "food"]
}
```

Rules compile at load time into fast predicate functions. Code-level systems (markets, pathfinding, utility scoring) stay in TypeScript; everything narrative and tunable goes in rules. Mutators are just rule overrides and number patches.

### 15.5 Career track data example

```json
{
  "track": "trade",
  "rank": 6,
  "title": "Merchant House",
  "gate": {
    "all": [
      { "skill": "trade", "gte": 55 },
      { "netWorth": "gte", "value": 2000 },
      { "or": [ { "creditScore": "gte", "value": 650 }, { "sponsorRank": "gte", "value": 8 } ] },
      { "law": "merchant_charter_allowed" }
    ]
  },
  "actions": ["floor_plan_line", "bid_supply_contract", "hedge_harvest", "poach_clerk", "open_branch"],
  "codex": ["codex.floor_plan", "codex.carry_cost"],
  "risks": ["rate_spike", "margin_call", "rival_sabotage"],
  "requiresTech": ["double_entry_bookkeeping", "bills_of_exchange"]
}
```

### 15.6 Determinism rules (non-negotiable)

- One seeded PRNG per system stream (for example PCG32 or xoshiro), split from the world seed, so adding a system doesn't change others' rolls.
- No `Math.random`, no `Date.now`, no iteration over unordered maps without sorting ids.
- Money is integer minor units (no floats in the ledger).
- Floats elsewhere use fixed operation order; cross-platform drift is tested by golden runs.
- Player inputs are logged as timestamped commands; seed + command log = full replay.

### 15.7 Saves and performance budget

- Save = typed-array snapshot (binary, compressed) + event log since snapshot. Target: < 50 MB for a 500-year world.
- Budget at 1 day/s on a mid laptop: T1 2,000 agents + T2 20,000 + cohorts in < 8 ms per tick in the worker.
- Headless batch target: 100 runs × 200 years in under 10 minutes on 8 cores (worker pool).

### 15.8 Test pyramid

| Test type | Example | Runs |
| --- | --- | --- |
| Invariant | total money = created − destroyed; no agent in two places; ages only increase | every tick in debug, every CI run |
| Determinism | same seed + commands → identical state hash after 1,000 years | every CI run |
| Property | random rule sets never crash or produce NaN | nightly |
| Balance | 200 seeds: population survives 300 years in > 90% of default worlds | nightly |
| Golden story | seed 42 still produces the "Varela revolt" story | per release |

### 15.9 Three performance traps to design out early

**1. Too many actions to score (§4.6, §11.1).** Agents never scan the full \~120-verb catalog. Each verb is indexed at load time by the context that makes it possible: place type, role or rank, the need it serves, and the law or tech it requires. A decision gathers candidates from the agent's current index keys and scores 5–20 of them, capped at 20. Decisions are also staggered: each T1 agent acts on its own day offset, so roughly a seventh of them decide on any given day. The player's verb wheel uses the same index.

**2. The causal graph grows too large (§12.1).** A compaction pass runs every in-game decade:

- **Keep in full:** events matched by a story pattern, events involving the protagonist or a living dynasty, landmark events (wars, laws, disasters, foundings, inventions), and the cause chain behind each of them.
- **Compress:** everything else becomes per-region, per-year counters ("312 thefts, 41 trials, bread price high 14, low 6"), keeping one example event per type.
- **Re-attach broken links:** a kept event whose cause was compressed points to the counter ("cause: famine conditions in Portsmere, 1243").

Replay is unaffected because replay comes from seed + command log (§15.6), not from the event graph. Target: the causal graph stays under 30 MB of the 50 MB save at year 500.

**3. Prices swing wildly every day (§7.2).** Daily order books with mixed cohort and individual orders oscillate. Three dampers fix this:

- **Merchant stock buffers:** traders and granaries hold inventory and sell when price is above their reference price and buy when below. This is real behavior, and it smooths prices.
- **Sticky quotes:** sellers move their asking price by at most a set step per day (for example ±8%) toward the clearing price, instead of jumping to it.
- **Cohort orders clear weekly**, split into daily slices, so large aggregate orders don't hit one day's book at once.

The dampers smooth noise but must not hide real shocks. A true famine should still multiply the bread price several times over weeks, which is what makes famines readable. Milestone 3 tests both: daily moves stay under ±15% in normal years, and a forced 50% harvest loss still produces a large, sustained price rise.

## 16. Failure modes and safeguards

Gemini listed four failure modes. A world this deep has at least sixteen; each needs a detector (a metric that warns early) and a fix built into the rules, not a designer patch.

| # | Failure mode | Detector | Safeguard |
| --- | --- | --- | --- |
| 1 | Money vanishes or appears | ledger invariant fails | double-entry ledger; state recycles tax within N months; bankruptcy liquidation to auctions |
| 2 | Extinction spiral | population < 20% of carrying capacity | foraging bonus at low density, birth-rate rebound, refugee inflow from neighbors |
| 3 | Runaway snowball (one faction or family wins forever) | top-1% wealth share or territory > threshold for 100 years | succession crises, overextension costs, envy-driven unrest, estate splitting |
| 4 | Frozen world (nothing happens) | event rate below floor for 20 years | disaster and invention odds rise with stagnation; generational value drift |
| 5 | Permanent war | war-years ratio > 60% | war exhaustion, debt, plague in camps, leader death raises peace odds |
| 6 | Hyperinflation by default | price index ×10 in a decade without a print-money law | central bank AI with a rule; printing is a visible political choice |
| 7 | Agents all act alike | low variance in action choices | personality weights, noise, quirks, culture norms; tested in balance suite |
| 8 | Player is the only interesting person | stories without the player < 50% | sifter ranks NPC stories equally; director spotlights them |
| 9 | Player feels powerless | decision cards per hour too low or outcomes ignore choices | minimum agency budget per stage; leverage grows with rank |
| 10 | Player feels overwhelmed | more than 3 urgent cards per in-game week | throttle, bundle and auto-resolve low-stakes events by plan |
| 11 | "Why did I lose?" | player rage-quit heuristics, Why? button use | full cause chains; pre-warnings with countdowns; death recap |
| 12 | Dominant strategy (one career always best) | Monte Carlo career outcome spread | tracks balanced by risk-adjusted lifetime utility; eras shift which tracks pay |
| 13 | Save-scumming kills tension | reload frequency | Ironman option; Dynasty mode makes death a continuation, not a loss |
| 14 | Performance collapse in big cities | tick time > budget | LOD tiers, spatial hashing, cadence spreading (agents act on staggered days) |
| 15 | Text repetition | template reuse rate | 5+ variants per template, culture-specific vocab, optional LLM rewrite |
| 16 | Sensitive content handled carelessly (slavery, genocide, abuse) | content flags in rules | framed as history with consequences, never rewarded as optimal play; content toggles in settings |

Balance is tuned by running the Lab on itself: every nightly build runs 200 seeds and posts the distribution of key outcomes, so a change that breaks the world is caught before anyone plays it.

## 17. Roadmap for building it with Claude Code

Build a playable vertical slice first: one island, \~2,000 people, three career tracks, Life mode and a chronicle. Everything in this bible is then added as data and systems on top of a core that already works. Each milestone ends with a test that proves it, not a feeling.

### 17.1 Milestones

| # | Milestone | Done when |
| --- | --- | --- |
| 1 | Kernel: SoA stores, seeded RNG streams, clock cadences, event bus, snapshot | same seed → same state hash after 10,000 ticks |
| 2 | Ledger + households + food: people eat, work, buy, starve | money invariant holds 500 years; population stable on default seed |
| 3 | Map gen + tiles + seasons + one market per town | CLI prints a 200-year chronicle with harvests, famines, price swings; daily price moves stay under ±15% in normal years while a forced bad harvest still spikes prices (§15.9) |
| 4 | Agent mind v1: personality, values, needs, utility AI, opinions | 200-seed test shows varied behavior (variance check passes); no decision scores more than 20 candidate actions (§15.9) |
| 5 | Lifecycle: birth, family tree, aging, death, inheritance | 10-generation family trees render in CLI; demography curves sane |
| 6 | Careers v1: data loader + 3 tracks (Trade, Craft, Faith) with gates | NPCs climb and fall; rank distribution looks like a pyramid |
| 7 | **Playable slice**: PixiJS map, person panel, decision cards, Life mode | a new player can live one full life in 30 minutes and understand why things happened |
| 8 | Beliefs + rumors + crime and justice | false rumors measurably change prices and opinions; crimes get tried |
| 9 | Politics v1: two factions, laws, taxes, unrest, war pipeline | wars have causes, campaigns, peace; no permanent-war seeds in 200 runs |
| 10 | Narrative: causal graph, 12 story patterns, director, biographies | 80% of playtesters can name a story they followed; decade compaction keeps a 500-year causal graph under 30 MB (§15.9) |
| 11 | Lab v1: 20 mutators, twin worlds, batch runner, report dashboard | "no inheritance" vs control produces a readable headline report |
| 12 | LOD tiers and cohorts; scale to 20k+ agents | performance budget §15.7 met |
| 13 | Dynasty + Patron modes, codex, legacy perks | a 5-generation run feels continuous |
| 14 | Creator pipeline: replay, overlays, script draft, video export | a 5-minute video can be made from one run in under an hour |

After 14: remaining career families, religions, tech to the information age, audio, modding, localization (Spanish and English first), Steam build.

### 17.2 MVP scope (what to cut until it is fun)

In: one map preset, 2 cultures, 1 religion, money as coin, 25 goods, 3 career tracks, Life mode, Observer mode, chronicle, Why? button. Out for now: LLM narrator, Rust/WASM, internet-era tech, espionage, video export. A good test of the MVP is whether watching one stranger's life for ten minutes is more interesting than watching a chart.

### 17.3 How to work with Claude Code day to day

1. Keep this bible in the repo as `docs/DESIGN.md`; put the rules for the agent in `CLAUDE.md`.
2. One milestone per branch. Start each session with: *"Read CLAUDE.md and docs/DESIGN.md §X. Plan milestone N, list files and tests, then wait."* Approve the plan, then let it build.
3. Ask for tests first on every system (invariants and determinism), then the code.
4. After each milestone, run the CLI chronicle and read it. If the history is boring, fix the rules before adding UI.
5. Keep data files small and many; ask Claude Code to write a schema for every new file before filling it.

### 17.4 CLAUDE.md starter

```markdown
# STRATA — rules for Claude Code

## Architecture (do not violate)
- packages/sim is pure: no DOM, no Date.now, no Math.random, no I/O.
- All randomness comes from kernel/rng streams split from the world seed.
- Money is integer minor units; every transfer goes through ledger.post().
- Component data lives in typed-array stores (SoA); no per-agent class instances in hot paths.
- Systems declare reads/writes; order is fixed in kernel/pipeline.ts.
- Every significant state change emits an event with `causes: EventId[]` or a cause label.
- Content (traits, goods, careers, laws, mutators, text) lives in /data and is validated with Zod schemas.

## Workflow
- Plan first, list files and tests, then implement.
- Write tests before code: invariants + determinism for every system.
- Run `pnpm test` and `pnpm sim --seed 42 --years 200` before claiming done.
- Never change a golden test to make it pass without saying why.

## Style
- TypeScript strict, no `any`. Small files (< 400 lines). Pure functions where possible.
- Names follow docs/DESIGN.md terms (agent, cohort, rank, gate, codex, mutator, story).
```

### 17.5 First prompt to start the repo

> Read CLAUDE.md and docs/DESIGN.md §15. Scaffold a pnpm monorepo with packages sim, cli and tests. Implement milestone 1: SoA component stores, PCG32 RNG with named streams, a clock with hour/day/week/month/year cadences, an event bus with cause links, and binary snapshots. Add a determinism test (seed 42, 10,000 ticks, state hash) and a CLI that runs N ticks and prints the hash. Show me the plan before writing code.
