# Strata · Simulation model vs. real societal evolution

24 dic 2026 · @Diego Enrico

## Headline findings

STRATA simulates events well and structure poorly: it has droughts, plagues, coups and lost knowledge, but none of the slow loops that made real societies grow, stall and transform. Five changes matter most.

- **Population and food are not coupled.** All agricultural techniques together add 14% to harvest and births ignore wages, so a century of invention leaves the same hungry village. Real history is the opposite: big output gains absorbed by population until fertility fell.
- **Scale does nothing.** About 1,800 people reach electricity in 87 years. In the record, the size and connectedness of a population set its pace of invention, and small isolated groups lose complex skills.
- **War destroys but never builds.** Towns fight 9 wars a century and stay five separate towns. The best-supported driver of large states is warfare with spreading military technology, on top of productive farming.
- **There is one good and no energy.** Without fuel, tools or land competition there is no ceiling to hit and no industrial break to cross. The grain price sits at its cap in every seed.
- **Crises have no clock.** Unrest follows hunger and taxes. Historical instability follows falling wages, too many would-be elites and a broke state, in waves generations long.

The proposal is twelve rule layers, built in the order below, starting with land and real wages. Each is checked against twelve measurable facts from the historical record, so added complexity has to earn its place.

## What STRATA simulates today

STRATA today is a deterministic island of about 1,100 founders in 5 towns, run day by day for 100 years, with 28 rule layers on in the game. The description below comes from the repo (`dvenxs-diegoenrico/Strata`, `CLAUDE.md`, `docs/PENDIENTE.md`, `docs/REPERCUSIONES.md`) and the 50-seed audit of 25 Dec 2026 (`docs/audit/game_map_treasury_2026-12-25.txt`).

| Domain | What exists in code | What is still only in the design bible |
| --- | --- | --- |
| World | Generated island, 5 towns, yearly weather, drought, flood, fire, volcano, SIR epidemics, damage to fields and houses | Rivers, per-tile fertility, forests, fisheries, resource deposits, pollution, roads, ruins |
| People | Big Five traits, 10 values, quirks, genes, needs, mood, weekly utility decisions, opinions, kinship, inheritance, funerals, reading (`reads`) | Belief store, episodic memory, inherited grudges, education as places, ambitions, courtship |
| Economy | One good (grain), one price per town, integer coin ledger with conservation, wages, spoilage, sea trade by merchants, wealth levy, tariff | 60 goods and recipes, firms, banks, credit, money creation, labor market, shadow economy |
| Politics | Rulers with legitimacy, council groups, statutes, unrest ladder to civil war, rebellion, diplomacy and pacts, wars by rounds, ruler agendas | Government forms, parties, elections, regime change, armies on the map, mobilization costs |
| Knowledge | 4 fields (agriculture, craft, trade, letters), 31 techniques with prerequisites, decay 5% a year, diffusion between towns in contact, 7 eras, literacy ladder, archives that burn | Knowledge held by individual practitioners and books, secrecy, rediscovery from ruins |
| Careers | 4 base ladders with 6 ranks; land and office ladders written but off | 42 tracks, 10 ranks, codex of hidden mechanics, office politics |
| Culture | Town traits that bias harvest, council and starting laws | Norm sliders, religion, ideology, language, institutions as agents |
| Narrative | Event graph with causes, “Why?” button, 10 story patterns, chronicle | Director, 30 more patterns, biographies beyond funerals |

### What a median century looks like (50 seeds, all game layers)

| Measure | Median | Range |
| --- | --- | --- |
| Population at year 100 | 1,791 | 897 to 2,064 |
| Deaths by hunger | 494 of 3,310 deaths | 318 to 1,109 |
| Wars | 9 | 2 to 22 |
| Riots | 30 | 3 to 147 |
| Wealth Gini | 0.62 | 0.52 to 0.74 |
| Literacy | 27% | 5% to 79% |
| Grain price ceiling | 68 in every seed | always hits the cap |
| Era reached | Grid and broadcast in 70% of seeds | Internet in 12% |

Endings split into continuity 44%, civil war 28%, riot cycle 22%, famine 4% and deposition 2%. Writing arrives at year 13, printing at year 77, electricity at year 87.

