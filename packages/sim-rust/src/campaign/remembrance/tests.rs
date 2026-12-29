use super::*;

const TOWN: usize = 0;
const ON: CampaignOptions = CampaignOptions {
    remembrance: true,
    ..CampaignOptions::NONE
};

struct Case {
    world: World,
    /// Those of the town old enough to remember, in ascending id.
    here: Vec<usize>,
}

fn case() -> Case {
    let world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, ON);
    let here = world.residents(TOWN);
    let here = here.filter(|&id| world.people[id].age(world.month) >= 5);
    Case {
        here: here.collect(),
        world,
    }
}

impl Case {
    fn campaign(&self) -> &Campaign {
        self.world.campaign.as_ref().unwrap()
    }

    fn edit<T>(&mut self, act: impl FnOnce(&mut Campaign, &mut World) -> T) -> T {
        let mut campaign = self.world.campaign.take().unwrap();
        let out = act(&mut campaign, &mut self.world);
        self.world.campaign = Some(campaign);
        out
    }

    fn die(&mut self, day: u32, who: usize, cause: DeathCause, event: Option<usize>) {
        self.edit(|campaign, world| {
            campaign.day = day;
            campaign.die(world, who, cause, event);
        });
    }

    fn tell(&mut self, kind: EventKind, cause: Option<usize>) -> usize {
        self.edit(|campaign, _| campaign.event_add(kind, Some(TOWN), &[], cause, String::new()))
    }

    /// This many of the town starve on each of these days, from the end of the list.
    fn famine(&mut self, days: &[(u32, usize)]) {
        for &(day, count) in days {
            for _ in 0..count {
                let who = self.here.pop().unwrap();
                self.die(day, who, DeathCause::Hunger, None);
            }
        }
    }

    fn close(&mut self, day: u32) {
        self.edit(|campaign, world| {
            campaign.day = day;
            campaign.close_spells(world);
        });
    }

    fn day(&self) -> &KeptDay {
        self.campaign().days_kept(TOWN).next().unwrap()
    }

    /// The day comes round this many years later.
    fn keep(&mut self, years: u32) {
        self.keep_in(TOWN, years);
    }

    fn keep_in(&mut self, town: usize, years: u32) {
        let day = self.campaign().days_kept(town).next().unwrap();
        let day = day.about + years * DAYS_PER_YEAR;
        self.edit(|campaign, world| {
            campaign.day = day;
            world.month = day / DAYS_PER_MONTH;
            campaign.keep_days(world);
        });
    }

    fn last_told(&self) -> &Event {
        let events = self.campaign().events();
        let mut told = events.rev();
        told.find(|event| event.kind == EventKind::Remembrance)
            .unwrap()
    }

    /// Everybody of the town but these holds nothing.
    fn only(&mut self, keep: &[(usize, Held)]) {
        self.edit(|campaign, _| {
            campaign.remembrance.held.clear();
            for &(id, held) in keep {
                campaign.hold(id, held);
            }
        });
    }
}

fn held(event: usize, lived: bool, strength: u8) -> Held {
    Held {
        event,
        lived,
        loss: false,
        from: None,
        strength,
    }
}

#[test]
fn a_calamity_that_takes_few_leaves_no_day() {
    let mut case = case();
    case.famine(&[(30, 2), (40, 2)]);
    case.close(200);
    assert_eq!(case.campaign().days_kept(TOWN).count(), 0);
    assert!(case.campaign().remembrance.spells.is_empty());
}

#[test]
fn it_is_over_when_it_has_been_quiet_and_its_day_is_that_of_the_worst_week() {
    let mut case = case();
    case.famine(&[(30, 1), (60, 2), (63, 4), (90, 3)]);
    case.close(90 + 55);
    assert_eq!(case.campaign().days_kept(TOWN).count(), 0);
    case.close(90 + 56);
    let day = case.day();
    assert_eq!((day.kind, day.dead, day.about), (Calamity::Hunger, 10, 60));
    assert_eq!(day.title(), "el hambre del año 1");
}

