//! A home that could not pay its bread, brought to the end of a month beside the followed one,
//! which has coin and thinks well of it.
use super::super::tests::{opinion, scenario, state};
use super::*;

mod again;
mod alike;
mod answers;
mod loan;

const MONTH: u32 = DAYS_PER_MONTH;
const COINS: u64 = 100_000;
/// What the asker thinks of the one asked before anything happens, and the other way round.
const REGARD: [i8; 2] = [10, 60];

#[derive(Clone)]
struct Case {
    world: World,
    asker: usize,
    asked: usize,
    /// Of the asker, and of the one asked.
    homes: [usize; 2],
}

/// Day 27: nobody else is hungry, and nobody else thinks anything of the asker.
fn eve() -> Case {
    let (mut world, asked, _) = scenario();
    while world.campaign.as_ref().unwrap().day < MONTH - 1 {
        world.advance_day();
    }
    let mut campaign = world.campaign.take().unwrap();
    // The one asked rules a town, and a followed ruler gives their own orders: here nobody gives any.
    campaign.quiet_rulers = true;
    let rich = campaign.lives[asked].household;
    let town = campaign.homes[rich].town;
    let mut homes = campaign.active_homes.iter().copied();
    let poor = homes
        .find(|&home| {
            let family = &campaign.homes[home];
            home != rich && family.town == town && family.members.len() > 2
        })
        .unwrap();
    for life in &mut campaign.lives {
        life.hunger = 0;
        life.unfed_unaffordable = 0;
    }
    for &id in &campaign.homes[poor].members.clone() {
        campaign.lives[id].hunger = 30;
        campaign.lives[id].unfed_unaffordable = 5;
    }
    campaign.homes[poor].coins = 0;
    campaign.homes[rich].coins = COINS;
    let asker = campaign.pleader(&world, poor).unwrap();
    for life in &mut campaign.lives {
        life.opinions.retain(|(peer, _)| *peer != asker);
    }
    campaign.lives[asker].opinions = vec![(asked, REGARD[0])];
    campaign.lives[asked].opinions = vec![(asker, REGARD[1])];
    world.campaign = Some(campaign);
    Case {
        world,
        asker,
        asked,
        homes: [poor, rich],
    }
}

/// The question waits, on the evening of day 28.
fn case() -> Case {
    let mut case = eve();
    case.world.advance_day();
    assert_eq!(case.world.moment_kind(case.asked), Some(MomentKind::Plea));
    // What the answer does by itself, without what everyone feels once the day is judged: a life
    // with feelings is compared with a resident's in `alike.rs`.
    case.edit().psyche = Default::default();
    case
}

impl Case {
    fn campaign(&self) -> &Campaign {
        self.world.campaign.as_ref().unwrap()
    }

    fn edit(&mut self) -> &mut Campaign {
        self.world.campaign.as_mut().unwrap()
    }

    /// Lets the campaign act on the world it belongs to.
    fn with<T>(&mut self, act: impl FnOnce(&mut Campaign, &mut World) -> T) -> T {
        let mut campaign = self.world.campaign.take().unwrap();
        let done = act(&mut campaign, &mut self.world);
        self.world.campaign = Some(campaign);
        done
    }

    /// The end of this month, and nothing else of its day.
    fn month(&mut self, day: u32) {
        assert!(day.is_multiple_of(MONTH));
        self.with(|campaign, world| {
            campaign.day = day;
            campaign.monthly_pleas(world);
        });
    }

    fn asked_times(&self) -> u32 {
        self.campaign().choice_totals().asked[MomentKind::Plea as usize]
    }

    fn amount(&self) -> u64 {
        match self.campaign().moments.waiting[0].about {
            About::Plea { amount, .. } => amount,
            ref other => panic!("{other:?}"),
        }
    }