## How real societies evolved

Real history is about 12,000 years of near-stagnation followed by 200 years of explosive change, and eleven mechanisms explain most of that shape. Each one below is stated as a rule a simulation can implement, with the evidence behind it.

### 1. The Malthusian trap

World population went from about 4 million in 10,000 BCE to 595 million in 1700, an average of 0.04% a year ([Our World in Data, population](https://ourworldindata.org/population-growth-over-time)). Better tools produced more people, not richer people. About 27% of babies died in their first year and about half of children died before 15, in hunter-gatherer and farming societies alike ([Our World in Data, child mortality](https://ourworldindata.org/child-mortality-in-the-past)). Life expectancy was under 30 worldwide as late as 1800 ([Our World in Data, life expectancy](https://ourworldindata.org/life-expectancy-globally)).

### 2. More people, more ideas

Ideas can be copied for free, so a larger population invents faster. [Kremer (1993)](https://econpapers.repec.org/RePEc:oup:qjecon:v:108:y:1993:i:3:p:681-716.) found that through most of history population growth was proportional to population size, and that among regions cut off from each other, those that started larger advanced faster. The reverse also holds: [Henrich (2004)](https://henrich.fas.harvard.edu/resource/pdf-69) models how Tasmania, isolated for about 8,000 years, kept simple skills and lost complex ones. That model is disputed ([Vaesen et al. 2016](https://pmc.ncbi.nlm.nih.gov/articles/PMC4843435)), so treat it as a hypothesis worth testing in the Lab.

### 3. Farming plus war builds states

[Turchin et al. (2022)](https://pmc.ncbi.nlm.nih.gov/articles/PMC9232109) tested 17 candidate drivers of social complexity on 373 societies. Only two families survived: agricultural productivity and military technology, with iron weapons plus cavalry the strongest single predictor. Trade, irrigation, public goods, internal class conflict and moralizing religion were not supported as drivers. Farming alone was not enough: 23% of regions that farmed before 500 BCE still had no large state by 1500. An earlier agent-based model by the same group reproduced 65% of the variance in where empires arose, and only 16% once the spread of military technology was removed ([Turchin et al. 2013](https://pmc.ncbi.nlm.nih.gov/articles/PMC3799307)).

### 4. Complexity moves as one bundle, in steps

Size, hierarchy, specialized government, writing, money and infrastructure rise together along a single dimension ([Turchin et al. 2018](https://discovery.ucl.ac.uk/id/eprint/10041342/)). The order matters: polities first grow in scale, then must improve information processing (writing, records, money) before they can grow again ([Shin et al. 2020](https://pmc.ncbi.nlm.nih.gov/articles/PMC7224170/)). The authors suggest that polities growing faster than their record-keeping stall or break apart, and note this is still untested.

### 5. Cities multiply output and trouble

Across cities, wealth and innovation scale with population to the power of about 1.2, and infrastructure to about 0.8 ([Bettencourt et al. 2007](https://pmc.ncbi.nlm.nih.gov/articles/PMC1852329)). Doubling a city adds roughly 15% per person in wages and patents. Crime and disease follow the same superlinear class.

### 6. Energy sets the ceiling

Before fossil fuel, all energy came from that year’s plant growth: food, fodder for draught animals and firewood competed for the same land. Wrigley calls this the organic economy and puts its long-run growth limit near 0.5% a year; coal and then the steam engine removed it ([Wrigley, CEPR column](https://cepr.org/article/industrial-revolution-energy-revolution)).

### 7. The demographic transition

Sustained growth in income per person began only when families chose fewer, better-educated children, so productivity gains stopped being absorbed by population ([Galor 2010](https://economics.brown.edu/sites/g/files/dprerj726/files/papers/2010-19_paper.pdf)). The world then doubled from 2.5 to 5 billion in 36 years, against 1,024 years for the doubling that ended around 1495, and growth peaked near 2.3% a year in 1963 before falling.

### 8. Secular cycles

Agrarian states oscillate over 100 to 300 years. Population growth depresses real wages, the elite grows faster than the positions available to it, state finances weaken, and the combination produces instability ([Turchin, structural-demographic theory](https://peterturchin.com/research/structural-demographic-theory)). Rebellions are led by frustrated would-be elites, not by the hungry alone.

### 9. Inequality ratchets up in peace

Scheidel finds that across recorded history only four violent shocks reduced inequality substantially: mass-mobilization war, transformative revolution, state collapse and severe pandemics ([LSE review of The Great Leveler](https://blogs.lse.ac.uk/usappblog/2018/02/25/book-review-the-great-leveler-violence-and-the-history-of-inequality-from-the-stone-age-to-the-twenty-first-century-by-walter-scheidel)). After the Black Death, scarce labor raised wages; inequality returned as population recovered.

### 10. Complexity has rising costs

Tainter argues that societies add offices, rules and infrastructure to solve problems, that each addition returns less than the last, and that collapse is a fast drop to a cheaper level of organization ([Bardi et al. 2018](https://arxiv.org/pdf/1810.07056)).

### 11. Norms and kinship shape institutions

Populations exposed longer to the medieval Western Church, which banned cousin marriage and broke up clans, are today more individualistic and more willing to trust strangers ([Schulz et al. 2019](https://coevolution.fas.harvard.edu/sites/projects.iq.harvard.edu/files/culture_cognition_coevol_lab/files/sciencefull.pdf)). Family rules set centuries earlier change how people cooperate, trade and govern.

## Gap analysis

STRATA already models shocks, unrest and knowledge loss better than most games; what it lacks is the slow feedback between population, food, energy and scale that produced real history. The island climbs from frontier to electricity in 87 years with fewer than 2,100 people, five small towns and one good, so its history is a tech ladder laid over a village that never changes shape.

| Real mechanism | STRATA today | What the audit shows |
| --- | --- | --- |
| Malthusian trap: output gains become population until fertility falls | All 5 agriculture techniques together raise harvest 14% (`harvestPermille` 20+30+20+30+40). Births do not respond to wages or child survival. | Population grows about 0.5% a year for the whole century; hunger causes 15% of all deaths over the century |
| Scale drives ideas | Knowledge grows linearly with practitioners per town (`discoveries.json` sources) with a flat threshold per technique | Printing at year 77 and electricity at year 87 with under 2,100 people |
| Skills need a minimum population | Flat 5% yearly decay; no minimum number of practitioners per technique tier | 22 techniques lost per run (median) through decay, fires and emptied towns; group size plays no part |
| War and farming build larger polities | 9 wars a century fought in rounds; no conquest, tribute or annexation; no military technology field | Towns end the century as independent as they began |
| Information limits scale | The letters ladder gates ranks 4+ and doubles council weight | It never limits how much a ruler can govern, because polities never grow |
| Cities scale superlinearly | Town size has no effect on output, innovation, crime or disease per head | About 360 people per town at year 100; no city forms |
| Energy ceiling | No energy, fuel or land competition; steam only speeds rebuilding by 20% | No visible break between the organic and industrial economy |
| Division of labor | One good (`goods.json` holds only grain); craft and trade ladders produce coin, not things | Grain price hits the cap of 68 in all 50 seeds, so price carries no information |
| Demographic transition | `learned_health` lowers child and maternal deaths; nothing lowers births | More readers produce more famine, never smaller families |
| Secular cycles | Unrest reacts to hunger, levy and resentment; depositions (9) and risings (3) occur | No wage series, no count of frustrated elites, no fiscal stress index driving the timing |
| Inequality ratchet and levelers | Wealth Gini 0.62; theft acts as the main leveler (`REPERCUSIONES.md` ablation) | Epidemics kill but do not raise wages; war does not tax or mobilize |
| Rising cost of complexity | Statutes, offices and techniques are free to keep | Endings are civil war, riot cycle or famine; none is a retreat to simpler organization |
| Norms, kinship, religion | Fixed town traits; no transmission between people | Towns cannot diverge culturally or converge by contact |
| Credit and money | Conserved integer coin; no lending | Harvest loss cannot become debt, foreclosure or a bank run |
| Ecology | Soil, forest and fish are not stocks | No overshoot and no reason to migrate before famine |

Three things STRATA does that match the evidence and should be kept: knowledge that can be lost and eras that can fall back, literacy as a gate on higher ranks, and cause links on every event.

## Proposed model upgrades

Twelve new rule layers would give STRATA the feedback structure of real history: one growth loop through population, town scale and knowledge, held back by land, energy and elite competition. Each follows the repo’s existing pattern: its own file in `campaign/`, its numbers in `data/world/<layer>.json`, a save flag, off in the game until `strata-audit` shows no dead or dominant option.

*Diagram: Growth runs through scale and knowledge; land and elites brake it (target feedback structure · one growth loop, three brakes)*

+ Shaded boxes are the brakes. The lower row is the growth loop.
+ Elites and state · claimants vs seats (shaded)
+ Unrest and war · risings, raids, fire (shaded)
+ Land, soil, fuel · fixed until new fuel (shaded)
+ Population · births minus deaths
+ Towns and contact · size, trade, peace
+ Knowledge · skills held, by tier
+ Output per person · food, goods, wages
+ Population → Towns and contact
+ Towns and contact → Knowledge
+ Knowledge → Output per person
+ Output per person → Population: higher output: more births, fewer deaths, until land binds
+ Population → Elites and state: more claimants
+ Elites and state → Unrest and war: frustrated elites lead revolts
+ Unrest and war → Knowledge: burns archives
+ Land, soil, fuel → Output per person: caps output

Population feeds town size, town size feeds knowledge, knowledge raises output, and output feeds population again; fixed land, a growing elite and the unrest it leads are what stop the loop.

| Layer | New state | Core rule | What it changes |
| --- | --- | --- | --- |
| `land` | Arable land per town (fixed), soil 0 to 1,000 | Harvest = yield x sqrt(land x field labor). Real wage = grain per worker. | Each extra farmer adds less; wages fall as towns fill; technique yield bonuses can be large because population catches up |
| `fertility` | Desired births per woman | Rises with real wage; falls with child survival, mothers who read and schooling | Growth speeds up with early medicine, then slows: a demographic transition instead of permanent famine |
| `scale` | Connected population per town; practitioners per technique | Knowledge gain x a factor looked up from connected population. Each tier needs a minimum number of practitioners or it is lost. | Large linked islands advance faster; a town cut off by war or embargo slides back |
| `urban` | Town size class | Output and discovery per head rise about 15% per doubling; so do contagion and theft | A real city can emerge, with the disease load that makes it depend on migrants |
| `energy` | Fuel good (wood from forest land; coal after steam); tools good | Every craft output and every technique tier costs fuel; forest competes with fields for land | A hard ceiling before steam and a visible break after it; second and third goods give craft and trade ladders something to make |
| `cycles` | Wage index, elite ratio, fiscal index per polity | Pressure = low wages x claimants per seat x empty treasury; it scales riot, deposition and rising odds | Crises arrive in multi-generation waves and are led by literate people shut out of rank 4+ |
| `conquest` | Polity made of several towns; `arms` knowledge field | Wars can end in raid, tribute or annexation. Towns a ruler can hold = a number set by letters techniques. | Polities grow, hit an administrative limit, split; military techniques spread by fighting |
| `norms` | 5 norm values per person (kin loyalty, trust in strangers, thrift, piety, deference) | Inherited from parents with noise, then copied from the majority and from high-rank neighbors | Towns drift apart in isolation and converge through trade and marriage; norms change evasion, trade cost and who joins a rising |
| `overhead` | Yearly upkeep per office, statute, defense and technique | The n-th office of a kind returns 1/n of the first; unpaid upkeep sheds layers | A new ending, simplification, distinct from civil war |
| `credit` | Loans with collateral; bank reserves after `trade.banking` | Households borrow after a lost harvest; default moves land to the lender; banks lend a multiple of deposits | Inequality ratchets up in good years; bank runs and debt crises become possible |
| `commons` | Forest and fish stocks per town; soil wear | Integer logistic regrowth; over-harvest collapses the stock for decades | Overshoot, resource wars and a reason to migrate before famine |
| `levelers` | Floating wage; war levy and draft | Wages rise when workers are scarce; war pulls workers from fields and taxes the richest fifth | Epidemics and wars compress inequality, as the record shows |

### Fitting the engine’s hard rules

The sim allows only `+ - * /` and `sqrt`, integers where possible, and no unordered iteration. Three consequences:

- Diminishing returns use `sqrt`, which is a Cobb-Douglas function with exponent 0.5 and needs no `powf`.
- Scaling exponents such as 1.2 come from a lookup table in JSON keyed by population class (for example 100, 200, 400, 800, 1,600, 3,200), not from a power function. A doubling step of +15% is exact in permille.
- Credit keeps the ledger invariant by booking every loan as a paired asset and liability, so `sum(accounts)` stays constant while spendable money grows.

Every number in these layers is a tuning start, not a finding. The sources fix the direction and rough size of each effect; the audit fixes the values.

## Validation: stylized facts to reproduce

A deeper model is only better if it reproduces patterns it was not hand-tuned to hit, so each fact below becomes a check in `strata-audit` across 50 seeds. The first four can be measured today; the rest need the new layers.

| Fact from the record | Target in STRATA | How to test |
| --- | --- | --- |
| About 27% of infants and about half of children died before modern medicine | Infant deaths 250 to 300 per 1,000 and deaths before 15 near 50% in eras 1 and 2 | Life table by era from `--demography` |
| Life expectancy under 30 before 1800, about 73 today | Under 35 through era 3, rising past 60 only with medicine tiers 4 to 6 | Same life table |
| Growth near 0.04% a year for millennia, peaking above 2% during the transition, then falling | A hump: slow, fast, slow, with the peak after child mortality falls | Population growth rate by 10-year window |
| Real wages flat before fossil energy | Grain per worker within a band until `craft.steam_engine`, rising after | New wage series from `land` |
| Larger connected populations advance faster | Across seeds, year of `letters.printing` falls as connected population rises | Regression across the 50 seeds; Lab run with all pacts forbidden |
| Small isolated groups lose complex skills | A town of under 200 cut off for 100 years loses its top-tier techniques and keeps the simple ones | Lab scenario with one embargoed town |
| Wealth and innovation scale with city size at about 1.15 to 1.2 | Slope of log output on log town population in that range | Regression over towns and seeds |
| Removing military technology removes most large states | With `arms` diffusion off, the largest polity holds far fewer towns | A/B run, as in Turchin’s 65% against 16% |
| Polities stall without record-keeping | Largest polity stays at 1 or 2 towns until `letters.writing`, grows after `letters.written_law` and `letters.archive` | Polity size against letters techniques |
| Instability comes in waves of 100 to 300 years | Riot and rising counts cluster, each cluster preceded by a falling wage index and a rising elite ratio | Needs runs of 300 years or more; autocorrelation of unrest |
| Inequality falls only after violent shocks | Gini rises in quiet decades and drops after epidemics, lost wars and collapses | Gini change per decade, split by shock or no shock |
| Complexity yields less over time | Treasury share spent on upkeep rises; simplification endings follow a decade of falling return per office | New `overhead` series |

Two of these are disputed in the literature and should be treated as experiments, not targets to force: the Tasmania effect and the 100 to 300 year cycle length. If STRATA produces them from the rules above without tuning for them, that is a result worth a video.

## Build order

Build the Malthusian core first, because every later layer reads the real wage it produces. One layer per branch, each behind its own flag, each merged only after a 50-seed audit, as `CLAUDE.md` already requires.

1. **Free the grain price.** It hits the cap of 68 in every seed, so nothing downstream can read scarcity. Raise or remove the cap and re-run the baseline.
2. **`land`.** Arable land, soil and the `sqrt` harvest rule; publish a real wage series in `strata-report --series`. Then raise the technique yield bonuses from 14% in total to several-fold and check that population, not income, absorbs them.
3. **`fertility`.** Births respond to wage, child survival and reading mothers. This turns `learned_health` from a famine generator into a transition.
4. **`scale`.** Contact factor and minimum practitioners per tier. Retune thresholds so eras 4 to 7 need a large connected population, not just elapsed years.
5. **`energy` and the second and third goods.** Fuel and tools, with forest competing for land. Closes the largest gap named in `PENDIENTE.md` (only grain).
6. **`cycles`.** Replace flat unrest triggers with the three-index pressure. Extend audit runs to 300 years to see waves.
7. **`credit`.** Household debt after lost harvests, then banks once `trade.banking` is held.
8. **`conquest`.** Multi-town polities, the `arms` field and administrative limits from letters.
9. **`urban` and `levelers`.** Size effects and floating wages; both need migration toward higher wages to be strong enough to form a city.
10. **`norms`.** Per-person norm values and copying; start with two norms (kin loyalty, trust in strangers) before five.
11. **`overhead` and `commons`.** Upkeep, simplification ending, forest and fish stocks.

Two engineering limits shape this order. A 100-year game with all layers takes a median 14.2 s at about 1,800 people, so 300-year audits are affordable now. Scale effects (steps 4, 8, 9) only show with 10,000 or more people, which needs the cohort level of detail planned as milestone 12; schedule it before step 8.

## Sources

STRATA: repository `dvenxs-diegoenrico/Strata` at `main` (`CLAUDE.md`, `docs/STRATA_OVERVIEW.md`, `docs/PENDIENTE.md`, `docs/REPERCUSIONES.md`, `data/world/discoveries.json`, `data/world/goods.json`, `docs/audit/game_map_treasury_2026-12-25.txt`), the Game Design Bible and the repository audit of 15 Dec 2026.

Pages read for figures:

- [Turchin et al. 2022, Disentangling the evolutionary drivers of social complexity, Science Advances](https://pmc.ncbi.nlm.nih.gov/articles/PMC9232109)
- [Shin et al. 2020, Scale and information-processing thresholds in Holocene social evolution, Nature Communications](https://pmc.ncbi.nlm.nih.gov/articles/PMC7224170/)
- [Our World in Data, How has world population growth changed over time?](https://ourworldindata.org/population-growth-over-time)
- [Our World in Data, Mortality in the past: every second child died](https://ourworldindata.org/child-mortality-in-the-past)
- [Our World in Data, Twice as long: life expectancy around the world](https://ourworldindata.org/life-expectancy-globally)

Abstracts and summaries only (read the full text before relying on details):

- [Kremer 1993, Population Growth and Technological Change, QJE](https://econpapers.repec.org/RePEc:oup:qjecon:v:108:y:1993:i:3:p:681-716.)
- [Henrich 2004, Demography and Cultural Evolution: the Tasmanian case](https://henrich.fas.harvard.edu/resource/pdf-69) and the critique by [Vaesen et al. 2016, PNAS](https://pmc.ncbi.nlm.nih.gov/articles/PMC4843435)
- [Turchin et al. 2018, single dimension of complexity, PNAS](https://discovery.ucl.ac.uk/id/eprint/10041342/)
- [Turchin et al. 2013, War, space, and the evolution of Old World complex societies, PNAS](https://pmc.ncbi.nlm.nih.gov/articles/PMC3799307)
- [Bettencourt et al. 2007, Growth, innovation, scaling, and the pace of life in cities, PNAS](https://pmc.ncbi.nlm.nih.gov/articles/PMC1852329)
- [Wrigley, Opening Pandora’s box: a new look at the industrial revolution, CEPR](https://cepr.org/article/industrial-revolution-energy-revolution)
- [Galor 2010, Unified Growth Theory and Comparative Development](https://economics.brown.edu/sites/g/files/dprerj726/files/papers/2010-19_paper.pdf)
- [Turchin, Structural-Demographic Theory](https://peterturchin.com/research/structural-demographic-theory)
- [LSE review of Scheidel, The Great Leveler](https://blogs.lse.ac.uk/usappblog/2018/02/25/book-review-the-great-leveler-violence-and-the-history-of-inequality-from-the-stone-age-to-the-twenty-first-century-by-walter-scheidel)
- [Bardi, Falsini and Perissi 2018, on Tainter’s model of diminishing returns](https://arxiv.org/pdf/1810.07056)
- [Schulz et al. 2019, The Church, intensive kinship, and global psychological variation, Science](https://coevolution.fas.harvard.edu/sites/projects.iq.harvard.edu/files/culture_cognition_coevol_lab/files/sciencefull.pdf)
