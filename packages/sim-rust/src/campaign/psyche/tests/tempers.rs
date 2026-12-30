//! A love does not do the same to everybody: how it bends each of them by what they were born with.
use super::loves::couple;
use super::*;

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
