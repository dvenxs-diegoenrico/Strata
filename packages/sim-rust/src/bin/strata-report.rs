// Town-id loops read several per-town tables at once, as in the simulation (see lib.rs).
#![allow(clippy::needless_range_loop)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::{env, fs, path::Path, process::ExitCode, thread};
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::{World, TOWN_NAMES};
use strata_sim::lab::{Layer, LAYERS};
use strata_sim::lives::{self, rates};
use strata_sim::minds;
use strata_sim::replay::{self, MAX_SAVE_BYTES};
use strata_sim::reports;
use strata_sim::terrain::Freshwater;

/// `run` lists the rules after it, by their names in `lab::LAYERS`.
const USAGE: &str = "strata-report [--seed 42] [--years 100] [--founders 1100] [--historical] [--revision N]
              [--map] [--houses] [--family ID]
              [--demography] [--juego] [--<regla>] [--without REGLA] [--live N [--islands M]] [--era-bundle FILE] [--era-json] [--stories] [--scene] [--series] [--tree auto|ID] [--stats] [--minors-list] [--load FILE] [--record FILE]";

struct Options {
    seed: u32,
    revision: Option<u8>,
    years: u32,
    founders: u32,
    difficulty: Difficulty,
    map: bool,
    live: Option<usize>,
    /// With `live`: how many islands, from `seed` on, to measure what a life is asked.
    islands: Option<u32>,
    houses: bool,
    family: Option<usize>,
    demography: bool,
    /// The rules of the island, as asked for: the world turns on what each one needs.
    rules: CampaignOptions,
    era_bundle: Option<String>,
    era_json: bool,
    stats: bool,
    minors_list: bool,
    stories: bool,
    scene: bool,
    series: bool,
    tree: Option<Option<usize>>,
    load: Option<String>,
    record: Option<String>,
}

/// The rule a flag asks for: `--price-signal` is `price_signal`.
fn rule_named(flag: &str) -> Option<&'static Layer> {
    let name = flag.strip_prefix("--")?.replace('-', "_");
    LAYERS.iter().find(|layer| layer.name == name)
}

fn options() -> Result<Option<Options>, String> {
    let mut args = env::args().skip(1);
    let mut options = Options {
        seed: 42,
        years: 100,
        founders: 1_100,
        difficulty: Difficulty::Gentle,
        map: false,
        live: None,
        islands: None,
        houses: false,
        family: None,
        demography: false,
        rules: CampaignOptions::NONE,
        era_bundle: None,
        era_json: false,
        stats: false,
        minors_list: false,
        stories: false,
        scene: false,
        series: false,
        tree: None,
        revision: None,
        load: None,
        record: None,
    };
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| format!("Falta el valor de {arg}."))
        };
        match arg.as_str() {
            "--help" | "-h" => return Ok(None),
            "--seed" => options.seed = value()?.parse().map_err(|_| "Semilla inválida.")?,
            "--revision" => {
                options.revision = Some(value()?.parse().map_err(|_| "Revisión inválida.")?)
            }
            "--years" => options.years = value()?.parse().map_err(|_| "Años inválidos.")?,
            "--founders" => {
                options.founders = value()?.parse().map_err(|_| "Población inválida.")?
            }
            "--historical" => options.difficulty = Difficulty::Historical,
            "--map" => options.map = true,
            "--houses" => options.houses = true,
            "--family" => {
                options.family = Some(
                    value()?
                        .parse::<usize>()
                        .ok()
                        .and_then(|n| n.checked_sub(1))
                        .ok_or("Usa el número de linaje, comenzando en 1.")?,
                )
            }
            "--demography" => options.demography = true,
            // Exactly the rule sets a new game starts with (`CampaignOptions::GAME`), so a check
            // of "what the game does" cannot leave a layer out.
            "--juego" => {
                for layer in LAYERS
                    .iter()
                    .filter(|layer| CampaignOptions::GAME.has(layer.name))
                {
                    layer.switch(&mut options.rules, true);
                }
            }
            // One rule of the game left out, to compare against (`--juego --without era-rules`).
            "--without" => {
                let name = value()?;
                rule_named(&format!("--{name}"))
                    .ok_or_else(|| format!("Regla desconocida: {name}."))?
                    .switch(&mut options.rules, false)
            }
            "--series" => options.series = true,
            "--stats" => options.stats = true,
            // The cases of children, not the rule: that is `--minors`.
            "--minors-list" => options.minors_list = true,
            "--era-bundle" => {
                options.era_bundle = Some(value()?);
                options.rules.era_rules = true;
            }
            // Without the layer it prints the same history figures, as a baseline.
            "--era-json" => options.era_json = true,
            "--live" => {
                let lives = value()?
                    .parse::<usize>()
                    .ok()
                    .filter(|n| (1..=64).contains(n));
                options.live = Some(lives.ok_or("--live expects 1 to 64 lives")?);
            }
            "--islands" => {
                let islands = value()?.parse::<u32>().ok();
                let islands = islands.filter(|n| (1..=256).contains(n));
                options.islands = Some(islands.ok_or("--islands expects 1 to 256 islands")?);
            }
            "--stories" => options.stories = true,
            "--scene" => options.scene = true,
            "--tree" => {
                let arg = value()?;
                options.tree = Some(if arg == "auto" {
                    None
                } else {
                    Some(
                        arg.parse::<usize>()
                            .ok()
                            .and_then(|n| n.checked_sub(1))
                            .ok_or("Usa auto o el número de linaje, comenzando en 1.")?,
                    )
                })
            }
            "--load" => options.load = Some(value()?),
            "--record" => options.record = Some(value()?),
            _ => rule_named(&arg)
                .ok_or_else(|| format!("Argumento desconocido: {arg}."))?
                .switch(&mut options.rules, true),
        }
    }
    if !(5..=65_536).contains(&options.founders) || options.years > 200 {
        return Err("Usa 5 a 65 536 fundadores y 0 a 200 años.".into());
    }
    if options.islands.is_some() && options.live.is_none() {
        return Err("--islands va con --live.".into());
    }
    Ok(Some(options))
}

fn print_demography(d: &reports::Demography) {
    println!(
        "Tabla de vida · esperanza al nacer {:.1} años",
        d.life_expectancy
    );
    println!("  edad  muertes  exposición  q(5a)  sobrevivientes/1000");
    for band in d.bands.iter().filter(|band| band.exposure_years > 0.0) {
        println!(
            "  {:>2}-{:<2} {:>7} {:>11.0} {:>6.3} {:>8.0}",
            band.from,
            band.from + 4,
            band.deaths,
            band.exposure_years,
            band.q,
            band.survivors
        );
    }
    for (cause, count) in reports::CAUSES.iter().zip(d.deaths_by_cause) {
        // The rarest is said only when it has happened.
        if cause != &strata_sim::campaign::DeathCause::Suicide || count > 0 {
            println!("  {:>20}: {count}", cause.name());
        }
    }
    for (who, mean) in [
        ("hombres", d.first_marriage_men),
        ("mujeres", d.first_marriage_women),
    ] {
        if let Some((n, age)) = mean {
            println!("Edad media al primer matrimonio ({who}): {age:.1} años (n={n})");
        }
    }
}