    fn answer(&mut self, option: usize) -> Result<(), &'static str> {
        self.world.answer(self.asked, Some(option))
    }

    fn coins(&self) -> [u64; 2] {
        self.homes.map(|home| self.campaign().homes[home].coins)
    }

    /// What the asker thinks of the one asked, and the other way round.
    fn regard(&self) -> [i8; 2] {
        [
            opinion(&self.world, self.asker, self.asked),
            opinion(&self.world, self.asked, self.asker),
        ]
    }

    fn last(&self) -> &Event {
        self.campaign().events.last().unwrap()
    }

    fn dice(&self, name: &'static str) -> [u32; 4] {
        self.world.clone().rng.stream(name).unwrap().state()
    }

    /// Another adult of this town, from a home that is neither of the two, with coin.
    fn other(&mut self, town: usize, nth: usize) -> usize {
        let campaign = self.world.campaign.as_ref().unwrap();
        let mut heads = campaign.active_homes.iter().filter_map(|&home| {
            let family = &campaign.homes[home];
            let head = family.members[0];
            (!self.homes.contains(&home)
                && family.town == town
                && self.world.people[head].age(self.world.month) >= 16)
                .then_some(head)
        });
        let id = heads.nth(nth).unwrap();
        let home = campaign.lives[id].household;
        self.edit().homes[home].coins = COINS;
        id
    }

    fn likes(&mut self, id: usize, points: i8) {
        let asker = self.asker;
        self.edit().lives[id].opinions = vec![(asker, points)];
    }

    fn chosen(&self) -> Option<usize> {
        self.campaign().kindest(&self.world, self.asker, 1_000)
    }
}

#[test]
fn the_one_who_likes_them_best_is_asked() {
    let mut case = eve();
    let town = case.world.people[case.asked].town;
    assert_eq!(case.chosen(), Some(case.asked));
    let [a, b] = [0, 1].map(|nth| case.other(town, nth));
    let far = case.other((town + 1) % 5, 0);
    case.likes(far, 100);
    assert_eq!(case.chosen(), Some(case.asked), "another town");
    // Someone of their own home.
    let mate = *case.campaign().homes[case.homes[0]]
        .members
        .iter()
        .find(|&&id| id != case.asker)
        .unwrap();
    case.likes(mate, 100);
    assert_eq!(case.chosen(), Some(case.asked), "the same home");
    case.likes(a, 61);
    assert_eq!(case.chosen(), Some(a));
    case.likes(b, 61);
    assert_eq!(case.chosen(), Some(a.min(b)), "the lowest id");
    // Without twice the coins, or asked not long ago, they are passed over.
    let home = case.campaign().lives[a.min(b)].household;
    case.edit().homes[home].coins = 1_999;
    assert_eq!(case.chosen(), Some(a.max(b)));
    case.edit().homes[home].coins = 2_000;
    assert_eq!(case.chosen(), Some(a.min(b)));
    let day = case.campaign().day;
    case.edit().moments.asked_until.insert(home, day + 1);
    assert_eq!(case.chosen(), Some(a.max(b)));
    case.edit().moments.asked_until.insert(home, day);
    assert_eq!(case.chosen(), Some(a.min(b)));
    // A child does not lend the coins of the home.
    let born = case.world.people[a.min(b)].born;
    case.world.people[a.min(b)].born = case.world.month as i32 - 15 * 12;
    assert_eq!(case.chosen(), Some(a.max(b)));
    case.world.people[a.min(b)].born = born;
    for points in [0, -20] {
        for id in [a, b, case.asked] {
            case.likes(id, points);
        }
        assert_eq!(case.chosen(), None);
    }
}

#[test]
fn the_oldest_adult_of_a_home_that_went_unfed_asks() {
    let mut case = eve();
    let poor = case.homes[0];
    let members = case.campaign().homes[poor].members.clone();
    let oldest = |case: &Case| {
        let born = |id: usize| case.campaign().lives[id].born_day;
        members.iter().copied().min_by_key(|&id| (born(id), id))
    };
    let pleader = |case: &Case| case.campaign().pleader(&case.world, poor);
    assert_eq!(Some(case.asker), oldest(&case));
    // The hunger of one of them is enough, whoever it is.
    for &id in &members {
        case.edit().lives[id].hunger = 0;
    }
    assert_eq!(pleader(&case), None);
    let last = *members.last().unwrap();
    case.edit().lives[last].hunger = 1;
    assert_eq!(pleader(&case), Some(case.asker));
    // A town without grain is no reason to ask for coins.
    case.edit().lives[last].unfed_unaffordable = 0;
    case.edit().lives[last].unfed_no_grain = 9;
    assert_eq!(pleader(&case), None);
    case.edit().lives[last].unfed_unaffordable = 1;
    for &id in &members {
        case.world.people[id].born = case.world.month as i32 - 15 * 12;
    }
    assert_eq!(pleader(&case), None, "children do not ask");
}

