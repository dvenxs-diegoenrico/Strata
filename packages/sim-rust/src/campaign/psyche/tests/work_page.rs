//! What work under a boss weighs beside the rest of a life, what is left of it when somebody dies the
//! same day, and what the page says of it.
use super::super::rules::{rules, Candidate};
use super::super::ties::Tie;
use super::view::name;
use super::work::{mill, Mill, HARD, KIND};
use super::*;

/// Never as heavy as an illness, with one exception that is meant: betrayals weigh the most, so a place
/// taken by a boss who was dear weighs more, and still less than a plea that a partner turns down.
#[test]
fn work_weighs_less_than_illness_except_as_a_betrayal_and_never_as_a_partners() {
    let weight = |kind: EventKind, tone: i8, role: Role| {
        let mut all = rules().appraisals.iter();
        let entry = all.find(|entry| entry.kind == kind && entry.tone == tone);
        let blow = entry?.reach[role as usize].as_ref()?.blow.as_ref()?;
        let plain = u32::from(blow.amount) * blow.weigh / 100;
        let worse = &rules().appraisal.betrayal;
        let dear = plain * worse.feel * worse.weigh / 10_000;
        assert!(kind != EventKind::Work || (blow.for_life.is_none() && !blow.apart));
        assert!(!blow.blame.contains(&Candidate::Ruler) || kind != EventKind::Work);
        Some((plain, blow.betrays.then_some(dear)))
    };
    let illness = weight(EventKind::Illness, 0, Role::Subject).unwrap().0;
    let partner = weight(EventKind::Choice, -1, Role::Subject).unwrap().1;
    let (mut rows, mut betrayals) = (0, vec![]);
    for tone in -5..=6 {
        for role in Role::ALL {
            let Some((plain, dear)) = weight(EventKind::Work, tone, role) else {
                continue;
            };
            rows += 1;
            let good = tone > 0;
            assert!(good && plain <= 60 || plain < illness, "{tone} {role:?}");
            if let Some(dear) = dear {
                assert!(illness < dear && Some(dear) < partner, "{tone} {role:?}");
                betrayals.push((tone, role as usize));
            }
        }
    }
    assert_eq!(rows, 17);
    let subject = Role::Subject as usize;
    assert_eq!(betrayals, [(-2, subject), (-1, subject)]);
}

/// The same place lost to a stranger is no betrayal.
#[test]
fn a_dear_boss_betrays_and_a_stranger_does_not() {
    let after = |opinion: i8, brothers: bool| {
        let mut mill = mill(HARD);
        let (boss, worker) = (mill.boss, mill.worker);
        campaign(&mut mill.world).lives[worker].opinions = vec![(boss, opinion)];
        if brothers {
            let mother = mill.world.people.len() - 1;
            for id in [boss, worker] {
                mill.world.people[id].parents = Some([mother, mother]);
            }
        }
        mill.ill(None);
        let memory = mind(&mill.world, worker).memories[0].clone();
        (feels(&mill.world, worker, Feeling::Anger), memory.dear)
    };
    assert_eq!(after(0, false), (42, None));
    assert_eq!(after(70, false), (73, Some(Tie::Friend)));
    assert_eq!(after(0, true), (73, Some(Tie::Sibling)));
}

/// The heaviest that work can do: a friend gives their place away while they mourn.
#[test]
fn a_dear_boss_weighs_the_most_while_they_mourn() {
    let mut mill = mill(HARD);
    let (boss, worker) = (mill.boss, mill.worker);
    campaign(&mut mill.world).lives[worker].opinions = vec![(boss, 70)];
    let told = mill.mourning();
    let memories = &mind(&mill.world, worker).memories;
    let memory = memories.iter().find(|memory| memory.event == told).unwrap();
    assert_eq!((memory.weight, memory.dear), (119, Some(Tie::Friend)));
}

