//! What a town's table for the hungry is to whoever begins it, eats at it, keeps it or pays for it, and
//! what is left of it when it is missed or ends (`customs/`).
use super::super::super::customs::Asked;
use super::stress::feel;
use super::*;
use Feeling::{Fear, Gratitude, Joy};

pub(super) const TOWN: usize = 0;
pub(super) const YES: usize = 0;
pub(super) const NO: usize = 1;
pub(super) const NOBODY: [usize; 0] = [];

/// The first town, where nobody is hungry or known to anybody and every home has bread for a year.
pub(super) struct Case {
    pub(super) world: World,
    /// Adults of the town, each of a different home.
    pub(super) adults: Vec<usize>,
}

pub(super) fn case() -> Case {
    let world = island(1_100);
    let adults = neighbours(&world, TOWN, 12);
    Case { world, adults }.fed()
}

impl Case {
    pub(super) fn fed(mut self) -> Self {
        for &id in &self.adults {
            aged(&mut self.world, id, 40);
        }
        let campaign = campaign(&mut self.world);
        for life in &mut campaign.lives {
            life.hunger = 0;
            life.traits[3] = 0;
        }
        for home in campaign.active_homes.clone() {
            campaign.homes[home].coins = 365 * campaign.bread_cost(home);
        }
        campaign.markets[TOWN].grain = 100_000;
        self
    }

    pub(super) fn campaign(&self) -> &Campaign {
        self.world.campaign().unwrap()
    }

    /// Somebody went hungry, and it has been judged. Nobody feels anything of it any more.
    pub(super) fn went_hungry(&mut self, who: usize) -> usize {
        let told = tell(&mut self.world, EventKind::Hunger, TOWN, &[who]);
        self.forget();
        told
    }

    pub(super) fn forget(&mut self) {
        let campaign = campaign(&mut self.world);
        let people: Vec<usize> = (0..campaign.lives.len()).collect();
        campaign.psyche_forget(&people);
        for mind in &mut campaign.psyche.minds {
            mind.stirred = None;
        }
    }

    /// Begins one over a hunger. Nobody has judged it yet.
    pub(super) fn begins(&mut self, who: usize, cause: usize, kind: CustomKind) -> usize {
        let otherwise = None;
        let ask = Asked::Begin {
            kind,
            cause,
            otherwise,
        };
        with(&mut self.world, |campaign, world| {
            campaign.act_custom(world, who, ask, YES, true)
        });
        self.last()
    }

    pub(super) fn last(&self) -> usize {
        let last = self
            .campaign()
            .events
            .iter()
            .rfind(|of| of.kind == EventKind::Custom);
        last.unwrap().id
    }

    /// The first adult keeps one over the hunger of the second, and nobody feels anything of it any
    /// more. Those who think well of them pay.
    pub(super) fn kept(payers: &[usize]) -> Self {
        let mut case = case();
        let hungry = case.went_hungry(case.adults[1]);
        case.begins(case.adults[0], hungry, CustomKind::FirstCatch);
        for &place in payers {
            case.likes(case.adults[place], case.adults[0], 20);
        }
        case.forget();
        case
    }

    /// Somebody begins one over the hunger of another. Nobody has judged it yet.
    pub(super) fn begun(&mut self, founder: usize, hungry: usize) -> usize {
        let cause = self.went_hungry(hungry);
        self.begins(founder, cause, CustomKind::FirstCatch)
    }

    /// Somebody of age who lives with this one.
    pub(super) fn grown_at_home(&mut self, who: usize) -> usize {
        let mate = self.at_home(who)[0];
        aged(&mut self.world, mate, 30);
        mate
    }

    pub(super) fn likes(&mut self, who: usize, keeper: usize, opinion: i8) {
        campaign(&mut self.world).lives[who].opinions = vec![(keeper, opinion)];
    }

    pub(super) fn hungry(&mut self, who: &[usize]) {
        for &id in who {
            campaign(&mut self.world).lives[id].hunger = 40;
        }
    }

    pub(super) fn custom(&self) -> &Custom {
        self.campaign().customs(TOWN).next().unwrap()
    }

    /// The next day of the table comes, as `advance_day` has it, and is not over yet.
    pub(super) fn comes(&mut self) -> usize {
        let days = self.campaign().days_to_table(self.custom());
        with(&mut self.world, |campaign, world| {
            campaign.day += days;
            world.month = campaign.day / DAYS_PER_MONTH;
            let thought = campaign.thought_before_tables(world);
            campaign.lay_tables(world);
            campaign.psyche_fed(thought);
        });
        self.last()
    }

