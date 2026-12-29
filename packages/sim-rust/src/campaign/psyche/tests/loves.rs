//! Loves: the one a person shares a home and a life with, their first child, and a friend made in a
//! hard time.
use super::memory::weights;
use super::*;

/// A couple who share a home, and another of the house.
fn couple(world: &mut World) -> [usize; 3] {
    let first = neighbours(world, 0, 1)[0];
    let home = world.campaign().unwrap().lives[first].household;
    let members = world.campaign().unwrap().homes[home].members.clone();
    let [one, other, third] = [members[0], members[1], members[2]];
    world.people[one].partner = Some(other);
    world.people[other].partner = Some(one);
    for person in [one, other, third] {
        aged(world, person, 30);
    }
    [one, other, third]
}

fn career(world: &mut World, person: usize, tone: i8) {
    let event = tell(world, EventKind::Career, 0, &[person]);
    campaign(world).psyche_tone(event, tone);
}

/// Grief is as great for both on the day; the one who shared a life with the dead carries it more
/// heavily, and apart from any other death.
#[test]
fn a_partners_death_is_remembered_apart_from_any_other() {
    let mut world = island(1_100);
    let [dead, widow, mate] = couple(&mut world);
    dies(&mut world, dead, DeathCause::OldAge, None);
    day_ends(&mut world);
    assert_eq!(feels(&world, mate, Feeling::Grief), 160);
    assert_eq!(feels(&world, widow, Feeling::Grief), 160);
    assert!(weights(&world, widow)[0] > weights(&world, mate)[0]);
    dies(&mut world, mate, DeathCause::OldAge, None);
    day_ends(&mut world);
    assert_eq!(mind(&world, widow).memories.len(), 2);
}

/// Whoever is no longer under the same roof is still family, and no more than that.
#[test]
fn a_partner_is_whoever_shares_the_home() {
    let mut world = island(1_100);
    let [dead, _, _] = couple(&mut world);
    let far = neighbours(&world, 0, 2)[1];
    world.people[dead].partner = Some(far);
    dies(&mut world, dead, DeathCause::OldAge, None);
    day_ends(&mut world);
    assert_eq!(feels(&world, far, Feeling::Grief), 120);
}

#[test]
fn a_partners_rise_and_disgrace_are_felt_more_than_a_housemates() {
    for (tone, feeling) in [(1, Feeling::Joy), (-1, Feeling::Shame)] {
        let mut world = island(1_100);
        let [one, partner, mate] = couple(&mut world);
        for person in [partner, mate] {
            make(&mut world, person, Disposition::SelfEsteem, 0);
            make(&mut world, person, Disposition::Pride, 0);
        }
        career(&mut world, one, tone);
        day_ends(&mut world);
        let [close, near] = [partner, mate].map(|person| feels(&world, person, feeling));
        assert!(close > near && near > 0, "{feeling:?}: {close} {near}");
    }
}

/// A wedding is no more joyful than it was, and stays for life in most; in the coldest it fades.
#[test]
fn a_wedding_stays_for_life_when_heavy_enough() {
    for (nerves, for_life) in [(50, true), (15, false)] {
        let mut world = island(1_100);
        let people = neighbours(&world, 0, 2);
        for &person in &people {
            aged(&mut world, person, 30);
            campaign(&mut world).lives[person].traits[4] = nerves;
        }
        tell(&mut world, EventKind::Marriage, 0, &people);
        day_ends(&mut world);
        if nerves == 50 {
            assert_eq!(feels(&world, people[0], Feeling::Joy), 110);
        }
        let memory = &mind(&world, people[0]).memories[0];
        assert!(memory.weight > feels(&world, people[0], Feeling::Joy));
        assert_eq!(memory.formative, for_life);
        // Nor does it weigh so on those who only lived with them.
        let mate = housemate(&world, people[0]);
        aged(&mut world, mate, 30);
        assert!(mind(&world, mate).memories.iter().all(|m| !m.formative));
    }
}

/// The first child is its own memory, for both parents; the second is a birth like the rest.
#[test]
fn the_first_child_is_remembered_apart() {
    let mut world = island(1_100);
    let [mother, father, first] = couple(&mut world);
    let second = neighbours(&world, 0, 2)[1];
    for parent in [mother, father] {
        campaign(&mut world).lives[parent].children = vec![first, second];
    }
    campaign(&mut world).lives[first].born_day = 0;
    campaign(&mut world).lives[second].born_day = 0;
    for child in [first, second] {
        tell(&mut world, EventKind::Birth, 0, &[mother, father, child]);
        day_ends(&mut world);
    }
    for parent in [mother, father] {
        let memories = &mind(&world, parent).memories;
        assert_eq!(memories.len(), 2, "{memories:?}");
        assert!(memories[0].weight > memories[1].weight);
        assert!(memories[0].formative);
    }
}

