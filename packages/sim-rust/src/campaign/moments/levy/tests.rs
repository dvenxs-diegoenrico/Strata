//! A home of savers brought to the end of a month, so each answer can be compared with what a
//! resident home does by itself.
use super::super::tests::{scenario, state};
use super::*;

mod coin;
mod seat;

const MONTH: u32 = DAYS_PER_MONTH;
const YEAR: u32 = 336;
const COINS: u64 = 100_000;

struct Case {
    world: World,
    /// The two of a couple, the first member of the home first, and the home.
    couple: [usize; 2],
    home: usize,
}

/// A couple with savings whose head is followed, on day 27, the watch finding out `watch` of a
/// thousand. The head would hide the levy at every chance, or never.
fn case(hides: bool, watch: u64) -> Case {
    let (mut world, ..) = scenario();
    let single = |female: bool| {
        let mut living = world.living.iter().copied();
        living.find(|&id| {
            let person = &world.people[id];
            person.town == 0
                && person.female == female
                && person.partner.is_none()
                && (20..40).contains(&person.age(0))
        })
    };
    let couple = [single(false).unwrap(), single(true).unwrap()];
    let mut campaign = world.campaign.take().unwrap();
    campaign.marry(&mut world, couple[0], couple[1], None);
    let home = campaign.lives[couple[0]].household;
    world.campaign = Some(campaign);
    world.follow(couple[0]).unwrap();
    let mut case = Case {
        world,
        couple,
        home,
    };
    while case.campaign().day < MONTH - 1 {
        case.world.advance_day();
    }
    case.temper(hides);
    case.rich(watch);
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

    fn temper(&mut self, hides: bool) {
        let first = self.couple[0];
        let life = &mut self.edit().lives[first];
        life.traits = [if hides { 0 } else { 255 }; 7];
        life.values = [if hides { 0 } else { 255 }; 10];
    }

    fn rich(&mut self, watch: u64) {
        let home = self.home;
        let campaign = self.edit();
        campaign.homes[home].coins = COINS;
        campaign.watch = [watch; MAX_TOWNS];
    }

    /// The next month's end, and nothing else of the month.
    fn month(&mut self, watch: u64) {
        self.rich(watch);
        self.with(|campaign, world| {
            campaign.day = (campaign.day / MONTH + 1) * MONTH;
            campaign.monthly_state(world);
        });
    }

    fn asked(&self) -> u32 {
        self.campaign().choice_totals().asked[MomentKind::Levy as usize]
    }

    fn waits(&self) -> bool {
        !self.campaign().moments.waiting.is_empty()
    }

    fn levy(&self) -> &Levy {
        match &self.campaign().moments.waiting[0].about {
            About::Levy(levy) => levy,
            other => panic!("{other:?}"),
        }
    }

    /// Month after month until the home is asked.
    fn until_asked(&mut self, watch: u64) {
        for _ in 0..60 {
            self.month(watch);
            if self.waits() {
                return;
            }
        }
        panic!("never asked");
    }

    fn coins(&self) -> u64 {
        self.campaign().homes[self.home].coins
    }

    fn answer(&mut self, option: usize) {
        self.world.answer(self.couple[0], Some(option)).unwrap();
    }

    fn told(&self) -> Vec<&str> {
        let first = self.couple[0];
        self.campaign()
            .events()
            .filter(|event| event.kind == EventKind::Choice && event.actors[..] == [first])
            .map(|event| event.text.as_str())
            .collect()
    }
}

#[test]
fn asked_once_a_year_and_the_word_stands() {
    for (hides, option) in [(false, HIDE), (true, PAY), (true, HIDE), (false, PAY)] {
        let mut case = case(hides, 0);
        case.until_asked(0);
        let asked_on = case.campaign().day;
        case.answer(option);
        let evasions = case.campaign().justice_totals().evasions;
        let (mut hidden, mut paid) = (0, 0);
        while case.campaign().day + MONTH < asked_on + YEAR {
            case.month(0);
            assert!(!case.waits(), "its word stands");
            if case.coins() == COINS {
                hidden += 1;
            } else {
                paid += 1;
            }
        }
        assert_eq!(hidden + paid, 11);
        // About one month in four gives the chance; the others are paid.
        if option == HIDE {
            assert!(hidden > 0 && paid > 0, "{hides}");
            assert!(case.campaign().justice_totals().evasions >= evasions + hidden);
        } else {
            assert_eq!(hidden, 0, "{hides}");
        }
        assert_eq!(case.asked(), 1);
        case.until_asked(0);
        assert!(case.campaign().day >= asked_on + YEAR);
        assert_eq!(case.asked(), 2);
    }
}