    pub(super) fn lay(&mut self) -> usize {
        let told = self.comes();
        day_ends(&mut self.world);
        told
    }

    pub(super) fn no_bread(&mut self) {
        campaign(&mut self.world).markets[TOWN].grain = 0;
    }

    pub(super) fn goes(&mut self, who: usize) {
        dies(&mut self.world, who, DeathCause::OldAge, None);
        self.forget();
    }

    pub(super) fn felt(&self, person: usize) -> Vec<(Feeling, u8)> {
        let felt = Feeling::ALL
            .into_iter()
            .zip(mind(&self.world, person).feelings);
        felt.filter(|&(_, level)| level > 0).collect()
    }

    /// Everybody who feels something, but these.
    pub(super) fn moved_but(&self, but: &[usize]) -> Vec<usize> {
        let all = 0..self.campaign().lives.len();
        all.filter(|id| !but.contains(id) && !self.felt(*id).is_empty())
            .collect()
    }

    pub(super) fn remembered(&self, person: usize) -> Vec<(usize, Feeling)> {
        let memories = mind(&self.world, person).memories.iter();
        memories.map(|of| (of.event, of.feeling)).collect()
    }

    /// The home of these but for them.
    pub(super) fn at_home(&self, who: usize) -> Vec<usize> {
        let campaign = self.campaign();
        let members = &campaign.homes[campaign.lives[who].household].members;
        members.iter().copied().filter(|&id| id != who).collect()
    }
}

#[test]
fn whoever_begins_one_is_proud_and_whoever_was_hungry_thanks_them() {
    let mut case = case();
    let (founder, hungry) = (case.adults[0], case.adults[1]);
    let cause = case.went_hungry(hungry);
    let begun = case.begins(founder, cause, CustomKind::FirstCatch);
    feel(&mut case.world, founder, Fear, 50);
    day_ends(&mut case.world);
    assert_eq!(case.felt(founder), [(Joy, 60), (Fear, 30)]);
    assert_eq!(case.felt(hungry), [(Gratitude, 50)]);
    assert_eq!(case.moved_but(&[founder, hungry]), NOBODY);
    assert_eq!(case.remembered(founder), [(begun, Joy)]);
    assert_eq!(case.remembered(hungry), [(begun, Gratitude)]);
    let memory = |id| &mind(&case.world, id).memories[0];
    assert_eq!(memory(founder).blame, Blame::Myself);
    assert_eq!(memory(hungry).blame, Blame::Person(founder));
    assert!(!memory(founder).formative && !memory(hungry).formative);
    // They think the better of them, as for any other good turn.
    let campaign = case.campaign();
    assert_eq!(campaign.opinion_of(hungry, founder), 6);
    assert_eq!(campaign.opinion_reason(hungry, founder), Some(begun));
}

/// Also when they live together: neither is judged as the other's family.
#[test]
fn whoever_was_hungry_at_home_thanks_them_and_whoever_was_it_themselves_is_proud() {
    let mut case = case();
    let founder = case.adults[0];
    let mate = housemate(&case.world, founder);
    let cause = case.went_hungry(mate);
    case.begins(founder, cause, CustomKind::FirstCatch);
    day_ends(&mut case.world);
    assert_eq!(case.felt(founder), [(Joy, 60)]);
    assert_eq!(case.felt(mate), [(Gratitude, 50)]);
    assert_eq!(case.moved_but(&[founder, mate]), NOBODY);

    let mut case = self::case();
    let founder = case.adults[0];
    let cause = case.went_hungry(founder);
    case.begins(founder, cause, CustomKind::FirstCatch);
    day_ends(&mut case.world);
    assert_eq!(case.felt(founder), [(Joy, 60)]);
    assert_eq!(case.moved_but(&[founder]), NOBODY);
}

#[test]
fn whoever_died_of_the_hunger_thanks_nobody() {
    let mut case = case();
    let (founder, dead) = (case.adults[0], case.adults[1]);
    let cause = dies(&mut case.world, dead, DeathCause::Hunger, None);
    case.forget();
    case.begins(founder, cause, CustomKind::LastLoaves);
    day_ends(&mut case.world);
    assert_eq!(case.felt(founder), [(Joy, 60)]);
    assert_eq!(case.moved_but(&[founder]), NOBODY);
}

