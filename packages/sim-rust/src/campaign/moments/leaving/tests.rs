//! A town two months into a crisis, brought to the end of the third beside a followed home that
//! is the only one that may leave it.
use super::super::tests::{scenario, state};
use super::*;
use crate::demo_world::Decree;

mod alike;
mod answers;

const MONTH: u32 = DAYS_PER_MONTH;
const RELOCATED: EventKind = EventKind::Relocation;

#[derive(Clone)]
struct Case {
    world: World,
    /// The followed life, head of its home.
    head: usize,
    home: usize,
    origin: usize,
    destination: usize,
}

/// Day 27.
fn eve() -> Case {
    let (mut world, ..) = scenario();
    while world.campaign.as_ref().unwrap().day < MONTH - 1 {
        world.advance_day();
    }
    let campaign = world.campaign.as_mut().unwrap();
    // A town with a neighbour on its island that could take anyone.
    let neighbour = |origin: usize| {
        let mut towns = 0..campaign.town_count;
        towns.find(|&town| town != origin && campaign.island(town) == campaign.island(origin))
    };
    let (origin, destination) = (0..campaign.town_count)
        .find_map(|town| Some((town, neighbour(town)?)))
        .unwrap();
    let mut homes = campaign.active_homes.iter().copied();
    let home = homes
        .find(|&home| {
            let family = &campaign.homes[home];
            let adult = |&id: &usize| world.people[id].age(world.month) >= 20;
            family.town == origin
                && family.members.len() > 2
                && family.members[..2].iter().all(adult)
        })
        .unwrap();
    campaign.homes[home].coins = 0;
    let [head, partner] = [0, 1].map(|nth| campaign.homes[home].members[nth]);
    world.people[head].partner = Some(partner);
    world.people[partner].partner = Some(head);
    campaign.crisis[origin] = 2;
    world.towns[origin].order = Some((Decree::Drought, 99));
    for town in 0..campaign.town_count {
        if town != origin && town != destination {
            world.towns[town].capacity = 0;
        }
    }
    world.towns[destination].capacity = 2_000;
    world.towns[destination].weather = 100;
    world.follow(head).unwrap();
    let mut case = Case {
        world,
        head,
        home,
        origin,
        destination,
    };
    case.hold_the_rest();
    case
}

/// The question waits, on the evening of day 28, and character would go.
fn case() -> Case {
    let mut case = eve();
    case.world.advance_day();
    assert_eq!(case.world.moment_kind(case.head), Some(MomentKind::Leaving));
    case.edit().moments.waiting[0].usual = GO;
    case.hold_the_rest();
    case
}

impl Case {
    fn campaign(&self) -> &Campaign {
        self.world.campaign.as_ref().unwrap()
    }

    fn edit(&mut self) -> &mut Campaign {
        self.world.campaign.as_mut().unwrap()
    }

    /// Every other home, also those formed since, has just moved.
    fn hold_the_rest(&mut self) {
        let home = self.home;
        let campaign = self.edit();
        for other in (0..campaign.homes.len()).filter(|&other| other != home) {
            campaign.moved.insert(other, 1);
        }
    }

    /// Lets the campaign act on the world it belongs to.
    fn with<T>(&mut self, act: impl FnOnce(&mut Campaign, &mut World) -> T) -> T {
        let mut campaign = self.world.campaign.take().unwrap();
        let done = act(&mut campaign, &mut self.world);
        self.world.campaign = Some(campaign);
        done
    }

    /// The departures of this month, and nothing else of its last day; the crisis goes on.
    fn month(&mut self, month: u32) {
        let origin = self.origin;
        self.edit().crisis[origin] = 3;
        self.with(|campaign, world| {
            campaign.day = month * MONTH;
            campaign.monthly_leavings(world);
        });
    }

    fn asked_times(&self) -> u32 {
        self.campaign().choice_totals().asked[MomentKind::Leaving as usize]
    }

