# STRATA — rules for Claude Code

Deterministic world + individual-life simulation, built in Rust. Source of truth for intent:
`docs/DESIGN.md` (§15 architecture, §17 roadmap). Challenge the design when it is technically
unsound, but say so in the plan and in `docs/PROGRESS.md`. How the Rust line differs from the
original TypeScript reference: `docs/RUST_MIGRATION.md`. Dev guide (Spanish): `docs/DESARROLLO.md`.

## Repo map

- `packages/sim-rust` (`strata-sim`) the simulation. No windowing, no filesystem, no wall clock.
  - `campaign/` daily engine: `mod.rs` (events, market, decrees), `people.rs` (needs, verbs, health,
    kinship, inheritance), `rules.rs` (tables from `data/`), `ledger.rs` (grain/coin market).
  - `demo_world.rs` world + monthly engine kept to replay old saves; `terrain.rs` map generator.
  - `calendar.rs`, `hash.rs`, `rng.rs` primitives pinned to the TypeScript reference (`27271b3`).
  - `replay.rs` binary save (seed + ordered commands, versioned; layout 2 in `replay/format2.rs` also
    records the rules fingerprint and the digest of the world reached); `rule_files.rs` lists every
    embedded data file (a new `include_str!` must be added there, a test checks it);
    `tests/fixtures/saves/` frozen saves per ruleset (add files, never rewrite them); `reports.rs` read-only views
    (life table, descent tree, stats); `stories/` read-only story sifter (26 patterns; each reads events, never invents a motive: `tests/story_lives.rs` checks every claim); `bin/strata-report.rs`
    headless runner. Each rule layer (justice, rumors, unrest, polity, council, rebellion, diplomacy,
    migration, funerals, floods, spoilage) is its own file in `campaign/` with its data in
    `data/world/<layer>.json`, a header flag and a replay version (see `replay.rs`, versions 7-23).
