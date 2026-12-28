//! Whom people hold answerable, and what that makes them feel.
use super::*;

#[test]
fn the_same_blow_lands_differently() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 3);
    let (first, second) = (people[0], people[1]);
    let (devout, wary) = (housemate(&world, first), housemate(&world, second));
    seat(&mut world, 0, people[2]);
    make(&mut world, devout, Disposition::Devotion, 220);
    make(&mut world, devout, Disposition::Doubt, 40);
    make(&mut world, wary, Disposition::Trust, 20);
    make(&mut world, wary, Disposition::Devotion, 40);
    let flood = tell(&mut world, EventKind::Flood, 0, &[]);
    campaign(&mut world).psyche.seen = flood + 1;
    let deaths =
        [first, second].map(|dead| dies(&mut world, dead, DeathCause::Accident, Some(flood)));
    let judgements = [
        judged(&world, deaths[0], devout).unwrap(),
        judged(&world, deaths[1], wary).unwrap(),
    ];
    assert_eq!(judgements[0].blame, Blame::God);
    assert_eq!(judgements[0].feeling, Feeling::Grief);
    assert_eq!(judgements[1].blame, Blame::Ruler);
    assert_eq!(judgements[1].feeling, Feeling::Anger);
    assert_eq!(judgements[0].amount, judgements[1].amount);
    day_ends(&mut world);
    assert_eq!(feels(&world, devout, Feeling::Grief), 160);
    assert!(is(&world, devout, Disposition::Devotion) > 220);
    assert_eq!(feels(&world, wary, Feeling::Grief), 0);
    assert!(feels(&world, wary, Feeling::Anger) >= 160);
    assert_eq!(is(&world, wary, Disposition::Devotion), 40);
}

#[test]
fn god_is_accepted_by_the_devout_and_held_at_fault_by_the_doubting() {
    for (doubt, feeling, devotion_after, doubt_after) in [
        // Accepting moves nothing at once, and doubting 3; the memory of 160, at thirty, 4 more of
        // devotion, or 6 of doubt and 4 less of devotion.
        (200, Feeling::Grief, 204, 200),
        (201, Feeling::Anger, 196, 210),
    ] {
        let mut world = island(1_100);
        let dead = neighbours(&world, 0, 1)[0];
        let widow = housemate(&world, dead);
        aged(&mut world, widow, 30);
        make(&mut world, widow, Disposition::Devotion, 200);
        make(&mut world, widow, Disposition::Doubt, doubt);
        dies(&mut world, dead, DeathCause::OldAge, None);
        day_ends(&mut world);
        assert_eq!(feels(&world, widow, feeling), 160);
        assert_eq!(is(&world, widow, Disposition::Devotion), devotion_after);
        assert_eq!(is(&world, widow, Disposition::Doubt), doubt_after);
    }
}

/// The data sets the step of acceptance to nothing; the rule still follows what the data says.
#[test]
fn faith_moves_at_once_by_what_the_data_says() {
    let mut tuning = rules::rules().appraisal.clone();
    assert_eq!(tuning.god_accepted, 0);
    (tuning.god_accepted, tuning.god_doubted) = (2, 3);
    let world = island(1_100);
    for (doubt, thanks, after) in [
        (200, false, [202, 200]),
        (201, false, [200, 204]),
        (201, true, [202, 201]),
        (255, false, [200, 255]),
    ] {
        let mut mind = mind(&world, 0).clone();
        mind.character[Disposition::Devotion as usize] = 200;
        mind.character[Disposition::Doubt as usize] = doubt;
        mind.touch_faith(thanks, &tuning);
        let faith = [Disposition::Devotion, Disposition::Doubt];
        assert_eq!(faith.map(|side| mind.character[side as usize]), after);
    }
}