    fn answer(&mut self, option: usize) -> Result<(), &'static str> {
        self.world.answer(self.head, Some(option))
    }

    fn town(&self, home: usize) -> usize {
        self.campaign().homes[home].town
    }

    fn members(&self, home: usize) -> Vec<usize> {
        self.campaign().homes[home].members.clone()
    }

    fn dice(&self, name: &'static str) -> [u32; 4] {
        self.world.clone().rng.stream(name).unwrap().state()
    }

    fn last(&self) -> &Event {
        self.campaign().events.last().unwrap()
    }

    /// Another home of the town in crisis that may leave it, richer than the followed one.
    fn second(&mut self) -> usize {
        let (first, origin) = (self.home, self.origin);
        let campaign = self.edit();
        let mut homes = campaign.active_homes.iter().copied();
        let second = homes
            .find(|&home| home != first && campaign.homes[home].town == origin)
            .unwrap();
        campaign.moved.remove(&second);
        campaign.homes[second].coins = 1_000_000;
        second
    }

    /// Leaves the destination with places for this many more people.
    fn places(&mut self, count: usize) {
        let town = &mut self.world.towns[self.destination];
        town.capacity = town.population + count as u32;
    }
}

/// Everything outside the dice that leaving or staying can touch.
fn whole(case: &Case) -> impl PartialEq + std::fmt::Debug {
    let campaign = case.campaign();
    let events = campaign
        .events()
        .map(|e| (e.day, e.kind, e.text.clone(), e.cause));
    let people = case.world.people.iter();
    (
        state(&case.world, case.head),
        case.world.towns.clone(),
        campaign.homes.iter().map(|h| h.town).collect::<Vec<_>>(),
        people.map(|p| (p.town, p.died)).collect::<Vec<_>>(),
        (campaign.practitioners, campaign.crisis),
        (campaign.moved.clone(), campaign.moments.stays.clone()),
        (
            campaign.migration_totals,
            campaign.moments.harmless.clone(),
            crate::replay::state_digest(&case.world),
        ),
        events.collect::<Vec<_>>(),
    )
}

#[test]
fn staying_gives_a_year_of_peace() {
    let mut case = case();
    let home = case.home;
    case.answer(STAY).unwrap();
    assert_eq!(case.town(home), case.origin);
    let mut asks = |month: u32| {
        let before = (case.asked_times(), case.dice("campaign.surprises"));
        // A home that stays does not use up the month either: another one could go.
        case.month(month);
        let asked = case.asked_times() > before.0;
        assert_eq!(case.dice("campaign.surprises") != before.1, asked);
        asked
    };
    assert!((2..=12).all(|month| !asks(month)));
    assert!(asks(13));
    // What has lapsed is not kept.
    assert!(case.campaign().moments.stays.is_empty());
}

#[test]
fn a_home_in_peace_does_not_use_up_the_month() {
    let mut case = case();
    let second = case.second();
    let head = case.members(second)[0];
    case.answer(STAY).unwrap();
    // A town this small sends one a month, and one that stays counts.
    case.world.towns[case.origin].population = 399;
    let told = case.campaign().events.len();
    case.month(2);
    let events = &case.campaign().events[told..];
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].actors[0], head);
}

#[test]
fn a_home_that_was_asked_uses_up_the_month() {
    for option in [GO, STAY] {
        let mut case = eve();
        let second = case.second();
        case.world.towns[case.origin].population = 399;
        case.month(1);
        assert_eq!(case.asked_times(), 1);
        case.answer(option).unwrap();
        assert_eq!(case.town(second), case.origin);
        assert!(!case.campaign().moments.stays.contains_key(&second));
    }
}

#[test]
fn a_home_that_moves_by_any_road_forgets_that_it_stayed() {
    for road in ["migrates", "is chartered", "is moved", "stays"] {
        let mut case = case();
        case.answer(STAY).unwrap();
        let (home, head, destination) = (case.home, case.head, case.destination);
        assert_eq!(case.campaign().moments.stays.get(&home), Some(&13));
        match road {
            "migrates" => {
                case.with(|campaign, world| campaign.migrate(world, home, destination, 1))
            }
            "is chartered" => {
                case.with(|campaign, world| campaign.rehome(world, home, destination));
            }
            "is moved" => drop(case.world.relocate_household(head, destination).unwrap()),
            _ => {}
        }
        let kept = case.campaign().moments.stays.contains_key(&home);
        assert_eq!(kept, road == "stays", "{road}");
    }
}