fn print_stats(s: &reports::Stats) {
    println!("Población por década:");
    for (year, population) in &s.history {
        println!("  año {year:>3}: {population}");
    }
    for (i, count) in s.towns.iter().enumerate() {
        println!("  {:>14}: {count} vivos", TOWN_NAMES[i]);
    }
    println!("Persona viva de más edad: {} años", s.oldest_living);
}

fn print_careers(campaign: &strata_sim::campaign::Campaign) {
    println!(
        "Oficios · pirámide de rangos (rango 1 a {})",
        strata_sim::campaign::RANKS
    );
    for (track, row) in campaign.rank_histogram().iter().enumerate() {
        let cells: Vec<String> = row.iter().map(u32::to_string).collect();
        println!(
            "{:>12} {}",
            strata_sim::campaign::track_name(track),
            cells.join(" ")
        );
    }
}

fn print_trade(campaign: &strata_sim::campaign::Campaign) {
    let totals = campaign.trade_totals();
    println!(
        "Comercio marítimo · {} viajes · {} de grano · ganancias {} · pérdidas {} monedas",
        totals.sailings, totals.grain, totals.gains, totals.losses
    );
}

fn print_state(world: &World) {
    let campaign = world.campaign().expect("campaign");
    let totals = campaign.state_totals();
    let stats = strata_sim::wealth::wealth(world);
    println!(
        "Estado · gravamen de riqueza {} · herencias {} · arancel {} · limosnas {} · obras {} monedas",
        totals.wealth_levy, totals.estate_levy, totals.tariff, totals.alms, totals.works
    );
    println!(
        "Riqueza · {} hogares · mediana {} · mayor {} · 1 % superior {} % · 10 % superior {} % · Gini {} · tesorerías {}",
        stats.households,
        stats.median,
        stats.richest,
        stats.top1_percent,
        stats.top10_percent,
        stats.gini_permille,
        stats.treasury_coins
    );
}

fn print_justice(campaign: &strata_sim::campaign::Campaign) {
    let totals = campaign.justice_totals();
    println!(
        "Justicia · {} hurtos ({} monedas, {} atrapados) · {} evasiones ({} monedas, {} atrapadas) · multas {} · guardia {} monedas · vigilancia {:?} ‰",
        totals.thefts,
        totals.stolen,
        totals.thieves_caught,
        totals.evasions,
        totals.evaded,
        totals.evaders_caught,
        totals.fines,
        totals.watch_paid,
        (0..campaign.town_count()).map(|town| campaign.watch_level(town)).collect::<Vec<_>>()
    );
}

fn print_rumors(campaign: &strata_sim::campaign::Campaign) {
    let totals = campaign.rumor_totals();
    println!(
        "Rumores · {} nacidos ({} falsos) · {} contados · {} creídos ({} falsos) · {} sospechas registradas",
        totals.started,
        totals.false_started,
        totals.retold,
        totals.believed,
        totals.false_believed,
        campaign.tales().len()
    );
}

fn print_unrest(campaign: &strata_sim::campaign::Campaign) {
    let totals = campaign.unrest_totals();
    println!(
        "Descontento · {} protestas · {} motines ({} monedas repartidas) · nivel {:?}",
        totals.protests,
        totals.riots,
        totals.looted,
        (0..campaign.town_count())
            .map(|town| campaign.unrest(town))
            .collect::<Vec<_>>()
    );
}

fn print_polity(campaign: &strata_sim::campaign::Campaign) {
    let totals = campaign.polity_totals();
    println!(
        "Gobierno · {} herencias · {} designaciones · {} destituciones · {} cambios de gravamen",
        totals.heirs, totals.appointed, totals.depositions, totals.law_changes
    );
    for town in 0..campaign.town_count() {
        if let Some(seat) = campaign.seat(town) {
            println!(
                "{:>14} gobernante {} · legitimidad {} · gravamen {} ‰ · desde el día {}",
                TOWN_NAMES[town], seat.ruler, seat.legitimacy, seat.levy_permille, seat.since_day
            );
        }
    }
}

fn print_council(campaign: &strata_sim::campaign::Campaign) {
    let totals = campaign.council_totals();
    println!(
        "Consejo · {} decretos · {} votaciones aprobadas ({} rechazadas) · {} referendos ({} rechazados)",
        totals.decrees,
        totals.votes_passed,
        totals.votes_failed,
        totals.referendums,
        totals.referendums_failed
    );
    for town in 0..campaign.town_count() {
        let (clout, seat) = (campaign.clout(town), campaign.seat(town));
        println!(
            "{:>14} peso {:?} ‰ de {:?} · leyes {:?}",
            TOWN_NAMES[town],
            clout.clout,
            strata_sim::campaign::GROUPS,
            seat.map(|seat| seat.laws)
        );
    }
}

fn print_rebellion(campaign: &strata_sim::campaign::Campaign) {
    let totals = campaign.rebellion_totals();
    println!(
        "Rebelión · {} alzamientos · {} victorias rebeldes · {} del gobierno · {} sin vencedor · {} muertos",
        totals.risings,
        totals.rebel_wins,
        totals.government_wins,
        totals.stalemates,
        totals.dead
    );
}

fn print_diplomacy(campaign: &strata_sim::campaign::Campaign) {
    let totals = campaign.diplomacy_totals();
    println!(
        "Diplomacia · {} pactos firmados ({} rotos) · {} guerras ({} del agresor, {} del defensor, {} sin vencedor) · {} muertos · reparaciones {}",
        totals.pacts_signed,
        totals.pacts_broken,
        totals.wars,
        totals.attacker_wins,
        totals.defender_wins,
        totals.white_peaces,
        totals.dead,
        totals.reparations
    );
    for a in 0..5 {
        let row: Vec<String> = (0..5)
            .map(|b| format!("{:>6}", campaign.relation(a, b)))
            .collect();
        println!("  relaciones {a}: {}", row.join(""));
    }
}

fn print_migration(campaign: &strata_sim::campaign::Campaign) {
    let totals = campaign.migration_totals();
    println!(
        "Migración · {} hogares ({} personas) emigraron de pueblos en crisis",
        totals.households, totals.people
    );
}

fn print_funerals(campaign: &strata_sim::campaign::Campaign) {
    let totals = campaign.funeral_totals();
    println!(
        "Funerales · {} celebrados, {} sin familia · {} deudos · {} lazos reforzados · {} monedas en honorarios",
        totals.held, totals.unattended, totals.mourners, totals.bonds, totals.fees
    );
}

