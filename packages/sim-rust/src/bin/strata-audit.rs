//! Headless balance audit over many seeds (see `strata_sim::audit`).
use serde::Serialize;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;
use std::{env, fs, process::ExitCode, thread};
use strata_sim::audit::{self, flags, SeedAudit, MAX_YEARS};
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::lab;

const USAGE: &str = "strata-audit [--seeds 50] [--seed-start 1] [--years 100] [--rules all]
             [--modifiers REGLAS] [--historical] [--parallel] [--threads N]
             [--revision N] [--map juego|original] [--verify-determinism] [--json audit_report.json]
             [--quiet]
REGLAS como en strata-lab (all | none | game | capas; -capa quita una). --map juego (por defecto) usa el
mapa generado de una partida nueva; original, el mapa fijo del laboratorio (líneas base anteriores). La simulación termina en el
año 200: --years mayor se recorta a 200 y el informe lo dice.";

struct Options {
    seeds: u32,
    start: u32,
    years: u32,
    rules: String,
    difficulty: Difficulty,
    parallel: bool,
    threads: usize,
    verify: bool,
    json: String,
    quiet: bool,
    revision: u8,
    map: audit::AuditMap,
}

#[derive(Serialize)]
struct Throughput {
    runs: usize,
    ms_median: u64,
    ms_p95: u64,
    sim_days_per_sec_median: u64,
    wall_ms: u64,
}

#[derive(Serialize)]
struct Report<'a> {
    seeds: u32,
    seed_start: u32,
    years_requested: u32,
    years_run: u32,
    rules: Vec<&'static str>,
    revision: u8,
    map: &'static str,
    difficulty: &'static str,
    parallel: bool,
    determinism: Option<Vec<(u32, Vec<String>)>>,
    throughput: Throughput,
    summary: &'a flags::Summary,
    per_seed: &'a [SeedAudit],
}

fn parse() -> Result<Options, String> {
    let mut o = Options {
        seeds: 50,
        start: 1,
        years: 100,
        rules: "all".into(),
        difficulty: Difficulty::Gentle,
        parallel: false,
        threads: thread::available_parallelism().map_or(1, |n| n.get()),
        verify: false,
        json: "audit_report.json".into(),
        quiet: false,
        revision: strata_sim::campaign::BALANCE_REVISION,
        map: audit::AuditMap::Game,
    };
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| format!("Falta el valor de {arg}."))
        };
        let mut number = |max: u64| -> Result<u64, String> {
            let v = value()?;
            v.parse::<u64>()
                .ok()
                .filter(|n| *n <= max)
                .ok_or_else(|| format!("{arg}: número inválido «{v}»."))
        };
        match arg.as_str() {
            "--help" | "-h" => return Err(String::new()),
            "--seeds" => o.seeds = number(100_000)?.max(1) as u32,
            "--seed-start" => o.start = number(u64::from(u32::MAX))? as u32,
            "--years" => o.years = number(100_000)?.max(1) as u32,
            "--threads" => o.threads = number(256)?.max(1) as usize,
            "--rules" | "--modifiers" => o.rules = value()?,
            "--json" => o.json = value()?,
            "--historical" => o.difficulty = Difficulty::Historical,
            "--parallel" => o.parallel = true,
            "--verify-determinism" => o.verify = true,
            "--quiet" => o.quiet = true,
            "--revision" => o.revision = number(255)? as u8,
            "--map" => {
                o.map = match value()?.as_str() {
                    "juego" => audit::AuditMap::Game,
                    "original" => audit::AuditMap::Original,
                    other => return Err(format!("--map: «{other}»; usa juego u original.")),
                }
            }
            other => return Err(format!("Opción desconocida: {other}")),
        }
    }
    if u64::from(o.start) + u64::from(o.seeds) > u64::from(u32::MAX) + 1 {
        return Err("--seed-start + --seeds pasa de la última semilla (u32).".into());
    }
    Ok(o)
}