#[test]
fn nobody_is_asked_twice_in_a_season() {
    let mut case = case();
    let mut asks = |day: u32| {
        let before = (case.asked_times(), case.dice("campaign.surprises"));
        case.month(day);
        let asked = case.asked_times() > before.0;
        // One throw for each plea that finds someone, and none for the rest.
        assert_eq!(case.dice("campaign.surprises") != before.1, asked);
        asked
    };
    assert!(!asks(2 * MONTH) && !asks(3 * MONTH));
    // Eighty-four days after the question, answered or not.
    assert!(asks(4 * MONTH));
    assert!(!asks(5 * MONTH) && !asks(6 * MONTH));
    assert_eq!(case.campaign().moments.asked_until.len(), 1);
    let poor = case.homes[0];
    for id in case.campaign().homes[poor].members.clone() {
        case.edit().lives[id].hunger = 0;
    }
    case.month(7 * MONTH);
    assert!(case.campaign().moments.asked_until.is_empty());
}

/// Two hungry homes and one that likes both: the coins are not promised twice.
#[test]
fn one_home_is_not_asked_by_two_on_a_day() {
    let mut case = eve();
    let town = case.world.people[case.asked].town;
    let second = case.other(town, 0);
    let home = case.campaign().lives[second].household;
    case.edit().homes[home].coins = 0;
    let life = &mut case.edit().lives[second];
    (life.hunger, life.unfed_unaffordable) = (30, 5);
    let second = case.campaign().pleader(&case.world, home).unwrap();
    let asked = case.asked;
    case.edit().lives[asked].opinions.push((second, 60));
    for id in case.world.living.clone() {
        if id != asked {
            let opinions = &mut case.edit().lives[id].opinions;
            opinions.retain(|(peer, _)| *peer != second);
        }
    }
    case.month(MONTH);
    assert_eq!(case.asked_times(), 1);
    let About::Plea { asker, .. } = case.campaign().moments.waiting[0].about else {
        panic!("a plea")
    };
    // Homes ask in the order of their ids.
    let expected = if case.homes[0] < home {
        case.asker
    } else {
        second
    };
    assert_eq!(asker, expected);
}

#[test]
fn a_hungry_followed_home_asks_by_itself() {
    let mut case = eve();
    case.world.follow(case.asker).unwrap();
    case.world.advance_day();
    assert_eq!(case.world.moment_kind(case.asker), None);
    assert_eq!(case.asked_times(), 0);
    let texts = ["dio", "prestó", "no ayudó"];
    let told = |event: &&Event| {
        event.actors[..] == [case.asked, case.asker]
            && texts.iter().any(|text| event.text.contains(text))
    };
    assert_eq!(case.campaign().events().filter(told).count(), 1);
}

#[test]
fn printing_does_not_say_what_character_would_do() {
    let printed = [GIVE, REFUSE].map(|usual| {
        let mut case = case();
        case.edit().moments.waiting[0].usual = usual;
        format!("{:?}", case.campaign().moments)
    });
    assert!(printed[0].contains("Plea"));
    assert_eq!(printed[0], printed[1]);
}

#[test]
fn the_card_says_who_how_many_how_long_and_what_they_think() {
    let mut case = case();
    let members = case.campaign().homes[case.homes[0]].members.clone();
    let amount = case.amount();
    let card = case.world.moment(case.asked).unwrap();
    let days = members
        .iter()
        .map(|&id| case.campaign().lives[id].unfed_unaffordable)
        .max()
        .unwrap();
    for part in [
        case.world.people[case.asker].name(case.asker),
        format!("{amount} monedas"),
        format!("son {}", members.len()),
        format!("{days} días"),
        "Te mira con buenos ojos.".into(),
    ] {
        assert!(card.situation.contains(&part), "{}", card.situation);
    }
    assert!(!card.situation.contains('{'), "{}", card.situation);
    let labels: Vec<_> = card.options.iter().map(|option| option.label).collect();
    assert_eq!(labels, ["Dárselas", "Prestárselas", "Negarse"]);
    assert!(card.options.iter().all(|option| option.blocked.is_none()));
    let terms = format!("te deberá {} en 28 días", amount + amount / 10);
    assert!(
        card.options[LEND].cost.contains(&terms),
        "{:?}",
        card.options
    );
    // One person alone, one day.
    let (asker, home) = (case.asker, case.homes[0]);
    case.edit().homes[home].members = vec![asker];
    case.edit().lives[asker].unfed_unaffordable = 1;
    let card = case.world.moment(case.asked).unwrap();
    assert!(
        card.situation
            .contains("Vive sin nadie más y ha pasado un día"),
        "{}",
        card.situation
    );
}