fn print_floods(campaign: &strata_sim::campaign::Campaign) {
    let totals = campaign.flood_totals();
    println!(
        "Crecidas · {} pronósticos ({} falsas alarmas) · {} crecidas · {} diques · grano perdido {} (salvado {})",
        totals.forecasts, totals.false_alarms, totals.floods, totals.dikes_built, totals.grain_lost, totals.grain_saved
    );
}

fn print_aftermath(campaign: &strata_sim::campaign::Campaign) {
    let t = campaign.aftermath_totals();
    println!(
        "Secuelas: desastres {}, resentimiento acumulado {}, socorros {} ({} de grano), brotes llegados por mar {}",
        t.disasters, t.grievance, t.relief_sent, t.relief_grain, t.imported_outbreaks
    );
}

fn print_damage(campaign: &strata_sim::campaign::Campaign) {
    let t = campaign.damage_totals();
    println!(
        "Daños: campos arrasados {} veces, casas destruidas {}, reconstruidas {} ({} monedas en jornales), cosecha perdida {}",
        t.fields_hit, t.homes_destroyed, t.homes_rebuilt, t.rebuild_coins, t.harvest_lost
    );
}

fn print_fire(campaign: &strata_sim::campaign::Campaign) {
    let t = campaign.fire_totals();
    println!(
        "Incendios: avisos {}, falsas alarmas {}, incendios {}, cortafuegos {}, muertos {}, grano quemado {}, grano salvado {}",
        t.warnings, t.false_alarms, t.fires, t.firebreaks, t.dead, t.grain_lost, t.grain_saved
    );
}

fn print_volcano(campaign: &strata_sim::campaign::Campaign) {
    let t = campaign.volcano_totals();
    println!(
        "Volcán: señales {}, falsas alarmas {}, erupciones {}, evacuaciones {}, muertos {}, salvados {}, grano sepultado {}",
        t.signs, t.false_alarms, t.eruptions, t.evacuations, t.dead, t.saved, t.grain_buried
    );
}

fn print_epidemics(campaign: &strata_sim::campaign::Campaign) {
    let t = campaign.epidemic_totals();
    println!(
        "Epidemias: avisos {}, brotes {}, evitados {}, contagiados {}, recuperados {} (inmunes {}), muertos {}, cuarentenas {}",
        t.warnings, t.outbreaks, t.averted, t.infected, t.recovered, campaign.immune_count(), t.dead, t.quarantines
    );
}

fn print_spoilage(campaign: &strata_sim::campaign::Campaign) {
    let rotten: Vec<String> = (0..5)
        .map(|t| campaign.grain_spoiled(t).to_string())
        .collect();
    println!("Grano podrido por pueblo: {}", rotten.join(" / "));
}

/// Decade table of the monthly economic series: harvest against consumption, price range and
/// reserve days across the towns in use, then the hunger deaths by cause.
fn print_economy(campaign: &strata_sim::campaign::Campaign) {
    println!("Economía por década · cosecha/consumo · precio (mín-media-máx) · reserva (días, media y máx)");
    for (decade, rows) in campaign.economy_series().chunks(120).enumerate() {
        // Only the towns in use: an empty slot has a price and no people.
        let towns = campaign.town_count();
        let produced: u64 = rows.iter().flat_map(|r| r.produced).sum();
        let demand: u64 = rows.iter().flat_map(|r| r.demand).sum();
        let prices: Vec<u32> = rows
            .iter()
            .flat_map(|r| r.price.into_iter().take(towns))
            .collect();
        let days: Vec<u64> = rows
            .iter()
            .flat_map(|r| (0..towns).map(|t| r.reserve_days(t)))
            .collect();
        println!(
            "  años {:>3}-{:<3} cosecha {:>4} % del consumo · precio {}-{}-{} · reserva {}-{}",
            decade * 10 + 1,
            decade * 10 + rows.len() / 12,
            100 * produced / demand.max(1),
            prices.iter().min().unwrap_or(&0),
            prices.iter().map(|&p| u64::from(p)).sum::<u64>() / prices.len().max(1) as u64,
            prices.iter().max().unwrap_or(&0),
            days.iter().sum::<u64>() / days.len().max(1) as u64,
            days.iter().max().unwrap_or(&0),
        );
    }
    let r = campaign.price_response();
    println!(
        "Señal del precio: sube en {} de {} años de sequía · baja en {} de {} años de buena cosecha tras carestía · media {} con menos de 60 días de grano, {} con 180 o más",
        r.drought_rises,
        r.drought_years,
        r.good_falls,
        r.good_years,
        r.scarce_price / u64::from(r.scarce_months.max(1)),
        r.plenty_price / u64::from(r.plenty_months.max(1)),
    );
    let hunger = campaign.hunger_deaths();
    println!(
        "Muertes por hambre: {} sin grano en el pueblo · {} con grano que el hogar no pudo pagar",
        hunger.no_grain, hunger.unaffordable
    );
}