#[test]
fn everybody_there_holds_it_and_whoever_lost_somebody_more_firmly() {
    let mut case = case();
    case.famine(&[(30, 12)]);
    let gone = case.campaign().spell_bereaved();
    case.close(100);
    let event = case.day().event;
    let (campaign, rule) = (case.campaign(), rules());
    let mut losses = 0;
    for id in case.world.residents(TOWN) {
        let held = campaign.held_of(id, event);
        if case.world.people[id].age(case.world.month) < 5 {
            assert_eq!(held, None);
            continue;
        }
        let held = held.unwrap();
        assert!(held.lived && held.from.is_none());
        assert_eq!(held.loss, gone.contains(&id));
        losses += u32::from(held.loss);
        let strength = [rule.holds.lived, rule.holds.loss][usize::from(held.loss)];
        assert_eq!(held.strength, strength);
    }
    assert!(losses > 0);
    let elsewhere = case.world.residents(TOWN + 1).next().unwrap();
    assert!(campaign.holds_of(elsewhere).is_empty());
}

#[test]
fn a_death_counts_for_the_calamity_behind_it_and_for_one_only() {
    let mut case = case();
    let flood = case.tell(EventKind::Flood, None);
    let outbreak = case.tell(EventKind::Epidemic, Some(flood));
    let illness = case.tell(EventKind::Illness, Some(outbreak));
    let [a, b, c, d] = std::array::from_fn(|_| case.here.pop().unwrap());
    case.die(9, a, DeathCause::Illness, Some(illness));
    // Hungry because of the outbreak: they starved.
    case.die(9, b, DeathCause::Hunger, Some(illness));
    case.die(9, c, DeathCause::OldAge, None);
    let alone = case.tell(EventKind::Illness, None);
    case.die(9, d, DeathCause::Illness, Some(alone));
    let spells = &case.campaign().remembrance.spells;
    let found: Vec<_> = spells
        .iter()
        .map(|spell| (spell.kind, spell.event, spell.dead.clone()))
        .collect();
    let one = vec![(9, 1)];
    assert_eq!(
        found,
        [
            (Calamity::Epidemic, outbreak, one.clone()),
            (Calamity::Hunger, illness, one)
        ]
    );
}

#[test]
fn a_flood_that_wrecks_enough_homes_is_remembered_too() {
    for (homes, kept) in [(200, 1), (39, 0)] {
        let mut case = case();
        let flood = case.tell(EventKind::Flood, None);
        case.edit(|campaign, _| {
            campaign.day = 20;
            campaign.note_wrecked(TOWN, homes, flood);
        });
        case.close(100);
        assert_eq!(case.campaign().days_kept(TOWN).count(), kept, "{homes}");
        if kept == 1 {
            let day = case.day();
            assert_eq!((day.kind, day.about, day.dead), (Calamity::Flood, 20, 0));
        }
    }
}

#[test]
fn a_town_keeps_one_day_of_a_kind_the_heavier() {
    let mut case = case();
    case.famine(&[(30, 10)]);
    case.close(100);
    let first = case.day().event;
    case.famine(&[(400, 8)]);
    case.close(500);
    assert_eq!(case.campaign().days_kept(TOWN).count(), 1);
    assert_eq!(case.day().event, first);
    case.famine(&[(900, 12)]);
    case.close(1_000);
    assert_eq!(case.campaign().days_kept(TOWN).count(), 1);
    assert_eq!((case.day().about, case.day().dead), (900, 12));
    // Nobody is left holding the one that gave way.
    let held = &case.campaign().remembrance.held;
    assert!(held.values().flatten().all(|held| held.event != first));
}

