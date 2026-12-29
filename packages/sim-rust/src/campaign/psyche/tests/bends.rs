//! What a memory does to the character of whoever forms it.
use super::*;

/// Someone of thirty, whose character keeps 78 % of a blow.
fn adult(world: &mut World) -> usize {
    let person = neighbours(world, 0, 1)[0];
    aged(world, person, 30);
    person
}

fn falls(world: &mut World, person: usize) {
    let fall = tell(world, EventKind::Career, 0, &[person]);
    campaign(world).psyche_tone(fall, -1);
    day_ends(world);
}

/// What has changed in someone who started at 128 in everything.
fn moved(world: &World, person: usize) -> Vec<(Disposition, i32)> {
    Disposition::ALL
        .into_iter()
        .map(|disposition| (disposition, i32::from(is(world, person, disposition)) - 128))
        .filter(|&(_, moved)| moved != 0)
        .collect()
}

#[test]
fn the_same_shame_breaks_one_and_drives_another() {
    let after = |pride| {
        let mut world = island(1_100);
        let person = adult(&mut world);
        make(&mut world, person, Disposition::Pride, pride);
        falls(&mut world, person);
        assert_eq!(feels(&world, person, Feeling::Shame), 120);
        [Disposition::SelfEsteem, Disposition::Ambition].map(|side| is(&world, person, side))
    };
    // Shame of 120 at 78 %: 7 of self-esteem and 11 of ambition, or half of each and 19 more ambition.
    assert_eq!(after(90), [121, 117]);
    assert_eq!(after(159), [121, 117]);
    assert_eq!(after(160), [124, 141]);
    assert_eq!(after(200), [124, 141]);
}

#[test]
fn a_hungry_child_changes_more_than_a_hungry_adult() {
    let after = |years| {
        let mut world = island(1_100);
        let person = neighbours(&world, 0, 1)[0];
        aged(&mut world, person, years);
        // Laid at nobody's door.
        make(&mut world, person, Disposition::Resilience, 255);
        tell(&mut world, EventKind::Hunger, 0, &[person]);
        day_ends(&mut world);
        [
            Disposition::Trust,
            Disposition::Discipline,
            Disposition::Courage,
        ]
        .map(|side| is(&world, person, side))
    };
    // 90 of fear: at eight the character keeps 150 %, at thirty 78 %.
    assert_eq!(after(8), [123, 147, 117]);
    assert_eq!(after(30), [128, 128, 122]);
}

#[test]
fn whom_they_blame_decides_what_changes() {
    // A death laid at nobody's door hardens.
    let mut world = island(1_100);
    let dead = neighbours(&world, 0, 1)[0];
    let widow = housemate(&world, dead);
    aged(&mut world, widow, 30);
    dies(&mut world, dead, DeathCause::OldAge, None);
    day_ends(&mut world);
    assert_eq!(moved(&world, widow), [(Disposition::Resilience, 20)]);
    // Hunger laid at the ruler's costs trust.
    let mut world = island(1_100);
    let person = adult(&mut world);
    let ruler = neighbours(&world, 0, 2)[1];
    seat(&mut world, 0, ruler);
    make(&mut world, person, Disposition::Trust, 100);
    tell(&mut world, EventKind::Hunger, 0, &[person]);
    day_ends(&mut world);
    // From 100, and 4 less of trust, 5 of belonging; indignation is no fear.
    assert_eq!(
        moved(&world, person),
        [
            (Disposition::Trust, -32),
            (Disposition::Courage, 4),
            (Disposition::Belonging, -6)
        ]
    );
}

/// Everyone the rows for a kind of event tell apart: each temper on both sides of the levels they
/// ask about, with or without a partner, in good times and bad, young and old.
fn everyone(kind: EventKind) -> Vec<([u8; 12], Then, u32)> {
    let mut levels: BTreeMap<usize, Vec<u8>> = BTreeMap::new();
    let rows = &super::super::rules::rules().bends.rows;
    for row in rows.iter().filter(|row| row.kind == Some(kind)) {
        for &(side, [from, to]) in &row.temper {
            let known = levels.entry(side as usize).or_default();
            known.extend([from, from.saturating_sub(1), to, to.saturating_add(1)]);
        }
        for side in row.leans.into_iter().flatten() {
            levels.entry(side as usize).or_default().extend([0, 255]);
        }
    }
    let mut tempers = vec![[128; 12]];
    for (side, mut known) in levels {
        known.sort_unstable();
        known.dedup();
        tempers = (tempers.iter())
            .flat_map(|born| {
                known.iter().map(move |&level| {
                    let mut born = *born;
                    born[side] = level;
                    born
                })
            })
            .collect();
    }
    let stood = [(false, false), (false, true), (true, false), (true, true)];
    let mut all = Vec::new();
    for born in tempers {
        for (alone, hard) in stood {
            all.extend([18, 50].map(|age| (born, Then { alone, hard }, age)));
        }
    }
    all
}