#[test]
fn a_death_by_hunger_can_be_laid_at_the_rulers_door() {
    for ruled in [true, false] {
        let mut world = island(1_100);
        let people = neighbours(&world, 0, 2);
        let (dead, ruler) = (people[0], people[1]);
        let widow = housemate(&world, dead);
        if ruled {
            seat(&mut world, 0, ruler);
        }
        make(&mut world, widow, Disposition::Trust, 20);
        let hunger = tell(&mut world, EventKind::Hunger, 0, &[dead]);
        let death = dies(&mut world, dead, DeathCause::Hunger, Some(hunger));
        let judgement = judged(&world, death, widow).unwrap();
        if ruled {
            assert_eq!(judgement.blame, Blame::Ruler);
            assert_eq!(judgement.feeling, Feeling::Anger);
        } else {
            assert_ne!(judgement.blame, Blame::Ruler, "nobody rules here");
        }
    }
}

/// A ruler does not blame the ruler, and a dead one is not blamed until the seat is filled.
#[test]
fn a_ruler_is_blamed_only_by_others_and_only_alive() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (ruler, payer) = (people[0], people[1]);
    seat(&mut world, 0, ruler);
    let levy = tell(&mut world, EventKind::Levy, 0, &[]);
    assert_eq!(judged(&world, levy, payer).unwrap().blame, Blame::Ruler);
    assert_eq!(judged(&world, levy, ruler).unwrap().blame, Blame::Nobody);
    dies(&mut world, ruler, DeathCause::OldAge, None);
    assert_eq!(judged(&world, levy, payer).unwrap().blame, Blame::Nobody);
}

/// The kind is looked for up to four causes back, and no further.
#[test]
fn a_cause_is_looked_for_four_steps_back() {
    for (steps, found) in [(4, true), (5, false)] {
        let mut world = island(1_100);
        let dead = neighbours(&world, 0, 1)[0];
        let widow = housemate(&world, dead);
        make(&mut world, widow, Disposition::Belonging, 0);
        let mut cause = tell(&mut world, EventKind::War, 0, &[]);
        for _ in 1..steps {
            cause = campaign(&mut world).event_add(
                EventKind::Weather,
                Some(0),
                &[],
                Some(cause),
                String::new(),
            );
        }
        let death = dies(&mut world, dead, DeathCause::Accident, Some(cause));
        let blame = judged(&world, death, widow).unwrap().blame;
        assert_eq!(blame == Blame::Group, found, "{steps} steps: {blame:?}");
    }
}

#[test]
fn a_thief_is_guilty_and_the_robbed_do_not_know_who_it_was() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 3);
    let [thief, victim, stranger] = people[..] else {
        unreachable!()
    };
    let crime = tell(&mut world, EventKind::Crime, 0, &[thief, victim]);
    let of = |world: &World, person| judged(world, crime, person).unwrap();
    assert_eq!(of(&world, thief).feeling, Feeling::Guilt);
    assert_eq!(of(&world, thief).amount, 50);
    assert_eq!(of(&world, victim).feeling, Feeling::Anger);
    assert_eq!(of(&world, victim).amount, 110);
    for robbed in [victim, housemate(&world, victim)] {
        make(&mut world, robbed, Disposition::Pride, 255);
        let judgement = judged(&world, crime, robbed).unwrap();
        assert_eq!(judgement.feeling, Feeling::Anger);
        assert_eq!(judgement.blame, Blame::Nobody, "the seat is empty");
    }
    assert_eq!(of(&world, stranger).feeling, Feeling::Fear);
    assert_eq!(of(&world, stranger).blame, Blame::Nobody);
}

/// The accused is the last named: with whom suspects them in the first tale, alone in town talk.
#[test]
fn a_rumor_turns_the_accused_on_the_accuser() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (accuser, accused) = (people[0], people[1]);
    make(&mut world, accused, Disposition::Pride, 200);
    let tale = tell(&mut world, EventKind::Rumor, 0, &[accuser, accused]);
    let talk = campaign(&mut world).event_add(
        EventKind::Rumor,
        Some(0),
        &[accused],
        Some(tale),
        String::new(),
    );
    for event in [tale, talk] {
        let judgement = judged(&world, event, accused).unwrap();
        assert_eq!(judgement.blame, Blame::Person(accuser));
        assert_eq!((judgement.feeling, judgement.amount), (Feeling::Anger, 80));
    }
}

