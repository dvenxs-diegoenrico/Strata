//! What a page makes of what came back, came twice or came too early to be remembered.
use super::stress::feel;
use super::view::{lines, name, remembers, view};
use super::*;

/// Moves the calendar to the first day of a year, counted from 1, with nothing felt any more.
fn year(world: &mut World, person: usize, year: u32) {
    world.month = (year - 1) * 12;
    let campaign = campaign(world);
    campaign.day = (year - 1) * DAYS_PER_YEAR;
    campaign.psyche.minds[person].feelings = [0; 10];
}

/// Someone who loses two of their home, eight years apart: the widow, and both of the dead.
fn twice_bereaved(world: &mut World) -> [usize; 3] {
    let first = neighbours(world, 0, 1)[0];
    let home = world.campaign().unwrap().lives[first].household;
    let members = world.campaign().unwrap().homes[home].members.clone();
    let [second, widow] = [members[1], members[2]];
    aged(world, widow, 30);
    dies(world, first, DeathCause::OldAge, None);
    day_ends(world);
    year(world, widow, 9);
    dies(world, second, DeathCause::Illness, None);
    day_ends(world);
    [widow, first, second]
}

/// Today's grief is for the last to die; the memory began with the first, and says it came back.
#[test]
fn a_feeling_is_about_the_last_time_and_a_memory_about_the_first() {
    let mut world = island(1_100);
    let [widow, first, second] = twice_bereaved(&mut world);
    let page = view(&world, widow);
    assert_eq!(page.memories.len(), 1);
    let grief = &page.feelings[0];
    assert_eq!(grief.about, format!("por {}", name(&world, second)));
    let campaign = world.campaign().unwrap();
    let of = |event: Option<usize>| campaign.event(event.unwrap()).unwrap().actors[0];
    assert_eq!(of(grief.event), second);
    assert_eq!(of(page.memories[0].event), first);
    let said = lines(&world, widow);
    let line = format!(
        "Recuerda: «{} falleció por vejez» (año 1, y otra vez en la familia, en el año 9).",
        name(&world, first)
    );
    assert_eq!(said.last(), Some(&line));
}

/// What comes back can be theirs, of their family or of somebody they are fond of, and having been
/// ill twice is not the same as having a sick brother.
#[test]
fn what_came_back_says_to_whom() {
    for (role, words) in [
        (Role::Subject, "algo así otra vez en el año 9"),
        (Role::Other, "algo así otra vez en el año 9"),
        (Role::Partner, "otra vez en la familia, en el año 9"),
        (Role::Household, "otra vez en la familia, en el año 9"),
        (Role::Kin, "otra vez en la familia, en el año 9"),
        (Role::Friend, "otra vez a alguien cercano, en el año 9"),
        (Role::Rival, "algo así otra vez en el año 9"),
        (Role::Town, "algo así otra vez en el año 9"),
    ] {
        let mut world = island(1_100);
        let person = neighbours(&world, 0, 1)[0];
        aged(&mut world, person, 30);
        let illness = tell(&mut world, EventKind::Illness, 0, &[person]);
        campaign(&mut world).events[illness].text = "Una enfermedad.".into();
        day_ends(&mut world);
        year(&mut world, person, 9);
        let again = tell(&mut world, EventKind::Illness, 0, &[person]);
        day_ends(&mut world);
        let latest = &mut campaign(&mut world).psyche.minds[person].memories[0].latest;
        assert_eq!((latest.event, latest.role), (again, Role::Subject));
        latest.role = role;
        let line = format!("Recuerda: «Una enfermedad» (año 1, y {words}).");
        assert_eq!(lines(&world, person).last(), Some(&line), "{role:?}");
    }
}

/// A stranger's death opens the wound again, and what comes back is the old grief, not one for them.
#[test]
fn a_reopened_wound_is_felt_for_its_own_dead() {
    let mut world = island(1_100);
    let [widow, _, second] = twice_bereaved(&mut world);
    let stranger = neighbours(&world, 0, 3)[2];
    year(&mut world, widow, 20);
    dies(&mut world, stranger, DeathCause::OldAge, None);
    day_ends(&mut world);
    let grief = &view(&world, widow).feelings[0];
    assert_eq!(grief.feeling, Feeling::Grief);
    assert_eq!(grief.about, format!("por {}", name(&world, second)));
}