#[test]
fn with_three_kept_another_comes_in_only_by_its_weight() {
    let mut case = case();
    let kinds = [EventKind::Epidemic, EventKind::Fire, EventKind::Volcano];
    for (kind, dead) in kinds.into_iter().zip([9, 8, 12]) {
        let event = case.tell(kind, None);
        for _ in 0..dead {
            let who = case.here.pop().unwrap();
            case.die(10, who, DeathCause::Illness, Some(event));
        }
    }
    case.close(100);
    let of = |case: &Case| -> Vec<Calamity> {
        let days = case.campaign().days_kept(TOWN);
        days.map(|day| day.kind).collect()
    };
    let three = [Calamity::Epidemic, Calamity::Fire, Calamity::Eruption];
    assert_eq!(of(&case), three);
    case.famine(&[(200, 8)]);
    case.close(300);
    assert_eq!(of(&case), three);
    case.famine(&[(400, 9)]);
    case.close(500);
    let three = [Calamity::Epidemic, Calamity::Eruption, Calamity::Hunger];
    assert_eq!(of(&case), three);
}

#[test]
fn who_did_not_live_it_hears_it_at_home_less_firmly_and_it_fades() {
    let mut case = case();
    case.famine(&[(30, 12)]);
    case.close(100);
    let event = case.day().event;
    let homes = &case.campaign().homes;
    let home = homes.iter().find(|home| {
        let members = home.members.iter();
        members.filter(|id| case.here.contains(id)).count() >= 3
    });
    let members = home.unwrap().members.iter().copied();
    let [child, faint, firm]: [usize; 3] = members
        .filter(|id| case.here.contains(id))
        .take(3)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    // The rest of the town holds it, so that the day is kept.
    case.edit(|campaign, _| {
        campaign.remembrance.held.remove(&child);
        campaign.hold(faint, held(event, true, 50));
        campaign.hold(firm, held(event, true, 90));
        let home = campaign.lives[child].household;
        for id in campaign.homes[home].members.clone() {
            if ![child, faint, firm].contains(&id) {
                campaign.remembrance.held.remove(&id);
            }
        }
        campaign.lives[child].values = [50; 10];
    });
    let mut cold = case.world.clone();
    cold.campaign.as_mut().unwrap().lives[child].values = [20; 10];
    case.keep(1);
    let heard = case.campaign().held_of(child, event).unwrap();
    assert_eq!((heard.lived, heard.from), (false, Some(firm)));
    assert_eq!(heard.strength, 58);
    let mut cold = Case {
        world: cold,
        here: Vec::new(),
    };
    cold.keep(1);
    let less = cold.campaign().held_of(child, event).unwrap().strength;
    assert!(less < heard.strength, "{less}");
    case.keep(2);
    let campaign = case.campaign();
    assert_eq!(campaign.held_of(child, event).unwrap().strength, 57);
    assert_eq!(campaign.held_of(firm, event).unwrap().strength, 90);
}

#[test]
fn those_who_lost_somebody_grow_closer_up_to_a_limit() {
    let mut case = case();
    case.famine(&[(30, 12)]);
    case.close(100);
    let event = case.day().event;
    let mourn = Held {
        loss: true,
        ..held(event, true, 100)
    };
    let (a, b, c) = (case.here[0], case.here[1], case.here[2]);
    let rest: Vec<_> = case.here[2..]
        .iter()
        .map(|&id| (id, held(event, true, 60)))
        .collect();
    case.only(&[&[(a, mourn), (b, mourn)][..], &rest].concat());
    case.edit(|campaign, _| {
        for id in [a, b, c] {
            campaign.lives[id].opinions.clear();
        }
        campaign.lives[b].opinions = vec![(a, 40)];
    });
    case.keep(1);
    let campaign = case.campaign();
    assert_eq!(campaign.opinion_of(a, b), 2);
    assert_eq!(campaign.opinion_of(b, a), 40);
    assert_eq!(
        (campaign.opinion_of(a, c), campaign.opinion_of(c, a)),
        (0, 0)
    );
}