/// The year is counted from the day of the question, also when the answer comes a day late.
#[test]
fn a_word_lapses_on_its_day_whoever_gave_it() {
    let mut answered = case(true, 0);
    answered.until_asked(0);
    let day = answered.campaign().day;
    let mut alone = Case {
        world: answered.world.clone(),
        ..answered
    };
    let mut silent = Case {
        world: answered.world.clone(),
        ..answered
    };
    answered.answer(PAY);
    alone.world.answer(alone.couple[0], None).unwrap();
    silent.with(|campaign, world| {
        campaign.day += 1;
        campaign.settle_moments(world);
    });
    for (case, hide) in [(answered, Some(false)), (alone, None), (silent, None)] {
        let word = case.campaign().moments.levy_word.as_ref().unwrap();
        assert_eq!((word.until, word.hide), (day + YEAR, hide));
    }
}

#[test]
fn no_chance_no_question() {
    for hides in [false, true] {
        let mut case = case(hides, 0);
        let mut months = 0;
        while !case.waits() {
            case.month(0);
            months += 1;
            // A month with no chance is paid at once, and one with a chance waits.
            assert_eq!(case.coins() < COINS, !case.waits());
            assert!(months < 60);
        }
        assert_eq!(case.asked(), 1);
        // A home that owes nothing is never asked.
        let mut case = self::case(hides, 0);
        for _ in 0..24 {
            let home = case.home;
            case.edit().homes[home].coins = 100;
            case.with(|campaign, world| {
                campaign.day += MONTH;
                campaign.monthly_state(world);
            });
        }
        assert_eq!((case.asked(), case.waits()), (0, false));
    }
}

/// The coins with which the levy and its fine are worth a day of the home's bread, or just not.
fn on_the_edge(case: &Case) -> [u64; 2] {
    let bread = case.campaign().day_cost(case.home, &case.world);
    // Forty of every ten thousand above fifteen thousand are due, and three times that is the fine.
    let worth = |coins: u64| (coins - 15_000) * 40 / 10_000 * 4 >= bread;
    let enough = (15_000..).step_by(10).find(|&coins| worth(coins));
    enough.map(|coins| [coins, coins - 260]).unwrap()
}

impl Case {
    /// The next month's end with so many coins at home; what is left.
    fn month_with(&mut self, coins: u64) -> u64 {
        let home = self.home;
        self.edit().watch = [0; MAX_TOWNS];
        self.edit().homes[home].coins = coins;
        self.with(|campaign, world| {
            campaign.day = (campaign.day / MONTH + 1) * MONTH;
            campaign.monthly_state(world);
        });
        self.coins()
    }
}

/// A levy that is not worth a day's bread is never asked about: whoever is followed does what a
/// resident would, with the same dice, and no answer is noted.
#[test]
fn small_change_is_left_to_character_without_a_word() {
    for hides in [false, true] {
        let mut seat = case(hides, 0);
        let [enough, less] = on_the_edge(&seat);
        let mut resident = Case {
            world: seat.world.clone(),
            ..seat
        };
        resident.edit().followed = None;
        let mut hidden = 0;
        for _ in 0..36 {
            let left = seat.month_with(less);
            assert_eq!(left, resident.month_with(less));
            hidden += u32::from(left == less);
            assert_eq!((seat.asked(), seat.waits()), (0, false));
            assert!(seat.campaign().moments.levy_word.is_none());
            for name in ["campaign.crime", "campaign.seat"] {
                let dice = [&seat, &resident]
                    .map(|case| case.world.clone().rng.stream(name).unwrap().state());
                assert_eq!(dice[0], dice[1], "{name}");
            }
        }
        assert_eq!(hidden > 0, hides);
        // The next chance that is worth it is asked about.
        let mut months = 0;
        while !seat.waits() {
            seat.month_with(enough);
            months += 1;
            assert!(months < 60);
        }
        assert_eq!(seat.asked(), 1);
    }
}

/// The card says that the answer is good for a year, so it covers small amounts too.
#[test]
fn an_answer_covers_the_small_months_of_its_year() {
    for (hides, option) in [(false, HIDE), (true, PAY)] {
        let mut case = case(hides, 0);
        case.until_asked(0);
        let until = case.campaign().day + YEAR;
        case.answer(option);
        let less = on_the_edge(&case)[1];
        let mut hidden = 0;
        while case.campaign().day + MONTH < until {
            hidden += u32::from(case.month_with(less) == less);
            assert!(!case.waits());
        }
        assert_eq!(hidden > 0, option == HIDE);
    }
}

