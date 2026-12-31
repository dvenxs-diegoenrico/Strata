# What a town remembers: design

Status: approved by Diego on 2026-12-29 ("Yes, I approve the town memory design"), with each step going into normal games and to main once its
checks pass. The five ideas came from the graphics session. Fits `2026-12-28-psyche-6-town-mind-design.md` (its parts 15 and 16 will read what
is built here).

## Intent

A town has a past that its people carry. Something happens, somebody remembers it, children hear it at home, it changes on the way, and when
nobody holds it any more it is gone. Five things grow from that one memory, in five steps:

| Step | What the player sees |
|---|---|
| 1. Remembrance days | A town marks the day of a famine, epidemic, war, fire, flood or eruption every year. Who lost somebody feels it most. As they die it becomes a feast or fades. |
| 2. Customs | A real person starts one (the first catch shared, the last loaves given away). Others join if they think well of whoever keeps it. The food is real. |
| 3. Local fame | Children hear of the best baker, the bravest guard, the worst ruler. The story drifts with each telling and can be compared with what happened. |
| 4. Between towns | A war or help in a famine leaves a grudge or thanks that parents hand on; it weighs on pacts, wars and grain sales. |
| 5. Breaking with a custom | The young who never lived it may want to stop. Somebody leads each side, friendships suffer, and the followed life picks a side. |

## Rules for every step

1. **A memory belongs to people.** The town's is counted from its residents, never kept as a truth that nobody holds.
2. **Living and told are different.** What a person lived stays in `psyche` when it is on. Here is kept what they hold of a town's past: whether
   they lived it, who told them, how strong it is. Bounded per person.
3. **Only what the teller could know.** An unseen thief is never named to a child.
4. **Weaker each time it is handed on**, taken more or less by the child's birth temper. No dice.
5. **Opinions move only through `move_opinion`.** `Mind`, `remember` and `psyche_day` are not touched. All five work with `psyche` off.
6. **Paid by events** (a calamity ending, the day itself, a birth), never every week over everybody.
7. **A town keeps few memories**, so that a special day stays special.
8. Each step is its own layer with its own flag, off means the same bytes, and is switched on when measured. No coin or grain appears or vanishes.

## Step 1 in detail: remembrance days

**What is remembered.** Deaths are gathered per town and kind while they keep coming: hunger, epidemic, war (between towns or a rising),
fire, eruption, flood. A flood rarely kills, so homes wrecked count too. When a kind has been quiet for two months its spell closes. It leaves a day if its
dead reach both a floor and a share of the town. The day is that of the worst week, so that it is the day people would name.

**One day per kind and town, three at most.** A worse calamity of the same kind takes the day; a lesser one only renews what is held. With
three kept, a new one enters only by weighing more than the lightest.

**Who holds it.** Everybody of five or more in town when it closed lived it: strongly if they lost a partner, parent, child, sibling or
housemate; less if not. On the day, each child of 5 to 15 who has never heard it hears it from whoever holds it most firmly at home, and keeps who told them.
What was lived does not fade; what was told fades a little each year, and once let go it is not told again. Whoever moves away keeps it, but no longer counts for the town.

**What happens on the day.** Those who hold it firmly gather. It feeds their need for company, and those who lost somebody to the same thing
think a little better of each other for some months, up to a limit (as at a funeral). One event a year per day kept, led by whoever holds it most firmly.

**How it ends.** When those who lived it are few, but enough of the town still holds it, it turns into a feast: everybody comes, it is lighter,
and the telling says so. When too few hold it, nobody comes and it is over; the chronicle says who was the last to remember.

**What the player sees.** «Memoria» on the town page: the next day kept, why, what it has become, how many remember and how many of them
lived it. The chronicle tells the first one, the turn into a feast and the end; every tenth in between.

**What others can ask** (read-only, for the "live the day" planner): `special_day(town)`, how today's was kept: who came and in what
part (mourns, attends, hears it for the first time), who told it, and whether it turned into a feast or was the last; `days_kept(town)`,
`next_kept(town)`; and `will_keep(world, day)`, the same answer ahead of time.

## Step 2 in detail: customs