#[test]
fn it_feeds_company_and_moves_no_coin() {
    let mut case = case();
    case.famine(&[(30, 12)]);
    case.close(100);
    let who = case.here[0];
    case.edit(|campaign, _| campaign.lives[who].needs[2] = 100);
    let coins = case.campaign().total_coins();
    case.keep(1);
    assert_eq!(case.campaign().lives[who].needs[2], 130);
    assert_eq!(case.campaign().total_coins(), coins);
    let told = case.last_told();
    let name = TOWN_NAMES[TOWN];
    let words = format!("{name} guarda por primera vez el día del hambre del año 1: ");
    assert!(told.text.starts_with(&words), "{}", told.text);
    assert_eq!(told.cause, Some(case.day().event));
    assert_eq!(told.actors.len(), 1);
}

#[test]
fn with_few_left_who_lived_it_the_town_makes_a_feast_of_it() {
    let mut case = case();
    case.famine(&[(30, 12)]);
    case.close(100);
    let event = case.day().event;
    let holds: Vec<_> = case.here[1..]
        .iter()
        .enumerate()
        .map(|(place, &id)| (id, held(event, place == 0, 60)))
        .collect();
    case.only(&holds);
    let guest = case.here[0];
    case.edit(|campaign, _| {
        campaign.lives[guest].needs[2] = 100;
        // With nobody at home, nobody has told them.
        let home = campaign.homes.len();
        campaign.homes.push(campaign.homes[0].clone());
        campaign.homes[home].members = vec![guest];
        campaign.lives[guest].household = home;
    });
    case.keep(1);
    assert!(case.day().feast);
    assert_eq!(case.campaign().lives[guest].needs[2], 160);
    let text = &case.last_told().text;
    assert!(
        text.contains("hace fiesta") && text.contains("queda 1 que lo vivió"),
        "{text}"
    );
    case.keep(2);
    let text = &case.last_told().text;
    assert!(text.starts_with("Fiesta en "), "{text}");
    assert_eq!(case.campaign().remembrance_totals().feasts, 1);
}

#[test]
fn with_few_who_hold_it_it_is_over_and_nobody_keeps_it() {
    for left in [1, 0] {
        let mut case = case();
        case.famine(&[(30, 12)]);
        case.close(100);
        let event = case.day().event;
        let last = case.here[0];
        let holds: Vec<_> = [(last, held(event, true, 100))]
            .into_iter()
            .take(left)
            .collect();
        case.only(&holds);
        case.keep(1);
        let campaign = case.campaign();
        assert_eq!(campaign.days_kept(TOWN).count(), 0);
        assert!(campaign.remembrance.held.is_empty());
        let told = case.last_told();
        assert_eq!(
            told.actors,
            holds.iter().map(|(id, _)| *id).collect::<Vec<_>>()
        );
        assert_eq!(told.cause, Some(event));
        let count = campaign.events.len();
        let mut later = case;
        later.edit(|campaign, world| {
            campaign.day += DAYS_PER_YEAR;
            campaign.keep_days(world);
        });
        assert_eq!(later.campaign().events.len(), count);
    }
}

#[test]
fn an_empty_town_and_those_who_leave_are_no_trouble() {
    let mut case = case();
    case.famine(&[(30, 12)]);
    let mut empty = Case {
        world: case.world.clone(),
        here: Vec::new(),
    };
    let all: Vec<usize> = empty.world.residents(TOWN).collect();
    for id in all {
        empty.die(60, id, DeathCause::OldAge, None);
    }
    empty.close(200);
    assert_eq!(empty.campaign().days_kept(TOWN).count(), 0);

    case.close(100);
    let day = case.day().clone();
    let before = case.campaign().who_remember(&case.world, &day);
    let mover = case.here[0];
    case.world.people[mover].town = TOWN + 1;
    let after = case.campaign().who_remember(&case.world, &day);
    assert_eq!((after.of, after.hold), (before.of - 1, before.hold - 1));
    assert_eq!(case.campaign().holds_of(mover).len(), 1);
    assert_eq!(case.campaign().part_in(&case.world, mover, &day), None);
    let all: Vec<usize> = case.world.residents(TOWN).collect();
    for id in all {
        case.die(150, id, DeathCause::OldAge, None);
    }
    case.keep(1);
    assert_eq!(case.campaign().days_kept(TOWN).count(), 0);
}