/// Runs `work` on each island, several at a time. The order of the results is that of the seeds,
/// whichever ends first.
fn each_island<T: Send>(seeds: &[u32], work: impl Fn(u32) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let threads = thread::available_parallelism().map_or(1, |n| n.get());
    let mut done: Vec<(usize, T)> = thread::scope(|scope| {
        let workers: Vec<_> = (0..threads.min(seeds.len()))
            .map(|_| {
                scope.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        let Some(&seed) = seeds.get(index) else {
                            return mine;
                        };
                        mine.push((index, work(seed)));
                    }
                })
            })
            .collect();
        let each = workers.into_iter();
        each.flat_map(|worker| worker.join().expect("an island that ends"))
            .collect()
    });
    done.sort_by_key(|(index, _)| *index);
    done.into_iter().map(|(_, island)| island).collect()
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let Some(options) = options()? else {
        println!("{USAGE}");
        let flags: Vec<String> = LAYERS
            .iter()
            .map(|layer| format!("--{}", layer.name.replace('_', "-")))
            .collect();
        println!("reglas: {}", flags.join(" "));
        return Ok(());
    };
    let loaded = options.load.is_some();
    let layers = options.rules;
    if let Some(count) = options.live {
        if !layers.choices || loaded || options.record.is_some() {
            return Err("--live va con --choices, y no con --load ni --record.".into());
        }
        if let Some(islands) = options.islands {
            let seeds: Vec<u32> = (0..islands).map(|n| options.seed.wrapping_add(n)).collect();
            let measured = each_island(&seeds, |seed| {
                rates::island(seed, count, options.years, layers)
            });
            print!(
                "Semillas desde {} · {}",
                options.seed,
                rates::table(&measured)
            );
            return Ok(());
        }
        let lives = lives::measure(options.seed, count, options.years, layers);
        print!("Semilla {} · {}", options.seed, lives::table(&lives));
        return Ok(());
    }
    let mut world = if let Some(path) = options.load {
        if fs::metadata(&path)?.len() > MAX_SAVE_BYTES as u64 {
            return Err("El archivo excede el tamaño de un replay.".into());
        }
        replay::restore(&fs::read(&path)?)?
    } else {
        World::new_seeded_campaign(options.seed, options.founders, options.difficulty, layers)
    };
    if let Some(revision) = options.revision {
        if loaded {
            return Err("--revision no se combina con --load: la partida trae la suya.".into());
        }
        world.use_balance_revision(revision)?;
    }
    if !loaded {
        world.last_at_least(options.years)?;
    }
    if let Some(path) = &options.era_bundle {
        if loaded || options.record.is_some() {
            return Err("--era-bundle no se combina con --load ni --record.".into());
        }
        world.use_era_bundle(&fs::read_to_string(path)?)?;
    }
    // Every account counts: in a loaded game homes, treasuries and chests already hold coin.
    let starting_coins: u64 = world.campaign().map_or_else(
        || {
            let towns = world.towns().iter();
            towns.map(|town| town.market.total_coins()).sum()
        },
        |campaign| campaign.total_coins(),
    );
    let mut goods = strata_sim::reports::goods::GoodsWatch::default();
    let mut owned = strata_sim::reports::holdings::HoldingsWatch::default();
    let end = (world.month() + options.years * 12).min(world.end_month());
    while world.month() < end && !world.finished() {
        world.advance();
        goods.note(&world);
        owned.note(&world);
    }
    println!(
        "Semilla {} · mes {} · {} habitantes · {} nacimientos · {} muertes · {} generaciones",
        world.seed(),
        world.month(),
        world.population(),
        world.births(),
        world.deaths(),
        world.generation()
    );
    for (i, town) in world.towns().iter().enumerate() {
        println!(
            "{:>14} {:5} habitantes · {:7} de grano · {} monedas por ración",
            TOWN_NAMES[i],
            town.population,
            town.grain,
            town.market.price()
        );
    }
    if let Some(campaign) = world.campaign() {
        let coins = campaign.total_coins();
        println!(
            "Moneda: {coins} · conservación: {}",
            coins == starting_coins
        );
        println!(
            "Medicina T{} · {} puntos · {} / 4 metas",
            campaign.medicine_tier(),
            campaign.knowledge(),
            world.score()
        );
        if options.rules.careers || campaign.careers_enabled() {
            print_careers(campaign);
        }
        if campaign.trade_enabled() {
            print_trade(campaign);
        }
        print_state(&world);
        if campaign.justice_enabled() {
            print_justice(campaign);
        }
        if campaign.rumors_enabled() {
            print_rumors(campaign);
        }
        if campaign.unrest_enabled() {
            print_unrest(campaign);
        }
        if campaign.polity_enabled() {
            print_polity(campaign);
        }
        if campaign.council_enabled() {
            print_council(campaign);
        }
        if campaign.rebellion_enabled() {
            print_rebellion(campaign);
        }
        if campaign.diplomacy_enabled() {
            print_diplomacy(campaign);
        }
        if campaign.migration_enabled() {
            print_migration(campaign);
        }
        if campaign.funerals_enabled() {
            print_funerals(campaign);
        }
        if campaign.floods_enabled() {
            print_floods(campaign);
        }
        if campaign.spoilage_enabled() {
            print_spoilage(campaign);
        }
        if campaign.epidemics_enabled() {
            print_epidemics(campaign);
        }
        if campaign.volcano_enabled() {
            print_volcano(campaign);
        }
        if campaign.fire_enabled() {
            print_fire(campaign);
        }
        if campaign.damage_enabled() {
            print_damage(campaign);
        }
        if campaign.aftermath_enabled() {
            print_aftermath(campaign);
        }
        if campaign.era_rules_enabled() || options.era_json {
            print_era(campaign, &world, options.era_json, coins == starting_coins);
        }
        if campaign.discoveries_enabled() {
            print_discoveries(campaign, &world);
        }
        if options.series {
            print_economy(campaign);
        }
        if options.map {
            let terrain = campaign.terrain();
            if let Some(geography) = terrain.geography {
                let climate = terrain
                    .climate
                    .map_or(String::new(), |kind| format!(" · {}", kind.name()));
                println!(
                    "{}{climate} · {} × {} casillas",
                    geography.name(),
                    terrain.width,
                    terrain.height
                );
            }
            for row in terrain.tiles.chunks(terrain.width) {
                let line: String = row
                    .iter()
                    .map(|tile| {
                        if tile.freshwater == Freshwater::Lake {
                            'o'
                        } else if tile.freshwater == Freshwater::River {
                            '='
                        } else if tile.town > 0 {
                            char::from(b'0' + tile.town)
                        } else {
                            b"~MGtdsJmf."[tile.biome as usize] as char
                        }
                    })
                    .collect();
                println!("{line}");
            }
        }
        if options.houses {
            let mut houses = campaign.houses(&world);
            let extinct = houses.iter().filter(|house| house.living == 0).count();
            println!("{} casas registradas · {extinct} extintas", houses.len());
            houses.sort_by_key(|house| std::cmp::Reverse(house.living));
            for house in houses.iter().take(10) {
                println!(
                    "Casa {} · {} vivos / {} registrados · {} monedas",
                    house.founder_home + 1,
                    house.living,
                    house.recorded,
                    house.wealth
                );
            }
        }
        if options.demography {
            print_demography(&reports::demography(&world));
        }
        if options.stats {
            print_stats(&reports::stats(&world, 10));
        }
        if options.minors_list {
            println!("Menores y la ley:");
            for line in reports::minors::lines(&world) {
                println!("{line}");
            }
        }
        if campaign.building_enabled() {
            let t = campaign.building_totals();
            println!(
                "Obras de pago · {} casas y reparaciones pagadas · {} monedas de los hogares a las casas de los pueblos · {} semanas de espera por no poder pagar",
                t.paid_works, t.coins, t.waited
            );
        }
        if campaign.husbandry_enabled() {
            let t = campaign.husbandry_totals();
            println!(
                "Ganadería · {} de grano en leche y huevos · {} en carne durante hambrunas",
                t.dairy_and_eggs, t.meat
            );
        }
        if campaign.wounds_enabled() {
            println!("Heridos en desastres · {}", campaign.wound_totals().wounded);
        }
        if campaign.survival_enabled() {
            let t = campaign.survival_totals();
            println!(
                "Buscarse la vida · {} días de salir a por comida, {} con suerte · {} raciones del monte y del mar · {} monedas de recados y {} de limosna · {} menores sin nadie contados, {} llegaron a los 16",
                t.days, t.good_days, t.wild, t.earned, t.given, t.alone, t.grown
            );
        }
        if campaign.refuge_enabled() {
            let t = campaign.refuge_totals();
            println!(
                "Acogida · {} personas con su padre o su madre, {} con familia, {} con vecinos, {} por orden del pueblo · {} hogares prefirieron seguir solos y {} no tuvieron a nadie · las casas de acogida pagaron {} monedas a {} hogares",
                t.parents, t.family, t.neighbours, t.sent, t.proud, t.alone, t.paid, t.kept
            );
        }
        if campaign.credit_enabled() {
            let t = campaign.credit_totals();
            let (claims, debts) = campaign.credit_books();
            println!(
                "Crédito · {} préstamos ({} públicos) · prestado {} · interés {} · devuelto {} · {} impagos (embargado {}) · perdido {} · quemado en motines {} · de la ceca {} (vuelto {})",
                t.loans, t.public_loans, t.lent, t.interest, t.repaid, t.defaults, t.seized,
                t.written_off, t.forgiven, t.from_vault, t.retired
            );
            println!("  Libros: se debe {debts} · se reclama {claims}");
            if campaign.temper_enabled() {
                let (mut greedy, mut homes) = (0, 0);
                for home in 0.. {
                    if campaign.household(home).is_none() {
                        break;
                    }
                    if let Some(manner) = campaign.lending_manner(home) {
                        homes += 1;
                        greedy += u32::from(manner == strata_sim::campaign::Manner::Greedy);
                    }
                }
                println!(
                    "  Codicia y prudencia · {greedy} de {homes} hogares codiciosos · pan con usura {} préstamos, {} monedas · días sin fiar por el granero {} · días de hambre sin atreverse a pedir {}",
                    t.usury_loans, t.usury_lent, t.guarded_days, t.proud_days
                );
                println!(
                    "  Plazos concedidos {} · pan regalado {} veces, {} monedas",
                    t.forborne, t.gifts, t.given
                );
            }
            if campaign.provision_enabled() {
                let p = campaign.provision_totals();
                println!(
                    "Abasto · {} tratos entre pueblos · grano comprado {} y regalado {} · pagó la tesorería {}, el negocio {}, la derrama {}, las limosnas {} · fiado {} (devuelto {}, perdido {}) · negativas {}",
                    p.deals, p.bought, p.given, p.from_treasury, p.from_firm, p.levied, p.alms, p.on_trust, p.repaid, p.unpaid, p.refusals
                );
            }
            let h = campaign.hunger_deaths();
            println!(
                "  Muertes de hambre · sin grano {} · sin poder pagar {} | días de hogar con hambre y sin crédito · embargado {} · sin jornal {} · en el tope {} · sin prestamista {}",
                h.no_grain, h.unaffordable, t.barred_days, t.no_wage_days, t.at_limit_days, t.no_lender_days
            );
            println!(
                "  Para casas · {} préstamos · {} monedas | para cargamentos · {} préstamos · {} monedas",
                t.house_loans, t.house_lent, t.cargo_loans, t.cargo_lent
            );
            println!("  Por pueblo (cómo se fía · deuda viva · a la tesorería · deudores · acreedores · embargados · impagos):");
            for town in 0..campaign.town_count() {
                let c = campaign.town_credit(town);
                println!(
                    "  {} · {} · {} · {} · {} · {} · {} · {}",
                    TOWN_NAMES[town],
                    campaign.credit_stage(town).0,
                    c.outstanding,
                    c.public,
                    c.debtors,
                    c.lenders,
                    c.in_default,
                    c.defaults
                );
            }
            println!(
                "  Bancos · depositado {} · retirado {} · interés a depositantes {} · {} corridas · depósitos perdidos {} | dinero de los hogares {} con {} monedas en circulación",
                t.deposited,
                t.withdrawn,
                t.deposit_interest,
                t.bank_runs,
                t.deposits_lost,
                campaign.money_supply(),
                campaign.circulating_coins()
            );
            for town in 0..campaign.town_count() {
                let b = campaign.bank(town);
                if b.open || b.runs > 0 {
                    println!(
                        "  Banco de {} · {} · caja {} · depósitos {} de {} hogares · le deben {} · {} corridas",
                        TOWN_NAMES[town],
                        if b.open { "abierto" } else { "cerrado" },
                        b.vault,
                        b.deposits,
                        b.depositors,
                        b.loans,
                        b.runs
                    );
                }
            }
            let (guild, private) = campaign.guild_claims();
            println!(
                "  Prestamistas de oficio (gremio de comercio) · les deben {guild} de las {private} monedas que se deben a hogares"
            );
            println!("  Quién presta a quién (los cinco mayores acreedores):");
            for claim in campaign.creditors().into_iter().take(5) {
                let who = match claim.lender {
                    strata_sim::campaign::Lender::Treasury(town) => {
                        format!("Tesorería de {}", TOWN_NAMES[town])
                    }
                    strata_sim::campaign::Lender::Bank(town) => {
                        format!("Banco de {}", TOWN_NAMES[town])
                    }
                    strata_sim::campaign::Lender::Home(home) => campaign
                        .household(home)
                        .and_then(|h| h.members.first().copied())
                        .map_or_else(
                            || format!("Hogar {home}"),
                            |id| {
                                format!(
                                    "Casa de {}{} ({} monedas)",
                                    world
                                        .people()
                                        .nth(id)
                                        .map_or_else(String::new, |(i, p)| p.name(i)),
                                    if campaign.moneylender(home) {
                                        ", prestamista"
                                    } else {
                                        ""
                                    },
                                    campaign.household(home).map_or(0, |h| h.coins)
                                )
                            },
                        ),
                };
                println!(
                    "  {who} · le deben {} · {} hogares",
                    claim.owed, claim.debtors
                );
            }
        }
        if campaign.hands_enabled() {
            print_hands(&world, campaign);
        }
        if campaign.remembrance_enabled() {
            print_days_kept(&world, campaign);
        }
        if campaign.fish_trade_enabled() {
            print_fish(&world, campaign);
        }
        if campaign.customs_enabled() {
            print_customs(&world, campaign);
        }
        if campaign.fame_enabled() {
            print_fame(&world, campaign);
        }
        if campaign.goods_enabled() {
            println!("Del campo a la mesa:");
            for line in goods.lines(&world) {
                println!("  {line}");
            }
        }
        if campaign.holdings_enabled() {
            println!("Propiedad:");
            for line in owned.lines(&world) {
                println!("  {line}");
            }
        }
        if campaign.diet_enabled() {
            println!("Dieta (comida animal media en ‰ · nivel de -1000 a 1000 · talla de los adultos criados en la isla):");
            for town in 0..campaign.town_count() {
                let (mut shares, mut people, mut heights, mut grown) = (0u64, 0u64, 0u64, 0u64);
                for (id, person) in world.people() {
                    if person.died.is_some() || person.town != town {
                        continue;
                    }
                    shares += u64::from(campaign.animal_share(id).unwrap_or(0));
                    people += 1;
                    if let Some(height) = campaign.grown_height(&world, id) {
                        heights += u64::from(height);
                        grown += 1;
                    }
                }
                println!(
                    "  {} · {} ‰ · nivel {} · {} mm",
                    TOWN_NAMES[town],
                    shares / people.max(1),
                    campaign.town_fare(town).unwrap_or(0),
                    heights / grown.max(1)
                );
            }
        }
        if campaign.diseases_enabled() {
            println!("Enfermedades (brotes · enfermos · muertos · inmunes):");
            for (id, (t, immune)) in campaign.disease_summary() {
                println!(
                    "  {id:<12} {:>4} · {:>6} · {:>5} · {:>5}",
                    t.outbreaks, t.infected, t.dead, immune
                );
            }
        }
        if campaign.ecology_enabled() {
            let t = campaign.ecology_totals();
            println!(
                "Ecología · {} raciones de pesca · {} vedas y {} reaperturas · {} de leña y madera, {} quemado · {} montes pelados",
                t.fish_caught, t.closures, t.reopenings, t.wood_used, t.wood_burnt, t.bared
            );
            for town in 0..campaign.town_count() {
                let ((fish, fish_full), (wood, wood_full)) =
                    (campaign.fish_stock(town), campaign.forest(town));
                println!(
                    "  {} · pesca al {} % · monte al {} %",
                    TOWN_NAMES[town],
                    (fish * 100).checked_div(fish_full).unwrap_or(0),
                    (wood * 100).checked_div(wood_full).unwrap_or(0)
                );
            }
        }
        if campaign.indexation_enabled() {
            println!(
                "Moneda por cabeza · {} ‰ de la que tenían los fundadores: el suelo del pan, las exenciones y el coste de la casa valen eso",
                campaign.coin_index()
            );
        }
        if campaign.unrest_enabled() {
            println!("Qué empuja el descontento (media por pueblo y mes): hambre · gravamen · desigualdad · agravios · leyes de era | socorro");
            for town in 0..campaign.town_count() {
                let p = campaign.unrest_parts(town);
                let m = i64::from(p.months.max(1));
                println!(
                    "{:>14} {:>4} · {:>3} · {:>3} · {:>3} · {:>3} | {:>4}",
                    TOWN_NAMES[town],
                    p.hunger / m,
                    p.levy / m,
                    p.gap / m,
                    p.grievance / m,
                    p.era / m,
                    p.relief / m
                );
            }
        }
        if campaign.districts_enabled() {
            let districts: Vec<String> = (0..campaign.town_count())
                .filter(|&town| campaign.district(town) == town)
                .map(|head| {
                    campaign
                        .district_towns(head)
                        .into_iter()
                        .map(|town| TOWN_NAMES[town])
                        .collect::<Vec<_>>()
                        .join(" + ")
                })
                .collect();
            println!("Comarcas · {}", districts.join(" · "));
        }
        if campaign.mint_enabled() {
            let t = campaign.mint_totals();
            println!(
                "Acuñación · {} emisiones · {} monedas acuñadas · quedan {} en la ceca · moneda en circulación {} ‰ de la inicial · {} meses sin metal que acuñar",
                t.issues, t.coins, campaign.mint_vault(), campaign.money_index(), t.vault_empty
            );
            let struck: Vec<String> = (0..campaign.town_count())
                .filter(|&town| campaign.minted(town) > 0)
                .map(|town| format!("{} {}", TOWN_NAMES[town], campaign.minted(town)))
                .collect();
            if !struck.is_empty() {
                println!("  Por pueblo: {}", struck.join(" · "));
            }
        }
        if campaign.trade_enabled() {
            let flows: Vec<String> = (0..campaign.town_count())
                .map(|town| {
                    let flow = campaign.trade_flow(town);
                    format!(
                        "{} {:+}",
                        TOWN_NAMES[town],
                        flow.brought_in as i64 - flow.paid_out as i64
                    )
                })
                .collect();
            println!(
                "Balanza del comercio (monedas que entran menos las que salen): {}",
                flows.join(" · ")
            );
        }
        if campaign.charters_enabled() {
            let t = campaign.charter_totals();
            println!(
                "Cartas de pueblo · {} aldeas hechas pueblo · {} vecinos · {} monedas y {} de grano salieron con ellas · {} pueblos",
                t.chartered, t.people, t.coins, t.grain, campaign.town_count()
            );
            for charter in campaign.charters() {
                println!(
                    "  año {:>3} · {} se hizo {} (de {}) con {} vecinos · hoy {} habitantes",
                    charter.day / 336 + 1,
                    charter.hamlet,
                    TOWN_NAMES[charter.town],
                    TOWN_NAMES[charter.parent],
                    charter.people,
                    world.towns()[charter.town].population
                );
            }
        }
        if campaign.hamlets_enabled() {
            let t = campaign.hamlet_totals();
            println!(
                "Aldeas · {} fundadas · {} monedas pagadas por desmontar · meses sin tierra libre {} · sin familias que paguen {}",
                t.founded, t.paid, t.no_land, t.no_founders
            );
            for hamlet in campaign.hamlets() {
                println!(
                    "  año {:>3} · {} (de {}) · {} familias · {} plazas · cosecha +{} % · casilla {}",
                    hamlet.founded_day / 336 + 1,
                    hamlet.name,
                    TOWN_NAMES[hamlet.town],
                    hamlet.households,
                    hamlet.places,
                    hamlet.harvest_percent,
                    hamlet.tile
                );
            }
        }
        if options.scene {
            use strata_sim::campaign::{AnimalKind, DwellingState, Hazard};
            let day = campaign.day();
            let t = campaign.scene_totals();
            println!(
                "Escena · casas: {} levantadas, {} en ruinas por desastre, {} reconstruidas, {} abandonadas, {} reocupadas",
                t.houses_built, t.houses_ruined, t.houses_rebuilt, t.houses_abandoned, t.houses_reoccupied
            );
            for town in 0..world.town_count() {
                let mut count = [0; 4];
                for house in campaign.dwellings(town) {
                    count[match house.state(day) {
                        DwellingState::Standing => 0,
                        DwellingState::Works { .. } => 1,
                        DwellingState::Ruin => 2,
                        DwellingState::Empty => 3,
                    }] += 1;
                }
                let herd = campaign.herd(town);
                let of = |kind| herd.iter().filter(|a| a.kind == kind).count();
                println!(
                    "  {:>12}: {} casas en pie, {} en obras, {} en ruinas, {} vacías · {} ovejas, {} gallinas ({} crías)",
                    TOWN_NAMES[town], count[0], count[1], count[2], count[3],
                    of(AnimalKind::Sheep), of(AnimalKind::Hen),
                    herd.iter().filter(|a| a.young(day)).count()
                );
            }
            let dead = campaign.casualties();
            let by = |hazard| dead.iter().filter(|c| c.hazard == hazard).count();
            println!(
                "  Muertos en desastres: {} (incendio {}, volcán {}, epidemia {}, guerra {})",
                dead.len(),
                by(Hazard::Fire),
                by(Hazard::Volcano),
                by(Hazard::Plague),
                by(Hazard::War)
            );
            println!(
                "  Animales: {} nacidos, {} comidos en hambrunas, {} perdidos en desastres",
                t.animals_born, t.animals_culled, t.animals_lost
            );
        }
        if options.stories {
            println!("Historias · las 15 de mayor drama");
            for story in strata_sim::stories::sift(&world, 15) {
                println!(
                    "  [{:>3}] {} · {} · día {}\n        {}",
                    story.drama, story.pattern, story.title, story.day, story.summary
                );
            }
        }
        if let Some(minds) = minds::told(&world) {
            print!("{minds}");
        }
        if let Some(choice) = options.tree {
            let root = choice
                .or_else(|| reports::largest_lineage(&world))
                .filter(|&id| world.try_person(id).is_some())
                .ok_or("Linaje desconocido.")?;
            println!(
                "Árbol de descendencia · {} descendientes",
                reports::descendants(&world, root)
            );
            for line in reports::descent_tree(&world, root, 12) {
                println!("{line}");
            }
        }
        if let Some(id) = options.family {
            let person = world.try_person(id).ok_or("Linaje desconocido.")?;
            let life = campaign.life(id).ok_or("Linaje desconocido.")?;
            println!(
                "{} · generación {} · casa {}",
                person.name(id),
                person.generation,
                life.house + 1
            );
            for parent in person.parents.into_iter().flatten() {
                println!("  Progenitor: {}", world.person(parent).name(parent));
            }
            for &child in &life.children {
                println!("  Descendiente: {}", world.person(child).name(child));
            }
            for event in life
                .history
                .iter()
                .filter_map(|id| campaign.event(*id))
                .filter(|event| {
                    matches!(
                        event.kind,
                        EventKind::Marriage | EventKind::Birth | EventKind::Death
                    )
                })
            {
                println!("  Día {:5}: {}", event.day, event.text);
            }
        }
    }
    if let Some(path) = options.record {
        use std::io::Write;
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(Path::new(&path))?;
        file.write_all(&replay::encode(&world))?;
    }
    Ok(())
}