/// The news of the town weighs a little on a memory of one's own, and does not take its place.
#[test]
fn the_news_of_a_stranger_does_not_become_ones_own() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (person, stranger) = (people[0], people[1]);
    // Laid at nobody's door.
    make(&mut world, person, Disposition::Resilience, 255);
    let own = tell(&mut world, EventKind::Hunger, 0, &[person]);
    day_ends(&mut world);
    campaign(&mut world).day += 1;
    tell(&mut world, EventKind::Hunger, 0, &[stranger]);
    day_ends(&mut world);
    let page = view(&world, person);
    assert_eq!(page.feelings[0].event, Some(own));
    assert_eq!(page.feelings[0].about, "por el hambre");
}

/// Nor does the death of one, to whoever is as angry with God for it as for their own dead: nobody
/// dies in the first person, but there is someone to lose.
#[test]
fn the_death_of_a_stranger_does_not_become_ones_own() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (person, stranger) = (people[0], people[1]);
    make(&mut world, person, Disposition::Devotion, 200);
    make(&mut world, person, Disposition::Doubt, 255);
    let kin = housemate(&world, person);
    let own = dies(&mut world, kin, DeathCause::OldAge, None);
    day_ends(&mut world);
    campaign(&mut world).day += 1;
    let theirs = dies(&mut world, stranger, DeathCause::OldAge, None);
    let judgement = judged(&world, theirs, person).unwrap();
    assert_eq!(
        (judgement.feeling, judgement.blame),
        (Feeling::Anger, Blame::God)
    );
    day_ends(&mut world);
    let page = view(&world, person);
    assert_eq!(page.feelings[0].feeling, Feeling::Anger);
    assert_eq!(page.feelings[0].event, Some(own));
}

/// Of two memories of a feeling, today's is put down to the one there is still something left of,
/// however heavy the other was.
#[test]
fn a_new_guilt_is_not_put_down_to_an_old_one() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (person, owner) = (people[0], people[1]);
    aged(&mut world, person, 20);
    make(&mut world, person, Disposition::SelfEsteem, 0);
    tell(&mut world, EventKind::Hunger, 0, &[person]);
    day_ends(&mut world);
    assert_eq!(view(&world, person).feelings[0].about, "por el hambre");
    year(&mut world, person, 40);
    let theft = tell(&mut world, EventKind::Crime, 0, &[person, owner]);
    day_ends(&mut world);
    let guilt = &view(&world, person).feelings[0];
    assert_eq!(guilt.feeling, Feeling::Guilt);
    assert_eq!(guilt.event, Some(theft));
    let about = format!("por haber robado a {}", name(&world, owner));
    assert_eq!(guilt.about, about);
}

/// One event can leave two memories, of two feelings: the page tells it once.
#[test]
fn what_left_two_memories_is_told_once() {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    aged(&mut world, person, 30);
    let fine = tell(&mut world, EventKind::Justice, 0, &[person]);
    campaign(&mut world).events[fine].text = "Una multa.".into();
    remembers(&mut world, person, fine, Feeling::Shame, Blame::Myself);
    remembers(&mut world, person, fine, Feeling::Anger, Blame::Ruler);
    campaign(&mut world).psyche.minds[person].memories[1].formative = true;
    assert_eq!(view(&world, person).memories.len(), 1);
    let told = lines(&world, person);
    let told: Vec<_> = told.iter().filter(|l| l.contains("Una multa")).collect();
    assert_eq!(told, ["Recuerda: «Una multa» (año 1, no se borra)."]);
}

/// Nobody remembers what they lived before the age of four; it marked them all the same.
#[test]
fn what_came_before_memory_is_told_as_a_mark() {
    for (years, line) in [
        (3, "Le marcó sin que lo recuerde: «Hubo hambre» (año 1)."),
        (4, "Recuerda: «Hubo hambre» (año 1, no se borra)."),
    ] {
        let mut world = island(1_100);
        let person = neighbours(&world, 0, 1)[0];
        aged(&mut world, person, years);
        let hunger = tell(&mut world, EventKind::Hunger, 0, &[person]);
        campaign(&mut world).events[hunger].text = "Hubo hambre.".into();
        remembers(&mut world, person, hunger, Feeling::Fear, Blame::Nobody);
        campaign(&mut world).day = 30 * DAYS_PER_YEAR;
        let later = tell(&mut world, EventKind::Hunger, 0, &[person]);
        let memory = &mut campaign(&mut world).psyche.minds[person].memories[0];
        memory.formative = true;
        // The hunger they do remember is another, and says nothing of this one.
        if years < 4 {
            memory.latest.event = later;
        }
        year(&mut world, person, 40);
        feel(&mut world, person, Feeling::Fear, 0);
        assert_eq!(lines(&world, person).last().unwrap(), line);
    }
}