/// What went before with a boss is another matter: it does not make a wrong forgettable.
#[test]
fn having_left_or_been_kept_does_not_dull_being_replaced() {
    for kept in [false, true] {
        let mut mill = mill([HARD, KIND][usize::from(kept)]);
        let (boss, worker) = (mill.boss, mill.worker);
        if kept {
            mill.ill(None);
            let life = &mut campaign(&mut mill.world).lives[boss];
            (life.values[0], life.values[6], life.traits[3]) = (HARD, 100 - HARD, 100 - HARD);
        } else {
            campaign(&mut mill.world).lives[worker].opinions = vec![(boss, -40)];
            mill.month();
            campaign(&mut mill.world).test_also_works(0, worker);
        }
        let told = mill.ill(None);
        assert_eq!(feels(&mill.world, worker, Feeling::Anger), 42, "{kept}");
        let mut memories = mind(&mill.world, worker).memories.iter();
        assert!(memories.any(|memory| memory.event == told), "{kept}");
    }
}

/// The living is lost at home too, as when a bad month sends somebody back.
#[test]
fn a_place_lost_ill_or_in_mourning_worries_the_home() {
    for (mourning, words) in [(false, "durante su enfermedad"), (true, "en pleno duelo")] {
        let mut mill = mill(HARD);
        let worker = mill.worker;
        for life in &mut campaign(&mut mill.world).lives {
            life.traits[4] = 250;
        }
        let mate = a_mate(&mill.world, worker, worker)[0];
        if mourning {
            mill.mourning();
        } else {
            mill.ill(None);
        }
        let said = format!(
            "por el puesto que perdió {} {words}",
            name(&mill.world, worker)
        );
        assert_eq!(mill.about(mate, Feeling::Fear), said);
        dies(&mut mill.world, mate, DeathCause::OldAge, None);
        assert_eq!(mill.said(mate, Feeling::Fear), said);
        // Whoever loses it is angry, and not afraid as well.
        assert_eq!(feels(&mill.world, worker, Feeling::Fear), 0);
    }
}

/// The home is grateful for what was done for one of theirs.
#[test]
fn a_place_kept_is_thanked_at_home() {
    let mut mill = mill(KIND);
    let (boss, worker) = (mill.boss, mill.worker);
    for life in &mut campaign(&mut mill.world).lives {
        life.traits[4] = 250;
    }
    let mate = housemate(&mill.world, worker);
    mill.ill(None);
    let [boss, worker] = [boss, worker].map(|id| name(&mill.world, id));
    let said = format!("hacia {boss}, por haberle guardado el puesto a {worker}");
    assert_eq!(mill.about(mate, Feeling::Gratitude), said);
    dies(&mut mill.world, mate, DeathCause::OldAge, None);
    assert_eq!(mill.said(mate, Feeling::Gratitude), said);
}

/// Whoever is dead by the evening feels nothing of that day; to the living it is the death and the lost
/// place, one and the other.
#[test]
fn a_death_on_the_same_day_leaves_the_rest_as_it_was() {
    for boss_dies in [true, false] {
        let plain = mill(HARD);
        let (boss, worker) = (plain.boss, plain.worker);
        let mate = housemate(&plain.world, worker);
        let dead = [worker, boss][usize::from(boss_dies)];
        let mut alone = plain.clone();
        dies(&mut alone.world, dead, DeathCause::OldAge, None);
        day_ends(&mut alone.world);
        let mut mill = plain;
        campaign(&mut mill.world).lives[worker].condition = Some(Condition::Fever);
        let told = mill.lives(None, |campaign, world| {
            campaign.test_long_away(world, worker);
            campaign.die(world, dead, DeathCause::OldAge, None);
        });
        let more = |person: usize, feeling: Feeling| {
            feels(&mill.world, person, feeling) - feels(&alone.world, person, feeling)
        };
        assert_eq!(mill.heart(dead), [], "{boss_dies}");
        assert_eq!(more(mate, Feeling::Fear), 20, "{boss_dies}");
        assert_eq!(more(mate, Feeling::Grief), 0, "{boss_dies}");
        if boss_dies {
            assert_eq!(more(worker, Feeling::Anger), 42);
            let mut memories = mind(&mill.world, worker).memories.iter();
            let memory = memories.find(|memory| memory.event == told).unwrap();
            assert_eq!(memory.blame, Blame::Person(boss));
            assert_eq!(mill.thinks(worker, boss), -25);
        } else {
            assert_eq!(mill.heart(boss), alone.heart(boss));
        }
    }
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
        "por una renuncia en el taller",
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
