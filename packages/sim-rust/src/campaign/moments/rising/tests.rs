//! A town that rises at the end of the first month, with one of its people followed.
use super::super::tests::{opinion, rising, scenario};
use super::*;

mod alike;
mod card;
mod ends;
mod rounds;

const SURPRISES: &str = "campaign.surprises";

#[derive(Clone)]
struct Case {
    world: World,
    /// One of the people of the town, whose opinions nobody else shapes.
    who: usize,
    town: usize,
}

/// Day 28, before anyone rises.
fn eve() -> Case {
    let (mut world, ..) = scenario();
    while world.campaign.as_ref().unwrap().day < DAYS_PER_MONTH {
        world.advance_day();
    }
    let town = 0;
    let mut campaign = world.campaign.take().unwrap();
    campaign.moments.waiting.clear();
    // Even enough for a war of several rounds.
    campaign.clouts[town].clout = [450, 300, 250];
    campaign.seething[town] = 5;
    campaign.unrest[town] = 600;
    campaign.seats[town].as_mut().unwrap().legitimacy = 100;
    let people = campaign.grouping(&world, town)[PEOPLE].clone();
    let leader = campaign.pick_organizer(&people).unwrap();
    let ruler = campaign.seat(town).unwrap().ruler;
    let mut others = people.into_iter();
    let who = others.find(|&id| id != leader && id != ruler).unwrap();
    world.campaign = Some(campaign);
    world.follow(who).unwrap();
    Case { world, who, town }
}

/// The rising has begun, the question waits, and nobody has a side.
fn risen() -> Case {
    let mut case = eve();
    case.month();
    case.edit().moments.stances = Stances::default();
    assert_eq!(case.world.moment_kind(case.who), Some(MomentKind::Rising));
    case
}

impl Case {
    fn campaign(&self) -> &Campaign {
        self.world.campaign.as_ref().unwrap()
    }

    fn edit(&mut self) -> &mut Campaign {
        self.world.campaign.as_mut().unwrap()
    }

    fn with<T>(&mut self, act: impl FnOnce(&mut Campaign, &mut World) -> T) -> T {
        let mut campaign = self.world.campaign.take().unwrap();
        let done = act(&mut campaign, &mut self.world);
        self.world.campaign = Some(campaign);
        done
    }

    /// What a month's end does about risings, and nothing else.
    fn month(&mut self) {
        self.with(|campaign, world| campaign.monthly_rebellion(world));
    }

    /// A month later, a round of a war that nobody is winning yet.
    fn round(&mut self) {
        let town = self.town;
        let war = self.edit().rebellions[town].as_mut().unwrap();
        (war.momentum, war.rounds) = (0, 0);
        self.edit().day += DAYS_PER_MONTH;
        self.month();
    }

    fn war(&self) -> Rebellion {
        self.campaign().rebellion(self.town).unwrap()
    }

    fn ruler(&self) -> usize {
        self.campaign().seat(self.town).unwrap().ruler
    }

    fn groups(&self) -> [Vec<usize>; 3] {
        self.campaign().grouping(&self.world, self.town)
    }

    fn sides(&self) -> [Vec<usize>; 2] {
        self.campaign().sides(self.town, &self.groups())
    }

    fn power(&self) -> [i64; 2] {
        self.campaign().declared_power(self.town, &self.sides())
    }

    fn stances(&self) -> &BTreeMap<usize, Stance> {
        &self.campaign().moments.stances.0[self.town]
    }

    fn take(&mut self, id: usize, stance: Stance) {
        let town = self.town;
        self.edit().moments.stances.0[town].insert(id, stance);
    }

    /// Adults of a group who neither lead nor rule, and not the followed one.
    fn plain(&self, group: usize) -> Vec<usize> {
        let mut members = self.groups()[group].clone();
        let known = [self.who, self.war().organizer, self.ruler()];
        members.retain(|id| !known.contains(id));
        members
    }

    fn answer(&mut self, option: usize) -> Result<(), &'static str> {
        self.world.answer(self.who, Some(option))
    }

    fn asked(&self) -> bool {
        self.world.moment(self.who).is_some()
    }

    fn asked_times(&self) -> u32 {
        self.campaign().choice_totals().asked[MomentKind::Rising as usize]
    }

    /// The next day begins, and nothing else of it.
    fn dawn(&mut self) {
        self.with(|campaign, world| campaign.settle_moments(world));
    }

    fn dice(&self, name: &'static str) -> [u32; 4] {
        self.world.clone().rng.stream(name).unwrap().state()
    }

    /// Throws the dice until the one that falls to the followed life is in this range.
    fn until_dice(&mut self, wanted: std::ops::Range<u32>) {
        let groups = self.groups();
        let mut adults = groups.concat();
        adults.sort_unstable();
        let campaign = self.campaign();
        let leader = campaign.pick_organizer(&groups[PEOPLE]).unwrap();
        let known = [leader, self.ruler()];
        adults.retain(|id| !known.contains(id));
        let place = adults.iter().position(|&id| id == self.who).unwrap();
        loop {
            let mut rng = self.world.rng.clone();
            let own = rng.stream(SURPRISES).unwrap();
            let dice = (0..=place).map(|_| roll(own, 1_000)).last().unwrap();
            if wanted.contains(&dice) {
                return;
            }
            roll(self.world.rng.stream(SURPRISES).unwrap(), 1_000);
        }
    }
}