/// Runs `work` on every seed, on `threads` workers. Each seed owns its world, and results are
/// stored by seed index, so the output does not depend on scheduling.
fn batch<T: Send>(seeds: &[u32], threads: usize, work: impl Fn(u32) -> T + Sync) -> Vec<T> {
    let slots: Vec<Mutex<Option<T>>> = seeds.iter().map(|_| Mutex::new(None)).collect();
    let next = AtomicUsize::new(0);
    thread::scope(|scope| {
        for _ in 0..threads.min(seeds.len()).max(1) {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(&seed) = seeds.get(i) else { break };
                let out = work(seed);
                *slots[i].lock().unwrap_or_else(|e| e.into_inner()) = Some(out);
            });
        }
    });
    slots
        .into_iter()
        .map(|m| {
            m.into_inner()
                .unwrap_or_else(|e| e.into_inner())
                .expect("every seed ran")
        })
        .collect()
}

fn run() -> Result<bool, String> {
    let o = parse()?;
    let options: CampaignOptions = lab::parse_rules(&o.rules)?;
    let years = o.years.min(MAX_YEARS);
    if years < o.years {
        eprintln!(
            "aviso: la simulación termina en el año {MAX_YEARS}; se auditan {years} años, no {}.",
            o.years
        );
    }
    let seeds: Vec<u32> = (0..o.seeds).map(|i| o.start + i).collect();
    let threads = if o.parallel { o.threads } else { 1 };
    let difficulty = o.difficulty;
    let revision = o.revision;
    if revision > strata_sim::campaign::LATEST_REVISION {
        return Err(format!(
            "--revision: la última es {}.",
            strata_sim::campaign::LATEST_REVISION
        ));
    }
    let timed = |seed: u32| {
        let t = Instant::now();
        let a = audit::run_seed_on(seed, years, difficulty, options, revision, o.map);
        (a, t.elapsed().as_millis() as u64)
    };
    let wall = Instant::now();
    let first = batch(&seeds, threads, timed);
    let determinism = o.verify.then(|| {
        let again = batch(&seeds, threads, timed);
        first
            .iter()
            .zip(&again)
            .map(|((a, _), (b, _))| (a.seed, audit::diff(a, b)))
            .filter(|(_, d)| !d.is_empty())
            .collect::<Vec<_>>()
    });
    let wall_ms = wall.elapsed().as_millis() as u64;
    let audits: Vec<SeedAudit> = first.iter().map(|(a, _)| a.clone()).collect();
    let mut ms: Vec<u64> = first.iter().map(|(_, ms)| *ms).collect();
    ms.sort_unstable();
    let at = |p: usize| ms[(ms.len() - 1) * p / 100];
    let days = u64::from(audits.iter().map(|a| a.months).max().unwrap_or(0)) * 28;
    let throughput = Throughput {
        runs: ms.len() * if o.verify { 2 } else { 1 },
        ms_median: at(50),
        ms_p95: at(95),
        sim_days_per_sec_median: days * 1000 / at(50).max(1),
        wall_ms,
    };
    let summary = flags::summarize(&audits);
    let report = Report {
        seeds: o.seeds,
        seed_start: o.start,
        years_requested: o.years,
        years_run: years,
        rules: options.names(),
        revision,
        map: o.map.name(),
        difficulty: if difficulty == Difficulty::Gentle {
            "gentle"
        } else {
            "historical"
        },
        parallel: o.parallel,
        determinism: determinism.clone(),
        throughput,
        summary: &summary,
        per_seed: &audits,
    };
    let json = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    fs::write(&o.json, json + "\n").map_err(|e| format!("{}: {e}", o.json))?;
    if !o.quiet {
        print_table(&report);
    }
    println!("informe: {}", o.json);
    match &determinism {
        Some(d) if !d.is_empty() => {
            eprintln!("DETERMINISMO ROTO en {} semillas:", d.len());
            for (seed, fields) in d {
                eprintln!("  semilla {seed}: {}", fields.join("; "));
            }
            Ok(false)
        }
        Some(_) => {
            println!(
                "determinismo: {} semillas idénticas en dos pasadas",
                o.seeds
            );
            Ok(true)
        }
        None => Ok(true),
    }
}