**What a custom is.** A table laid once a year, on a date of its own, by people who pay for it. Three at first, each with its place in the data:

| Custom | Where it can begin | What is shared |
|---|---|---|
| The first catch | a home with somebody who works at sea, when one of theirs or somebody dear went hungry that year | bread for whoever is hungry, on the day the boats go out |
| The last loaves | any town, in the lean weeks before the harvest, after somebody dear **died** of hunger. Hunger alone is not enough: measured, it gave every town this one by year two | bread for whoever is hungry |
| The table of the day | a town that keeps a day of remembrance of a hunger or an epidemic | a meal for those who mourn and for the hungry, on that same day |

**Who begins one.** A resident, by name, with an event behind it: somebody of their home or somebody they care for went hungry or died of it. They
have bread to spare for their own home first, and a character that gives: their kindness reaches a line in the data. No dice (what a neighbour at the
door gets does roll them, so that rule is not reused). One
custom of a kind and two at most in a town. The founder is its first keeper.

**Who joins.** Homes whose head thinks well of the keeper, and that have bread for their own for some weeks. Each pays a small share. A bad year
means fewer homes and a smaller table; a year with no table is told, and three in a row end the custom.

**The food is real.** Each ration is bought at the day's price: coins go from the homes that keep it to the town's market, grain leaves the store,
and the hunger of who eats falls as with any other bread. The hungriest eat first. With no grain on sale there is no table. Coins are the same before and after.

**What it leaves.** Whoever ate thinks a little better of the keeper, up to a limit, through `move_opinion`. The children of the homes that keep it
hold it as their own. When the keeper dies, the one who has joined most years and thinks best of them takes it on; with nobody, it ends, and the chronicle says with whom.

**The followed life.** It joins or not as its character says, until its card asks: to begin one when it could, to take one on when its keeper dies.
The card says what it costs in days of bread, never how it will go.

**What the player sees.** «Memoria» lists each custom: who began it and why, who keeps it, how many homes, how many ate last year. The chronicle
tells its beginning, who takes it on, a year with no table, and its end.

**What others can ask**, read-only: `customs(town)`, `table_today(town)` (who lays it, who eats, how many rations) and `next_table(town)`.

**It fails** if every town ends with the same customs, if the poor pay for them, if a keeper's own home goes hungry for one, or if hunger deaths rise.

**For step 5.** A custom keeps when it began and which homes keep it, so that those who never saw the hunger behind it can want to stop.

## Step 3 in detail: local fame

**What a town tells.** At most one tale of each kind, each about a real person and pointing at the event that earned it:

| Fame | Who earns it | The fact kept with it |
|---|---|---|
| The master | whoever has held the top ranks of a trade in the town the longest | years at that rank |
| The giver | whoever keeps a table for the hungry (step 2) | people who have eaten at it |
| The watch | whoever led the watch while the most thieves were stopped | thieves stopped in their time |
| The good ruler | a ruler of some years under whom few went hungry and nobody rose | years in the seat |
| The bad ruler | a ruler under whom many died of hunger or the town rose | dead of hunger in their time |

**A change from the first idea.** "The bravest guard" cannot be told truly: no event says which guard stopped a thief. The fame goes to whoever **led**
the watch, whom the game does know.

**How it is earned.** Looked at once a year in each town, from counts kept as things happen. Each kind has a floor, so a town can have nobody to tell of. A new
person takes a kind only by clearly passing the fact of whoever has it, not what is told of them. The tale outlives its person.

**Who holds it.** Grown people of the town when it begins know it as it was. Children of 5 to 15 hear it at home, once, from whoever holds it most firmly, and
keep who told them. What was lived does not fade; what was told does. With too few who hold it, it ends.

**How it drifts.** Each person keeps how far their story is from what happened. Whoever tells it hands on their own, moved by what they are: the proud and those who think
well of that person make it bigger, those who think ill of them make it smaller for a good fame and bigger for a bad one. Never past three times the fact, nor under
half of it. The fact itself grows only while they go on, so the page can put the two side by side.

**What it does.** A child who hears it thinks a little better, or worse, of that person if they live, through `move_opinion`. A child raised on a master is
somewhat likelier to choose that trade at 16 if there is room. Nothing else: no coin, no grain, no vote.

