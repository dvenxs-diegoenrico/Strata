//! What the page of whoever was robbed says, and never gives away.
use super::stress::feel;
use super::view::{name, remembers, view};
use super::*;

/// The chronicle knows who the thief was; whoever was robbed does not.
#[test]
fn the_robbed_do_not_remember_a_name_they_never_learned() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (thief, owner) = (people[0], people[1]);
    let text = format!("{} se llevó 9 monedas.", name(&world, thief));
    let campaign_ = campaign(&mut world);
    let crime = campaign_.event_add(EventKind::Crime, Some(0), &[thief, owner], None, text);
    remembers(&mut world, owner, crime, Feeling::Anger, Blame::Nobody);
    remembers(&mut world, thief, crime, Feeling::Guilt, Blame::Myself);
    let said = |person| view(&world, person).memories[0].text.clone();
    assert_eq!(said(owner), "Un robo en casa de los suyos");
    assert_eq!(
        said(thief),
        format!("{} se llevó 9 monedas", name(&world, thief))
    );
}

/// Nor does the page lead them to the event that names the thief: not by what they remember, nor by
/// what they feel, nor by how it changed them. The words stay. Whoever did it may look it up.
#[test]
fn no_event_of_a_page_names_a_thief_to_the_robbed() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 3);
    let (thief, owner, kin) = (people[0], people[1], people[2]);
    for person in [thief, owner, kin] {
        aged(&mut world, person, 30);
    }
    world.people[kin].parents = Some([owner, owner]);
    let text = format!("{} se llevó 9 monedas.", name(&world, thief));
    let campaign_ = campaign(&mut world);
    let crime = campaign_.event_add(EventKind::Crime, Some(0), &[thief, owner], None, text);
    for (person, feeling, blame, side) in [
        (owner, Feeling::Anger, Blame::Ruler, Disposition::Trust),
        (kin, Feeling::Anger, Blame::Ruler, Disposition::Trust),
        (thief, Feeling::Guilt, Blame::Myself, Disposition::Pride),
    ] {
        remembers(&mut world, person, crime, feeling, blame);
        feel(&mut world, person, feeling, 100);
        make(&mut world, person, side, 90);
        let known = (person == thief).then_some(crime);
        let page = view(&world, person);
        assert_eq!(page.memories[0].event, known, "remembered");
        assert_eq!(page.feelings[0].event, known, "felt");
        assert!(!page.feelings[0].about.is_empty());
        assert_eq!(page.changes, [(side, -38, known)], "changed");
        let said = world.campaign().unwrap().mind_lines(&world, person);
        let said = said.unwrap().join("\n");
        let robbery = "desde «Un robo en casa de los suyos» (año 1).";
        assert_eq!(said.contains(robbery), person != thief, "{said}");
        assert_eq!(said.contains(&name(&world, thief)), person == thief);
    }
}

/// The guards name a thief they catch, to everyone; and what took nothing is not told as a robbery.
#[test]
fn a_foiled_theft_is_told_as_it_was() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 3);
    let (thief, owner, kin) = (people[0], people[1], people[2]);
    for person in people {
        aged(&mut world, person, 30);
    }
    world.people[kin].parents = Some([owner, owner]);
    let text = format!("{} intentó llevarse 9 monedas", name(&world, thief));
    let campaign_ = campaign(&mut world);
    let actors = [thief, owner];
    let crime = campaign_.event_add(EventKind::Crime, Some(0), &actors, None, format!("{text}."));
    campaign_.event_add(
        EventKind::Justice,
        Some(0),
        &actors,
        Some(crime),
        "Una multa.".into(),
    );
    for (person, feeling, blame, about) in [
        (
            owner,
            Feeling::Anger,
            Blame::Nobody,
            "por un intento de robo".to_owned(),
        ),
        (
            kin,
            Feeling::Anger,
            Blame::Nobody,
            "por un intento de robo".to_owned(),
        ),
        (
            thief,
            Feeling::Guilt,
            Blame::Myself,
            format!("por haber intentado robar a {}", name(&world, owner)),
        ),
    ] {
        remembers(&mut world, person, crime, feeling, blame);
        feel(&mut world, person, feeling, 100);
        let page = view(&world, person);
        assert_eq!(page.memories[0].text, text);
        assert_eq!(page.memories[0].event, Some(crime));
        assert_eq!(page.feelings[0].about, about);
        assert_eq!(page.feelings[0].event, Some(crime));
    }
}

/// A theft the guards stop takes nothing: a scare for that home, and the owner's anger is at the thief
/// they caught. Nobody rages as if they had been robbed, nor at the ruler whose guards stopped it.
#[test]
fn a_foiled_theft_is_a_scare_and_not_a_robbery() {
    for noticed in [false, true] {
        let mut world = island(1_100);
        let people = neighbours(&world, 0, 6);
        let [ruler, thief, owner, kin, friend, stranger] = people[..] else {
            unreachable!()
        };
        let at_home = housemate(&world, owner);
        world.people[kin].parents = Some([owner, owner]);
        seat(&mut world, 0, ruler);
        for person in [owner, at_home, kin, friend] {
            aged(&mut world, person, 30);
            // They would lay it at the ruler's door before anybody else's.
            make(&mut world, person, Disposition::Trust, 0);
        }
        campaign(&mut world).lives[friend].opinions = vec![(owner, 60)];
        let campaign_ = campaign(&mut world);
        let home = campaign_.lives[owner].household;
        campaign_.homes[home].coins += 500;
        let owner = campaign_.homes[home].members[0];
        let offence = with(&mut world, |campaign, world| {
            campaign.steal(world, thief, home, noticed, None)
        });
        let crime = offence.unwrap().crime;
        let made = |person| {
            judged(&world, crime, person).map(|it| (it.feeling, it.blame, it.amount >= 60))
        };
        if noticed {
            assert_eq!(made(owner), Some((Feeling::Fear, Blame::Nobody, false)));
            assert_eq!(made(at_home), Some((Feeling::Fear, Blame::Nobody, false)));
            let heard = |person| judged(&world, crime, person).map(|it| (it.feeling, it.amount));
            let of_the_town = heard(stranger);
            assert_eq!(of_the_town, Some((Feeling::Fear, 4)));
            assert_eq!([heard(kin), heard(friend)], [of_the_town; 2]);
            assert_eq!(made(thief).map(|it| it.0), Some(Feeling::Guilt));
            let caught = judged(&world, crime + 1, owner).unwrap();
            assert_eq!(caught.feeling, Feeling::Anger);
            assert_eq!(caught.blame, Blame::Person(thief));
        } else {
            assert_eq!(made(owner), Some((Feeling::Anger, Blame::Ruler, true)));
            assert_eq!(made(at_home), Some((Feeling::Anger, Blame::Ruler, true)));
        }
    }
}