/// Whoever thinks a disgrace their own doing is ashamed; whoever lays it on another is angry.
#[test]
fn a_disgrace_is_shame_until_someone_else_is_blamed() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (thief, owner) = (people[0], people[1]);
    let sentence = tell(&mut world, EventKind::Justice, 0, &[thief, owner]);
    campaign(&mut world).psyche_tone(sentence, -1);
    for (pride, feeling, blame) in [
        (0, Feeling::Shame, Blame::Myself),
        (200, Feeling::Anger, Blame::Person(owner)),
    ] {
        make(&mut world, thief, Disposition::Pride, pride);
        let judgement = judged(&world, sentence, thief).unwrap();
        assert_eq!((judgement.feeling, judgement.blame), (feeling, blame));
        assert_eq!(judgement.amount, 130);
    }
}

/// A theft nobody saw names no one. The victim's anger finds a name in their own suspicion, right
/// or wrong, or in the one the guards punished.
#[test]
fn the_robbed_name_only_whom_they_suspect_or_saw_punished() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 3);
    let [thief, victim, innocent] = people[..] else {
        unreachable!()
    };
    make(&mut world, victim, Disposition::Pride, 255);
    let crime = tell(&mut world, EventKind::Crime, 0, &[thief, victim]);
    let judgements = world.campaign().unwrap().appraise(&world, crime);
    assert!(judgements
        .iter()
        .all(|judgement| !matches!(judgement.blame, Blame::Person(_))));
    let told = |world: &mut World, kind, actors: &[usize]| {
        campaign(world).event_add(kind, Some(0), actors, Some(crime), String::new())
    };
    let suspicion = told(&mut world, EventKind::Rumor, &[victim, innocent]);
    let sentence = told(&mut world, EventKind::Justice, &[thief, victim]);
    campaign(&mut world).psyche_tone(sentence, -1);
    for (event, named) in [(suspicion, innocent), (sentence, thief)] {
        let judgement = judged(&world, event, victim).unwrap();
        assert_eq!(judgement.blame, Blame::Person(named));
        assert_eq!((judgement.feeling, judgement.amount), (Feeling::Anger, 40));
    }
}

/// Faith answers to what befalls a person and their own, not to the news of the town.
#[test]
fn a_town_wide_disaster_does_not_move_a_bystanders_faith() {
    for (devotion, feeling) in [(220, Feeling::Fear), (150, Feeling::Anger)] {
        let mut world = island(1_100);
        let people = neighbours(&world, 0, 3);
        let [dead, bystander, friend] = people[..] else {
            unreachable!()
        };
        let widow = housemate(&world, dead);
        for person in [bystander, friend, widow] {
            make(&mut world, person, Disposition::Devotion, devotion);
            make(&mut world, person, Disposition::Doubt, 200);
        }
        campaign(&mut world).lives[friend].opinions = vec![(dead, 60)];
        let flood = tell(&mut world, EventKind::Flood, 0, &[]);
        campaign(&mut world).psyche_tone(flood, -1);
        assert_eq!(judged(&world, flood, bystander).unwrap().blame, Blame::God);
        dies(&mut world, dead, DeathCause::Accident, Some(flood));
        day_ends(&mut world);
        assert!(feels(&world, bystander, feeling) >= 60);
        let faith = |person| {
            [Disposition::Devotion, Disposition::Doubt].map(|side| is(&world, person, side))
        };
        assert_eq!(faith(bystander), [devotion, 200]);
        assert_eq!(faith(friend), [devotion, 200]);
        assert_ne!(faith(widow), [devotion, 200], "it was their own");
    }
}