/// Everything a war can touch, but for what is told.
fn whole(case: &Case) -> impl PartialEq + std::fmt::Debug {
    let campaign = case.campaign();
    let people = case.world.people.iter();
    let lives = campaign.lives.iter();
    (
        people.map(|p| (p.town, p.died)).collect::<Vec<_>>(),
        lives.map(|l| l.opinions.clone()).collect::<Vec<_>>(),
        campaign.homes.iter().map(|h| h.coins).collect::<Vec<_>>(),
        (campaign.rebellions, campaign.rebellion_totals),
        (campaign.seats, campaign.unrest, campaign.treasury),
        case.world.living.clone(),
    )
}

/// What is told of the war, without the choice of the followed life.
fn told(case: &Case) -> Vec<(u32, EventKind, String)> {
    let events = case.campaign().events();
    let events = events.filter(|event| event.kind != EventKind::Choice);
    events.map(|e| (e.day, e.kind, e.text.clone())).collect()
}

/// The bands of the dice: crosses, declares, keeps out and stays undeclared.
const BANDS: [std::ops::Range<u32>; 4] = [0..15, 15..45, 45..145, 145..1_000];

#[test]
fn the_dice_say_who_crosses_declares_or_keeps_out() {
    for (rises, answers) in [
        (true, [DEFEND, JOIN, KEEP_OUT, UNDECLARED]),
        (false, [JOIN, DEFEND, KEEP_OUT, UNDECLARED]),
    ] {
        for (band, answer) in BANDS.into_iter().zip(answers) {
            for dice in [band.start, band.end - 1] {
                assert_eq!(usual_side(dice, rises), answer, "{dice}");
            }
        }
    }
}

#[test]
fn everyone_throws_once_whoever_is_followed() {
    let base = eve();
    let adults = base.groups().concat().len();
    let mut left = Vec::new();
    for seat in ["asked", "delegated", "nobody"] {
        let mut case = base.clone();
        match seat {
            "delegated" => (case.world)
                .delegate(case.who, MomentKind::Rising, true)
                .unwrap(),
            "nobody" => case.edit().followed = None,
            _ => {}
        }
        case.month();
        let spared = if case.war().organizer == case.ruler() {
            1
        } else {
            2
        };
        let mut world = base.world.clone();
        for _ in 0..adults - spared {
            roll(world.rng.stream(SURPRISES).unwrap(), 1_000);
        }
        // Nothing else moves.
        assert_eq!(case.world.rng.export_states(), world.rng.export_states());
        assert_eq!(case.asked(), seat == "asked");
        assert_eq!(case.asked_times(), u32::from(seat != "nobody"));
        // An answer throws nothing.
        let thrown = case.dice(SURPRISES);
        if seat == "asked" {
            case.answer(JOIN).unwrap();
        }
        assert_eq!(case.dice(SURPRISES), thrown);
        case.edit().moments.stances.0[0].remove(&base.who);
        left.push((whole(&case), case.stances().clone()));
    }
    assert!(!left[0].1.is_empty());
    assert!(left[0] == left[1] && left[1] == left[2]);
}

#[test]
fn neither_leader_nor_ruler_is_asked() {
    let base = eve();
    let mut known = base.clone();
    known.month();
    let (leader, ruler) = (known.war().organizer, known.ruler());
    assert_ne!(leader, ruler);
    for id in [leader, ruler] {
        let mut case = base.clone();
        case.world.follow(id).unwrap();
        case.month();
        assert_eq!(case.asked_times(), 0);
        assert!(case.world.moment(id).is_none());
        assert!(!case.stances().contains_key(&id));
        assert_eq!(case.dice(SURPRISES), known.dice(SURPRISES));
    }
}

#[test]
fn a_town_at_peace_and_a_game_without_the_layer_ask_nobody() {
    let mut calm = eve();
    calm.edit().unrest[0] = 0;
    let mut off = eve();
    off.edit().surprises_on = false;
    for (case, wars) in [(&mut calm, 0), (&mut off, 1)] {
        let before = case.dice(SURPRISES);
        case.month();
        assert_eq!(case.campaign().rebellion_totals.risings, wars);
        assert_eq!(case.dice(SURPRISES), before);
        assert!(case.stances().is_empty() && !case.asked());
    }
}

/// Whoever joins a rising has the ruler against them, but for the one who leads it: a ruler does
/// not take ill that somebody stands with them.
#[test]
fn a_ruler_who_leads_the_rising_is_not_against_who_joins() {
    for leads in [false, true] {
        let mut case = risen();
        case.edit().psyche_turn_on();
        let (town, leader, ruler) = (case.town, case.war().organizer, case.ruler());
        assert_ne!(leader, ruler);
        if leads {
            case.edit().rebellions[town].as_mut().unwrap().organizer = ruler;
        }
        case.answer(JOIN).unwrap();
        let campaign = case.campaign();
        let told = campaign.events.last().unwrap();
        assert!(told.text.contains("se une al alzamiento"));
        let against: &[usize] = if leads { &[] } else { &[ruler] };
        assert_eq!(campaign.psyche_unnamed(told.id), against);
    }
}