#[test]
fn a_game_from_before_asks_whatever_is_owed() {
    let mut case = case(true, 0);
    case.edit().surprise_level = 0;
    let less = on_the_edge(&case)[1];
    let mut months = 0;
    while !case.waits() {
        case.month_with(less);
        months += 1;
        assert!(months < 60);
    }
    assert_eq!(case.asked(), 1);
}

#[test]
fn either_of_the_couple_is_asked() {
    for hides in [false, true] {
        let mut case = case(hides, 0);
        let partner = case.couple[1];
        case.world.follow(partner).unwrap();
        // The usual answer is the first member's, whatever the partner is like.
        let life = &mut case.edit().lives[partner];
        life.traits = [if hides { 255 } else { 0 }; 7];
        life.values = [if hides { 255 } else { 0 }; 10];
        case.until_asked(0);
        assert_eq!(case.world.moment_kind(partner), Some(MomentKind::Levy));
        let waiting = &case.campaign().moments.waiting;
        assert_eq!(waiting.len(), 1);
        assert_eq!(waiting[0].usual == HIDE, hides);
        case.world.answer(partner, Some(PAY)).unwrap();
        assert!(case.coins() < COINS);
    }
}

#[test]
fn another_life_is_asked_afresh() {
    let mut case = case(true, 0);
    let [first, partner] = case.couple;
    case.until_asked(0);
    case.answer(PAY);
    let day = case.campaign().day;
    case.world.follow(partner).unwrap();
    assert!(case.campaign().moments.levy_word.is_none());
    case.until_asked(0);
    assert!(case.campaign().day < day + YEAR);
    assert_eq!(case.asked(), 2);
    // Left behind with the question open, the partner decides alone: it is not the word of the
    // life followed now.
    case.world.follow(first).unwrap();
    case.with(|campaign, world| campaign.settle_moments(world));
    assert!(!case.waits());
    assert!(case.campaign().moments.levy_word.is_none());
}

/// The followed head moves to a new home, and back to the old one when `back`.
fn moved(back: bool) -> Case {
    let mut case = case(true, 0);
    case.until_asked(0);
    case.answer(PAY);
    let (old, first) = (case.home, case.couple[0]);
    case.home = case.with(|campaign, _| {
        let new = campaign.new_home(campaign.homes[old].town);
        campaign.move_home(first, new);
        if back {
            campaign.move_home(first, old);
            // The first of the home once more, whose character it follows.
            campaign.homes[old].members.sort_by_key(|&id| id != first);
        }
        if back {
            old
        } else {
            new
        }
    });
    case
}

#[test]
fn moving_home_ends_the_word_for_good() {
    for back in [false, true] {
        let mut case = moved(back);
        let day = case.campaign().day;
        case.until_asked(0);
        assert!(case.campaign().day < day + YEAR, "{back}");
        assert_eq!(case.asked(), 2);
    }
}

#[test]
fn printing_does_not_say_whether_it_is_found_out() {
    let shown = [0, 1].map(|noticed| {
        let mut case = case(true, 0);
        case.until_asked(0);
        let campaign = case.edit();
        if let About::Levy(levy) = &mut campaign.moments.waiting[0].about {
            levy.noticed = noticed == 1;
        }
        let printed = format!("{:?}", campaign.moments);
        assert!(printed.contains("Levy"));
        (printed, case.world.moment(case.couple[0]))
    });
    assert_eq!(shown[0], shown[1]);
}

#[test]
fn the_card_says_what_is_owed_the_fine_and_the_risk() {
    for (watch, risk) in [(0, Risk::Low), (200, Risk::Medium), (500, Risk::High)] {
        let mut case = case(true, 0);
        case.until_asked(0);
        let due = case.levy().due;
        case.edit().watch = [watch; MAX_TOWNS];
        let card = case.world.moment(case.couple[0]).unwrap();
        assert!(card.situation.contains(&format!("debe {due} monedas")));
        assert!(card.situation.contains("un año"));
        let [pay, hide] = &card.options[..] else {
            panic!("two answers")
        };
        assert_eq!((pay.label, pay.risk), ("Pagarlo", Risk::Low));
        assert_eq!((hide.label, hide.risk), ("Esconder los ahorros", risk));
        assert!(hide.cost.contains(&(3 * due).to_string()), "{}", hide.cost);
    }
}
