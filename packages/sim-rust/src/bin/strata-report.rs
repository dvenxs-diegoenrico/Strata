use std::{env, fs, path::Path, process::ExitCode};
use strata_sim::campaign::{Difficulty, EventKind};
use strata_sim::demo_world::{World, TOWN_NAMES};
use strata_sim::replay::{self, MAX_SAVE_BYTES};

const USAGE: &str = "strata-report [--seed 42] [--years 100] [--founders 1100] [--historical]
              [--map] [--houses] [--family ID] [--load FILE] [--record FILE]";

struct Options {
    seed: u32,
    years: u32,
    founders: u32,
    difficulty: Difficulty,
    map: bool,
    houses: bool,
    family: Option<usize>,
    load: Option<String>,
    record: Option<String>,
}

fn options() -> Result<Option<Options>, String> {
    let mut args = env::args().skip(1);
    let mut options = Options {
        seed: 42,
        years: 100,
        founders: 1_100,
        difficulty: Difficulty::Gentle,
        map: false,
        houses: false,
        family: None,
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
            "--load" => options.load = Some(value()?),
            "--record" => options.record = Some(value()?),
            _ => return Err(format!("Argumento desconocido: {arg}.")),
        }
    }
    if !(5..=65_536).contains(&options.founders) || options.years > 100 {
        return Err("Usa 5 a 65 536 fundadores y 0 a 100 años.".into());
    }
    Ok(Some(options))
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let Some(options) = options()? else {
        println!("{USAGE}");
        return Ok(());
    };
    let mut world = if let Some(path) = options.load {
        if fs::metadata(&path)?.len() > MAX_SAVE_BYTES as u64 {
            return Err("El archivo excede el tamaño de un replay.".into());
        }
        replay::restore(&fs::read(&path)?)?
    } else {
        World::new_campaign(options.seed, options.founders, options.difficulty)
    };
    let starting_coins: u64 = world
        .towns()
        .iter()
        .map(|town| town.market.total_coins())
        .sum();
    let end = (world.month() + options.years * 12).min(1_200);
    while world.month() < end && !world.finished() {
        world.advance();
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
        if options.map {
            let terrain = campaign.terrain();
            for row in terrain.tiles.chunks(terrain.width) {
                let line: String = row
                    .iter()
                    .map(|tile| {
                        if tile.town > 0 {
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

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}