/// Whose the fish was: where the island's catch went, and how each town sells it and since when.
fn print_fish(world: &World, campaign: &strata_sim::campaign::Campaign) {
    use strata_sim::campaign::FishStep;
    let totals = campaign.fish_totals();
    println!(
        "Pescado con dueño (raciones): {} pescadas · {} comidas en casa de quien las sacó o las vende · {} compradas ({} en puestos) · {} regaladas ({} donde no había barcas) · {} perdidas",
        totals.caught / 10,
        totals.own / 10,
        totals.bought / 10,
        totals.at_stalls / 10,
        totals.given / 10,
        totals.shared / 10,
        totals.spoiled / 10
    );
    println!(
        "  monedas: {} a las casas de las barcas ({} raciones se las compraron los puestos) · {} a las de los tenderos",
        totals.to_boats,
        totals.wholesale / 10,
        totals.to_stalls
    );
    for (town, name) in TOWN_NAMES.iter().enumerate().take(world.town_count()) {
        let told = campaign
            .events()
            .filter(|event| event.kind == EventKind::Fish && event.town == Some(town));
        let years: Vec<String> = told
            .map(|event| format!("año {}", event.day / 336 + 1))
            .collect();
        println!(
            "  {name} · {} · la ración a {} · cambió de paso: {}",
            match campaign.fish_step(town) {
                FishStep::Shore => "en la orilla",
                FishStep::Stalls => "en los puestos",
            },
            campaign.fish_price(town),
            if years.is_empty() {
                "nunca".to_owned()
            } else {
                years.join(", ")
            }
        );
    }
}

