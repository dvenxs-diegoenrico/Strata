//! What work under a boss weighs beside the rest of a life, and what the page says of it.
use super::super::rules::{rules, Candidate};
use super::view::name;
use super::work::{mill, Mill, HARD};
use super::*;

/// Never as heavy as an illness, nor, from somebody dear, as a plea that a partner turns down.
#[test]
fn work_never_weighs_as_illness_or_a_partners_betrayal() {
    let weight = |kind: EventKind, tone: i8, role: Role| {
        let mut all = rules().appraisals.iter();
        let entry = all.find(|entry| entry.kind == kind && entry.tone == tone);
        let blow = entry?.reach[role as usize].as_ref()?.blow.as_ref()?;
        let dear = if blow.betrays {
            let worse = &rules().appraisal.betrayal;
            worse.feel * worse.weigh
        } else {
            10_000
        };
        let plain = u32::from(blow.amount) * blow.weigh / 100;
        assert!(kind != EventKind::Work || (blow.for_life.is_none() && !blow.apart));
        assert!(!blow.blame.contains(&Candidate::Ruler) || kind != EventKind::Work);
        Some((plain, plain * dear / 10_000))
    };
    let illness = weight(EventKind::Illness, 0, Role::Subject).unwrap().0;
    let betrayal = weight(EventKind::Choice, -1, Role::Subject).unwrap().1;
    let mut rows = 0;
    for tone in -5..=6 {
        for role in Role::ALL {
            let Some((plain, dear)) = weight(EventKind::Work, tone, role) else {
                continue;
            };
            rows += 1;
            let good = tone > 0;
            assert!(good && plain <= 60 || plain < illness, "{tone} {role:?}");
            assert!(dear < betrayal, "{tone} {role:?}");
        }
    }
    assert_eq!(rows, 14);
}

/// To each what it was to them, and the same once they are dead.
#[test]
fn the_page_says_to_each_what_their_part_was() {
    let nervous = |greed: u8| {
        let mut mill = mill(greed);
        for life in &mut campaign(&mut mill.world).lives {
            life.traits[4] = 250;
        }
        mill
    };
    let read = |mill: &mut Mill, person: usize, feeling: Feeling, words: &str| {
        let alive = mill.about(person, feeling);
        assert!(alive.ends_with(words), "{alive}");
        dies(&mut mill.world, person, DeathCause::OldAge, None);
        assert_eq!(mill.said(person, feeling), alive);
    };
    let mut cut = nervous(HARD);
    let (boss, worker) = (cut.boss, cut.worker);
    cut.cut();
    let mate = housemate(&cut.world, worker);
    let home = format!("por el despido de {}", name(&cut.world, worker));
    read(&mut cut, mate, Feeling::Fear, &home);
    read(&mut cut, worker, Feeling::Fear, "por el despido");
    read(
        &mut cut,
        boss,
        Feeling::Guilt,
        "por haber despedido a alguien",
    );
    let mut left = nervous(HARD);
    let (boss, worker) = (left.boss, left.worker);
    campaign(&mut left.world).lives[worker].opinions = vec![(boss, -40)];
    make(&mut left.world, boss, Disposition::Pride, 60);
    left.month();
    let glad = format!(
        "por haber dejado de trabajar para {}",
        name(&left.world, boss)
    );
    read(&mut left, worker, Feeling::Hope, &glad);
    read(
        &mut left,
        boss,
        Feeling::Shame,
        "por una renuncia en su taller",
    );
    let mut taught = nervous(50);
    let told = taught.month();
    let learner = *taught.world.campaign().unwrap().events[told]
        .actors
        .last()
        .unwrap();
    let boss = taught.boss;
    let home = a_mate(&taught.world, learner, boss);
    let mut learnt = taught.clone();
    aged(&mut learnt.world, learner, 18);
    learnt.month();
    let done = "por haber terminado el aprendizaje";
    read(&mut learnt, learner, Feeling::Joy, done);
    read(
        &mut learnt,
        boss,
        Feeling::Joy,
        "por haber enseñado el oficio",
    );
    for mate in home {
        let said = format!("por el aprendizaje de {}", name(&taught.world, learner));
        read(&mut taught, mate, Feeling::Joy, &said);
    }
    read(
        &mut taught,
        learner,
        Feeling::Hope,
        "por haber entrado de aprendiz",
    );
}

fn a_mate(world: &World, person: usize, but: usize) -> Vec<usize> {
    let campaign = world.campaign().unwrap();
    let home = &campaign.homes[campaign.lives[person].household].members;
    let mates = home.iter().copied();
    mates
        .filter(|&id| id != person && id != but)
        .take(1)
        .collect()
}
