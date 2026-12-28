//! What a page says has to be true: what a leaning gives, and what the year before it left.
use super::*;

/// Each thing a leaning may promise, and how the rules keep it. `effect` is what the activity does
/// to hunger, energy, company, comfort and meaning.
#[test]
fn a_leaning_promises_only_what_its_activity_does() {
    for leaning in &rules().leanings {
        let activity = leaning.activity();
        let verb = &verbs()[activity as usize];
        let [_, energy, company, comfort, meaning] = verb.effect;
        let trains = matches!(activity, Activity::Study | Activity::Learn);
        for promise in leaning.gives.split([',', ';']).flat_map(|p| p.split(" y ")) {
            let kept = match promise.trim() {
                "energía" => energy > 0,
                "compañía" => company > 0,
                "comodidad" => comfort > 0,
                "sentido" => meaning > 0,
                "cosecha" | "jornal" => verb.works,
                "mejor trato con un vecino" | "te lo agradecen" => verb.opinion > 0,
                "enemistad" => verb.opinion < 0,
                // `careers.rs` (skill, with a job) and `discoveries` (letters and fields, from 16).
                "práctica si ya tiene oficio" => trains,
                "práctica en el oficio de casa" => leaning.at_work,
                "desde los 16" => activity == Activity::Study,
                "saber" => activity == Activity::Study,
                other => panic!("{}: «{other}» is not checked", leaning.label),
            };
            assert!(kept, "{}: «{promise}»", leaning.label);
        }
        // The share is taken every week the activity is done, not once for the year.
        let share = match verb.coins_percent {
            0 => String::new(),
            percent => format!("un {percent} % de lo que hay en casa cada semana"),
        };
        assert_eq!(leaning.costs, share, "{}", leaning.label);
    }
}

fn add(world: &mut World, kind: EventKind, actors: &[usize], cause: Option<usize>, text: &str) {
    campaign_mut(world).event_add(kind, Some(0), actors, cause, text.to_owned());
}

fn kill(world: &mut World, id: usize) -> String {
    let mut campaign = world.campaign.take().unwrap();
    campaign.die(world, id, DeathCause::Accident, None);
    world.campaign = Some(campaign);
    format!("{} falleció por accidente.", world.people[id].name(id))
}

fn wed(world: &mut World, person: usize, mate: usize) {
    let mut campaign = world.campaign.take().unwrap();
    campaign.marry(world, person, mate, None);
    world.campaign = Some(campaign);
}

fn told(world: &World) -> Vec<String> {
    let campaign = campaign(world);
    campaign.year_told(campaign.year.as_ref().unwrap())
}

/// Someone of the island who shares neither home nor blood with `person`.
fn stranger(world: &World, person: usize) -> usize {
    let mine = &campaign(world).lives[person];
    let near = |id: usize| {
        campaign(world).lives[id].household == mine.household
            || mine.children.contains(&id)
            || world.people[person].partner == Some(id)
            || (world.people[person].parents).is_some_and(|parents| parents.contains(&id))
    };
    let found = world.living.iter().copied().find(|&id| !near(id));
    found.expect("a stranger")
}

#[test]
fn a_robbery_is_told_as_the_home_knew_it() {
    let (mut world, person) = turning_on(3);
    let thief = stranger(&world, person);
    let crime = EventKind::Crime;
    let seen = campaign(&world).events.len();
    add(&mut world, crime, &[thief, person], None, "Uno lo intentó.");
    let fine = EventKind::Justice;
    add(&mut world, fine, &[thief, person], Some(seen), "Multa.");
    add(
        &mut world,
        crime,
        &[thief, person],
        None,
        "Tal se las llevó.",
    );
    add(&mut world, crime, &[person, thief], None, "Robaste tú.");
    assert_eq!(
        told(&world),
        [
            "Uno lo intentó.",
            "Alguien se llevó monedas de casa sin que nadie lo viera.",
            "Robaste tú."
        ]
    );
}

#[test]
fn every_death_near_is_told_once() {
    let (mut world, person) = turning_on(3);
    let mate = stranger(&world, person);
    wed(&mut world, person, mate);
    let home = campaign(&world).lives[person].household;
    assert_eq!(campaign(&world).lives[mate].household, home);
    // A lodger who is no kin, a child who lives elsewhere, and somebody else.
    let lodger = stranger(&world, person);
    let inside = campaign_mut(&mut world);
    let old = inside.lives[lodger].household;
    inside.homes[old].members.retain(|&id| id != lodger);
    inside.homes[home].members.push(lodger);
    inside.lives[lodger].household = home;
    let child = stranger(&world, person);
    campaign_mut(&mut world).lives[person].children.push(child);
    let other = stranger(&world, person);
    let first = kill(&mut world, mate);
    let second = kill(&mut world, lodger);
    let third = kill(&mut world, child);
    kill(&mut world, other);
    // Married again and moved within the year: the first spouse is not forgotten.
    let bride = stranger(&world, person);
    wed(&mut world, person, bride);
    assert_ne!(campaign(&world).lives[person].household, home);
    let told = told(&world);
    let deaths: Vec<_> = (told.iter())
        .filter(|line| line.contains("falleció"))
        .collect();
    assert_eq!(deaths, [&first, &second, &third], "{told:?}");
}

#[test]
fn only_the_newest_five_events_are_told() {
    let (mut world, person) = turning_on(3);
    for name in ["0", "1", "2", "3", "4", "5"] {
        add(&mut world, EventKind::Birth, &[person], None, name);
    }
    add(&mut world, EventKind::Illness, &[person], None, "Enfermó.");
    assert_eq!(told(&world), ["1", "2", "3", "4", "5"]);
}

#[test]
fn a_trade_is_compared_only_with_itself() {
    let (mut world, person) = turning_on(3);
    let job = |track, skill| Job {
        track,
        rank: 1,
        skill,
        since: 0,
    };
    let grew = "Tu habilidad en el oficio pasó de 100 a 130.".to_owned();
    let entered = format!("Empezaste en un oficio: {}.", track_name(1));
    for (before, now, line) in [
        (Some(job(0, 100)), Some(job(0, 130)), Some(grew)),
        (Some(job(0, 100)), Some(job(1, 50)), None),
        (Some(job(0, 100)), None, None),
        (None, Some(job(1, 20)), Some(entered)),
        (None, None, None),
    ] {
        let campaign = campaign_mut(&mut world);
        campaign.year.as_mut().unwrap().start.job = before;
        campaign.jobs.remove(&person);
        campaign.jobs.extend(now.map(|job| (person, job)));
        assert_eq!(told(&world), Vec::from_iter(line));
    }
}

/// Dropped after four weeks and taken up again: what was lived is not denied.
#[test]
fn a_leaning_lived_in_part_is_not_told_as_never_lived() {
    let (mut world, person) = turning_on(3);
    world.lean(person, STUDY, true).unwrap();
    world.begin_year(person).unwrap();
    days_lived(&mut world, person, STUDY, 20 * DAYS_PER_WEEK);
    assert_eq!(lived(&world, STUDY), 4);
    world.lean(person, STUDY, false).unwrap();
    world.lean(person, STUDY, true).unwrap();
    let told = told(&world);
    let half = "«Estudiar» se quedó a medias: faltaron 70 días.".to_owned();
    assert!(told.contains(&half), "{told:?}");
}