/// The days each town keeps and who still remembers them.
fn print_days_kept(world: &World, campaign: &strata_sim::campaign::Campaign) {
    let totals = campaign.remembrance_totals();
    println!(
        "Días de recuerdo: {} empezados, {} hechos fiesta, {} olvidados",
        totals.begun.iter().sum::<u32>(),
        totals.feasts,
        totals.ended
    );
    for (town, name) in TOWN_NAMES.iter().enumerate().take(world.town_count()) {
        for day in campaign.days_kept(town) {
            let count = campaign.who_remember(world, day);
            println!(
                "  {name} · {}{} · muertos {}, plazas {} · veces {} · lo recuerdan {} de {}, {} lo vivieron",
                day.title(),
                if day.feast { " (fiesta)" } else { "" },
                day.dead,
                day.homes,
                day.times,
                count.hold,
                count.of,
                count.lived
            );
        }
    }
}

/// Of whom each town tells its children, what happened and what is said of it by now.
fn print_fame(world: &World, campaign: &strata_sim::campaign::Campaign) {
    let totals = campaign.fame_totals();
    println!(
        "Fama (oficio, mesa, guardia, buen y mal gobierno): empezadas {:?}, de ellas en lugar de otra {:?}, acabadas {:?} · oída {} veces · {} primeros oficios del maestro oído",
        totals.begun, totals.passed_on, totals.ended, totals.told, totals.followed
    );
    for (town, name) in TOWN_NAMES.iter().enumerate().take(world.town_count()) {
        for fame in campaign.fames(town) {
            let said = campaign.fame_said(world, fame);
            println!(
                "  {name} · {} · {} · desde el año {} · fue {} · se dice {} (de {} a {}) · lo saben {} de {}, lo vieron {}",
                fame.kind.name(),
                world.person(fame.person).name(fame.person),
                fame.since / 336 + 1,
                fame.fact.unit.count(fame.fact.number),
                said.figure,
                said.least,
                said.most,
                said.hold,
                said.of,
                said.lived
            );
        }
    }
}