- `apps/lab-worker` the simulation alone as plain WebAssembly: the lab's web workers (`apps/bevy/web/taller.js`) live the repeats
  of an experiment with it. The lab itself is `panels/src/lab` (questions, verdicts, `news.rs`, speeds and camera in
  `view.rs`), `apps/bevy/src/lab` (table, towns up close, screen; `workshop.rs`: the bench, trays and each
  rule's thing, so a new layer needs one in `tool`; `balance.rs`: the scales, which tip only as far as the verdict is sure) and
  `sim-rust/src/lab/trial.rs` (one island with its dice, and how far luck explains a difference). Its verdict measures are
  fixed before the islands live; never pick them after.
- `packages/panels/src/alerts.rs` + `apps/bevy/src/warnings.rs` the disaster warnings over the island; their words, and the
  government panel's, come from `government::dangers`: a new disaster is added there once.
- `packages/panels/src/ending.rs` + `apps/bevy/src/ending.rs` the closing page of a game that reached its last year.
- `apps/bevy/src/sound` the sound: `synth.rs` makes it, `mix.rs` says how loud from the world and the camera (both pure),
  `speakers_*.rs` play it. Linux builds are silent without `--features sonido-linux`. It only reads the world.
- `apps/bevy` the game (Bevy, default member since part 7 of `docs/BEVY_PORT.md`); it runs the same sim
  through `CampaignOptions::GAME`, its panels come from `packages/panels`. Its CI job is separate (tests,
  one software-GPU frame and the browser build); the rust job excludes it.
  Keep it light: never one mesh for the whole island, and nothing rebuilt per drawing. Things are entities that share shapes made
  once, on demand (`library.rs`: `Library`, `Cast`, `Copy`; `Gaze` says what is near enough to move): plants `woods.rs`, houses
  `streets.rs`, dressing/wild/yards/crisis `dressing/troupe.rs`; far shapes are generated (`coarse.rs`). The ground is cut in squares
  with three details and repainted in the background (`chunks.rs`). Vertices are quantized in `pack.rs`. Shipped builds use the
  `dist`/`web` profiles, `packages/inventory` (an empty stand-in that lets Bevy's unused reflection go) and only the sprites
  `apps/bevy/build.rs` picks (add new sprite families there). Measure with `cargo run --release -p strata-bevy --example medir -- [years] [distance]`.
  The view has one look per era (`kit/forms.rs`, look = era index 0-6; the kit's own `building_`/`prop_` models are look 1):
  whatever a town draws needs a form in every era or a reason in `TIMELESS`, and a test enforces it. `--era 1-7` previews one.
  Rule: nothing a town draws is left behind by its era. Every building and object the view sets down has a form per later
  look (`kit/forms.rs`: `FORMS`, or a model `era<look>_<name>`) or is listed in `TIMELESS` with the reason; a test scans the
  drawing code, so a new object in neither list fails. People change up close (`kit/figures.rs`) and far away (`wardrobe.rs`).
  Light has one source, the sky (`sky.rs`, `shaders/sky.wesl`): sun, moon, stars and eclipses follow the island's date, on a slow day of
  their own (a game day would flash). New effects in `toon.wesl` take light and shade color from it, never constants of their own.
  The fifteen land and office ladders are dressed by one table, `kit/callings.rs` (`dress(trade, era)`: hat, cloth, tool, extras), which
  `figures.rs` reads up close and `wardrobe.rs` far away; a new ladder needs a `Trade`, a row there and a place in `seats/life/callings.rs`
  (tested) and a way of working in `kit/labors.rs` (`labor(trade, era)`: key poses of a loop, shared by scenes and map). Every new game has those ladders; `--sigue Judicatura` makes a capture follow one. Each illness has its look in `kit/ailments.rs`.
  The slow day: `sim::SPEEDS[LIVING]` (key `0`, button «Vivir el día») lives a day in `sky::DAY_SECONDS`. `SimClock.hour` is the one hour of what is
  seen: the sky follows it at every speed, and at the living speed the calendar does too (one day lived at midnight; a waiting card is shown at 07:00).
  `people/living.rs` plans the towns near the eye once a day on their real distances (`Spots` is where each `routine::Place` stands and the
  `Ground`), picks who is shown so both ends of an errand are on screen (`cast`) and draws each where their day has them at that minute (`seen`);
  `Folk.lived` holds those plans for whoever draws places or answers a click. People walk at twice the pace of the loops there (`STRIDE`) and
  whoever is late runs (`RUSH`, the planner's `hurry`). Towns seen from afar keep one errand each (`plans`). Nobody is drawn
  asleep indoors or out at sea. `STRATA_DIA=1` prints a town's day when it is planned; `--captura f.png --vivir si --hora 14.5` shows an hour of it.
  Motion: `drift.rs` is what the season puts in the air near the camera (never indoors), `streets.rs` gives finished, kept buildings a flag or vane and
  settles a house that goes up a stage, `seats::opening` pops a scene up, `panels::slide_in` slides a panel in. All read the clock and store nothing in the game.
  Seats (`seats/`): the stage that shows what the player plays up close, beside the panel. A scene is a function returning a `Set`
  (props, actors, eye) read from the world; `life.rs` picks among 28 for the followed person. `--panel vida --escena KEY` previews one.
  `choice.rs` does it for what that person has to decide (a card open, or the page of the year): a scene for the situation and one per option,
  laid out from `World::concern`, which never says what the card does not; a new kind of moment needs a `Matter` there (`--panel tentacion --escena tentacion:1`).
  `line.rs` does the same for a family (panel Linaje, `--panel linaje --escena ladera`): a hill with a step per generation, its
  living, houses, trades and graves. `rule.rs` does it for a town (panel Gobierno, `--panel gobierno --escena sala`): hall, street,
  stores and crises, read through `Reign`. `Act` names a scene of any of them; `Set::names` hangs names under people.
  `pantry.rs` holds what a life and a town share of the `goods` rules (mill, oven, brewery, how a home gets its bread; `--panel talleres`, `--panel gobierno --escena horno`,
  `--panel vida --escena pan`): a shop is drawn open, shut, burnt or as far up as its site is. Its buildings are `kit/shops.rs`, one form per look.
  `coffer.rs` does the same for loans and banks (`--panel gobierno --escena fiados|banco|corrida`, `--panel vida --escena cuentas`); its furniture is `furniture/coin.rs`.
  `tale.rs` does it for the stories (panel Historias, `--panel historias --escena libros`): one scene per pattern of the sifter, on the day it
  happened, with who lived then at the age they had (`Told`, `people::Kit::on`); a new pattern needs a line in `scenes!` (tested). `farewell.rs` does
  it for the closing page (`--panel fin --escena ultimo-dia|epocas|gente`). A scene never shows a motive nor an amount the events do not say.
  Disasters and war on the map: `blows.rs` reads what each house, field and wood suffered (never longer than the simulation says),
  `kit/scorched.rs` burns or ashes any house, `havoc.rs` shows flames, the volcano, levies and risings, `march.rs` finds their way.
  `--hasta incendio|volcan|guerra|alzamiento|mudanza` makes a capture wait until it really happens.
  `company.rs` does it for the followed life with one of its people (panel Gente, `--panel gente --escena trato:consolar`): one scene per deed of `ties`.
  One wind (`wind.rs`): smoke, cloth, vanes, plants and what drifts take their way from it, never from their building's turn; the shaders repeat its numbers (tested). A building carries hanging banners, never a flag of its own.
  One clock: shaders move by `beat()`, twelve drawings a second like the models, never by `globals.time` (tested). What drops its leaves takes its bare form in winter
  (`scenery::drawn_from`, `nature::wintered`) on map, stage and lab; what is alive (`troupe::alive`) holds no snow; trodden ground (`relief::TRODDEN`) keeps patches.
  One set of colors for words (`theme.rs`): no file that writes over the game makes up its own (tested). What turns with the season keeps its finish (`surface::leafy`).
  Between towns: `roads.rs` works out the roads (painted by `relief.rs`, a bridge at each crossing) and keeps plants off them; `journeys.rs`
  walks each household of a `Relocation` event along them. `scenery::grove` gathers the open land's wood into groves that `Climate::woods` thins.
  A town founded in the woods clears them around its hall (`Climate::hewn`): ask `Climate::biome`, never `tile.biome`, for what a tile's land is now. Island 42 has no
  such town: look at another one with `--semilla 5`.
  Start menu (`cover.rs`): beside the menu the island takes turns with a scene of each mode, drawn by `seats` and `lab`; `cover/cast.rs`
  picks who from the game in play or from a small sample island. `Cover::on` is None between two, so one gives the camera back before
  the next takes it. `--modo vida:3` previews one.
  The living town: `packages/sim-rust/src/routine` says who is where and why (read-only, another layer's job); the view draws it.
  `openings.rs` shuts and opens kept places (every model notes its doors and windows with `Builder::doorway`/`opening`, so a new
  building needs nothing else), `stops.rs` says where people stand (on land, outside walls, one to a spot), `yard::has_library`
  must stay the planner's rule, `seats/library.rs` is the inside at an hour, `kit/stalls.rs` and `kit/carry.rs` are what is sold and carried.
  `market.rs` draws the plaza's stalls, `daypage.rs` opens `panels/src/day.rs` on a click, `seats/hour.rs` is the followed life this minute
  (`--panel vida --escena ahora`, `--panel dia`, `--puertas abiertas|cerradas|tarde`). `windows.rs` leaves dark every house with nobody awake and every shut kept place,
  `today.rs` is the strip of nightfall (`day::today`), `daypage::ride` keeps the camera on one person, and `sound/mix.rs` takes the hour of
  the nearest lived town (`Hubbub`). `carried.rs` puts the plan's goods in hands, `habits.rs` brings out gulls, a cat and a dog, `timekeeper.rs`
  stands the era's timepiece (`kit/clocks.rs`), `afar.rs` draws boats on painted water (`ground::water`) and graves at `graveyard_spot`.
- `tools/strata` the `cargo strata` launcher: play, test, simulate, package, art pipeline.
- `data/` game content as JSON (`world/`, `people/`, `art/`). Never hard-code content in Rust.
- `assets/` packed art (`raw_generated/` and `packed/` are pipeline output; `hand_refined/<id>.png`
  overrides generated art). `docs/ART_BIBLE.md` is the visual direction: every visible state must
  come from real simulation state.
- `docs/REPERCUSIONES.md` map of cross-layer effects: read it before adding a feature.
- `schemas/world_rules.schema.json` era rule bundles (`data/era_rules/<era_id>.json`: laws, faction events, world
  modifiers). `scripts/` (Node, no deps): `extract_registries.mjs` derives `data/registries/registries.json` from real
  data; `validate_rules.mjs` (4 gates; gate 4 runs `strata-report` when it is built, else a JS model);
  `generate_era_rules.mjs` (LLM draft + validate). The sim embeds one bundle per era (`origins-frontier.json`,
  `agrarian-civic.json`, `mercantile-industrial.json`, `grid-broadcast.json`, `internet-network.json`, `automated-bio.json`,
  `strata-horizon.json`) as a set (`campaign/era_set.rs`): an era's laws, events and modifiers act only once the island
  reaches that era (discovery layer); passed laws stay. `--era-bundle FILE` replaces its era's slot. The save keeps the
  first bundle's fingerprint; changes to the others show through `rule_files`. When the first bundle changes, put its old
  text in `data/era_rules/archive/` (and `ARCHIVE` in `era_set.rs`, `rule_files.rs`): saves made with it then load and
  replay with it instead of being refused. Councils repeal era laws they now oppose (`era_repeal.rs`,
  `data/world/era_council.json`). (`campaign/era_rules.rs` parses, `era_layer.rs` applies; replay version-word bit 18 + 10-bit bundle fingerprint in bits 20-29, no version bump; bit 17 is `codes`).
  **On in the game and in `all`** since 2026-12-31, by the user's decision (PROGRESS): a change to its rules or data needs its own flag, level or version (the first bundle's old text goes to the archive, as above).
- Discovery layer (`campaign/discoveries.rs`, `data/world/discoveries.json`, DESIGN §9): per-town knowledge per field,
  techniques with prerequisites (held while knowledge stays over the threshold), eras as labels that follow what is held
  (can fall back). Techniques marked `late` (printing, steam, banking, electricity... up to eras 4-7) act only with
  `later_eras` (layout-2 extra flag 6, needs discoveries; on in the game and `all`); without it saves replay as before.
  The letters ladder (`campaign/discoveries/letters.rs`, `data/world/letters.json`, option `letters`, layout-2 extra flag 7)
  lays tallies-to-paper techniques over the data (new ones appended, indices stable), gives each person `reads`, gates
  faith/trade/medicine ranks 4+ on reading once a town writes, burns records with fires and lets gazettes stop false tales;
  with it the yearly step also applies learning/diffusion effects (they never acted before). On in the game and `all`.
  Learned health (`letters.json` health, option `learned_health`, layout-2 extra flag 9, needs the ladder): readers add to
  medical knowledge, reading mothers lose fewer children under five and die less in childbirth. On in the game and `all`. Knowledge diffuses only between towns in contact (no war; a pact or
  relation >= `contactRelation`). Legacy version-word bit 19 / layout-2 extra flag 3, needs `careers`; **on in the game
  and in `all`** since 2026-12-23. Its hooks (harvest, watch, theft, fire, rebuild, `rank_closed`) return their input
  unchanged when the layer is off. `discovery_view.rs` gives the panels field progress and technique names; the
  Gobierno panel shows a «Saber» section and the status line the era.
- Land careers (`campaign/careers.rs` + `data/world/careers_land.json`): five land ladders after the four base ones, chosen
  with town terrain; farming/fishing skill raise food (`land_food`). Layout-2 extra flag bit 4, needs `careers`; career
  choices use tag 204. **On in the game and in `all`** since 2026-12-29, with `offices` and `lore`, by the user's decision; without it careers behave exactly as before.
- Office careers (`campaign/offices.rs` + `data/world/careers_offices.json`): ten State and Force ladders after the land
  ones, seats capped per town and open only with the layer they serve; guards raise the watch, tax collectors the catch of
  evaders. Layout-2 extra flag bit 5, needs `land`; career choices use tag 205. **On in the game and in `all`** since 2026-12-29. Without `lore`
  no island reaches the electric era in a century: an experiment that turns `lore` off must turn both off too.
- Lore (`campaign/discoveries/lore.rs`, `data/world/lore.json`, option `lore`, second flag word, bit 15, needs discoveries and `land` or `offices`): the skill of
  the land and office ladders earns their town knowledge (`field_points`): farmers, herders and fishers agriculture; foresters, miners and
  soldiers craft; sailors, collectors and diplomats trade; clerks, judges and politicians letters. No dice, no coin. **On in the game and in `all`** since
  2026-12-29, by the user's decision (PROGRESS): a change to its rules or to `lore.json` needs its own flag or version.
- `src/audit/` + `bin/strata-audit.rs` headless balance audit: multi-seed runs (`--parallel` gives the same bytes as
  sequential), `--verify-determinism`, endings classified from registry thresholds, dead/dominant flags (<2 % / >65 %),
  `audit_report.json`. Runs stop at year 200 (`MAX_YEARS`; 100 by default). With promoted towns it adds a census
  (`audit/census.rs`): events by kind per 1000 person-years, founding against promoted towns. Baseline reports live in `docs/audit/`.
  `audit/life.rs` + `bin/strata-crisis.rs` measure career mobility across generations, laws, hazard repair and
  cause-chain depth, and list the largest crisis threads; `chains.rs` walks event causes up and down (read-only).
- Balance revisions (`campaign/balance.rs`, `data/world/balance.json`): a save stores the rule revision it was played
  under in version-word bits 30-31 and replays with it (old saves read 0). New games use `BALANCE_REVISION` (0);
  `LATEST_REVISION` (2) is a candidate chosen with `World::use_balance_revision` / `strata-audit --revision 2` / `strata-report --revision 2`.
- Politics (`campaign/politics.rs`, `data/world/politics.json`, option `politics`, layout-2 extra flag 8, needs the council):
  rulers' agendas move the tariff towards their group's favourite when no problem calls; merchants count tariffs. On in the
  game and `all`; with it the treasury "overflows" above the works reserve. M2 (`tests/divergence.rs`) runs 24 seeds: population
  22 (year 50 only), wealth 23, profiles (statutes + techniques) 22, living laws (5+ sets in years 50-100) 23; survival on seeds 1-3 (PROGRESS, 2026-12-25 and 2026-12-27).
- Treasury rules (option `treasury`, layout-2 extra flag 10, needs the state): popular unrest counts only the levy paid by
  homes outside the richest fifth. On in the game and `all`. The audit's famine ending needs 1 % of the town starved in the
  drought year, and empty towns are not sampled (2026-12-25).
- Pósito (`campaign/posito.rs`, `data/world/posito.json`, option `posito`, layout-2 extra flag 11): towns hold grain back in
  plenty, sell it at the just price in dearth and open it free for a month after a riot. On in the game and `all`.
- Hamlets (`campaign/hamlets.rs`, `data/world/hamlets.json`, option `hamlets`, layout-2 extra flag 12, event `Hamlet`):
  a town crowded for a year founds a hamlet on free land of its territory; founders pay the town firm, the town gains
  housing places and harvest. Up to 3 per town; the hamlet stays part of the town. On in the game and `all`.
- Twelve town slots: `MAX_TOWNS` (12) sizes every per-town table; `TOWN_COUNT` (5) is the founding towns. A game's
  towns in use are `town_count()` (`World::towns()` returns only those); loops in `campaign/` run `0..self.town_count`.
  Never roll dice per slot: only for towns in use, and the yearly rain only for the founding towns. Islands and sea
  routes are per game (`Campaign::island`, `sea_days`); `island_of` and `sea_travel_days` know the founding towns only.
- Town charters (`campaign/charters.rs`, `data/world/charters.json`, option `charters`, layout-2 extra flag 17, event
  `Charter`, needs hamlets): a town with all its hamlets that stays crowded turns its oldest hamlet into a town in the
  next free slot, with a quarter of its people, grain and coin and the hamlet's land, three tiles at least (`Terrain::split_town`). **On in the game and in `all`** since 2026-12-31, by the user's decision (PROGRESS): a change to its rules or data needs its own flag, level or version.
  With daily bread and `psyche` a typical island has three riots in a century, and one in five ends in a cycle of them (PROGRESS). Saves
  with it store town pairs in base 12. A town and the towns chartered out of it are one district
  (`Campaign::district`) and pool the knowledge they earn each year. Panels and main's Bevy view follow `town_count()`.
- Districts (`campaign/districts.rs`, `data/world/districts.json`, option `districts`, layout-2 extra flag 23, needs
  charters): towns of one district never war on each other and only the mother town declares wars; the yearly chance of
  a fire, epidemic or flood in a town of a district of several is scaled by its people over 500 (`hazard_shares`); a blight strikes the whole
  district; a new town's first ruler keeps the mother town's laws. No dice of its own. **On in the game and in `all`** since 2026-12-31, by the user's decision (PROGRESS): a change to its rules or data needs its own flag, level or version.
- Indexation (`campaign/indexation.rs`, `data/world/indexation.json`, option `indexation`, layout-2 extra flag 25, needs
  the state and the economy layer): coin is fixed while people multiply, so amounts written in founders' coins (bread price
  band and the pósito's just price, levy exemptions, riot thresholds, council treasury lines, works reserve, watch pay,
  house, rebuild, hamlet, funeral and intervention costs) are multiplied by the coin per living resident
  (`coin_index`, monthly, never above 1 000). No dice, no coin moved. On in the game and `all` since 2026-12-26.
  `Campaign::unrest_parts(town)` sums what pushed and eased a town's unrest (read-only, no flag).
- Minting (`campaign/mint.rs`, `data/world/mint.json`, option `mint`, layout-2 extra flag 21, event `Mint`, needs the
  state and the economy layer): the island starts with unissued coin (the vault, counted by `total_coins`); a ruler with
  an empty treasury and a hungry or restless town strikes coin into the treasury, and the bread price floor follows the
  coin in circulation (`circulating_coins`, `money_index`), which is inflation. **On in the game and in `all`** since 2026-12-31, by the user's decision (PROGRESS): a change to its rules or data needs its own flag, level or version.
  `Campaign::trade_flow(town)` is each town's balance of trade in coin (read-only, no flag). Extra flags 19 and 20
  are left for the `arable` and game-length branches.
- Building costs (`campaign/building.rs`, option `building`, extra flag 13): a household pays the town firm for its first
  house or the repair of an empty one, and waits without the down payment. Husbandry (`campaign/husbandry.rs`, option
  `husbandry`, flag 14): herds give food monthly and meat in famines, as market grain. Wounds (`campaign/wounds.rs`, option
  `wounds`, flag 15, stream `campaign.wounds`): survivors of a fire or an eruption can get the `Wound` condition, linked to
  the disaster. All three on in the game and `all`; data in `data/world/{building,husbandry,wounds}.json`.
- Game length (`campaign/length.rs`, layout-2 extra flag 20 plus one header word with the last month): a game ends at year
  100 (`END_MONTH`) unless `World::use_end_month(LONG_END_MONTH)` makes it 200 before its first day. Rules ask
  `Campaign::end_day`, never a constant. In a long game an era can ask for other techniques (`longRequires` in
  `discoveries.json`: the automation era needs medicine T5, not T6). The game starts 200-year games
  (`apps/bevy/src/sim.rs`, since 2026-12-26); a loaded save keeps its own length. A load replays the whole game, so it goes
  in steps (`replay::Loading`, `save::Loading`) and `game::step_load` draws its progress. The tools play a long game only when `--years` is over 100.
- Price signal (`campaign/economy.rs`, `market::step_to_cover`, `priceSignal` in `data/world/economy.json`, option
  `price_signal`, layout-2 extra flag 18, needs `economy`): the weekly quote moves towards floor × 180 / days of grain in
  store, with its own ceiling, instead of asking for grain until next summer (which pinned every game at 68). Off in the
  game and out of `all`: with it bread sits at its floor and towns stop telling their neighbours apart, past the limits of `tests/economy.rs` (PROGRESS, 2026-12-31). `Campaign::price_response` (read-only) measures it in `--series` and in the audit.
- Government orders (player commands, replay tags 206-208, no flag): `World::open_posito` (free bread for a month, once a
  year per town; in the game), `order_mint` (needs `mint`; twice the legitimacy cost) and `grant_charter` (needs `charters`;
  the oldest hamlet becomes a town now). The Gobierno panel offers each only when `can_*` allows it.
- `campaign/scene.rs` + `data/world/scene.json`: what an onlooker sees and no rule reads. Houses with the days
  their works start and end (`dwellings`), the dead of each disaster until burial (`casualties`, `unburied`) and herds
  with their young (`herd`). No save flag of its own: by itself it must never change a person, a coin, an event or
  another stream's rolls; the three layers above are what give it cost.
  `strata-report --scene` prints it.
- The living day (`src/routine/`, `data/people/routines.json`, design `docs/superpowers/specs/2026-12-29-living-day-design.md`): read-only like
  `stories/`. `routine::town_day_on(world, town, &ground)` lays out the day the campaign has just lived: for each resident a list of
  `Stop { from, until, place, doing, with, carrying, because }` (minutes 0-1440; the gap between two is the walk, measured by the `Ground` the
  view passes), the `Opening`s (a place is open while its keeper is there), what is `Closed` and why, and `Handover`s of real goods between named
  people (`TownDay::trace` follows one back). Keepers are residents picked by stated rules (`keepers.rs`); `TownDay::has(place)` is the one rule for
  whether a town has a library, a school or a stall. Truth rule: it may choose the hour and which resident handed which part of a real figure of
  that day; never a motive, a total or an event, never an unseen thief. `routine::faults` checks a plan (nobody in two places, time for every walk,
  keepers at their doors, both hands at a handover, every `because` real) and `tests/routine.rs` that a year planned daily keeps its digest.
  `campaign/onlooker.rs` keeps what the game decides and forgets the same day (whom a week was spent with, who played with whom, who told whom
  a tale, what the dead did, who went out for food and which door gave): like `scene.rs`, no flag, no dice, never read by a rule. A new kind of day goes in `days.rs`/`keeping.rs`/
  `leisure.rs`/`pulled.rs` (a town's day of remembrance is `keep_the_day`), a meeting in `meet.rs`, going out for food in `fending.rs` (room for it past a meal or out of work in `outing.rs`, never from an open door), a thing changing hands in `goods.rs`, the sales of owned fish in `fishing.rs` (boats, landing, stalls: only what `fish_deals` holds); hours by era in the data. `strata-day` prints a town's day.
- Accession largesse (`campaign/largesse.rs`, `data/world/largesse.json`, option `largesse`, layout-2 extra flag 16, needs the
  polity): a ruler seated by inheritance or appointment opens the pósito, remits the street's levy for three months and
  gains 100 legitimacy. On in the game and `all`. The audit's civil war ending, with rebellions on, needs a rising that
  fights at least 3 months in the last decade.
- Living ecology (`campaign/ecology.rs`, `ecology/forest.rs`, `data/world/ecology.json`, option `ecology`, layout-2 extra
  flag 22, event `Ecology`): fish stocks and woods regrow on a logistic curve. Over-fishing thins the catch and leads to a
  closed season (veda) until the stock returns; woods give firewood and timber, burn with town fires, and bare slopes
  raise flood chance. No dice. On in the game and `all`.
- Empty hamlets (`campaign/scene.rs`, option `empty_hamlets`, layout-2 extra flag 26, needs hamlets): when a town shrinks, its
  hamlets lose their share of the houses too (never the last one), and new houses fill the plots that wore away. It changes who
  pays for repairs, so it is a rule. On in the game and `all` since 2026-12-26.
- Disease ecology (`campaign/diseases.rs`, `data/world/diseases.json`, option `diseases`, layout-2 extra flag 24, needs
  epidemics): five named diseases (pox, flux, marsh fever, plague, lung sickness), each with its cause (afar, floods and
  crowding, wet land, full granaries, winter and thin woods), spread, deaths and immunity; chance scales with people; the
  island's medicine tiers treat them. Rolls come from the epidemic stream. On in the game and `all`.
- Climate cycles (`campaign/climate.rs`, `data/world/climate.json`, option `climate`, layout-2 extra flag 27): the
  island's rain follows an irregular 3-7 year cycle ending in one or two dry years, so droughts come together; the wet
  year after brings floods and marsh fever. `climate_year(seed, year)` is pure (own stream `campaign.climate`, nothing
  stored). On in the game and `all` since 2026-12-26, together with indexation: alone it raises civil war (PROGRESS).
- Diet (`campaign/diet.rs`, `data/world/diet.json`, option `diet`, layout-2 extra flag 28, event `Diet`): each person keeps
  the share of their food that is fish, milk or meat over about a year; it moves sickness, child deaths, old age and births
  around a neutral middle, and childhood fare sets adult height and share of wages (never the harvest). The herds' table goes to those who buy their
  bread, and agriculture techniques and electricity lay more on it. No dice, no grain or coin moved. On in the game and `all`.
- Credit and debt (`campaign/credit.rs` + `credit/{book,lend,collect,estate,stages,bank}.rs`, `data/world/credit.json`,
  option `credit`, layout-2 extra flag 29, events `Credit`, `Default` and `BankRun`): a hungry household that cannot pay its
  bread and gets no alms borrows a week of it against its wages, free of interest since 2026-12-28 (`breadInterest`). How a town lends follows its techniques (`stages` in the
  data; the last stage whose techniques the town holds, and back again if it loses them): `favor` (kin and neighbours, no
  interest, nothing seized), `tally` (`letters.tally` or `trade.weights`: interest, seizure), `contract`
  (`letters.written_law` + `trade.bookkeeping`: garnished wages, the treasury lends and with `mint` the vault, whose coin
  returns on repayment; the down payment of a house can be borrowed) and `bank` (`trade.banking`). From `tally` on the
  households of the trade guild are asked to lend first (`Campaign::moneylender`), and a merchant buys part of a cargo on
  credit and repays from its sale. A town at `bank` keeps a bank (`bank.rs`): lenders deposit spare coin, the bank lends it
  above a reserve and credits its savers, a saver short of bread withdraws before borrowing, and a bank that cannot pay a
  withdrawal or has lost a fifth of its deposits suffers a run (savers share the chest and lose the rest, loans pass to the
  treasury, unrest rises, the bank shuts three years). The chest is a coin account (`total_coins` counts it);
  `money_supply` is coin outside the chests plus deposits. Without the discovery layer a game lends as `contract`. Lenders
  withhold a share of wages above the day's bread. Each loan is one record, claim and debt; `credit_books` adds up both
  sides. Debts before heirs, claims and deposits to heirs; riots burn what the poor owe; defaults cost opinion and standing
  and push unrest (`UnrestParts::debt`). A household fails once a month however many lenders it owes (`tell_failures`); the island's chronicle
  leaves `Default` to each life's history. No dice. **On in the game and in `all`** since 2026-12-28, by the user's decision (PROGRESS): from
  then on a change to its rules or to `credit.json` needs its own flag or version, or saved games replay differently.
  `strata-report --credit` prints each town's stage, debt, defaults, banks and who lends to whom; the life panel shows a
  household's debts, claims and savings. The wealth levy, riots and the wealth figures count deposits (`depositsSeen`,
  `Campaign::means`). Not yet: loans for study (it costs no coin today).
- Greed and prudence (`campaign/credit/temper.rs`, `data/world/temper.json`, option `temper`, second flag word, bit 13, needs `credit`):
  no bread is lent when the grain on sale covers few days; the head of each home lends, asks and collects by character: the greedy take
  interest or lend to kin alone and leave little when they collect, the kind give more time once and feed who has no wage, nobody lends
  to whom they loathe, the proud wait before asking. Failures raise usury until repaid; a loss hardens and help softens
  (`Lending::lessons`). `greed`, `shame` and `patience` are the only readers of character (where `psyche` plugs in). No dice.
  **On in the game and in `all`** since 2026-12-28, by the user's decision.
- Provision (`campaign/provision.rs`, `provision/deals.rs`, `data/world/provision.json`, option `provision`, second flag word, bit 11, needs
  the state and the polity): every fortnight a town short of grain buys it from towns with more than they keep. The ruler's group
  decides when, who pays (owners: the town's business; the people: a levy on the rich; the devout: alms) and how it sells;
  patience, greed, tariff, pacts and war count; towns can owe each other (`town_debts`). Never pay it from the treasury of the
  people or the devout: that coin is the daily alms, and spending it raised hunger. `Campaign::grain_policy` is what panels show.
  No dice. **On in the game and in `all`** since 2026-12-28 (PROGRESS: deaths without grain fall from 161 an island to 6 in a century).
  From then on a change to either layer's rules or data needs its own flag or version.
- Shared decisions (`campaign/years.rs` + `years/`, `campaign/moments.rs` + `moments/`, `data/people/{years,moments}.json`, option
  `choices`, layout-2 extra flag 30, command tags 209-212, streams `campaign.choices` and `campaign.seat`): following someone is
  holding their seat. Each birthday opens a page (`World::year_page`, `lean`, `begin_year`) whose leanings fill free weeks with
  activities the person could already do; hungry or ill weeks yield to character. A moment (`World::moment`, `answer`, `delegate`)
  is a temptation to steal, likelier in need, or a match: the same dice for everyone, residents answer by character at once, the followed life is asked
  before the next day. `World::waiting()` says something is pending: whoever runs the days must check it before each one. With
  everything left to character the history equals one without a seat (tested). **On in the game and in `all`** since 2026-12-29, by the user's decision (PROGRESS): from then on a
  change to its rules, `years.json` or `moments.json` needs its own flag, level or version, or saved games replay differently. Nobody holds a seat in the lab,
  the samples and the audits, so nothing ever waits there. `--decisiones` is accepted and does nothing. Design:
  `docs/superpowers/specs/2026-12-27-one-world-many-seats-design.md`. Panels in
  `packages/panels/src/{year,moment}.rs`; `src/lives.rs` + `strata-report --choices --live N` measure whether plans matter.
- Words of the cards that come back (`campaign/wording.rs`, `data/people/wordings.json`, no flag): the neighbour, the dare, the blame, the parent
  ill, hunger and illness have several wordings, picked by a pure function of the person and of how often they were asked before, which
  their own events tell. A card that returns says so and how the last one ended (gave, lent and still owed, refused). It is only read: no dice,
  no state, so the file can change without a level (tested: a history whose chronicle is wiped every night has the same digest). The events
  of those answers are written with the constants of `wording.rs` and found by them: never write one by hand. Every dare is on the rock its
  scene shows. The text of events is not in `state_digest`, so a mistake in them is corrected where they are written.
- Necessity (`campaign/necessity.rs`, `data/world/necessity.json`, option `necessity`, second flag word, bit 0; the first word sets bit 31): when a
  person chooses the week's activity, the hunger they feel is the worst in their household, not only their own
  (`felt_hunger`), so an adult no longer rests while the children starve. Nothing else reads that value. No dice, no coin
  moved. **On in the game and in `all`** since 2026-12-27, by the user's decision (PROGRESS: it cuts hunger deaths by a quarter).
- Drive (`campaign/drive.rs`, `data/world/drive.json`, option `drive`, second flag word, bit 9): comfort lifts the mood and no longer weighs by itself in what people do (mood still does, a little). How many days
  of bread the home's coin buys (`Campaign::ease`) takes its place in the week's choice: little sends people to work, much sends them to market. The rich
  going to market is what brings their coin back to the town, so nothing that gives comfort may keep them from it. No dice, no coin moved. **On in the game
  and in `all`** since 2026-12-28, by the user's decision.
- Era steps (`next_step` in `campaign/discoveries.rs`, `eraYears` in `data/world/discoveries.json`, option `era_steps`, second flag word, bit 10, needs
  discoveries): the island climbs one new era at a time and lives each at least five years; an era it already lived comes back at once. Without it an
  island whose medicine ran ahead went through the automation era in no time. No dice. **On in the game and in `all`** since 2026-12-28.
- Hands and posts (`campaign/hands.rs`, `campaign/posts.rs`, `campaign/govern_ai.rs`, `data/world/{hands,posts,govern}.json`, options
  `hands` and `posts`, bits 1 and 2 of the second flag word, command tags 213-216, events `Politics` and `Ecology`; `posts` needs `hands`, which
  needs the state): a town's workers are shared, in permille, among fields, sea, woods, works and watch (`Campaign::shares`; the default
  shares give exactly what the game gave before), and a named resident heads each of them and the treasury. Overworked fields tire
  (`field_rest`); extra public hands are paid monthly or forced, which costs unrest and legitimacy. What an area gives is multiplied by its
  holder's effect (`post_permille`): the ruler and the panels only get `PostCandidate::said`, never a number. Resident rulers decide once a
  month, a player's order leaves the town alone for a year. No dice. **Both are on in the game and in `all`**, `hands` since
  2026-12-28 (with `goods`) and `posts` since 2026-12-29 (with `holdings`), by the user's decision: from then on a change to their rules or data
  needs its own flag or version, or saved games replay differently. The page is `packages/panels/src/rule.rs`; `strata-report --hands --posts` prints who heads what.
- Promotions (`campaign/careers/promotions.rs`, `data/world/promotions.json`, option `promotions`, second flag word, bit 6, needs
  careers): a free seat is given by whoever ranks highest in that trade and town (the same senior the sponsor gate asks), who adds to
  each candidate's merit (skill + recent study) what they think of them: opinion or first impression (likeness of values), kin, fear of
  being outshone, all scaled by their fairness. Workmates have a say and decide when nobody ranks above. `Campaign::regard(judge,
  candidate)` is the one judgement (no dice; the inner life plugs into `views`). A better candidate passed over is a `Career` event the
  rise points at. With `choices` the followed life gives the seats it leads and takes or turns down its own (`moments/promotion.rs`,
  `MomentKind::Promotion`; kinds past the second are delegated with tag 217). **On in the game and in `all`** since 2026-12-29, by the user's decision (PROGRESS):
  a change to its rules or to `promotions.json` needs its own flag, level or version.
- Childhood (`campaign/childhood.rs` + `childhood/{play,upbringing}.rs`, `data/people/childhood.json`, option `childhood`, second flag word, bit 8,
  command tags 220-221 and 223, stream `campaign.childhood`, needs choices, careers and letters): `World::cradles(town)` lists the homes that
  expect a child; `expect(mother)` empties the seat until that birth and gives it to the newborn; when someone followed dies under 16,
  `carry_on` goes on as the family's next child, here already or born within `waitDays`, else the youngest relative, else the town's
  next birth (`World::expecting` says whom it waits for). Children play with someone near their age: friends, and fights. The chronicle
  tells a friendship once. Weeks of learning before 12 multiply the chance of reading that school and home give (`schooled`); some weeks of
  chores from 8 on are spent at a parent's work (leaning «Acompañar al trabajo», `atWork` in `years.json`) and are a head start in that trade
  (`head_start`). At 16 the followed life chooses its first trade (`moments/trade.rs`, `MomentKind::FirstTrade`: once a life, never delegated):
  it already holds the one character took, and the answer changes it. Upbringing shaping temperament belongs to `psyche`. **On in the game and in `all`** since 2026-12-29, by the user's decision (PROGRESS): a
  change to its rules or to `childhood.json` needs its own flag, level or version. `expect_next(town)` (tag 223) waits for a town's next birth, whoever the mother: at the founding no home expects a child yet. The
  start menu picks how a first life begins (`menu::Beginning`; shown only when `Title::births`). Panel: `packages/panels/src/cradle.rs`, captures
  `--panel cuna|espera|nacido` and `--panel oficio`.
- Surprises of childhood (`campaign/moments/young.rs` + `young/{data,acts}.rs`, `data/people/childhood_surprises.json`, option
  `childhood_surprises`, second flag word, bit 12, command tag 222, stream `campaign.young`, needs childhood): five kinds of moment that only come from
  5 to 15 (`MomentKind::YOUNG`; `ALL` keeps those of a grown life and `COUNT` is both): a parent falls ill, the blame for a sibling's fight, a
  dare, a bully, a friend's family that leaves. Each starts from something that happened that day and is gathered in `young_evening`, after
  departures and before `psyche_day`; three throws for each, whoever it is, and a kind rests per child. Residents answer by their traits, with
  the same effects. A blocked answer that character would give becomes the plain one (`act_young`). Leaving a kind to character is tag 222
  (`person << 4 | place << 1 | on`). How a dare or a bully marks a temperament belongs to `psyche`. **On in the game and in `all`** since 2026-12-29, by the user's decision (PROGRESS):
  a change to its rules or to `childhood_surprises.json` needs its own flag, level or version. Captures `--panel enfermo|culpa|reto|burla|despedida`.
- Flour, bread and beer (`campaign/goods.rs` + `goods/{making,homes,lending,houses,neighbours,workshops,orders,view}.rs`,
  `data/world/goods_rules.json`, option `goods`, second flag word, bit 4, command tags 218-219, event `Goods`; turns on `hands`,
  `careers`, `discoveries`, `letters`, `ecology` and `economy`): nobody has an oven at the founding and every home boils its grain, which
  is what the game always gave. A home gets an oven or a hand mill only through somebody who knows how, materials, hands and pay
  (`making.rs`: four ways), or bakes in the oven of kin and friends; each town goes from home to a good hand to workshops as its
  techniques allow (`goods_step`), and back if it loses them. A `Workshop` is a till, workers for some days a week and a price; it lives
  off its till, closes when it cannot, and the till goes to the treasury (tills count in `total_coins`). Doing without never costs food.
  Orders: `order_workshop`, `ban_brewing`. No dice. **On in the game and in `all`** since 2026-12-28, by the user's decision (PROGRESS): from then on
  a change to its rules or to `goods_rules.json` needs its own flag or version, or saved games replay differently. An oven after a town's first is
  a `Homemade` event: told of every home, left out of the island's chronicle. An experiment that turns off a layer goods needs must turn goods off too. The page is `packages/panels/src/goods.rs`; `strata-report --goods` prints it all (`reports/goods.rs`).
- Surprises (`campaign/moments/{accusation,levy,plea,leaving,rising}.rs`, `data/people/surprises.json`, option `surprises`, second flag
  word, bit 7, needs `choices`; streams `campaign.surprises` for what residents do and `campaign.seat` for what only a card needs): five more
  kinds of moment. Suspected of a theft nobody saw; a chance to hide the levy (one answer lasts a year); a hungry neighbour at the door; a
  home about to leave a town in crisis; a rising. Residents do at once what character says, the followed life is asked, and the same act has
  the same effect for both. Pleas and departures are the last things of a month's last day; a home that a waiting moment needs leaves at dawn.
  The rules have levels (`SURPRISE_LEVEL` in `moments/rules.rs`, no flag: second byte of the balance revision's word): level 0 plays by
  `data/people/archive/surprises.v1.json`, so changing a number means a new level and archiving the old file (leaving and rising read the current
  file at every level). Level 1: the followed life is asked about the levy only when it and its fine are worth a day of the home's bread, homes in debt plead
  too and for two to seven days of bread, and whoever is the fifth to believe a tale of an unseen theft, counting the one robbed, asks about it as well (`askerBelievers`). The dice are the same whoever is followed.
  Kinds are left to character with tag 217 (`person << 4 | kind << 1 | on`), like promotions. `ChoiceTotals::asked` counts chances when a
  kind is left to character and questions when it is not: they differ for the levy, which counts only chances worth
  a day's bread (level 1). Rules that read a home's coins on a month's last day use
  `Campaign::purse`, which leaves out a levy that waits for its answer (unrest and choosing a ruler by wealth do not yet). A new kind goes at the end of `MomentKind::ALL` (`FirstTrade`, never delegated or saved, stays after them), with its own file named in
  `moments/about.rs`; a card never says how it would end. In a card's data an amount brings its noun (`card::coins`). **On in the game and in `all`** since 2026-12-29, by the user's decision (PROGRESS): a change to its
  rules needs a new level, as above (`strata-report --live N --islands M` measures how often each kind comes, PROGRESS, 2026-12-28). Captures: `--panel
  acusacion|gravamen|vecino|vecino-vuelve|marcharse|alzamiento` (`apps/bevy/src/asked.rs`).
- Inner life (`campaign/psyche.rs` + `psyche/`, `data/people/psyche.json`, option `psyche`, second flag word, bit 5, plus a level word;
  event `Feeling`; design `docs/superpowers/specs/2026-12-27-psyche-design.md`, piece 1 of 8): everyone has a `Mind`: twelve dispositions
  born from their traits and values and bent by what they remember, ten feelings, stress, twelve memories. `psyche_day` runs last in the day
  and judges each event for whom it reaches (role, weight, expectation, blame); an event's tone is tagged where it is emitted
  (`psyche_tone`). Once a week feelings fade, stress is weighed and the pull goes to `choose`; heavy stress breaks into a crisis from the
  age of 13. Nine ways to break (`psyche/crises.rs`, `crises` in the data): the first of `order` that fits who they are and what they carry, and not the one of last time
  (loss of faith, a vow, making peace, giving up an ambition, turning to God, a second wind; collapse is for the rest). Whoever has collapsed twice does not a third time, unless a
  blow of `heavyFrom` fell on them within the year: they come to terms or harden (`endings`), what they carried is `settled` (remembered, weighs nothing) and only a blow like that breaks
  them again. `Memory::settled` comes undone when it befalls them again. A new way to break needs its row, its place in `order`, a label in `view.crises` and tests in `tests/breaks.rs`.
  Each collapse leaves a mark (`crises.mark`): a lower breaking point, a lighter blow is enough and, from the second on, everything weighs more (`heavier`). No ending gives it back: only calm does, sooner with
  somebody dear at home and more slowly to whoever hardened. A `Feeling` event is told through `tell_inner`, which marks what it is (`InnerNews`): never tell one with `event_add`, nor know a crisis by its text.
  Grief takes a course (`psyche/mourning.rs`, `mourning` in the data; who holds up, who recovers, who mourns for years) from a sum of who they were born, whom they lost and
  whom they have left; a birth at home, a wedding, a friend, coming to terms, company or years lift a long one, and the cause is kept (`Grief::lifted`). Of the crises only coming to terms lifts one, or leaving that very death behind (`Mind::deaths_carried`), never another matter; good news and company
  only after its first year (`lift_old_mourning`), years from the third on (`fadedYears`), never a funeral. A long one eases down to `settlesAt` and stays there for years: by itself it breaks nobody. After a year a few go to an
  extreme (`extremes.rs`: blame, toil, shutting themselves away), decided at the end of their week and whose end is always told. Each grief keeps whom they blamed and who ruled the day of the death (`Grief::{blame,ruler}`,
  `Psyche::rulers`): nobody who came to rule later is guilty of it (a memory keeps it too, `Latest::ruler`), nor whoever caused an earlier death of a later one. Each vow is sworn on a memory of that death alone. The rarest end (`worst.rs`, `DeathCause::Suicide`) needs everything at once, never under 18, comes with the other deaths of the day (`psyche_partings`, right after `health`), is
  warned of on the page twelve weeks before (`warnDays`) and prevented by close family in town that does not think ill of them, by a friend, or by whoever keeps them company from then on (`Mind::company`: a talk, comfort or a gift
  in `visits` different weeks, by a resident or by a player's orders); family or a friend won over that very day is in time. It is no calamity's victim (`remembrance/toll.rs`). A family's story neither names nor counts it. **Its text says only that it happened: never a method, a place, a detail, praise or relief; no scene, card nor order shows or offers it;** self-harm is neither simulated nor
  mentioned. A day of remembrance is felt by what it is to each (`psyche/anniversary.rs`, by the parts of `Keeping` and what they hold) and never remembered (`weigh` 0): it begins, deepens and lifts no mourning,
  breaks nobody and blames nobody. It is no habit: a row with `wears` loses strength by the times the town had kept that very day (`day`) or never does (`never`: a story, a feast, a last time). A table for the hungry (`Custom`) is read by `psyche/table.rs` once a day, split in the parts each feels (who eats, then who keeps it, then who pays: one feeling each) and judged part by part;
  its yearly joy wears by the times that table was laid, and what can be remembered of it is always `whole` (felt whole, counted by its kind only for what it leaves). No row of it is for life, but a child fed year after year by the same person may carry that for life by the ordinary rule of childhood; one table alone, or an adult, never. `Mind::stirred` keeps only what left no memory, and only gives a page its words. Property is felt through `holdings/felt.rs` and work under a boss through `goods/workshops/bosses/felt.rs`, whose layer moves some opinions itself (`psyche_opined`: judging that event gives the reason and moves nothing more); a row with `countedApart` never becomes a habit with other news of its kind, and with `sparesNamed` whoever the event names besides its subject is never judged as their household.
  `Campaign::weighed_lately` is the page's line «Últimamente le pesaba». Opinions change only through `move_opinion`, so that a reason can be kept (`Campaign::opinion_reason`); a robbed person never
  learns the thief from a `Crime` they did not see. `Campaign::{mind, mind_view, mind_lines}` are read-only. A memory changes only in `psyche/kept.rs`
  (`Memories::change`, `fade`, `reopen`), which keeps the counts of kinds, wounds and names. With the layer on, `replay::state_digest` sees every mind and opinion (`psyche/digest.rs` takes each struct apart without `..`: a new field is written there). It never writes `traits` or
  `values`, never overrides an order, rolls no dice (the stream name `campaign.psyche` is reserved) and moves no coin. A new event kind
  that people should feel needs an entry in the data (`appraisals`) and `about` words. `tests/psyche_{century,seeds}.rs` hold its limits: tune the data by
  what a row means in a life, never one seed. **On in the game and in `all`** since 2026-12-31, by the user's decision: a change to its rules or to
  `psyche.json` needs a new level (`PSYCHE_LEVEL`, 3 today), and the first new one has to keep the level a game is played by in `Campaign` (a save writes the constant today) and archive the old `psyche.json`, as `surprises` do.
  A side in a rising that the player declares is public and whoever has them against feels it; one that character takes is as quiet as a resident's. `strata-report --psyche` prints it. `--mente` is accepted and does nothing: the life panel always has the tab «Mente» (`panels/src/mind.rs`), whose words all come from
  `Campaign::mind_told`; it opens only events that `Campaign::known` lets that person read. Somebody who has died is told in the past.
  Loves, betrayals and achievements weigh the most: in `psyche.json` a row's `weigh` says how much it matters (the feeling of the day stays the
  same), `marks` raise a first child, a high rank or an earned one, `forLife` keeps it, `apart` stops the same thing in another's life from renewing one's own, and
  `betrayal` weighs a wrong by somebody dear (`psyche/ties.rs`: partner, parent, child, sibling, friend as they stood before that day). Tones run from -5 to 7 (2: a seat in
  the government; -2: passed over, or a side taken against you; `psyche/tests/tones.rs` is the closed list; what a child decides is told in `moments/young/acts.rs`: 1 a kindness, 2 a goodbye, 3 a dare, -3 somebody let down). A `Crime` of tone -1 is a theft the guards stopped: a scare, and nobody was robbed. A betrayal needs a name the person knows, and an accuser of the real thief betrays nobody. Never
  lower a weight to make room: raise the others (`psyche/tests/{weight,loves,betrayal,deeds}.rs`; `weight.rs` pins illness, hunger and death). A row of `bends` with `first`
  acts only for the first of a kind someone remembers, or their first child. A love does not do the same to everybody: `temper` and `leans` choose the row by what they were **born**
  with (never by what they are now, or the island would tip), so births, weddings, hard-time friendships and a partner's rise or fall bend a lot, both ways, and the mean stays put. To give
  something more weight add the row for the opposite temper, not a bigger uniform one. `again` rows also act when a memory is renewed (each later child). At most `mostForLife` memories are for life (childhood's always stay): there is room for what
  comes next, and what finds none bends all the same. On the page a feeling from `builtFrom` on always says why, and `tones` and `wronged` in `about` (of the kind, or of one tone: whoever is named and it befell somebody else) word it for that event.
  Captures: `--panel mente[:duelo|carga|calma|recuerdos|infancia|dilema]`. On the rules of `f93b43dc` (before goods and hands) it halved riots and
  protests; what feelings make people do with their week accounts for all of it in protests and about 60 % in riots (saving and helping are the largest known part; how
  they act is only partly known). The balance is measured again once the lending and grain rules are merged. It costs about +28 % of a century's time (+14 to
  +35 % on islands 42, 7 and 1; +39 % before task 9) against a budget of +20 %: PROGRESS, 2026-12-31, and `docs/audit/psyche_1_2026-12-28.txt`. What makes it fast is derived, never saved nor in the digest: the counts of `kept.rs`, `Psyche::minded_by` (who may hold
  whom for a friend or a rival, written down in `note_crossing`) and `Psyche::stray`; a test compares each with the slow way over years. `audit/inner.rs` measures weeks,
  feelings, crises and friendships. `game_ties.save` was frozen with it on trial (level 1) and is refused since level 2; level 3 (`game_psyche.save`) is the first in new games: from then on a
  change of behaviour needs a new level, with the rules of the old one kept.
- Ties (`campaign/ties.rs` + `ties/{rules,friends,acts,orders,seeing,view}.rs`, `data/people/{ties,visits}.json`, option `ties`, second flag
  word, bit 14, command tags 228-230, event `Talk`, stream `campaign.ties` for who opens the door): a visit goes to whoever thinks best of
  the visitor until that is `enough`, then to the next; warmth fades half as fast as a grudge; nobody visits a rival. A week with someone is
  an `Act` (talk, confide, comfort a real trouble, gift...): residents take the one that fits (`week_act`), and the followed life orders them with
  `World::talk`, each paid with a week of its year (`choices` needed), and picks up to three with `World::see`, who come first until each is
  won. `World::people_known` is the page of its people (`packages/panels/src/people.rs`, captures `--panel gente` and `gente:charla`; the two visits on the stage, `--panel consuelo|rival`):
  why each thinks what they do comes from `psyche` and never names an unseen thief. `moments/visit.rs` (`MomentKind::Visit`): a friend in
  trouble comes for comfort, a rival to argue, once in 90 days a pair; tag 230 leaves them to character. `strata-report --ties --live N` counts
  friends and rivals under each plan. **The residents' side is on in the game and in `all`** since 2026-12-29, by the user's decision: from then on a change to its rules or data needs its own flag or version; so is the player's side, with `choices`. The whys need `psyche`: a game saved without it gives none.
- Fending for oneself (`campaign/survival.rs` + `survival/{seek,orders,tell}.rs`, `data/people/survival.json`, option `survival`, second flag word,
  bit 18, command tag 232, event `Survival`, stream `campaign.survival`): everyone, whoever they are, knows something of four ways to find food
  (gather, trap, errands, ask), with a ceiling from their genes, a gift some are born with and children inherit, and what they learn by living, by
  watching their home and by doing. In a home that cannot pay its bread and where somebody's hunger is `seekFrom`, each goes out: `Campaign::odds` is
  the chance **and** its reasons, which add up to it, so a page may show both. Woods, sea, errands and generous doors are scarce on purpose: with more of
  them protests vanish and population soars. Woods and sea give by each town's land and errands by its firm's coin: a share per head made all towns alike (`tests/divergence.rs`).
  Panel `packages/panels/src/fend.rs`, capture `--panel sustento`. New reasons go in `Reason::ALL`, never outside the sum. **On in the game and in `all`** with `refuge`
  since 2026-12-29 (PROGRESS): from then on a change to the rules or data of either needs its own flag or version.
- Shelter (`campaign/refuge.rs` + `refuge/house.rs`, `data/world/refuge.json`, option `refuge`, second flag word, bit 19, event `Refuge`, needs state and polity): takes the
  place of `guardians`. A home without anyone of 16 to 72 goes to a living parent, family, then a neighbour, if the head of that home is willing
  (closeness, opinion, `greed`) and can feed all; from 10 a child can live alone and from 12 may prefer it. A town with `letters.written_law` on an island
  with medicine 2 keeps a house whose bread is paid as its ruler's group sees fit. No dice. `World::fend` is the player's side of both.
- Property (`campaign/holdings.rs` + `holdings/{fields,homes,rent,trade,estate,choices,view}.rs`, `data/world/holdings.json`, option `holdings`,
  second flag word, bit 3, command tags 224-227, event `Holding`; turns on `hands` and `building`): every field and house is a `Holding` with one to
  four parts, each a person's, a town's or common; never assume that an owner is a person. Founders draw the plot they stand on (the only dice,
  stream `campaign.holdings`). Workers choose a field by what it leaves them and whose it is, and leave a quarter of their pay to its owner; a field
  tires and rests; a house is lived in by its owner's household, rented, lent to kin (`Roof`), or falls empty. Prices are months of what a thing gives.
  A household buys what it will use first and invests with what is left (`choices.rs`). Property counts as wealth for the levy, unrest and the council, but no
  levy on it takes a household's month of bread (`beyond_bread`). An order leaves buying and selling to the player for a year (`minded`).
  Panel `packages/panels/src/holding.rs`; `apps/bevy/src/deeds.rs` opens it with a click on the island and `N` colors the land by owner (paint,
  never meshes). `strata-report --holdings` prints it (`reports/holdings.rs`). **On in the game and in `all`** since
  2026-12-29, by the user's decision with `posts` (PROGRESS: fewer protests, families last, some 90 more hunger deaths an island in a century): from then on
  a change to its rules or to `holdings.json` needs its own flag or version, or saved games replay differently. Laws, boats, wills and workshops as property are later parts of
  `docs/superpowers/specs/2026-12-27-property-design.md`.
- Offers and rents (`campaign/holdings/asked.rs`, `campaign/moments/property.rs`, `data/people/deals.json`, option `deals`, second flag word, bit 16,
  command tag 231, needs `holdings` and `choices`): the followed life is asked (`MomentKind::Deal`, `Rent`) when a tenant owes three months, when its own home
  owes two, when somebody comes to buy and when something its home could pay for is on sale. Asks are put aside during the month and one is told in
  `property_evening`. A deal comes at most once in two years a home; an answer about a tenant goes for all of them for a year; time given ends after
  `timeDays`. Leaving rents to character does not hand over the sales. No dice, and with nobody followed a history is the same without it (tested). **On in
  the game and in `all`** since 2026-12-29, by the user's decision (PROGRESS): a change to its rules or to `deals.json` needs its own flag, level or version. Tests whose
  game has no property use `Campaign::moment_kinds` for what can be left to character. Captures `--panel inquilinos|alquiler|comprador|en-venta`.
- Old rent debts (`campaign/holdings/landlords.rs`, `data/world/landlords.json`, option `landlords`, second flag word, bit 17, needs `holdings`): an owner who
  would go on waiting ends a very old debt their own way (`ending_by`): written off, settled for three rents, or the family put out. Severity is
  `greed` (with what lending taught) plus what they have lived with rents (`lived_with_rents`) and what they think of the tenant; patience says how
  many months they wait (`waits_for_rents`: 8, 12 or 24). The player's own tenants still wait for the player's answer. No dice, no coin moved. **On in the game and in `all`** since
  2026-12-29, by the user's decision (PROGRESS): a change to its rules or data needs its own flag, level or version. `psyche` does not move it yet.
- Lodgers (`campaign/holdings/homes.rs`, option `lodgers`, second flag word, bit 26, needs `holdings`): whoever lodges is counted in the house their hosts move to. Without it a
  third family could be let into a full house (older saves replay that way). No dice, no data. On in the game and in `all` since 2026-12-31.
- Days of remembrance (`campaign/remembrance.rs` + `remembrance/{rules,toll,day,view}.rs`, `data/world/remembrance.json`, option `remembrance`, second flag
  word, bit 20, event `Remembrance`): the dead of a famine, epidemic, war, fire, eruption or flood (and the homes it wrecks) gather per town until it has
  been quiet for two months; if they are enough, the town keeps that day every year, one per kind and three at most. The memory belongs to people, not to the town: each holds
  up to four (`Held`), lived (never fades) or told once at home as a child (weaker than the teller's, and fading). With few left who lived it the day becomes a
  feast; with few who hold it, it ends. Mourners think better of each other, all who come have company. `will_keep` works out the whole day without touching
  anything and `keep_day` does exactly that, so whoever asks the evening before is told what will happen (unless somebody dies or moves in between): keep it so. Read-only for others: `special_day`, `days_kept`,
  `next_kept`, `will_keep`, `holds_of`, `who_remember`. A day kept as every year `is_routine` and the chronicle leaves it out. No dice, no coin. Page: «Memoria» in
  Gobierno. `strata-report --remembrance` prints them. **On in the game and in `all`** since 2026-12-30, by the user's decision (PROGRESS): a change to its rules or
  data needs its own flag, level or version. Step 1 of 5 of `docs/superpowers/specs/2026-12-29-town-memory-design.md`.
- Workshops of families (`campaign/goods/workshops/bosses.rs` + `bosses/{hiring,trainees,asked}.rs`, `campaign/holdings/shops.rs`, `campaign/moments/shop.rs`, `data/world/bosses.json`,
  `data/people/shop_cards.json`, option `bosses`, second flag word, bit 22, command tag 233, event `Work`, needs `goods` and `holdings`): a workshop is a `Holding` too
  (`HoldingKind::Workshop`): the town opens it and offers it, a family can buy, sell and inherit it. Its boss is the best worker of the family that owns it, or of the shop.
  How they run it (`Campaign::work_manner`: `Style::{Hard, Even, Kind}`) comes from their greed and from what they lived at work, and decides pay, prices, who is taken on, who is
  kept while ill or grieving, and a bad month. Workers remember, leave and refuse a hard boss; apprentices learn under a named one. The followed boss is asked
  (`MomentKind::Shop`, four cards; tag 233 leaves them to character, `person << 4 | on`). No dice. The user approved this for workshops only: ask before the same manner guides anything
  else. **On in the game and in `all`** since 2026-12-29, by the user's decision (PROGRESS): a change to its rules or data needs its own flag, level or version. Read-only for the view:
  `shop_boss`, `workplace`, `at_shop_today`. What work and workshops are to people is `bosses/felt.rs` (tones, and which opinions have already moved; read by `psyche`). Captures `--panel taller-manera|taller-falta|taller-mal-mes|taller-puesto`.
- Daily bread (`campaign/daily_bread.rs`, `data/world/daily_bread.json`, option `daily_bread`, second flag word, bit 24): three causes of people starving
  beside a full granary. The town's business keeps back by the size of the town before it pays wages (`kept_from_wages`, founders' coins, indexed; it was 1 000 for
  all), whoever is well works that week when the hunger at home is `seriousHunger` and there is no coin for today's bread (`must_earn`: an order, a visit or a planned
  week come first; at 35 instead of 55 protests nearly vanish), and the rent of a field is taken only from what is past the day's bread (`past_the_bread`): fields
  bought from other towns drained a town for decades until nobody could buy. No dice, no coin made. **On in the game and in `all`** since 2026-12-30, by the
  user's decision (PROGRESS): a change to its rules or data needs its own flag, level or version. `must_earn` also gets up whoever a collapse laid low or who shut themselves
  away (`psyche`'s `BARRED`): on purpose, a parent rises when the children starve (tested; under 1 % of those weeks).
- Children and the law (`campaign/minors.rs` + `minors/{thefts,sentence,record,gossip,rules}.rs`, `data/world/minors.json`, option `minors`, second flag word, bit
  25, stream `campaign.minors`, needs `justice` and `rumors`): from 7 to 15 a child now and then takes something small (60 coins at most) for a `Reason` that is kept
  and told. The law answers by age: a warning, from 12 half the fine if the home can pay it all with what is past its bread of the day (`over_the_bread`, with or
  without `daily_bread`), else weeks of work for the owner, from the full age as an adult. A week owed comes before a plan and an order, never before illness
  (`works_for`; the living day shows the morning at the owner's home and leaves the afternoon free). At full age the town forgets and gives back the standing its
  sentences took (`clean_start`), never what gossip cost; people do not forget. Anybody can be suspected; a tale about a child under 7 is never retold and what the
  one robbed says of somebody young is believed by halves, once: from there it goes on as any other. A case is told in each life, not in the island's chronicle
  (`is_young_case`), and no story of a theft is about the child who did it («El inocente señalado» stays and leaves out who it was). Suspicion alone never brings a
  sentence, and there is no violence against children, in rules or words. **Off in the game and out of `all`** until stage D of
  `docs/superpowers/specs/2026-12-29-minors-and-the-law-design.md`. `strata-report --minors --minors-list` lists the cases.
- Fish with an owner (`campaign/fish_trade.rs` + `fish_trade/day.rs`, `data/world/fish_trade.json`, option `fish_trade`, second flag word, bit 23, event
  `Fish`; the first two parts of step 3 of `docs/superpowers/specs/2026-12-29-living-day-design.md`): a town's catch is the same number, but it is its
  boats' (residents of the fisher ladder at work that week and well), split by 1000 + skill. A boat's home eats its own for nothing and sells the rest at the
  landing at 80 % of the bread price, paid by tenths and never for more than that meal would cost as bread (the pósito's just price in a dearth); what is unsold
  is given the next morning to homes that cannot pay their bread, then lost. A town that holds `trade.weights` keeps stalls (`FishStep::Stalls`: it opens the day
  a trader of rank 2 works and its boats land fish, and lasts while it has the technique and such a trader; its `Fish` event points at the news of the technique
  gained or lost): they buy lots at 70 % before anybody eats, keeping their home's bread of the day, up to what they sold the day before and a little over, and
  homes buy there first. It needs the land ladders (`land`), and its state is in `state_digest` (`fish_told`). A town with no
  boats shares its catch as before. Coins only go from home to home (`ledger::transfer`); no dice. `feed` calls `fish_morning`, `FishTrade::serve` for
  each meal and `fish_evening`; every day `caught + yesterday's kept == own + bought + given + kept + spoiled` (`fish_day`, tested). For the onlooker,
  never read by a rule: `fish_deals(town)` and `fish_landings(town)`. **On in the game and in `all`** since 2026-12-31, by the user's decision (PROGRESS: fewer
  bread loans, more thefts, riots that cannot be called): from then on a change to its rules or to `fish_trade.json` needs its own flag, level or version, or saved
  games replay differently. `strata-report --fish-trade` prints it; an experiment or a test of an older island leaves it out with `fish_trade: false`. The ship is the last part.
- Fish by road (`campaign/fish_trade/road.rs`, `data/world/fish_road.json`, option `fish_road`, second flag word, bit 27, event `Fish`, needs `fish_trade`): a town at the stalls
  that holds `trade.bookkeeping` sends its least stallholder of the day (never the only one) to the landing of the town of its island where fish is cheapest, if it is
  130 % dearer at home and they are not at war. They buy there at that town's price, by the lot and before its stalls, up to a load and never under `least` lots, all visitors
  together no more than half of what the boats offer; they sell it at their own stall the next day (`Stall::old`, sold first) and what is left that evening is lost. Whoever
  travels keeps no stall that day; whoever sells does not travel. `FishStep::Road` is the town's step. Every day and town `caught + kept + arrived == own + bought + given +
  kept + spoiled + sent`. For the onlooker: `fish_trips(town)`, `fish_brought(town)`, deals with `Buyer::Visitor`. In the living day the stallholder is out on `Place::Road`
  (`Because::FishRoad`) and is a visitor of the other town's day (`TownDay::visitors`: whoever comes from another town; `TownDay::of` finds them too). No dice, coin only
  moved. **Off in the game and out of `all`**: on today's game (towns chartered) 24 islands show fewer riots and less scarcity but more risings, and 3 of 24 end in civil war (PROGRESS, 2026-12-31); the user decides. `strata-report --fish-road --fish-trade` prints it.
- Customs (`campaign/customs.rs` + `customs/{rules,begin,table,asked,view}.rs`, `campaign/moments/custom.rs`, `data/world/customs.json`, `data/people/tables.json`, option `customs`,
  second flag word, bit 21, event `Custom`): somebody kind with bread to spare who saw hunger close by begins a table that is laid every year, two a town at most. The homes that think
  well of its keeper pay for it with what is over a month of their bread; the grain comes out of the store on sale. `laying` works out the whole table without touching anything and
  `hold_table` does exactly that. A home that paid takes it on when the keeper is gone, or it ends. The followed life is asked (`MomentKind::Custom`, `TableCard`, delegated with tag 231)
  to begin one before any resident does, to help pay for another's (once for each keeper: `Custom::said`) and to take one on (`Custom::refused` is the home's no). No dice, coin conserved.
  With nobody followed, or the kind left to character, a history is the same. A usual year `is_routine`. Page: «Memoria» (`panels/src/memory.rs`). `strata-report --customs`. Captures
  `--panel mesa|mesa-ajena|mesa-heredada`. **On in the game and in `all`** since 2026-12-30, by the user's decision (PROGRESS): a change to its rules or data needs its own flag, level or version. Step 2 of 5.
- Layout-2 extra flag bits are assigned on main, first come: 0-18 and 20-25 are taken (16 is `largesse`, kept there by the user's
  decision of 2026-12-25; 17 `charters`; 18 `price_signal`; 20 the game length; 21 `mint`; 22 `ecology`; 23 `districts`; 24 `diseases`; 25 `indexation`); 26 is
  `empty_hamlets`, 27 `climate`, 28 `diet`, 29 `credit`, 30 `choices`; 31 means a second flag word follows the header (after the
  last month of a long game), written only when one of its flags is set. In that word bit 0 is `necessity`, 1 `hands`,
  2 `posts`, 3 `holdings`, 4 `goods`, 5 `psyche` (which also writes its level in one more word, the last of the header), 6 `promotions`, 7 `surprises`, 8 `childhood`, 9 `drive`, 10 `era_steps`, 11 `provision`, 12 `childhood_surprises`, 13 `temper`, 14 `ties`, 15 `lore`, 16 `deals`, 17 `landlords`, 18 `survival`, 19 `refuge`, 20 `remembrance`, 21 `customs`, 22 `bosses`, 23 `fish_trade`, 24 `daily_bread`, 25 `minors`, 26 `lodgers` and 27 `fish_road`. New layers take its next free bit, in the order they reach main. Spoken for on branches: 19 `arable` (first word). Check
  `replay/format2.rs` on main before choosing.
- The lab carries the rules of an experiment in a `u128` (`lab/trial.rs`), handed to the web workers as four `u32`: there are more than 64 layers.
- Sets of rules (`CampaignOptions`) are never written out whole: name what is on and end with `..CampaignOptions::NONE` (`GAME` and
  `ALL` too), so a new rule that starts off touches none of them. `tests/rule_lists.rs` enforces it. `LAYERS` and `rule_files::FILES` carry
  no length, and `strata-report` takes any rule by its name in `LAYERS` (`--price-signal`). A branch that still has long lists, before it
  merges main: `git show origin/main:scripts/shorten_rule_lists.mjs > scripts/shorten_rule_lists.mjs && node scripts/shorten_rule_lists.mjs`,
  commit, then merge; in `strata-report.rs` keep main's options and add only arguments that are not rules.
- `docs/ramas/` copies of documents from the original branches. The old TypeScript tree lives at
  revision 0.7.1 (see README).

## Architecture: hard rules (do not violate)

1. `strata-sim` is pure. Time comes from the sim clock; the host passes elapsed time in. No
   `std::time`, no `std::fs`, no threads, no global mutable state.
2. All randomness comes from named streams split from the world seed (`rng.rs`). A stream is a pure
   function of `(seed, name)`; one stream per system. Adding a stream must not change another's rolls.
3. Money is integer. Every transfer goes through the ledger and keeps `sum(accounts)` constant; tests
   assert conservation. Never drop a funded account without sweeping it.
4. Systems run in a fixed daily order (weather and decisions, production, wages, purchases, levies,
   health; monthly households, births, markets; yearly medicine). Keep order and streams stable.
5. Every significant change emits an `Event` with a `cause` link so "Why?" and the chronicle can walk
   it. New event kinds need a replay-safe, stable id order.
6. Player input is a timestamped command in the replay log. Seed + commands = full replay. Replay
   versions are explicit: change a rule that alters saved games only behind a new version, and keep
   loading old versions.
7. Floating point: only `+ - * /` and `sqrt` inside the sim. No `sin cos exp ln powf` and friends
   (platform results differ, and native and wasm must agree). Prefer integers and fixed point.
   No NaN/Infinity in state.
8. No iteration over unordered collections (`HashMap`/`HashSet`) in the sim: use `Vec`, `BTreeMap`,
   or sort ids. Iteration over people is ascending id.
9. Presentation reads state; it never writes it except through commands.

## Time model

1 tick = 1 in-game hour. 24 h/day, 7 d/week, 4 weeks/month (28 days), 12 months/year (336-day
year). Agents decide weekly on their own day offset (0-6). Speed-up = more days per frame; never
change tick semantics.

## Workflow

- Plan first: list files and tests, flag disagreements with the design, wait for approval.
- Tests first: invariants, determinism and replay equality for every system, then the code.
- One milestone per branch; do not start the next milestone's work.
- Before claiming done run, and report the real output of:
  `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked --exclude strata-bevy -- -D warnings`,
  `cargo test --workspace --locked --release --exclude strata-bevy` (plus `cargo test -p strata-bevy` if you touched
  the game; on Linux it needs `libwayland-dev libxkbcommon-dev`), and
  `cargo run --release -p strata-sim --bin strata-report -- --years 100 --juego --houses --demography --series`
  (`--juego` turns on exactly the systems a new game starts with, `CampaignOptions::GAME`).
  If you touched the art line also run `cargo strata arte validate`. For wasm:
  `rustup target add wasm32-unknown-unknown` then
  `cargo check -p strata-sim --target wasm32-unknown-unknown`.
- Never edit a pinned hash/vector (TypeScript parity tests, replay fixtures) to make it pass without
  stating why the behavior change is intended: what changed, why, in `docs/PROGRESS.md` and the commit.
- Never skip, loosen or delete a failing test to get green. Fix the cause.
- Whenever you create or modify an era rule bundle (`data/era_rules/*.json`) or the schema, run
  `node scripts/validate_rules.mjs <file>` and fix every gate error until it exits `0`; never loosen a gate to pass. If you
  changed the data the registries come from, run `node scripts/extract_registries.mjs` first. Build
  `cargo build --release -p strata-sim` first so gate 4 runs the real sim. Changing the first era's bundle changes its
  fingerprint: archive the old text (see the era-rules entry) so saves made with it still replay; say so in
  `docs/PROGRESS.md`.
- Read the `strata-report` output after each milestone; if the history is boring, fix rules before UI.
- Update `docs/PROGRESS.md` at the end of each milestone (built, decisions, open questions, next).

## Style

- Rust stable, no `unsafe`, no `unwrap` on player input or saves (return `Result`/`Err(&'static str)`).
  Small files (< 400 lines where practical). Pure functions where possible.
- Validate at boundaries (saves, commands, CLI args, data files); trust types inside the sim.
- Names follow DESIGN.md terms: agent, cohort, rank, gate, codex, mutator, story. UI text is Spanish.
- GitHub checks every push: on Linux for `claude/**` branches, on Linux, Windows and Mac for `main`,
  `strata/**`, `rust/**` and pull requests. Read the result before a branch goes to main.
- `cargo fmt` and a clean `cargo clippy` are part of done: CI fails on any clippy warning. The Rust version is
  pinned in `rust-toolchain.toml`; raise it on purpose, in its own commit.
  Commit messages: imperative, explain why.

## Commands

- `cargo strata --help`; `cargo strata jugar` (the Bevy game), `pruebas`, `web` (Bevy, WebGPU, needs `wasm-bindgen`), `servir`, `windows`,
  `mac`, `arte list|validate|build`
- `cargo test --workspace --locked` (the century campaign test takes about a minute; use `--release`)
- `strata-report`: `cargo run --release -p strata-sim --bin strata-report -- [--seed 42] [--years 100]
  [--founders 1100] [--historical] [--map] [--houses] [--family ID] [--demography]
  [--tree auto|ID] [--stats] [--stories] [--scene] [--load FILE] [--record FILE]`, `--juego` (every layer the game
  enables) or the rule layers one by one, each
  implying the earlier ones where noted: `--careers --trade --state --justice --rumors --unrest
  --polity --council --rebellion --diplomacy --migration --funerals --floods --spoilage --economy`, plus `--series` (monthly economy table),
  `--discoveries` (knowledge, techniques, eras and readers per town), `--later-eras`, `--letters`, `--politics`, `--learned-health`, `--treasury`, `--posito`, `--hamlets`, `--building`, `--husbandry`, `--wounds`, `--largesse`, `--charters`, `--districts`, `--indexation`, `--mint`, `--price-signal`, `--empty-hamlets`, `--ecology`, `--diseases`, `--climate`, `--diet`, `--credit`, `--temper`, `--provision`, `--necessity`, `--drive`, `--promotions`, `--goods`, `--hands`, `--posts`, `--ties`, `--survival`, `--refuge`, `--fish-trade`, `--minors`, `--minors-list` (the cases of children and how often they come; not a rule), `--choices` (with `--live N`: N lives under six simple plans, and what they were asked about by kind; `--islands M` measures how often a life is asked, over M islands), `--surprises`, `--without RULE` (after `--juego`: the game without that rule), `--era-rules` (embedded bundle), `--era-bundle FILE` (a candidate; not with `--load`/`--record`) and `--era-json`
  (one machine-readable line, also without the layer as a baseline).
- `strata-day`: `cargo run --release -p strata-sim --bin strata-day -- [--seed 42] [--years 30] [--days 0] [--town 1] [--person N]
  [--everyone] [--trace] [--busiest] [--historical] [--kept] [--fish-trade] [--long]`: a town's living day (openings, shut doors, handovers, what people do at six hours, the
  cost of planning it, faults) and a person's day by the number after their name.
- `strata-crisis`: `cargo run --release -p strata-sim --bin strata-crisis -- [--seeds 4] [--first-seed 1] [--years 100]
  [--rules all] [--threads 8] [--json] [--no-repeat]`.
- `strata-audit`: `cargo run --release -p strata-sim --bin strata-audit -- [--seeds 50] [--seed-start 1] [--years 100]
  [--rules all|game|game,psyche] [--revision N] [--map juego|original] [--parallel] [--verify-determinism] [--json audit_report.json]`
  (exit 1 if determinism breaks). `--map juego` (default) is the generated map new games use; `original` is the Lab's fixed
  map, which every baseline before 2026-12-23 used.
- In the game: `0` lives the day (three minutes a day), `1`-`4` the faster speeds, `F` linage panel (descent tree, stats), `C` chronicle, `P` census, `S` followed, `G` guide, `O` government, `H` stories, `N` the land by owner.