fn print_table(r: &Report) {
    let s = r.summary;
    println!(
        "{} semillas desde {} · {} años · mapa {} · reglas {} · {} · mediana {} ms/partida, p95 {} ms, {} días/s · pared {} ms",
        r.seeds, r.seed_start, r.years_run, r.map, r.rules.join(","), r.difficulty, r.throughput.ms_median,
        r.throughput.ms_p95, r.throughput.sim_days_per_sec_median, r.throughput.wall_ms
    );
    let shares = |title: &str, list: &[flags::Share]| {
        let cells: Vec<String> = list
            .iter()
            .map(|x| format!("{} {}‰", x.name, x.permille))
            .collect();
        println!("{title:<10} {}", cells.join(" · "));
    };
    shares("finales", &s.endings);
    let reached = |title: &str, list: &[(flags::Share, Option<u32>)]| {
        let cells: Vec<String> = list
            .iter()
            .map(|(x, y)| {
                format!(
                    "{} {}‰ (año {})",
                    x.name,
                    x.permille,
                    y.map_or("-".into(), |y| y.to_string())
                )
            })
            .collect();
        println!("{title:<10} {}", cells.join(" · "));
    };
    reached("medicina", &s.medicine);
    if !s.eras.is_empty() {
        reached("eras", &s.eras);
        shares("era final", &s.final_eras);
        reached("técnicas", &s.techniques);
    }
    shares("rangos", &s.ranks);
    shares("en rango", &s.rank_workers);
    shares("estatutos", &s.statutes);
    if !s.era_laws.is_empty() {
        shares("leyes era", &s.era_laws);
    }
    println!(
        "{:<16} {:>9} {:>9} {:>9} {:>9}",
        "", "mediana", "p90", "mín", "máx"
    );
    for h in &s.history {
        println!(
            "{:<16} {:>9} {:>9} {:>9} {:>9}",
            h.name, h.median, h.p90, h.min, h.max
        );
    }
    let sum = |f: fn(&SeedAudit) -> u64| r.per_seed.iter().map(f).sum::<u64>();
    println!(
        "precio     sube en {} de {} años de sequía · baja en {} de {} años de buena cosecha tras carestía · media {} con menos de 60 días de grano, {} con 180 o más",
        sum(|a| a.price_response.drought_rises.into()),
        sum(|a| a.price_response.drought_years.into()),
        sum(|a| a.price_response.good_falls.into()),
        sum(|a| a.price_response.good_years.into()),
        sum(|a| a.price_response.scarce_price) / sum(|a| a.price_response.scarce_months.into()).max(1),
        sum(|a| a.price_response.plenty_price) / sum(|a| a.price_response.plenty_months.into()).max(1),
    );
    println!("{} avisos:", s.flags.len());
    for f in &s.flags {
        let seeds = if f.seeds.is_empty() {
            String::new()
        } else {
            format!(" · semillas {:?}", f.seeds)
        };
        println!("  {:<11} {} — {}{seeds}", f.code, f.subject, f.message);
    }
    print_census(r.per_seed);
}

/// Founding against promoted towns, when any seed chartered one.
fn print_census(audits: &[SeedAudit]) {
    use strata_sim::audit::census::Census;
    let Some(total) = Census::total(audits.iter().filter_map(|a| a.census.as_ref())) else {
        return;
    };
    println!(
        "censo de sucesos por 1000 personas-año desde la primera carta · fundadores {} · promovidos {} personas-año",
        total.person_months[0] / 12,
        total.person_months[1] / 12
    );
    println!("  {:<16}{:>12}{:>12}", "suceso", "fundadores", "promovidos");
    for kind in total.kinds.keys() {
        let [founding, promoted] = total.rates(kind);
        println!(
            "  {kind:<16}{:>9}.{:02}{:>9}.{:02}",
            founding / 100,
            founding % 100,
            promoted / 100,
            promoted % 100
        );
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) if e.is_empty() => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            ExitCode::from(2)
        }
    }
}
