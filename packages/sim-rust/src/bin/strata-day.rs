//! Prints the living day of a town (`strata_sim::routine`): what is open and who keeps it, what
//! is shut and why, what changes hands, and the day of one person, hour by hour.
use std::collections::BTreeMap;
use std::{env, process::ExitCode};

use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::{World, TOWN_NAMES};
use strata_sim::routine::{clock, faults, town_day, Doing, Paces, TownDay};

const USAGE: &str = "strata-day [--seed 42] [--years 30] [--days 0] [--town 1] [--person ID] [--everyone] [--trace] [--busiest] [--historical] [--kept] [--fish-trade] [--long]
  The rules are those of a new game. --town counts from 1. --person takes the number after a
  name (L212 is 212), prints that resident's day and picks their town; --everyone prints every day; --trace follows the longest chain of
  handovers back to its source; --busiest prints the day of whoever meets most people;
  --kept goes on until the town keeps a day of remembrance.";

struct Options {
    seed: u32,
    years: u32,
    days: u32,
    town: usize,
    person: Option<usize>,
    everyone: bool,
    trace: bool,
    busiest: bool,
    historical: bool,
    /// Goes on, a year at most, until the town keeps one of its days of remembrance.
    kept: bool,
    /// With the catch owned (`fish_trade`), while new games start without it.
    fish: bool,
    /// A game of 200 years, as the game itself starts them: another history from day one.
    long: bool,
}

fn options() -> Result<Options, String> {
    let mut options = Options {
        seed: 42,
        years: 30,
        days: 0,
        town: 0,
        person: None,
        everyone: false,
        trace: false,
        busiest: false,
        historical: false,
        kept: false,
        fish: false,
        long: false,
    };
    let mut args = env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut number = |name: &str| -> Result<u32, String> {
            let value = args.next().ok_or(format!("{name} needs a number"))?;
            value
                .parse()
                .map_err(|_| format!("{name}: {value} is not a number"))
        };
        match flag.as_str() {
            "--seed" => options.seed = number("--seed")?,
            "--years" => options.years = number("--years")?.min(200),
            "--days" => options.days = number("--days")?.min(336),
            "--town" => options.town = (number("--town")? as usize).saturating_sub(1),
            // People are known by the number after their name, which counts from 1.
            "--person" => options.person = Some((number("--person")? as usize).saturating_sub(1)),
            "--everyone" => options.everyone = true,
            "--trace" => options.trace = true,
            "--busiest" => options.busiest = true,
            "--historical" => options.historical = true,
            "--kept" => options.kept = true,
            "--fish-trade" => options.fish = true,
            "--long" => options.long = true,
            other => return Err(format!("unknown option {other}")),
        }
    }
    Ok(options)
}

fn name(world: &World, id: usize) -> String {
    world
        .try_person(id)
        .map_or_else(|| format!("#{id}"), |person| person.name(id))
}

fn print_person(world: &World, plan: &TownDay, id: usize) {
    let Some(stops) = plan.of(id) else {
        println!("{} no vive en este pueblo.", name(world, id));
        return;
    };
    let campaign = world.campaign().expect("a campaign");
    let age = world.person(id).age(world.month());
    let trade = campaign.job(id).map_or_else(String::new, |job| {
        format!(
            ", {}",
            strata_sim::campaign::rank_title(usize::from(job.track), usize::from(job.rank))
        )
    });
    println!("\n{} ({age} años{trade})", name(world, id));
    for stop in stops {
        println!(
            "  {:>5}-{:<5} {}  — {}",
            clock(stop.from),
            clock(stop.until),
            stop.told(world),
            stop.because.told(world)
        );
    }
}

