//! `strata-report --choices --live N`: the same lives lived under five simple plans.
use std::process::Command;
use strata_sim::campaign::{CampaignOptions, MomentKind, Stakes};
use strata_sim::lives::{self, rates, Plan};

fn options() -> CampaignOptions {
    CampaignOptions {
        choices: true,
        ..CampaignOptions::GAME
    }
}

#[test]
fn every_plan_lives_the_same_lives_from_sixteen() {
    let told = lives::measure(3, 2, 4, options());
    assert_eq!(told.len(), 2 * Plan::ALL.len());
    for lives in told.chunks(Plan::ALL.len()) {
        let who = lives[0].person;
        assert!(lives.iter().map(|life| life.plan).eq(Plan::ALL));
        assert!(lives.iter().all(|life| life.person == who));
        for life in lives {
            assert!(
                (16..=20).contains(&life.last.age) && !life.birthdays.is_empty(),
                "{life:?}"
            );
            let planned = life.planned_weeks > 0;
            assert!(
                planned != (life.plan == Plan::Character) || life.died,
                "{life:?}"
            );
        }
    }
}

#[test]
fn the_same_line_twice_gives_the_same_bytes() {
    let run = || {
        let out = Command::new(env!("CARGO_BIN_EXE_strata-report"))
            .args([
                "--juego",
                "--choices",
                "--live",
                "2",
                "--years",
                "3",
                "--seed",
                "4",
            ])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };
    let first = run();
    assert_eq!(first, run());
    for plan in Plan::ALL {
        assert!(first.contains(plan.name()), "{first}");
    }
}

#[test]
fn every_moment_is_told_by_its_kind() {
    let options = CampaignOptions {
        surprises: true,
        promotions: true,
        temper: false,
        provision: false,
        goods: false,
        hands: false,
        posts: false,
        era_steps: false,
        ..options()
    };
    let lived = lives::measure(6, 3, 25, options);
    let mut came = [0; MomentKind::ALL.len()];
    for life in &lived {
        for day in life.birthdays.iter().chain([&life.last]) {
            assert_eq!(day.kinds.iter().sum::<u32>(), day.moments, "{life:?}");
        }
        for (came, kind) in came.iter_mut().zip(life.last.kinds) {
            *came += kind;
        }
    }
    let new = &came[MomentKind::Accusation as usize..];
    assert!(new.iter().sum::<u32>() > 0, "{came:?}");
    let table = lives::table(&lived);
    let head = table
        .lines()
        .find(|line| line.starts_with("Momentos por vida"));
    for kind in ["tentación", "acusación", "gravamen", "vecino", "alzamiento"] {
        assert!(head.unwrap().contains(kind), "{table}");
    }
    assert!(
        table.contains("Momentos al año hasta los 60: mediana "),
        "{table}"
    );
}

/// The columns there were before the kinds stay as they were.
#[test]
fn the_table_keeps_its_columns() {
    let table = lives::table(&lives::measure(3, 1, 2, options()));
    let head: Vec<&str> = table.lines().nth(1).unwrap().split_whitespace().collect();
    let first = head.iter().position(|&word| word == "edad").unwrap();
    assert_eq!(
        head[first..].join(" "),
        "edad monedas rango habilidad hijos amistades ánimo % momentos sem. perdidas"
    );
}

#[test]
fn lives_need_the_layer() {
    let out = Command::new(env!("CARGO_BIN_EXE_strata-report"))
        .args(["--juego", "--live", "2"])
        .output()
        .unwrap();
    assert!(!out.status.success());
}

/// `--islands M`: how often a life is asked, in numbers that add up.
#[test]
fn what_a_life_is_asked_is_counted_by_year_and_kind() {
    let options = CampaignOptions {
        surprises: true,
        promotions: true,
        // The island was found before these joined the game.
        temper: false,
        provision: false,
        goods: false,
        hands: false,
        posts: false,
        era_steps: false,
        ..options()
    };
    let island = rates::island(6, 3, 12, options);
    assert_eq!(island, rates::island(6, 3, 12, options));
    assert_eq!(
        island.lives.len(),
        3,
        "nobody comes of age in year 41 of twelve"
    );
    let kinds = MomentKind::ALL.len();
    let mut asked = 0;
    for life in &island.lives {
        assert!(life.years.len() < 12);
        let count = |kind: MomentKind| -> u32 {
            let years = life.years.iter();
            years.map(|year| year[kind as usize]).sum()
        };
        // Every suspicion, levy and plea of those years brings its coins.
        for kind in [MomentKind::Accusation, MomentKind::Levy, MomentKind::Plea] {
            let told = life.stakes.iter().filter(|(about, _)| *about == kind);
            assert_eq!(told.count() as u32, count(kind), "{kind:?}");
        }
        assert!(life.stakes.iter().all(|(_, stakes)| stakes.bread > 0));
        asked += MomentKind::ALL.map(count).iter().sum::<u32>();
    }
    assert!(asked > 0);
    // Residents answer in the island where nobody is followed.
    let pleas = island.residents[MomentKind::Plea as usize];
    assert!(pleas.iter().sum::<u32>() > 0);
    let table = rates::table(&[island]);
    assert!(
        table.contains("mediana") && table.lines().count() > kinds,
        "{table}"
    );
}