**What the player sees.** «Memoria» on the town page: of whom they tell, what is said today, what happened, how many tell it and from whom the followed life
heard it. The chronicle tells when a fame begins, passes to another and is forgotten. No telling ever names an unseen thief or says why somebody did a thing.

**What others can ask**, read-only: `fames(town)`, `fame_told(person)` (what somebody holds and from whom) and `fame_of(person)`.

**It fails** if every town tells of the same kinds of people, if a tale never changes hands or never ends, if the numbers all end at the limit, or if one trade fills because of it.

## Step 4 in detail: between towns

*Written on 2026-12-31 and read by whoever keeps the inner life, whose changes are in it.*

**What happens today.** On three islands of today's game (seeds 1 to 3) a century had 4, 1 and 0 wars, and 37, 34 and 10 deals of grain. Most of that grain went on trust, and more was lost than paid.
So what towns do to each other in a famine will leave more than wars do. How one town regards another fades by a tenth a month: two years later nothing is left of it.

**What leaves a mark.**

| What happened | Who is marked, towards whom | What |
|---|---|---|
| A war ends | both towns, towards the other; more in the one that was attacked or lost | a grudge, with its dead |
| Grain came when a town was short, given or on trust | the town that ate, towards the one that sold | thanks, with the days of bread |
| A town short of grain was refused | the town that was refused | a grudge |
| Grain lent was never paid | the town that lent | a grudge, with the grain lost |

A mark needs a floor (dead, or days of bread for the whole town), so that a usual deal leaves nothing. One of each kind for each pair of towns: a worse one takes its place, a lesser one renews it.

**Who holds it.** As in step 1: whoever was five or older and lived in the town that day; then each child of 5 to 15, once, from whoever holds it most firmly at home, weaker by the child's birth temper. Somebody who lost one of theirs in that war
holds it firmly. That moves only how towns regard each other, never what is thought of a person, unrest or stress: grief stays with the inner life, and so `Grief::blame` is not read. Whoever moves away keeps it, but it counts only for the town where it happened. Whoever moves to the very town it is about lets it go little by little.

**What it changes.** One thing only: today a relation fades towards zero, and with this layer it fades towards what the residents hold (thanks less grudges, as a share of the town, within a limit). Pacts, wars and grain on trust
already read that relation, so nothing else is touched. What the ruler holds counts for more than anybody's, within the same limit. The limit stays well short of what a war asks for, and leaves a pact possible: a memory alone never starts a war, and old enemies can still make peace.
The ruler's part is in the same sum, and the page gives it as one of the reasons why the town is cold or warm.

**How it ends.** What was lived does not soften with years alone but with deeds: grain that comes in a famine, a debt repaid, a pact kept. Each takes them more or less by birth temper, and a few never forgive. The town lets a grudge go when those
who still hold it are few, even if somebody does. What was told also fades by itself, as in step 1. A wrong undoes thanks in the same way.

**What the player sees.** «Memoria», in the town page, says what the town holds against or in favour of each other town, since when, how many lived it and how many were told. A war or a refusal that comes with a grudge behind it says so and
points at what began it. No new card in this step. Its events carry no feeling yet: how war and peace between towns are felt belongs to a later level of the inner life.

**It fails** if every pair of towns ends up with a grudge, if wars or hunger deaths rise beyond the spread between islands, or if none is ever let go. Coin and grain do not move by themselves.

## Measured before it goes on

Twelve islands or more for a century: days begun, turned into feasts and ended; how many each town keeps; how many people hold one; hunger
deaths, riots and wars with and without it, which should not move beyond the spread between islands; time per century, at most +2 %.

It fails if every town keeps the same days, if none ever ends, or if a player never meets one in a life.

## Approaches

- **One memory, five things that grow from it (chosen).** They touch: a feast can be quarrelled over as a custom is.
- Five separate features: quicker each, but customs and quarrels would ignore each other.
- Wait for the town-mind piece: one piece less to fit together later, but much later.

## Left to the builder

Numbers live in `data/world/*.json`. Steps 2 to 5 get their own detailed part here before each is planned.