#[test]
fn either_of_the_couple_is_asked() {
    let base = eve();
    let members = base.members(base.home);
    let partner = base.world.people[base.head].partner.unwrap();
    for id in members {
        let mut case = base.clone();
        case.world.follow(id).unwrap();
        case.world.advance_day();
        let speaks = id == base.head || id == partner;
        assert_eq!(case.world.moment(id).is_some(), speaks);
        assert_eq!(case.asked_times(), u32::from(speaks));
        if speaks {
            case.world.answer(id, Some(GO)).unwrap();
        }
        // Nobody waits for whoever cannot speak for the home.
        let settled = case.town(case.home) == case.destination
            || case.campaign().moments.stays.contains_key(&case.home);
        assert!(settled);
    }
}

#[test]
fn a_child_at_the_head_of_a_home_is_not_asked() {
    let mut case = eve();
    case.world.people[case.head].born = case.world.month as i32 - 15 * 12;
    case.month(1);
    assert_eq!(case.asked_times(), 0);
    assert!(case.campaign().moments.waiting.is_empty());
    assert_eq!(case.last().actors[0], case.head);
}

#[test]
fn a_card_with_two_options_refuses_a_third() {
    let mut case = case();
    let card = case.world.moment(case.head).unwrap();
    let labels: Vec<_> = card.options.iter().map(|option| option.label).collect();
    assert_eq!(labels, ["Marcharse", "Quedarse"]);
    assert!(card.options.iter().all(|option| option.blocked.is_none()));
    let before = whole(&case);
    assert_eq!(case.answer(2), Err("Opción desconocida."));
    assert_eq!(whole(&case), before);
    assert!(case.world.moment(case.head).is_some());
    case.answer(STAY).unwrap();
}

#[test]
fn the_card_says_how_long_where_to_who_is_there_and_what_is_missing() {
    let mut case = case();
    let (origin, destination) = (case.origin, case.destination);
    let members = case.members(case.home);
    for &id in &members {
        case.edit().lives[id].opinions.clear();
    }
    let shown = |case: &Case| case.world.moment(case.head).unwrap().situation;
    let text = shown(&case);
    for part in [
        format!("La crisis de {} dura ya 3 meses", TOWN_NAMES[origin]),
        format!("marcharse a {}", TOWN_NAMES[destination]),
        format!("En {} hay sequía", TOWN_NAMES[origin]),
        format!(
            "En {} no faltan ni la comida ni el agua.",
            TOWN_NAMES[destination]
        ),
        "Allí no vive nadie a quien en casa se aprecie.".into(),
    ] {
        assert!(text.contains(&part), "{text}");
    }
    assert!(!text.contains('{'), "{text}");
    // Someone two of them like is one person; someone they dislike is none.
    let there: Vec<_> = case.world.residents(destination).take(3).collect();
    case.edit().lives[members[0]].opinions = vec![(there[0], 9), (there[1], -9)];
    case.edit().lives[members[1]].opinions = vec![(there[0], 9)];
    assert!(shown(&case).contains("Allí vive una persona a la que"));
    case.edit().lives[members[1]].opinions = vec![(there[2], 9)];
    assert!(shown(&case).contains("Allí viven 2 personas a las que"));
    // All that a town can lack.
    let daily = &mut case.edit().markets[origin].daily;
    daily.missing_grain = daily.demand / 10;
    let short = format!("En {} hay sequía y escasea la comida.", TOWN_NAMES[origin]);
    assert!(shown(&case).contains(&short), "{}", shown(&case));
    assert_eq!(
        town_state(origin, [true; 3]),
        format!(
            "En {} hay sequía, escasea la comida y queda poca agua en los pozos.",
            TOWN_NAMES[origin]
        )
    );
}

#[test]
fn printing_does_not_say_what_character_would_do() {
    let printed = [GO, STAY].map(|usual| {
        let mut case = case();
        case.edit().moments.waiting[0].usual = usual;
        let card = case.world.moment(case.head);
        (format!("{:?}", case.campaign().moments), card)
    });
    assert!(printed[0].0.contains("Leaving"));
    assert_eq!(printed[0], printed[1]);
}