/// The customs of each town, who keeps them and what they have come to.
fn print_customs(world: &World, campaign: &strata_sim::campaign::Campaign) {
    let totals = campaign.custom_totals();
    println!(
        "Costumbres: {} empezadas {:?} · {} mesas, {} sin pan · {} cambios de mano · {} acabadas · {} comidas por {} monedas",
        totals.begun.iter().sum::<u32>(),
        totals.begun,
        totals.laid,
        totals.missed,
        totals.handed_on,
        totals.ended,
        totals.fed,
        totals.coins
    );
    let person = |id: usize| world.person(id).name(id);
    for (town, name) in TOWN_NAMES.iter().enumerate().take(world.town_count()) {
        for custom in campaign.customs(town) {
            println!(
                "  {name} · {} · desde el año {} · la empezó {}, la pone {} · veces {} · casas {} · comieron {}",
                custom.kind.name(),
                custom.since / 336 + 1,
                person(custom.founder),
                person(custom.keeper),
                custom.times,
                custom.homes.iter().filter(|(_, years)| *years > 0).count(),
                custom.fed
            );
        }
    }
}

/// Who works where in each town and who is at the head of it, with the ability no panel shows.
fn print_hands(world: &World, campaign: &strata_sim::campaign::Campaign) {
    use strata_sim::campaign::Post;
    println!("Brazos (‰ en campo, mar, monte, obras y guardia · tierra ‰):");
    for town in 0..campaign.town_count() {
        println!(
            "  {} · {:?} (de siempre {:?}) · tierra {} · forzado {}",
            TOWN_NAMES[town],
            campaign.shares(town),
            campaign.default_shares(town),
            campaign.field_rest(town),
            campaign.hand_orders(town).forced
        );
        if !campaign.posts_enabled() {
            continue;
        }
        for post in Post::ALL {
            let Some(holder) = campaign.holder(town, post) else {
                continue;
            };
            println!(
                "    {} · {} · {} · valía {} · da {} ‰ · se le debe {}",
                post.name(),
                world.person(holder.person).name(holder.person),
                campaign
                    .tie_to_ruler(world, town, holder.person)
                    .unwrap_or("sin lazo"),
                campaign.post_ability(town, post).unwrap_or(0),
                campaign.post_permille(town, post),
                holder.owed
            );
        }
    }
    if campaign.posts_enabled() {
        let t = campaign.post_totals();
        println!(
            "Cargos · {} meses con alguien, {} ‰ en familia de quien gobierna · {} vacíos · {} monedas pagadas",
            t.held,
            u64::from(t.kin) * 1_000 / u64::from(t.held.max(1)),
            t.empty,
            t.paid
        );
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}

fn print_era(
    campaign: &strata_sim::campaign::Campaign,
    world: &World,
    json: bool,
    conserved: bool,
) {
    let era = campaign.era_totals().zip(campaign.era_bundle());
    if let Some((t, (id, fingerprint))) = era {
        println!(
            "Reglas de era {id} ({fingerprint:04x}): {} leyes aprobadas, {} rechazadas, {} derogadas ({} intentos fallidos) · {} sucesos · {} modificadores · rangos cerrados {} / reabiertos {} · {} monedas a tesorerías, {} desde ellas · peso de finales {}",
            t.laws_enacted, t.laws_rejected, t.laws_repealed, t.repeals_rejected, t.events_fired, t.modifiers_started, t.gates_closed,
            t.gates_opened, t.coins_to_treasury, t.coins_from_treasury, t.ending_weight
        );
        for (town, name) in TOWN_NAMES.iter().enumerate().take(world.town_count()) {
            let favor = campaign.era_favor(town).unwrap_or_default();
            println!(
                "{name:>14} leyes: {} · favor propietarios {} pueblo {} devotos {}",
                campaign.era_laws(town).join(", "),
                favor[0],
                favor[1],
                favor[2]
            );
        }
    }
    if !json {
        return;
    }
    // One line for scripts/validate_rules.mjs (gate 4). Ids are [a-z0-9_.-], so no escaping.
    let towns: Vec<String> = (0..world.town_count())
        .map(|town| {
            let laws: Vec<String> = campaign
                .era_law_ids(town)
                .iter()
                .map(|l| format!("\"{l}\""))
                .collect();
            let favor = campaign.era_favor(town).unwrap_or_default();
            format!(
                "{{\"laws\":[{}],\"favor\":[{},{},{}],\"unrest\":{},\"legitimacy\":{}}}",
                laws.join(","),
                favor[0],
                favor[1],
                favor[2],
                campaign.unrest(town),
                campaign.seat(town).map_or(0, |s| s.legitimacy)
            )
        })
        .collect();
    let fires: Vec<String> = campaign
        .era_event_fires()
        .iter()
        .map(|(id, n)| format!("\"{id}\":{n}"))
        .collect();
    let t = era.map(|(t, _)| t).unwrap_or_default();
    let (id, fingerprint) = era.map_or(("", 0), |(_, b)| b);
    let unrest = campaign.unrest_totals();
    let polity = campaign.polity_totals();
    let rebellion = campaign.rebellion_totals();
    let hunger = campaign.hunger_deaths();
    println!(
        "era-json {{\"era\":{},\"fingerprint\":{fingerprint},\"months\":{},\"population\":{},\"deaths\":{},\"laws_enacted\":{},\"laws_rejected\":{},\"events_fired\":{},\"event_fires\":{{{}}},\"modifiers_started\":{},\"gates_closed\":{},\"riots\":{},\"protests\":{},\"depositions\":{},\"risings\":{},\"rebel_wins\":{},\"hunger_deaths\":{},\"conserved\":{},\"towns\":[{}]}}",
        if era.is_some() { format!("\"{id}\"") } else { "null".into() },
        world.month(), world.population(), world.deaths(), t.laws_enacted, t.laws_rejected,
        t.events_fired, fires.join(","), t.modifiers_started, t.gates_closed, unrest.riots,
        unrest.protests, polity.depositions, rebellion.risings, rebellion.rebel_wins,
        hunger.no_grain + hunger.unaffordable,
        conserved,
        towns.join(",")
    );
}

fn print_discoveries(campaign: &strata_sim::campaign::Campaign, world: &World) {
    let totals = campaign.discovery_totals().unwrap_or_default();
    let (_, era) = campaign.current_era().unwrap_or(("", "-"));
    println!(
        "Saber · era: {era} · {} técnicas ganadas, {} perdidas, {} cambios de era",
        totals.gained, totals.lost, totals.era_changes
    );
    for (town, name) in TOWN_NAMES.iter().enumerate().take(world.town_count()) {
        let mut fields: Vec<String> = campaign
            .field_knowledge(town)
            .iter()
            .map(|(label, points)| format!("{label} {points}"))
            .collect();
        if let Some(permille) = campaign.literacy_permille(world, town) {
            fields.push(format!("leen {} %", permille / 10));
        }
        println!(
            "  {:>14} · {} · {}",
            name,
            fields.join(" · "),
            campaign.techniques(town).join(", ")
        );
    }
    let mut eras: Vec<String> = Vec::new();
    for event in campaign.events() {
        if event.kind == EventKind::Era {
            eras.push(format!("año {}: {}", event.day / 336, event.text));
        }
    }
    for line in eras {
        println!("  {line}");
    }
}
