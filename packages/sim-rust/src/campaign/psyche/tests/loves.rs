//! Loves: the one a person shares a home and a life with, their first child, and a friend made in a
//! hard time.
use super::memory::weights;
use super::*;

/// A couple who share a home, and another of the house.
pub(super) fn couple(world: &mut World) -> [usize; 3] {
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

/// Someone's temper at birth, which says how a love bends them.
pub(super) fn born(world: &mut World, person: usize, temper: &[(Disposition, u8)]) {
    for &(side, level) in temper {
        campaign(world).psyche.minds[person].born[side as usize] = level;
    }
}

/// How far each disposition of someone who stood at 128 has gone.
pub(super) fn bent(world: &World, person: usize) -> impl Fn(Disposition) -> i32 {
    let now = mind(world, person).character;
    move |side| i32::from(now[side as usize]) - 128
}

/// All of it, whichever way it went.
fn size(world: &World, person: usize) -> i32 {
    let bent = bent(world, person);
    Disposition::ALL
        .into_iter()
        .map(|side| bent(side).abs())
        .sum()
}

pub(super) fn is_born(world: &mut World, mother: usize, father: usize, child: usize) {
    for parent in [mother, father] {
        campaign(world).lives[parent].children.push(child);
    }
    tell(world, EventKind::Birth, 0, &[mother, father, child]);
    day_ends(world);
    campaign(world).day += 1;
}

pub(super) fn wed(world: &mut World, couple: [usize; 2]) {
    tell(world, EventKind::Marriage, 0, &couple);
    day_ends(world);
    campaign(world).day += 1;
}

/// What the first child does to a mother of that temper.
fn first_child(temper: &[(Disposition, u8)]) -> (World, usize) {
    let mut world = island(1_100);
    let [mother, father, _] = couple(&mut world);
    born(&mut world, mother, temper);
    let child = neighbours(&world, 0, 3)[2];
    is_born(&mut world, mother, father, child);
    (world, mother)
}

/// The calm open up and the anxious fear for them: neither is moved less than anyone was when a
/// first child did the same to all (16 of belonging and 21 of empathy).
#[test]
fn a_first_child_opens_the_calm_and_frightens_the_anxious() {
    use Disposition::{Belonging, Courage, Empathy, Resilience};
    let (world, calm) = first_child(&[(Resilience, 150)]);
    let opened = bent(&world, calm);
    assert!(opened(Empathy) >= 21 && opened(Belonging) >= 16);
    assert_eq!(opened(Courage), 0);
    let (world, anxious) = first_child(&[(Resilience, 100)]);
    let afraid = bent(&world, anxious);
    assert!(afraid(Courage) <= -10, "{}", afraid(Courage));
    assert!(size(&world, anxious) >= 37, "{}", size(&world, anxious));
    // The father too, whatever he is like: 31, as before.
    let father = world.people[anxious].partner.unwrap();
    assert!(size(&world, father) >= 31, "{}", size(&world, father));
}

/// The ambitious find order for the child or lose the ambition, by which weighs more in them; the
/// proud, humility.
#[test]
fn a_first_child_changes_what_the_ambitious_and_the_proud_were_after() {
    use Disposition::{Ambition, Belonging, Discipline, Pride};
    let (world, plain) = first_child(&[]);
    let plain = bent(&world, plain);
    assert_eq!([Ambition, Discipline, Pride].map(plain), [0; 3]);
    let (world, driven) = first_child(&[(Ambition, 170), (Belonging, 120)]);
    let driven = bent(&world, driven);
    assert!(driven(Discipline) >= 10 && driven(Ambition) == 0);
    let (world, homely) = first_child(&[(Ambition, 170), (Belonging, 180)]);
    let homely = bent(&world, homely);
    assert!(homely(Ambition) <= -10 && homely(Discipline) == 0);
    let (world, proud) = first_child(&[(Pride, 170)]);
    assert!(bent(&world, proud)(Pride) <= -10);
}

/// Some of it, for each of those that follow, renewed or not the memory they join.
#[test]
fn every_child_after_the_first_bends_too_and_less() {
    use Disposition::Resilience;
    for nerves in [150, 100] {
        let mut world = island(1_100);
        let [mother, father, _] = couple(&mut world);
        born(&mut world, mother, &[(Resilience, nerves)]);
        let mut sizes = vec![0];
        for child in neighbours(&world, 0, 6)[2..].to_vec() {
            is_born(&mut world, mother, father, child);
            sizes.push(size(&world, mother));
        }
        let more: Vec<i32> = sizes.windows(2).map(|pair| pair[1] - pair[0]).collect();
        assert!(
            more[1..].iter().all(|&by| by > 0 && by < more[0]),
            "{more:?}"
        );
    }
}

/// Most come out trusting and belonging; the wary and those who go their own way hold back at
/// first; and it is the unsure who think the better of themselves for being chosen. Nobody is moved
/// less than all were when it did the same to everyone (41 in all).
#[test]
fn a_wedding_does_not_do_the_same_to_everybody() {
    use Disposition::{Belonging, SelfEsteem, Trust};
    let after = |temper: &[(Disposition, u8)]| {
        let mut world = island(1_100);
        let [one, other, mate] = couple(&mut world);
        // A wedding at home first takes nothing from their own.
        let far = neighbours(&world, 0, 3)[2];
        wed(&mut world, [mate, far]);
        for side in Disposition::ALL {
            make(&mut world, one, side, 128);
        }
        born(&mut world, one, temper);
        wed(&mut world, [one, other]);
        let size = size(&world, one);
        assert!(size >= 41, "{temper:?}: {size}");
        [Trust, Belonging, SelfEsteem].map(bent(&world, one))
    };
    let [trust, belonging, esteem] = after(&[(SelfEsteem, 150)]);
    assert!(trust >= 16 && belonging >= 12 && esteem == 0);
    let [trust, _, esteem] = after(&[(SelfEsteem, 100)]);
    assert!(trust >= 16 && esteem >= 13);
    let [_, belonging, _] = after(&[(Trust, 90)]);
    assert!(belonging < 0, "the wary: {belonging}");
    let [_, belonging, esteem] = after(&[(Belonging, 90)]);
    assert!(
        belonging < 0 && esteem < 0,
        "their own way: {belonging} {esteem}"
    );
    // However the three come together.
    for temper in 0..8 {
        let level = |bit: u8| if temper >> bit & 1 == 0 { 90 } else { 150 };
        after(&[
            (Trust, level(0)),
            (Belonging, level(1)),
            (SelfEsteem, level(2)),
        ]);
    }
}

/// What a birth does to someone of that age and temper who lives there.
fn at_home(
    event: EventKind,
    years: i32,
    temper: &[(Disposition, u8)],
    single: bool,
) -> (World, usize) {
    let mut world = island(1_100);
    let [one, other, mate] = couple(&mut world);
    let far = neighbours(&world, 0, 4)[3];
    aged(&mut world, mate, years);
    world.people[mate].partner = (!single).then_some(far);
    world.people[far].partner = (!single).then_some(mate);
    born(&mut world, mate, temper);
    match event {
        EventKind::Birth => is_born(&mut world, one, other, far),
        _ => wed(&mut world, [one, other]),
    }
    (world, mate)
}

/// Those at home are moved no less than when a birth did the same to all of them (16), and not all
/// the same way: a child protects the newborn or envies it, and an old one softens.
#[test]
fn a_birth_at_home_bends_each_of_them_their_own_way() {
    use Disposition::{Belonging, Discipline, Empathy};
    let (mut most, mut least) = (0, 0);
    for (years, side) in [(8, Empathy), (30, Belonging), (60, Belonging)] {
        for level in [150, 100] {
            let (world, mate) = at_home(EventKind::Birth, years, &[(side, level)], true);
            // A blow stays in a man of sixty half as much, and in a child twice.
            let asked = 16 * super::super::character::plasticity(years as u32) as i32 / 78;
            assert!(
                size(&world, mate) >= asked,
                "{years} {level}: {}",
                size(&world, mate)
            );
            let moved = bent(&world, mate)(side);
            most = most.max(moved);
            least = least.min(moved);
            if years == 60 {
                assert!(bent(&world, mate)(Empathy) > 0 && bent(&world, mate)(Discipline) < 0);
            } else {
                assert_eq!(moved > 0, level == 150, "{years} {level}: {moved}");
            }
        }
    }
    assert!(most >= 10 && least <= -10);
}

/// So with a wedding, and whoever stays single under that roof feels it more than the rest.
#[test]
fn a_wedding_at_home_brings_them_closer_or_leaves_them_out() {
    use Disposition::Belonging;
    for (level, closer) in [(150, true), (100, false)] {
        let temper = [(Belonging, level)];
        let [single, paired] = [true, false].map(|single| {
            let (world, mate) = at_home(EventKind::Marriage, 30, &temper, single);
            assert_eq!(bent(&world, mate)(Belonging) > 0, closer);
            size(&world, mate)
        });
        assert!(paired >= 3 && single > paired, "{single} {paired}");
    }
}

/// A friend made in a hard time leaves something in them; in an easy one, only the friend.
#[test]
fn a_friend_made_in_a_hard_time_changes_who_they_are() {
    use Disposition::{Courage, Pride, Trust};
    let after = |hunger: u8, temper: &[(Disposition, u8)]| {
        let mut world = island(1_100);
        let people = neighbours(&world, 0, 2);
        aged(&mut world, people[0], 30);
        born(&mut world, people[0], temper);
        campaign(&mut world).lives[people[0]].hunger = hunger;
        let bond = tell(&mut world, EventKind::Bond, 0, &people);
        campaign(&mut world).psyche_tone(bond, 1);
        day_ends(&mut world);
        [Trust, Courage, Pride].map(bent(&world, people[0]))
    };
    assert_eq!(after(0, &[]), [0; 3]);
    let [trust, ..] = after(40, &[(Trust, 100)]);
    assert!(trust > 0, "the wary learn to trust");
    let [_, courage, _] = after(40, &[(Trust, 150)]);
    assert!(courage > 0);
    let [.., pride] = after(40, &[(Pride, 170)]);
    assert!(pride < 0, "they needed somebody");
}

/// Somebody who comes when things are bad changes whom they comfort, each in their way.
#[test]
fn being_comforted_changes_who_they_are() {
    use Disposition::{Belonging, Pride, Trust};
    let after = |tone: i8, temper: &[(Disposition, u8)]| {
        let mut world = island(1_100);
        let people = neighbours(&world, 0, 2);
        aged(&mut world, people[1], 30);
        born(&mut world, people[1], temper);
        let talk = tell(&mut world, EventKind::Talk, 0, &people);
        campaign(&mut world).psyche_tone(talk, tone);
        day_ends(&mut world);
        // Whoever comforts is not the one it changes.
        assert_eq!(Disposition::ALL.map(bent(&world, people[0])), [0; 12]);
        [Trust, Belonging, Pride].map(bent(&world, people[1]))
    };
    let [warm, wary, proud] = [
        &[(Belonging, 170)][..],
        &[(Belonging, 80), (Trust, 80)],
        &[(Pride, 180)],
    ]
    .map(|temper| after(1, temper));
    assert!(warm[1] >= 5, "they come closer: {warm:?}");
    // They trust, and would rather not have needed it.
    assert!(wary[0] > 0 && wary[1] <= -5, "{wary:?}");
    assert!(proud[2] <= -5, "they needed somebody: {proud:?}");
    // Whoever is put off gets none of it.
    assert!(after(-1, &[(Belonging, 170)])[1] <= 0);
}

/// A partner's rise is theirs too, or stings; a partner's disgrace brings them closer, or not.
#[test]
fn what_becomes_of_a_partner_bends_by_temper() {
    use Disposition::{Ambition, Belonging, SelfEsteem};
    let after = |tone: i8, temper: &[(Disposition, u8)]| {
        let mut world = island(1_100);
        let [one, other, _] = couple(&mut world);
        born(&mut world, other, temper);
        let event = tell(&mut world, EventKind::Career, 0, &[one]);
        campaign(&mut world).psyche_tone(event, tone);
        day_ends(&mut world);
        [Ambition, Belonging, SelfEsteem].map(bent(&world, other))
    };
    let [ambition, _, esteem] = after(1, &[(Ambition, 160)]);
    assert!(ambition > 0 && esteem < 0);
    let [ambition, belonging, _] = after(1, &[(Ambition, 100)]);
    assert!(ambition == 0 && belonging > 0);
    let [_, closer, _] = after(-1, &[(Belonging, 160)]);
    let [_, apart, _] = after(-1, &[(Belonging, 100)]);
    assert!(closer > 0 && apart < 0, "{closer} {apart}");
}

/// The page names the love behind a change, by the temper they were born with and whether they were
/// alone then, whatever they have become since.
#[test]
fn a_change_a_love_made_names_it() {
    use Disposition::{Belonging, Courage, Resilience};
    let (mut world, anxious) = first_child(&[(Resilience, 100)]);
    make(&mut world, anxious, Courage, 80);
    make(&mut world, anxious, Resilience, 200);
    let page = world
        .campaign()
        .unwrap()
        .mind_view(&world, anxious)
        .unwrap();
    let birth = mind(&world, anxious).memories[0].event;
    assert!(
        page.changes.contains(&(Courage, -48, Some(birth))),
        "{:?}",
        page.changes
    );

    let (mut world, single) = at_home(EventKind::Marriage, 30, &[(Belonging, 100)], true);
    let wedding = mind(&world, single).memories[0].event;
    // They marry later, and it is still what left them out.
    let partner = neighbours(&world, 0, 4)[3];
    world.people[single].partner = Some(partner);
    make(&mut world, single, Belonging, 40);
    let page = world.campaign().unwrap().mind_view(&world, single).unwrap();
    assert!(page
        .changes
        .iter()
        .any(|&(side, _, event)| side == Belonging && event == Some(wedding)));
}