/// One's own wedding, child or rise is not what a relative's renews: it is told apart.
#[test]
fn what_is_ones_own_is_remembered_apart_from_the_familys() {
    let mut world = island(1_100);
    let [one, _, mate] = couple(&mut world);
    let far = neighbours(&world, 0, 2)[1];
    for people in [[one, far], [mate, far]] {
        tell(&mut world, EventKind::Marriage, 0, &people);
        day_ends(&mut world);
    }
    let memories = &mind(&world, one).memories;
    assert!(memories
        .iter()
        .all(|memory| memory.latest.event == memory.event));
    assert!(memories[0].formative);
}

#[test]
fn a_friend_made_in_a_hard_time_is_worth_more() {
    let made = |hard: fn(&mut World, usize)| {
        let mut world = island(1_100);
        let people = neighbours(&world, 0, 2);
        aged(&mut world, people[0], 30);
        hard(&mut world, people[0]);
        let bond = tell(&mut world, EventKind::Bond, 0, &people);
        campaign(&mut world).psyche_tone(bond, 1);
        day_ends(&mut world);
        let kept = &mind(&world, people[0]).memories;
        (feels(&world, people[0], Feeling::Joy), kept[0].weight)
    };
    let easy = made(|_, _| {});
    assert_eq!(easy.0, 40);
    let hungry = made(|world, person| campaign(world).lives[person].hunger = 40);
    let ill = made(|world, person| {
        campaign(world).lives[person].condition = Some(Condition::Fever);
    });
    let bereaved = made(|world, person| {
        campaign(world).psyche.minds[person].feelings[Feeling::Grief as usize] = 150;
    });
    for hard in [hungry, ill, bereaved] {
        assert!(hard.0 > easy.0 && hard.1 > easy.1, "{hard:?} {easy:?}");
    }
}

/// What losing a partner did to someone names the partner, and not whoever else of the home died.
#[test]
fn a_change_names_the_partner_who_died() {
    let mut world = island(1_100);
    let [dead, widow, mate] = couple(&mut world);
    dies(&mut world, mate, DeathCause::OldAge, None);
    let loss = dies(&mut world, dead, DeathCause::OldAge, None);
    day_ends(&mut world);
    // Both hardened them, and only one took from their discipline.
    assert!(is(&world, widow, Disposition::Discipline) < 128);
    make(&mut world, widow, Disposition::Discipline, 80);
    let page = world.campaign().unwrap().mind_view(&world, widow).unwrap();
    let change = (Disposition::Discipline, -48, Some(loss));
    assert_eq!(page.changes[0], change);
}

/// How much of the belonging and the empathy of someone is left by what `tell`s of it, from 128.
fn warmed(world: &World, person: usize) -> [i32; 2] {
    [Disposition::Belonging, Disposition::Empathy]
        .map(|side| i32::from(is(world, person, side)) - 128)
}

/// Those who have a child, or marry, are bent by it no less than they were before these loves
/// weighed more: 10 of belonging and 13 of empathy for a mother, 9 of belonging for a spouse. Their
/// other children and the children and weddings of others are a joy, and bend nobody.
#[test]
fn a_first_child_and_a_wedding_bend_those_they_happen_to() {
    let mut world = island(1_100);
    let [mother, father, mate] = couple(&mut world);
    let children = neighbours(&world, 0, 4);
    let birth = |world: &mut World, child: usize| {
        for parent in [mother, father] {
            campaign(world).lives[parent].children.push(child);
        }
        tell(world, EventKind::Birth, 0, &[mother, father, child]);
        day_ends(world);
        campaign(world).day += 1;
    };
    birth(&mut world, children[2]);
    let first = warmed(&world, mother);
    assert!(first[0] >= 10 && first[1] >= 13, "{first:?}");
    assert!(warmed(&world, father)[1] >= 13);
    assert_eq!(warmed(&world, mate), [0, 0]);
    birth(&mut world, children[3]);
    assert_eq!(warmed(&world, mother), first);

    let mut world = island(1_100);
    let [one, other, mate] = couple(&mut world);
    let wedding = |world: &mut World, of: [usize; 2]| {
        tell(world, EventKind::Marriage, 0, &of);
        day_ends(world);
        campaign(world).day += 1;
    };
    // A wedding at home first takes nothing from their own.
    wedding(&mut world, [mate, children[2]]);
    assert_eq!(warmed(&world, one), [0, 0]);
    wedding(&mut world, [one, other]);
    assert!(warmed(&world, one)[0] >= 9, "{:?}", warmed(&world, one));
}
