use super::*;

mod felt;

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
    case_of(ON)
}

fn case_of(options: CampaignOptions) -> Case {
    let world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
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

    fn a_year_passes(&mut self) {
        self.edit(|campaign, world| campaign.let_a_year_pass(world));
    }

    fn last_told(&self) -> &Event {
        let events = self.campaign().events();
        let mut told = events.rev();
        told.find(|event| event.kind == EventKind::Remembrance)
            .unwrap()
    }

    /// Everybody of the town but these holds nothing.
    fn only(&mut self, keep: &[(usize, Held)]) {
        self.edit(|campaign, world| {
            campaign.remembrance.held.clear();
            for &(id, held) in keep {
                campaign.hold(world, id, held);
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
    assert_eq!(campaign.holds_of(elsewhere).count(), 0);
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
    // And whoever could not go on after one of those deaths is nobody's victim.
    let e = case.here.pop().unwrap();
    let last = case.campaign().events().rev();
    let ill = last
        .into_iter()
        .find(|event| event.actors.first() == Some(&a));
    let ill = ill.unwrap().id;
    case.die(9, e, DeathCause::Suicide, Some(ill));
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
    // One of each of eight homes, so that somebody is left to mourn them.
    let homes = &case.campaign().homes;
    let homes = homes.iter().map(|home| home.members.clone());
    let homes: Vec<Vec<usize>> = homes
        .filter(|home| home.len() > 1 && home.iter().all(|id| case.here.contains(id)))
        .take(8)
        .collect();
    assert_eq!(homes.len(), 8);
    let loss = |case: &Case, id| case.campaign().held_of(id, first).unwrap().loss;
    assert!(homes.iter().all(|home| !loss(&case, home[1])));
    for home in &homes {
        case.die(400, home[0], DeathCause::Hunger, None);
    }
    case.here
        .retain(|&id| homes.iter().all(|home| home[0] != id));
    case.close(500);
    assert_eq!(case.campaign().days_kept(TOWN).count(), 1);
    assert_eq!(case.day().event, first);
    // Who lived the first and lost somebody to the second mourns that same day.
    assert!(homes.iter().all(|home| loss(&case, home[1])));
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
        text.contains("hace fiesta") && text.contains("queda 1 que la vivió"),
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
    assert_eq!(case.campaign().holds_of(mover).count(), 1);
    let kept = case.campaign().will_keep(&case.world, &day);
    assert_eq!(kept.part(mover), None);
    let all: Vec<usize> = case.world.residents(TOWN).collect();
    for id in all {
        case.die(150, id, DeathCause::OldAge, None);
    }
    case.keep(1);
    assert_eq!(case.campaign().days_kept(TOWN).count(), 0);
    // It is no day of any town now, and they still have it.
    assert_eq!(case.campaign().holds_of(mover).count(), 1);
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
    assert_eq!(special.day.kind, Calamity::Hunger);
    assert_eq!(case.campaign().next_kept(TOWN).unwrap().1, DAYS_PER_YEAR);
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

/// Three of one home, two who hold a famine and a child who does not; the rest of the town holds it.
fn home_with_a_child(values: u8) -> (Case, [usize; 3]) {
    let mut case = case();
    case.famine(&[(30, 12)]);
    case.close(100);
    let event = case.day().event;
    let homes = &case.campaign().homes;
    let home = homes.iter().position(|home| {
        let members = home.members.iter();
        members.filter(|id| case.here.contains(id)).count() >= 3
    });
    let home = home.unwrap();
    let members = case.campaign().homes[home].members.clone();
    let old = members.iter().copied().filter(|id| case.here.contains(id));
    let three: [usize; 3] = old.take(3).collect::<Vec<_>>().try_into().unwrap();
    let [child, faint, firm] = three;
    case.edit(|campaign, world| {
        for id in members {
            campaign.remembrance.held.remove(&id);
            if id != child {
                world.people[id].born = -40 * 12;
            }
        }
        world.people[child].born = 0;
        campaign.hold(world, faint, held(event, true, 50));
        campaign.hold(world, firm, held(event, true, 90));
        campaign.lives[child].values = [values; 10];
    });
    (case, three)
}

#[test]
fn a_child_hears_it_at_home_less_firmly_and_it_fades() {
    let (mut case, [child, _, firm]) = home_with_a_child(50);
    let event = case.day().event;
    // At four they are too young.
    case.keep(4);
    assert_eq!(case.campaign().held_of(child, event), None);
    case.keep(5);
    let heard = case.campaign().held_of(child, event).unwrap();
    assert_eq!((heard.lived, heard.from), (false, Some(firm)));
    assert_eq!(heard.strength, 58);
    let part = |case: &Case, id| case.campaign().special_day(TOWN).unwrap().part(id);
    assert_eq!(part(&case, child), Some(DayPart::Hears));
    case.a_year_passes();
    case.keep(6);
    assert_eq!(part(&case, child), Some(DayPart::Attends));
    let campaign = case.campaign();
    assert_eq!(campaign.held_of(child, event).unwrap().strength, 57);
    assert_eq!(campaign.held_of(firm, event).unwrap().strength, 90);

    let (mut cold, _) = home_with_a_child(20);
    cold.keep(5);
    let less = cold.campaign().held_of(child, event).unwrap().strength;
    assert_eq!(less, 40);
}

#[test]
fn a_grown_newcomer_is_not_told_and_what_is_let_go_is_not_told_again() {
    let (mut case, [one, _, _]) = home_with_a_child(50);
    let event = case.day().event;
    case.world.people[one].born = -20 * 12;
    case.keep(1);
    assert_eq!(case.campaign().held_of(one, event), None);

    let (mut case, [child, _, firm]) = home_with_a_child(50);
    let faint = Held {
        from: Some(firm),
        ..held(event, false, 10)
    };
    case.edit(|campaign, world| campaign.hold(world, child, faint));
    for years in 5..8 {
        case.a_year_passes();
        case.keep(years);
        assert_eq!(case.campaign().held_of(child, event), None, "{years}");
        assert_eq!(case.campaign().holds_of(child).count(), 0);
    }
}

/// Somebody who moved away forgets at the same pace.
#[test]
fn what_was_told_fades_wherever_they_live() {
    let mut case = case();
    case.famine(&[(30, 12)]);
    case.close(100);
    let event = case.day().event;
    let away = case.here[0];
    case.edit(|campaign, world| campaign.hold(world, away, held(event, false, 30)));
    case.world.people[away].town = TOWN + 1;
    case.a_year_passes();
    assert_eq!(case.campaign().held_of(away, event).unwrap().strength, 29);
}

#[test]
fn those_who_lost_somebody_grow_closer_and_forget_nobody_for_it() {
    let mut case = case();
    case.famine(&[(30, 12)]);
    case.close(100);
    let event = case.day().event;
    let mourn = Held {
        loss: true,
        ..held(event, true, 100)
    };
    let [a, b, c, d, e] = std::array::from_fn(|place| case.here[place]);
    let mourners = [a, b, c, d];
    let rest = case.here[4..].iter().map(|&id| (id, held(event, true, 60)));
    let holds: Vec<_> = mourners.iter().map(|&id| (id, mourn)).chain(rest).collect();
    case.only(&holds);
    let full: Vec<(usize, i8)> = case.here[10..18].iter().map(|&id| (id, 1)).collect();
    case.edit(|campaign, _| {
        for id in [a, b, c, d, e] {
            campaign.lives[id].opinions.clear();
        }
        campaign.lives[b].opinions = vec![(a, 60), (c, -20), (d, 57)];
        campaign.lives[c].opinions = full.clone();
    });
    case.keep(1);
    let campaign = case.campaign();
    let of = |id: usize| &campaign.lives[id].opinions;
    assert_eq!(of(a), &[(b, 10), (c, 10), (d, 10)]);
    assert_eq!(of(b), &[(a, 60), (c, -10), (d, 60)]);
    assert_eq!(of(c), &full);
    assert!(of(e).is_empty());
}

/// What is said the evening before is what happens, whatever becomes of the day.
#[test]
fn what_will_be_kept_is_what_is_kept() {
    /// Whether whoever stands at this place in the town lived it, and how firmly they hold it.
    type Shape = fn(usize) -> Option<(bool, u8)>;
    let shapes: [Shape; 4] = [
        // Everybody lived it.
        |_| Some((true, 60)),
        // Told, some just at the edge of coming: a feast.
        |place| (place % 3 > 0).then_some((place == 1, 20 + (place % 2) as u8)),
        // Too few.
        |place| (place % 6 == 0).then_some((true, 80)),
        |_| None,
    ];
    let mut seen = Vec::new();
    for shape in shapes {
        let mut case = case();
        case.famine(&[(30, 12)]);
        case.close(100);
        let event = case.day().event;
        let holds: Vec<_> = case
            .here
            .iter()
            .enumerate()
            .filter_map(|(place, &id)| {
                let (lived, strength) = shape(place)?;
                let loss = lived && place % 4 == 0;
                Some((
                    id,
                    Held {
                        loss,
                        ..held(event, lived, strength)
                    },
                ))
            })
            .collect();
        case.only(&holds);
        case.world.month = 12;
        let day = case.day().clone();
        let said = case.campaign().will_keep(&case.world, &day);
        case.edit(|campaign, _| {
            for life in &mut campaign.lives {
                life.needs[2] = 0;
            }
        });
        case.keep(1);
        let campaign = case.campaign();
        let kept = campaign.special_day(TOWN).unwrap();
        assert_eq!(kept.parts, said.parts);
        assert_eq!(
            (kept.leader, kept.turns, kept.ends),
            (said.leader, said.turns, said.ends)
        );
        let company = |id: usize| campaign.lives[id].needs[2] > 0;
        for id in case.world.residents(TOWN) {
            assert_eq!(company(id), kept.part(id).is_some(), "{id}");
            let hears = kept.part(id) == Some(DayPart::Hears);
            let told = campaign
                .held_of(id, event)
                .is_some_and(|held| held.from.is_some());
            assert_eq!(hears, told);
        }
        seen.push((kept.turns, kept.ends, kept.leader.is_some()));
    }
    let every = [
        (false, false, true),
        (true, false, true),
        (false, true, true),
        (false, true, false),
    ];
    assert_eq!(seen, every);
}

/// The chronicle hears of the first one, every tenth and what changes.
#[test]
fn a_day_kept_as_every_year_is_no_news() {
    let mut case = case();
    case.famine(&[(30, 12)]);
    case.close(100);
    let mut news = Vec::new();
    for years in 1..=20 {
        // Nobody grows old enough to die here: only the day comes round.
        case.keep(years);
        if !case.campaign().is_routine(case.last_told().id) {
            news.push(years);
        }
    }
    assert_eq!(news, [1, 10, 20]);
}

#[test]
fn a_calamity_is_named_in_its_own_gender() {
    let day = |kind| KeptDay {
        town: TOWN,
        kind,
        event: 0,
        about: 11 * DAYS_PER_YEAR,
        dead: 9,
        homes: 0,
        feast: false,
        times: 0,
        last: None,
    };
    let said = |kind| (day(kind).title(), day(kind).of_title(), kind.pronoun());
    let of = |one: &str, two: &str, three| (one.to_owned(), two.to_owned(), three);
    assert_eq!(
        said(Calamity::Hunger),
        of("el hambre del año 12", "del hambre del año 12", "la")
    );
    assert_eq!(
        said(Calamity::Fire),
        of("el incendio del año 12", "del incendio del año 12", "lo")
    );
    assert_eq!(
        said(Calamity::War),
        of("la guerra del año 12", "de la guerra del año 12", "la")
    );
}

/// A war falls on the first day of a month: who turns five or sixteen with it is that age when it comes.
#[test]
fn the_evening_before_counts_the_ages_of_the_day() {
    let mut case = case();
    let war = case.tell(EventKind::War, None);
    for _ in 0..12 {
        let who = case.here.pop().unwrap();
        case.die(2 * DAYS_PER_MONTH, who, DeathCause::War, Some(war));
    }
    case.close(200);
    let homes = &case.campaign().homes;
    let mut homes = homes.iter().map(|home| home.members.clone());
    let homes = homes
        .by_ref()
        .filter(|home| home.len() > 1 && home.iter().all(|id| case.here.contains(id)));
    let children: Vec<usize> = homes.map(|home| home[0]).take(2).collect();
    let [five, sixteen] = children[..] else {
        panic!("two homes")
    };
    let month = 14;
    case.edit(|campaign, world| {
        for (id, age) in [(five, 5), (sixteen, 16)] {
            campaign.remembrance.held.remove(&id);
            world.people[id].born = month - age * 12;
        }
        campaign.day = month as u32 * DAYS_PER_MONTH - 1;
        world.month = month as u32 - 1;
    });
    let day = case.day().clone();
    let said = case.campaign().will_keep(&case.world, &day);
    assert_eq!(said.part(five), Some(DayPart::Hears));
    assert_eq!(said.part(sixteen), None);
    case.keep(1);
    let kept = case.campaign().special_day(TOWN).unwrap();
    assert_eq!(kept.parts, said.parts);
}

/// Whoever comes with a full memory hears the days of their new town once, and lets go of another's.
#[test]
fn the_days_of_their_own_town_always_fit() {
    let (mut case, [child, _, _]) = home_with_a_child(50);
    let event = case.day().event;
    let old: Vec<usize> = (0..4).map(|_| case.tell(EventKind::Fire, None)).collect();
    case.edit(|campaign, world| {
        for (&event, strength) in old.iter().zip([90, 70, 80, 95]) {
            campaign.hold(world, child, held(event, true, strength));
        }
    });
    case.keep(5);
    let holds = |case: &Case| -> Vec<usize> {
        let held = case.campaign().holds_of(child);
        held.map(|held| held.event).collect()
    };
    assert_eq!(holds(&case), [old[0], old[2], old[3], event]);
    // Faint as it is, another town's stronger memory does not push it out.
    let more = case.tell(EventKind::Fire, None);
    case.edit(|campaign, world| campaign.hold(world, child, held(more, true, 99)));
    assert_eq!(holds(&case), [old[0], old[3], event, more]);
    let told = case.campaign().remembrance_totals().told;
    case.keep(6);
    assert_eq!(case.campaign().remembrance_totals().told, told);
}