#[test]
fn two_days_can_fall_together_and_each_is_kept_once() {
    let mut case = case();
    let fire = case.tell(EventKind::Fire, None);
    for _ in 0..8 {
        let who = case.here.pop().unwrap();
        case.die(30, who, DeathCause::Accident, Some(fire));
    }
    case.famine(&[(30, 12)]);
    case.close(100);
    // Not on the day itself, nor before a year is over.
    let first = case.day().about;
    for day in [first, first + 335] {
        case.edit(|campaign, world| {
            campaign.day = day;
            campaign.keep_days(world);
        });
        assert_eq!(case.campaign().remembrance_totals().kept, 0);
        assert_eq!(case.campaign().special_day(TOWN), None);
    }
    assert_eq!(case.campaign().next_kept(TOWN).unwrap().1, 1);
    case.keep(1);
    assert_eq!(case.campaign().remembrance_totals().kept, 2);
    let special = case.campaign().special_day(TOWN).unwrap();
    assert_eq!(special.kind, Calamity::Hunger);
    assert_eq!(case.campaign().next_kept(TOWN).unwrap().1, DAYS_PER_YEAR);
}

#[test]
fn what_somebody_does_that_day_agrees_with_what_happens() {
    let mut case = case();
    case.famine(&[(30, 12)]);
    case.close(100);
    let day = case.day().clone();
    let parts = |case: &Case, wanted| {
        let part = |id: &&usize| case.campaign().part_in(&case.world, **id, &day) == Some(wanted);
        case.here.iter().filter(part).count()
    };
    let come = parts(&case, DayPart::Mourns) + parts(&case, DayPart::Attends);
    assert!(parts(&case, DayPart::Mourns) > 0);
    let remember = case.campaign().who_remember(&case.world, &day);
    assert_eq!(remember.hold as usize, come);
    assert_eq!(remember.of, remember.lived);
}

/// A war between two towns is one event, and each keeps its own day of it.
#[test]
fn two_towns_keep_the_same_war_each_on_its_own() {
    let mut case = case();
    let war = case.tell(EventKind::War, None);
    let other = TOWN + 1;
    for town in [TOWN, other] {
        let fall: Vec<usize> = case.world.residents(town).take(10).collect();
        for id in fall {
            case.die(30, id, DeathCause::War, Some(war));
        }
    }
    case.close(100);
    case.keep(1);
    let times = |case: &Case, town| {
        let mut days = case.campaign().days_kept(town);
        days.next().map(|day| (day.event, day.times))
    };
    assert_eq!(
        [times(&case, TOWN), times(&case, other)],
        [Some((war, 1)); 2]
    );
    // One lets it go; the other still has it.
    let here: Vec<usize> = case.world.residents(TOWN).collect();
    case.edit(|campaign, _| {
        for id in here {
            campaign.remembrance.held.remove(&id);
        }
    });
    case.keep(2);
    assert_eq!(
        [times(&case, TOWN), times(&case, other)],
        [None, Some((war, 2))]
    );
    case.keep_in(other, 3);
    assert_eq!(times(&case, other), Some((war, 3)));
}

/// A save that came to remember otherwise is not the same world.
#[test]
fn the_digest_sees_what_is_remembered() {
    let mut case = case();
    let digest = |case: &Case| crate::replay::state_digest(&case.world);
    case.famine(&[(30, 12)]);
    case.close(100);
    let before = digest(&case);
    let who = case.here[0];
    case.edit(|campaign, _| campaign.remembrance.held.get_mut(&who).unwrap()[0].strength -= 1);
    assert_ne!(digest(&case), before);
}