fn main() -> ExitCode {
    let options = match options() {
        Ok(options) => options,
        Err(error) => {
            eprintln!("{error}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    let mut world = World::new_seeded_campaign(
        options.seed,
        1_100,
        if options.historical {
            Difficulty::Historical
        } else {
            Difficulty::Gentle
        },
        CampaignOptions {
            fish_trade: options.fish || CampaignOptions::GAME.fish_trade,
            ..CampaignOptions::GAME
        },
    );
    if options.long {
        let long = strata_sim::demo_world::LONG_END_MONTH;
        world.use_end_month(long).expect("a game at day 0");
    }
    for _ in 0..options.years * 336 + options.days {
        world.advance_day();
    }
    if options.kept {
        let keeps = |world: &World| {
            let campaign = world.campaign().expect("a campaign");
            campaign.special_day(options.town).is_some()
        };
        let mut more = 0;
        while !keeps(&world) && more < 336 {
            world.advance_day();
            more += 1;
        }
        println!(
            "--kept: {} días más (para una captura: --dias {})",
            more,
            options.years * 336 + options.days + more
        );
    }
    let town = options
        .person
        .and_then(|id| world.try_person(id))
        .map_or(options.town, |person| person.town)
        .min(world.town_count() - 1);
    let plan = town_day(&world, town);
    // What a plan costs: the game makes one a day for each town under the eye.
    let started = std::time::Instant::now();
    let rounds = 20;
    for _ in 0..rounds {
        std::hint::black_box(town_day(&world, town));
    }
    let each = started.elapsed().as_secs_f64() * 1_000.0 / f64::from(rounds);
    let calendar = world.calendar();
    let town_name = TOWN_NAMES.get(town).copied().unwrap_or("pueblo");
    println!(
        "{town_name}, día {} del mes {} del año {} · {} vecinos",
        calendar.day_of_month + 1,
        calendar.month + 1,
        calendar.year + 1,
        plan.people.len()
    );

    let campaign = world.campaign().expect("a campaign");
    let report = campaign.food_report(town).unwrap_or_default();
    println!(
        "Raciones (décimas): pedidas {}, repartidas {}, pesca {} (servida {}), cosecha {}; era {}",
        report.demand,
        report.distributed,
        report.fish_caught,
        report.fish_served,
        report.harvest,
        campaign.era_index() + 1
    );
    let mut weeks = BTreeMap::<&str, usize>::new();
    for id in world.residents(town) {
        if let Some(life) = campaign.life(id) {
            *weeks.entry(life.activity.name()).or_default() += 1;
        }
    }
    println!("Semanas: {weeks:?}");

    println!("\nAbierto hoy");
    for open in &plan.openings {
        println!(
            "  {:<28} {:<14} {:>5}-{}",
            open.place.told(&world),
            name(&world, open.keeper),
            clock(open.from),
            clock(open.until)
        );
    }
    println!("\nCerrado hoy");
    for closed in &plan.closed {
        let keeper = closed
            .keeper
            .map_or_else(|| "nadie".to_owned(), |id| name(&world, id));
        println!(
            "  {:<28} {}",
            closed.place.told(&world),
            closed.why.told(&keeper)
        );
    }

    println!("\nDe mano en mano ({})", plan.handovers.len());
    let mut shown = BTreeMap::<_, usize>::new();
    for (at, handover) in plan.handovers.iter().enumerate() {
        let count = shown.entry((handover.good, handover.place)).or_default();
        *count += 1;
        if *count > 4 {
            continue;
        }
        let amount = handover
            .amount
            .map_or_else(String::new, |n| format!(" ({n})"));
        let source = handover
            .source
            .map_or_else(String::new, |s| format!("  ← nº {s}"));
        println!(
            "  nº {at:<3} {:>5}  {}{amount}: {} → {} en {}{source}",
            clock(handover.minute),
            handover.good.name(),
            name(&world, handover.from),
            name(&world, handover.to),
            handover.place.told(&world)
        );
    }
    for ((good, place), count) in shown.iter().filter(|(_, &count)| count > 4) {
        println!(
            "  … {} de {} en {} en total",
            count,
            good.name(),
            place.told(&world)
        );
    }

    let mut doing = BTreeMap::<Doing, [usize; 6]>::new();
    for (_, stops) in &plan.people {
        for (slot, hour) in [3u16, 7, 10, 13, 17, 21].into_iter().enumerate() {
            let minute = hour * 60;
            if let Some(stop) = stops.iter().find(|s| s.from <= minute && minute < s.until) {
                doing.entry(stop.doing).or_default()[slot] += 1;
            }
        }
    }
    println!("\nQué hace la gente      3:00  7:00 10:00 13:00 17:00 21:00");
    for (what, counts) in &doing {
        let cells: Vec<String> = counts.iter().map(|n| format!("{n:>5}")).collect();
        println!("  {:<20} {}", what.name(), cells.join(" "));
    }

    println!("\nPlanear este día: {each:.2} ms");
    let found = faults(&world, &plan, &Paces);
    println!("\nFaltas del plan: {}", found.len());
    for fault in found.iter().take(10) {
        println!("  {fault}");
    }

    if options.trace {
        let longest = (0..plan.handovers.len()).max_by_key(|&at| plan.trace(at).len());
        if let Some(at) = longest {
            println!("\nSeguir la cosa (nº {at}), de la mesa al origen");
            for step in plan.trace(at) {
                println!(
                    "  {:>5}  {}: {} → {} en {}",
                    clock(step.minute),
                    step.good.name(),
                    name(&world, step.from),
                    name(&world, step.to),
                    step.place.told(&world)
                );
            }
        }
    }
    if options.busiest {
        let busiest = plan
            .people
            .iter()
            .max_by_key(|(_, stops)| stops.iter().filter(|stop| stop.with.is_some()).count())
            .map(|(id, _)| *id);
        if let Some(id) = busiest {
            print_person(&world, &plan, id);
        }
    }
    if let Some(id) = options.person {
        print_person(&world, &plan, id);
    }
    if options.everyone {
        for (id, _) in &plan.people {
            print_person(&world, &plan, *id);
        }
    }
    ExitCode::SUCCESS
}