/// No single memory remakes an adult: of all that can be made of an event, whoever is blamed and
/// whatever they are like, a memory of 100 moves nothing by more than 25.
#[test]
fn no_memory_remakes_an_adult() {
    use super::super::character::{plasticity, pulls, Lesson};
    use super::super::reach::Role;
    use super::super::rules::{rules, Candidate};
    let mut most = (0, String::new());
    for entry in &rules().appraisals {
        for (role, effect) in Role::ALL.into_iter().zip(&entry.reach) {
            let Some(blow) = effect.as_ref().and_then(|effect| effect.blow.as_ref()) else {
                continue;
            };
            let named = entry.if_cause.iter().flat_map(|(_, of)| of);
            let blames = blow.blame.iter().chain(named).map(|who| match who {
                Candidate::Myself => Blame::Myself,
                Candidate::Person => Blame::Person(0),
                Candidate::Group => Blame::Group,
                Candidate::Ruler => Blame::Ruler,
                Candidate::God => Blame::God,
                Candidate::Nobody => Blame::Nobody,
            });
            for blame in blames.chain([Blame::Nobody]) {
                // As it is, or as `judge` turns it.
                for feeling in [blow.feel, Feeling::Guilt, Feeling::Anger] {
                    let turned = match blame {
                        Blame::Nobody => false,
                        Blame::Myself => feeling == Feeling::Guilt,
                        _ => feeling == Feeling::Anger,
                    };
                    if feeling != blow.feel && (entry.thanks || !turned) {
                        continue;
                    }
                    let kind = entry.kind;
                    for (born, then, age) in &everyone(kind) {
                        for (proud, times) in [(false, 1), (true, 1), (false, 3), (true, 3)] {
                            let moved = pulls(&Lesson {
                                first: true,
                                kind,
                                feeling,
                                blame,
                                role,
                                proud,
                                betrayed: blow.betrays,
                                times,
                                age: *age,
                                born: *born,
                                then: *then,
                                again: false,
                            });
                            for (side, pull) in Disposition::ALL.into_iter().zip(moved) {
                                let moved = pull.abs() * i64::from(plasticity(*age)) / 100;
                                if moved > most.0 {
                                    let told = format!(
                                        "{kind:?} {role:?} {feeling:?} {blame:?} {side:?} {born:?}"
                                    );
                                    most = (moved, told);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    // Hundredths of a point.
    assert!(most.0 <= 2_500, "{most:?}");
}

/// Whoever is unsure and is chosen thinks the better of themselves: with a rise of their own, what
/// gives back the self-esteem that hunger and falls take. The sure had no need of it.
#[test]
fn a_wedding_makes_the_unsure_surer_of_themselves() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    for (&person, level) in people.iter().zip([100, 150]) {
        aged(&mut world, person, 30);
        campaign(&mut world).psyche.minds[person].born[Disposition::SelfEsteem as usize] = level;
    }
    tell(&mut world, EventKind::Marriage, 0, &people);
    day_ends(&mut world);
    let more = |person| i32::from(is(&world, person, Disposition::SelfEsteem)) - 128;
    assert!(more(people[0]) >= 13);
    assert_eq!(more(people[1]), 0);
}

/// The third of a kind is survived, and gives back the courage the first two took: no more.
#[test]
fn coming_through_a_third_gives_back_the_courage_the_others_took() {
    let mut world = island(1_100);
    let person = adult(&mut world);
    campaign(&mut world).lives[person].traits[4] = 100;
    let mut courage = Vec::new();
    for _ in 0..3 {
        // Each time long after the last one: nothing of it is left.
        campaign(&mut world).psyche.minds[person].memories.clear();
        tell(&mut world, EventKind::Hunger, 0, &[person]);
        day_ends(&mut world);
        courage.push(is(&world, person, Disposition::Courage));
    }
    // From 128.
    assert_eq!(courage, [120, 113, 128]);
}

#[test]
fn a_marked_change_is_told_once_on_each_side() {
    for (female, down, up) in [
        (true, "más insegura", "más segura de sí"),
        (false, "más inseguro", "más seguro de sí"),
    ] {
        let mut world = island(1_100);
        let person = adult(&mut world);
        world.people[person].female = female;
        // Their own doing, for better or worse.
        make(&mut world, person, Disposition::Resilience, 0);
        campaign(&mut world).psyche.minds[person].born[Disposition::Resilience as usize] = 0;
        let told = |world: &World| -> Vec<(Option<usize>, String)> {
            let campaign = world.campaign().unwrap();
            let told = campaign.events().filter(|e| e.kind == EventKind::Feeling);
            told.map(|event| {
                assert_eq!(event.actors, [person]);
                assert_eq!(event.town, Some(0));
                (event.cause, event.text.clone())
            })
            .collect()
        };
        let again = |world: &mut World, level: u8, tone: i8| {
            make(world, person, Disposition::SelfEsteem, level);
            // A fall and a rise move these too, and three falls would be told of them.
            make(world, person, Disposition::Ambition, 128);
            make(world, person, Disposition::Discipline, 128);
            campaign(world).psyche.minds[person].memories.clear();
            campaign(world).psyche.minds[person].habits = Default::default();
            let event = tell(world, EventKind::Career, 0, &[person]);
            campaign(world).psyche_tone(event, tone);
            day_ends(world);
            event
        };
        again(&mut world, 128, -1);
        assert!(told(&world).is_empty(), "seven are not forty");
        let fall = again(&mut world, 90, -1);
        let rise = again(&mut world, 166, 1);
        again(&mut world, 90, -1);
        let name = world.people[person].name(person);
        let expected = [(fall, down), (rise, up)]
            .map(|(event, word)| (Some(event), format!("{name} se ha vuelto {word}.")));
        assert_eq!(told(&world), expected);
        let campaign = world.campaign().unwrap();
        assert_eq!(campaign.psyche.seen, campaign.events.len());
        assert!(campaign.lives[person].history.len() > 2);
    }
}

/// Judging a day and beginning a week, with all they move, take no roll from any stream.
#[test]
fn a_day_of_judgements_rolls_no_dice() {
    let mut world = island(1_100);
    for _ in 0..30 {
        world.advance_day();
    }
    let people = neighbours(&world, 0, 3);
    tell(&mut world, EventKind::Hunger, 0, &people[..1]);
    dies(&mut world, people[1], DeathCause::Hunger, None);
    let before = world.rng.export_states();
    assert!(!before.is_empty());
    day_ends(&mut world);
    assert!(!mind(&world, people[0]).memories.is_empty());
    super::stress::carry(&mut world, people[0], 1_000);
    super::stress::week(&mut world, people[0]);
    assert!(mind(&world, people[0]).crisis.is_some());
    assert_eq!(world.rng.export_states(), before);
}

/// What one did oneself sharpens honour; the hunger of one's home, however guilty of it one feels,
/// does not.
#[test]
fn only_doing_wrong_sharpens_honour() {
    for (kind, by) in [(EventKind::Hunger, 0), (EventKind::Crime, 9)] {
        let mut world = island(1_100);
        let person = adult(&mut world);
        let other = neighbours(&world, 0, 2)[1];
        make(&mut world, person, Disposition::SelfEsteem, 0);
        tell(&mut world, kind, 0, &[person, other]);
        day_ends(&mut world);
        assert!(feels(&world, person, Feeling::Guilt) >= 50, "{kind:?}");
        let honour = i32::from(is(&world, person, Disposition::Honour));
        assert_eq!(honour - 128, by, "{kind:?}");
    }
}

/// A rise forms whoever earns it. Those at home are glad and no other; a rival is glad of a fall,
/// and learns no order from it.
#[test]
fn a_rise_forms_only_whoever_rises() {
    let after = |tone: i8, who: usize| {
        let mut world = island(1_100);
        let risen = adult(&mut world);
        let (mate, rival) = (housemate(&world, risen), neighbours(&world, 0, 2)[1]);
        campaign(&mut world).lives[rival].opinions = vec![(risen, -60)];
        for person in [mate, rival] {
            aged(&mut world, person, 30);
            campaign(&mut world).lives[person].traits[4] = 100;
        }
        for person in [risen, mate] {
            make(&mut world, person, Disposition::Resilience, 0);
        }
        let event = tell(&mut world, EventKind::Career, 0, &[risen]);
        campaign(&mut world).psyche_tone(event, tone);
        day_ends(&mut world);
        let person = [risen, mate, rival][who];
        assert!(!mind(&world, person).memories.is_empty());
        use Disposition::{Ambition, Discipline, Pride, SelfEsteem};
        [Discipline, Ambition, SelfEsteem, Pride]
            .map(|side| i32::from(is(&world, person, side)) - 128)
    };
    assert_eq!(after(1, 0), [24, 24, 18, 9]);
    assert_eq!(after(1, 1), [0; 4]);
    assert_eq!(after(-1, 2), [0; 4]);
}
