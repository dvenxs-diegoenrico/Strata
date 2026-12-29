//! Headless life-and-crisis audit (`audit::life`; the balance audit is `strata-audit`): runs seeds in turn, prints one JSON line per seed and a
//! mean / min / max table, the largest crisis threads of the first seed (with the town and
//! people to jump to), the wall-clock cost per simulated year, and a determinism check.
use std::{env, process::ExitCode, time::Instant};
use strata_sim::audit::life::{self as audit, Audit};
use strata_sim::campaign::Difficulty;
use strata_sim::chains;
use strata_sim::demo_world::TOWN_NAMES;
use strata_sim::lab;

const USAGE: &str = "strata-crisis [--seeds 4] [--first-seed 1] [--years 100] [--historical]
              [--rules REGLAS] [--threads 8] [--json] [--no-repeat]
REGLAS: como en strata-lab (all | none | game | capas por coma; -capa quita una). Por defecto: all.
--json imprime solo las líneas JSON. --no-repeat omite la segunda pasada de determinismo.
Las partidas acaban a los 200 años: más años se recortan a 200.";

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(message) => {
            eprintln!("{message}\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<bool, String> {
    let (mut seeds, mut first, mut years, mut threads) = (4u32, 1u32, 100u32, 8usize);
    let (mut json, mut repeat) = (false, true);
    let mut difficulty = Difficulty::Gentle;
    let mut rules = "all".to_string();
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| format!("Falta el valor de {arg}."))
        };
        match arg.as_str() {
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(true);
            }
            "--seeds" => seeds = value()?.parse().map_err(|_| "Semillas inválidas.")?,
            "--first-seed" => first = value()?.parse().map_err(|_| "Semilla inválida.")?,
            "--years" => years = value()?.parse().map_err(|_| "Años inválidos.")?,
            "--threads" => threads = value()?.parse().map_err(|_| "Número inválido.")?,
            "--rules" => rules = value()?,
            "--historical" => difficulty = Difficulty::Historical,
            "--json" => json = true,
            "--no-repeat" => repeat = false,
            other => return Err(format!("Opción desconocida: {other}")),
        }
    }
    if !(1..=64).contains(&seeds) {
        return Err("Entre 1 y 64 semillas.".into());
    }
    let years = years.clamp(1, strata_sim::audit::MAX_YEARS);
    let options = lab::parse_rules(&rules)?;
    let mut batch: Vec<Audit> = Vec::new();
    let mut seconds = Vec::new();
    for seed in first..first + seeds {
        let start = Instant::now();
        let audit = audit::run(seed, years, difficulty, options, |_| {});
        seconds.push(start.elapsed().as_secs_f64());
        println!("{}", audit.json());
        batch.push(audit);
    }
    let mut deterministic = true;
    if repeat {
        let again = audit::run(first, years, difficulty, options, |_| {});
        deterministic = again == batch[0];
    }
    if json {
        return Ok(deterministic);
    }
    println!(
        "\nAuditoría · {} semillas desde {first} · {years} años · reglas {rules}",
        batch.len()
    );
    println!(
        "{:<34} {:>12} {:>12} {:>12}",
        "métrica", "media", "mín", "máx"
    );
    for (name, mean, min, max) in audit::summarize(&batch) {
        println!("{name:<34} {mean:>12} {min:>12} {max:>12}");
    }
    let total: f64 = seconds.iter().sum();
    println!(
        "\nRendimiento · {:.1} ms por año simulado ({:.1} s en total; día = 24 ticks)",
        total * 1_000.0 / f64::from(years * batch.len() as u32),
        total
    );
    if repeat {
        println!(
            "Determinismo · semilla {first} repetida: {}",
            if deterministic {
                "idéntica"
            } else {
                "DISTINTA"
            }
        );
    }
    let world = lab::run_world(first, years, difficulty, options);
    println!("\nHilos de crisis mayores · semilla {first}");
    for t in chains::threads(&world, 2, threads) {
        let town = t.town.map_or("—", |i| TOWN_NAMES[i]);
        let people: Vec<String> = t.people.iter().take(6).map(usize::to_string).collect();
        let more = t.people.len().saturating_sub(6);
        println!(
            "  #{:<7} {:<11} año {:>3} · {:<12} · {:>4} consecuencias, profundidad {:>2} · \
             {} muertes, {} oficios, {} disturbios, {} leyes · personas [{}{}]",
            t.root,
            chains::kind_name(t.kind),
            t.day / lab::DAYS_PER_YEAR,
            town,
            t.size,
            t.depth,
            t.deaths,
            t.careers,
            t.unrest,
            t.laws,
            people.join(", "),
            if more > 0 {
                format!(" +{more}")
            } else {
                String::new()
            }
        );
    }
    Ok(deterministic)
}
