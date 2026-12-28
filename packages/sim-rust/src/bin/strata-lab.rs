//! Experiment Lab (DESIGN §13): compare rule sets on the same seeds.
use std::{env, process::ExitCode};
use strata_sim::campaign::Difficulty;
use strata_sim::lab::{self, Metrics};

const USAGE: &str = "strata-lab [--seeds 8] [--first-seed 1] [--years 50] [--historical]
           [--a REGLAS] [--b REGLAS] [--code STRATA-SEMILLA-REGLAS] [--list]
REGLAS: all | none | game | capas separadas por coma; -capa quita una, p. ej. all,-floods.
Sin --b: informe de un solo conjunto. Con --b: lote comparado (A control, B variante),
titulares y, para la primera semilla, el año en que los mundos gemelos divergen.";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let (mut seeds, mut first, mut years) = (8u32, 1u32, 50u32);
    let mut difficulty = Difficulty::Gentle;
    let (mut a, mut b) = ("all".to_string(), None::<String>);
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| format!("Falta el valor de {arg}."))
        };
        match arg.as_str() {
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(());
            }
            "--list" => {
                for l in lab::LAYERS {
                    println!(
                        "{:<10} {}  [requiere: {}]",
                        l.name,
                        l.summary,
                        l.requires.join(", ")
                    );
                }
                return Ok(());
            }
            "--seeds" => {
                seeds = value()?
                    .parse()
                    .map_err(|_| "Número de semillas inválido.")?
            }
            "--first-seed" => first = value()?.parse().map_err(|_| "Semilla inválida.")?,
            "--years" => years = value()?.parse().map_err(|_| "Años inválidos.")?,
            "--historical" => difficulty = Difficulty::Historical,
            "--a" => a = value()?,
            "--b" => b = Some(value()?),
            "--code" => {
                let (seed, options) = lab::parse_share_code(&value()?)?;
                first = seed;
                seeds = 1;
                a = options.names().join(",");
            }
            _ => return Err(format!("Argumento desconocido: {arg}.")),
        }
    }
    if seeds == 0 || years == 0 {
        return Err("Semillas y años deben ser positivos.".into());
    }
    let control = lab::parse_rules(&a)?;
    println!("Laboratorio: {seeds} semilla(s) desde {first}, {years} años.");
    println!("A [{}]: {}", lab::share_code(first, &control), a);
    let batch = |options| -> Vec<Metrics> {
        (first..first + seeds)
            .map(|s| lab::run_metrics(s, years, difficulty, options))
            .collect()
    };
    let run_a = batch(control);
    let Some(spec_b) = b else {
        print_stats("A", &run_a);
        return Ok(());
    };
    let variant = lab::parse_rules(&spec_b)?;
    println!("B [{}]: {}", lab::share_code(first, &variant), spec_b);
    let run_b = batch(variant);
    println!(
        "\n{:<22}{:>10}{:>10}{:>10}",
        "métrica (media)", "A", "B", "cambio"
    );
    for (x, y) in lab::summarize(&run_a).iter().zip(lab::summarize(&run_b)) {
        let change = if x.mean == 0 {
            0
        } else {
            (y.mean as i64 - x.mean as i64) * 100 / x.mean as i64
        };
        println!("{:<22}{:>10}{:>10}{:>9}%", x.name, x.mean, y.mean, change);
    }
    println!("\nTitulares (cambio ≥ 10 %):");
    let lines = lab::headline(&run_a, &run_b, 10, 5);
    if lines.is_empty() {
        println!("  Sin diferencias apreciables: el cambio de reglas queda dentro del ruido.");
    }
    for line in lines {
        println!("  - {line}");
    }
    let twin = lab::twin(first, years.min(20), difficulty, control, variant);
    match twin.diverged {
        Some(year) => println!("\nMundos gemelos (semilla {first}): divergen en el año {year}."),
        None => println!("\nMundos gemelos (semilla {first}): idénticos en población y muertes."),
    }
    Ok(())
}

fn print_stats(label: &str, batch: &[Metrics]) {
    println!(
        "\n{:<22}{:>10}{:>10}{:>10}",
        format!("métrica ({label})"),
        "media",
        "mín",
        "máx"
    );
    for s in lab::summarize(batch) {
        println!("{:<22}{:>10}{:>10}{:>10}", s.name, s.mean, s.min, s.max);
    }
}