/// The followed life says yes the evening before, and it is judged with the next day; a resident
/// begins one at the end of the month. It is the same.
#[test]
fn a_resident_who_begins_one_feels_what_the_followed_life_does() {
    let felt = |chosen: bool| {
        let mut case = case();
        let (founder, hungry) = (case.adults[0], case.adults[1]);
        let cause = case.went_hungry(hungry);
        if chosen {
            case.begins(founder, cause, CustomKind::LastLoaves);
            campaign(&mut case.world).day += 1;
        } else {
            let dead = case.adults[2];
            dies(&mut case.world, dead, DeathCause::Hunger, None);
            case.forget();
            with(&mut case.world, |campaign, world| {
                campaign.lives[founder].traits[3] = 100;
                campaign.lives[founder].opinions = vec![(dead, 60)];
                campaign.begin_customs(world);
            });
            assert_eq!(case.custom().keeper, founder);
        }
        day_ends(&mut case.world);
        case.felt(founder)
    };
    assert_eq!(felt(true), felt(false));
    assert_eq!(felt(true), [(Joy, 60)]);
}

#[test]
fn who_eats_is_grateful_who_keeps_it_is_glad_and_who_pays_a_little() {
    let mut case = Case::kept(&[2]);
    let [keeper, _, payer, eats] = case.adults[..4] else {
        unreachable!()
    };
    let child = case.at_home(payer)[0];
    aged(&mut case.world, child, 8);
    let grown: Vec<usize> = case.at_home(payer).into_iter().skip(1).collect();
    for &id in &grown {
        aged(&mut case.world, id, 30);
    }
    let own = case.at_home(keeper);
    for &id in &own {
        aged(&mut case.world, id, 10);
    }
    case.hungry(&[eats]);
    feel(&mut case.world, eats, Fear, 50);
    let told = case.lay();
    let table = case.campaign().table_of(told).unwrap();
    assert_eq!((table.eats.len(), table.pays.len()), (1, 2));
    assert_eq!(case.felt(eats), [(Fear, 20), (Gratitude, 40)]);
    assert_eq!(case.felt(keeper), [(Joy, 20)]);
    for &id in grown.iter().chain([&payer]) {
        assert_eq!(case.felt(id), [(Joy, 10)]);
    }
    let of_it: Vec<usize> = [keeper, payer, eats].into_iter().chain(grown).collect();
    assert_eq!(
        case.moved_but(&of_it),
        NOBODY,
        "no child, and nobody by family"
    );
    // A year like any other: only who ate may remember it, and to whom they owe it.
    assert_eq!(case.remembered(keeper), []);
    assert_eq!(case.remembered(payer), []);
    let memory = &mind(&case.world, eats).memories[0];
    assert_eq!((memory.event, memory.blame), (told, Blame::Person(keeper)));
}

/// With nobody hungry it is laid all the same, and nobody pays.
#[test]
fn a_table_where_nobody_is_hungry_gladdens_only_its_keeper() {
    let mut case = Case::kept(&[2]);
    let keeper = case.adults[0];
    case.lay();
    assert_eq!(case.felt(keeper), [(Joy, 20)]);
    assert_eq!(case.moved_but(&[keeper]), NOBODY);
}

/// One feeling each: who eats, then who keeps it, then who pays.
#[test]
fn a_person_feels_one_thing_of_a_table() {
    let mut case = Case::kept(&[2]);
    let [keeper, _, payer] = case.adults[..3] else {
        unreachable!()
    };
    // Hungry, the keeper gives nothing: the other home pays for them.
    case.hungry(&[keeper]);
    let told = case.lay();
    assert_eq!(case.campaign().table_of(told).unwrap().eats, [keeper]);
    assert_eq!(case.felt(keeper), [(Gratitude, 40)]);
    // Nor to whoever is behind the table in the chronicle.
    let memory = &mind(&case.world, keeper).memories[0];
    assert_eq!(memory.blame, Blame::Nobody);
    assert_eq!(case.felt(payer), [(Joy, 10)]);
    // A home with somebody hungry pays for nobody, and if one ever did they would still be one thing.
    let campaign = case.campaign();
    let mut table = campaign.table_of(told).unwrap().clone();
    table.eats = vec![payer];
    let parts = campaign.parts_of_table(&case.world, &table);
    let times = |id: usize| {
        let who = parts
            .iter()
            .flat_map(|part| part.people.iter().chain(&part.others));
        who.filter(|&&of| of == id).count()
    };
    assert_eq!((times(payer), times(keeper)), (1, 1));
    assert_eq!(parts[0].people, [payer]);
}