#[test]
fn islands_measured_side_by_side_give_the_same_bytes() {
    let run = |extra: &[&str]| {
        let mut args = vec!["--juego", "--choices", "--surprises", "--years", "2"];
        args.extend(extra);
        let out = Command::new(env!("CARGO_BIN_EXE_strata-report"))
            .args(args)
            .output()
            .unwrap();
        (out.status.success(), out.stdout)
    };
    let line = ["--live", "1", "--islands", "3"];
    let first = run(&line);
    assert!(first.0);
    assert_eq!(first, run(&line));
    assert!(!run(&["--islands", "3"]).0, "it needs --live");
    assert!(!run(&["--live", "1", "--islands", "0"]).0);
}

/// The first trade of option `childhood` has no column of its own: it comes once in every life.
#[test]
fn a_first_trade_is_no_surprise_and_stops_no_count() {
    let options = CampaignOptions {
        childhood: true,
        surprises: true,
        // Short years on an island of the game before these joined it.
        temper: false,
        provision: false,
        goods: false,
        hands: false,
        posts: false,
        era_steps: false,
        ..options()
    };
    let island = rates::island(6, 6, 4, options);
    assert!(island.lives.iter().any(|life| !life.years.is_empty()));
}

/// Two islands by hand: a table whose every number can be worked out on paper.
#[test]
fn the_table_of_rates_adds_up() {
    const KINDS: usize = MomentKind::ALL.len();
    let year = |of: &[(MomentKind, u32)]| {
        let mut year = [0; KINDS];
        for &(kind, count) in of {
            year[kind as usize] = count;
        }
        year
    };
    use MomentKind::{Levy, Plea, Temptation};
    // Six whole years with 0, 0, 0, 1, 2 and 5 moments; another life has two years with none.
    let long = rates::Asked {
        person: 1,
        from: 0,
        years: vec![
            year(&[]),
            year(&[(Plea, 2)]),
            year(&[]),
            year(&[(Temptation, 1)]),
            year(&[(Plea, 1), (Levy, 1), (Temptation, 3)]),
            year(&[]),
        ],
        stakes: [(Levy, 50), (Plea, 100), (Plea, 200), (Plea, 400)]
            .map(|(kind, coins)| {
                let (means, bread) = (1_000, 80);
                (
                    kind,
                    Stakes {
                        coins,
                        means,
                        bread,
                    },
                )
            })
            .to_vec(),
    };
    let short = rates::Asked {
        years: vec![year(&[]); 2],
        ..rates::Asked::default()
    };
    let mut residents = [[0; 4]; MomentKind::COUNT];
    residents[Plea as usize] = [1, 2, 5, 0];
    let islands = [
        rates::Island {
            lives: vec![long],
            residents,
        },
        rates::Island {
            lives: vec![short],
            residents: [[0; 4]; MomentKind::COUNT],
        },
    ];
    let table = rates::table(&islands);
    // Spaces only line the columns up.
    let lines: Vec<String> = table
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect();
    for wanted in [
        "2 islas · 2 vidas · 8 años enteros de 16 a 60",
        // 0 0 0 0 0 1 2 5
        "Al año, todas: mediana 0, cuartiles 0 y 1, media 1,00, la que más 5 · ninguna 62,5 %, una 12,5 %, dos 12,5 %, más 12,5 %",
        // 0 0 0 0 0 0 2 2
        "Al año, las cinco nuevas: mediana 0, cuartiles 0 y 0, media 0,50, la que más 2 · ninguna 75,0 %, una 0,0 %, dos 25,0 %, más 0,0 %",
        "Por vida (1 de 5 años o más): mediana 1,33 al año, cuartiles 1,33 y 1,33; llegan a una al año 100,0 %",
        "tentación 4 50,0 % 2,00 0,50 50,0 %",
        "gravamen 1 12,5 % 0,50 0,13 50,0 %",
        "vecino 3 37,5 % 1,50 0,38 50,0 %",
        "boda 0 0,0 % 0,00 0,00 0,0 %",
        "gravamen 1 50 · 0,62 d · 50 ‰ 50 · 0,62 d · 50 ‰ 50 · 0,62 d · 50 ‰ 50 · 0,62 d · 50 ‰ 50 · 0,62 d · 50 ‰",
        "vecino 3 100 · 1,25 d · 100 ‰ 100 · 1,25 d · 100 ‰ 200 · 2,50 d · 200 ‰ 200 · 2,50 d · 200 ‰ 200 · 2,50 d · 200 ‰",
        "Vecinos, vecino: 4 por isla · da 12,5 %, presta 25,0 %, se niega 62,5 %",
    ] {
        assert!(lines.iter().any(|line| line == wanted), "{wanted}\n{table}");
    }
}
