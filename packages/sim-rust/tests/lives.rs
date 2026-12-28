//! `strata-report --choices --live N`: the same lives lived under five simple plans.
use std::process::Command;
use strata_sim::campaign::{CampaignOptions, MomentKind};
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
        goods: false,
        hands: false,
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