#[test]
fn whoever_died_that_day_feels_nothing_of_it() {
    let mut case = Case::kept(&[2]);
    let [keeper, _, payer, eats, other] = case.adults[..5] else {
        unreachable!()
    };
    case.hungry(&[eats, other]);
    case.comes();
    // Not of the day before the table: there is nothing else to feel.
    for id in [eats, keeper] {
        with(&mut case.world, |campaign, world| {
            campaign.die(world, id, DeathCause::OldAge, None);
        });
    }
    day_ends(&mut case.world);
    assert_eq!(case.felt(eats), []);
    assert_eq!(case.felt(keeper), []);
    // The bread was theirs all the same.
    assert_eq!(feels(&case.world, other, Gratitude), 40);
    assert_eq!(feels(&case.world, payer, Joy), 10);
}

/// `customs` has moved it: here is the reason, once, and nothing where it moved nothing.
#[test]
fn what_who_eats_thinks_of_the_keeper_moves_once_and_has_a_reason() {
    for (before, after) in [(0, 6), (47, 50), (50, 50), (70, 70)] {
        let mut case = Case::kept(&[2]);
        let (keeper, eats) = (case.adults[0], case.adults[3]);
        case.hungry(&[eats]);
        let known = if before == 0 {
            vec![]
        } else {
            vec![(keeper, before)]
        };
        campaign(&mut case.world).lives[eats].opinions = known;
        let told = case.lay();
        let campaign = case.campaign();
        assert_eq!(campaign.opinion_of(eats, keeper), after, "{before}");
        let reason = campaign.opinion_reason(eats, keeper);
        assert_eq!(reason, (after > before).then_some(told), "{before}");
        assert_eq!(case.felt(eats), [(Gratitude, 40)]);
    }
    // Nobody is forgotten to make room for the keeper, and nothing is made up of them.
    let mut case = Case::kept(&[2]);
    let eats = case.adults[3];
    case.hungry(&[eats]);
    let known: Vec<(usize, i8)> = case.adults[4..12].iter().map(|&id| (id, 30)).collect();
    campaign(&mut case.world).lives[eats].opinions = known.clone();
    case.lay();
    assert_eq!(case.campaign().lives[eats].opinions, known);
    assert_eq!(mind(&case.world, eats).reasons, []);
}

/// So it is in a day of the simulation, and not only when a test lays the table.
#[test]
fn a_whole_day_moves_it_once_too() {
    let mut case = Case::kept(&[2]);
    let (keeper, eats) = (case.adults[0], case.adults[3]);
    let days = case.campaign().days_to_table(case.custom());
    let campaign_ = campaign(&mut case.world);
    campaign_.day += days - 1;
    case.world.month = case.campaign().day / DAYS_PER_MONTH;
    case.hungry(&[eats]);
    case.world.advance_day();
    let campaign = case.campaign();
    let told = case.last();
    assert!(campaign.table_of(told).unwrap().eats.contains(&eats));
    assert_eq!(campaign.opinion_of(eats, keeper), 6);
    assert_eq!(campaign.opinion_reason(eats, keeper), Some(told));
    assert_eq!(feels(&case.world, eats, Gratitude), 40);
}

/// The inner life only listens: the same tables, homes, grain and opinions as `customs` alone.
#[test]
fn without_the_layer_nothing_is_said_nor_moved() {
    let world = World::new_seeded_campaign(
        5,
        1_100,
        Difficulty::Gentle,
        CampaignOptions {
            psyche: false,
            ..ON
        },
    );
    let adults = neighbours(&world, TOWN, 12);
    let mut case = Case { world, adults }.fed();
    let (keeper, eats) = (case.adults[0], case.adults[3]);
    let cause = tell(&mut case.world, EventKind::Hunger, TOWN, &[case.adults[1]]);
    case.begins(keeper, cause, CustomKind::FirstCatch);
    campaign(&mut case.world).lives[eats].opinions.clear();
    case.hungry(&[eats]);
    case.lay();
    let campaign = case.campaign();
    assert_eq!(campaign.opinion_of(eats, keeper), 6);
    assert!(campaign.mind(eats).is_none() && campaign.psyche.given.is_empty());
    assert!(campaign.psyche.opined.is_empty() && campaign.psyche.days.is_empty());
}
