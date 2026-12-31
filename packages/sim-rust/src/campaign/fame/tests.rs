//! Who earns a fame, how it is handed on and what it does.
use super::telling::hand_on;
use super::*;
use crate::campaign::Difficulty;

const TOWN: usize = 0;

/// A game with nothing told yet, on the last day of a year.
struct Case {
    world: World,
}

impl Case {
    fn new() -> Self {
        let options = CampaignOptions {
            fame: true,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
        for _ in 0..40 {
            world.advance_day();
        }
        let mut case = Self { world };
        case.edit().fames.deeds.clear();
        case
    }

    fn edit(&mut self) -> &mut Campaign {
        self.world.campaign.as_mut().unwrap()
    }

    fn campaign(&self) -> &Campaign {
        self.world.campaign.as_ref().unwrap()
    }

    fn with<T>(&mut self, act: impl FnOnce(&mut Campaign, &mut World) -> T) -> T {
        let mut campaign = self.world.campaign.take().unwrap();
        let done = act(&mut campaign, &mut self.world);
        self.world.campaign = Some(campaign);
        done
    }

    /// Only what the towns tell at the turn of a year, with everybody of the age they are today.
    fn turn(&mut self) {
        self.with(|campaign, world| {
            campaign.day = (campaign.day / DAYS_PER_YEAR + 1) * DAYS_PER_YEAR;
            campaign.tell_fames(world);
        });
    }

    fn adults(&self) -> Vec<usize> {
        let month = self.world.month;
        let here = self.world.residents(TOWN);
        here.filter(|&id| self.world.people[id].age(month) >= 30)
            .collect()
    }

    fn fame(&self, kind: FameKind) -> Option<Fame> {
        let mut told = self.campaign().fames(TOWN);
        told.find(|fame| fame.kind == kind).cloned()
    }

    fn deed(&mut self, person: usize, act: impl FnOnce(&mut Deeds)) {
        act(self.edit().fames.deeds.entry((TOWN, person)).or_default());
    }

    /// A child of an age to hear it, with somebody grown at home.
    fn child(&self) -> (usize, usize) {
        let month = self.world.month;
        let age = |id: usize| self.world.people[id].age(month);
        let mut here = self.world.residents(TOWN);
        here.find_map(|id| {
            let home = &self.campaign().homes[self.campaign().lives[id].household].members;
            let grown = home.iter().copied().find(|&other| age(other) >= 20)?;
            (6..=12).contains(&age(id)).then_some((id, grown))
        })
        .unwrap()
    }
}

#[test]
fn nobody_is_told_of_for_too_little() {
    let mut case = Case::new();
    let who = case.adults()[0];
    case.deed(who, |deeds| {
        deeds.meals = rules().earns.floors[FameKind::Giver as usize] - 1;
    });
    case.turn();
    assert!(case.fame(FameKind::Giver).is_none());
    case.deed(who, |deeds| deeds.meals += 1);
    case.turn();
    let fame = case.fame(FameKind::Giver).unwrap();
    assert_eq!((fame.person, fame.fact.unit), (who, Unit::Meals));
    let told = &case.campaign().events[fame.event];
    assert_eq!(told.kind, EventKind::Fame);
    assert_eq!(told.actors[..], [who]);
    assert!(!told.text.contains(['{', '}']), "{}", told.text);
}

/// What was done by whoever led the watch, ruled or kept a table is counted as it happens.
#[test]
fn deeds_go_to_whoever_was_there_that_day() {
    let mut case = Case::new();
    let [first, second] = [0, 1].map(|place| case.adults()[place]);
    case.with(|campaign, world| {
        campaign.posts[TOWN][Post::Watch as usize] = Some(Holder {
            person: first,
            since: campaign.day,
            owed: 0,
            event: 0,
        });
        let event = campaign.events.len() - 1;
        campaign.fame_stopped(TOWN, event);
        campaign.fame_fed(TOWN, first, 7, event);
        campaign.fame_fed(TOWN, first, 0, event);
        let ruler = campaign.seats[TOWN].unwrap().ruler;
        let sits = |campaign: &mut Campaign, id| campaign.seats[TOWN].as_mut().unwrap().ruler = id;
        campaign.fame_starved(world, TOWN, event);
        sits(campaign, second);
        campaign.fame_starved(world, TOWN, event);
        campaign.fame_rose(world, TOWN, event);
        // Deposed and seated again: it goes on from where it was.
        sits(campaign, ruler);
        campaign.fame_starved(world, TOWN, event);
        // The dead rule nobody, though their seat is filled only when the month ends.
        world.people[ruler].died = Some(world.month);
        campaign.fame_starved(world, TOWN, event);
        campaign.fame_rose(world, TOWN, event);
        let deeds = |id: usize| campaign.fames.deeds[&(TOWN, id)].clone();
        assert_eq!((deeds(first).thefts, deeds(first).meals), (1, 7));
        assert_eq!((deeds(ruler).starved, deeds(ruler).risings), (2, 0));
        assert_eq!((deeds(second).starved, deeds(second).risings), (1, 1));
    });
}

#[test]
fn another_takes_it_only_by_clearly_passing_it() {
    let mut case = Case::new();
    let [first, second] = [0, 1].map(|place| case.adults()[place]);
    case.deed(first, |deeds| deeds.thefts = 1_000);
    case.turn();
    let began = case.fame(FameKind::Watch).unwrap();
    assert_eq!(began.person, first);
    case.deed(second, |deeds| deeds.thefts = 1_200);
    case.turn();
    assert_eq!(case.fame(FameKind::Watch).unwrap(), began);
    case.deed(second, |deeds| deeds.thefts = 1_201);
    case.turn();
    let now = case.fame(FameKind::Watch).unwrap();
    assert_eq!(now.person, second);
    let text = &case.campaign().events[now.event].text;
    let name = case.world.people[first].name(first);
    assert!(text.contains(&name) && !text.contains(['{', '}']), "{text}");
    // Nobody holds the old one, and it does not come back with what was done until then.
    for id in case.adults() {
        let mut told = case.campaign().fame_told(id);
        assert!(told.all(|heard| heard.event != began.event));
    }
    // To be told of again they have to do as much as anybody, and then all of it is told.
    let floor = rules().earns.floors[FameKind::Watch as usize];
    case.deed(second, |deeds| deeds.thefts = 0);
    case.edit().fames.told.clear();
    case.deed(first, |deeds| deeds.thefts = 1_000 + floor - 1);
    case.turn();
    assert!(case.fame(FameKind::Watch).is_none());
    case.deed(first, |deeds| deeds.thefts += 1);
    case.turn();
    let back = case.fame(FameKind::Watch).unwrap();
    assert_eq!((back.person, back.fact.number), (first, 1_000 + floor));
}

/// Two that did the same: the lower id, and whoever has it already.
#[test]
fn a_tie_changes_nothing() {
    let mut case = Case::new();
    let [first, second] = [0, 1].map(|place| case.adults()[place]);
    for id in [first, second] {
        case.deed(id, |deeds| deeds.meals = 190);
    }
    case.turn();
    case.turn();
    assert_eq!(case.fame(FameKind::Giver).unwrap().person, first);
    assert_eq!(case.campaign().fame_totals().begun[1], 1);
}

#[test]
fn a_good_ruler_who_lets_them_starve_is_told_of_no_more() {
    let mut case = Case::new();
    let ruler = case.campaign().seats[TOWN].unwrap().ruler;
    case.edit().seats[TOWN].as_mut().unwrap().since_day = 0;
    case.deed(ruler, |deeds| deeds.ruled = 30);
    case.turn();
    let fame = case.fame(FameKind::GoodRuler).unwrap();
    assert_eq!((fame.person, fame.fact.number), (ruler, 31));
    assert!(case.fame(FameKind::BadRuler).is_none());
    case.deed(ruler, |deeds| deeds.starved = 30);
    case.turn();
    assert!(case.fame(FameKind::GoodRuler).is_none());
    let bad = case.fame(FameKind::BadRuler).unwrap();
    assert_eq!((bad.person, bad.fact.unit), (ruler, Unit::Starved));
    // Risings alone are told as risings.
    let mut case = Case::new();
    case.deed(ruler, |deeds| (deeds.starved, deeds.risings) = (2, 4));
    case.turn();
    let fact = case.fame(FameKind::BadRuler).unwrap().fact;
    assert_eq!((fact.unit, fact.number), (Unit::Risings, 4));
}

/// Dead or gone, they are still told of, and it grows no more.
#[test]
fn the_story_stays_when_they_are_gone() {
    let mut case = Case::new();
    let who = *case.campaign().jobs.keys().next().unwrap();
    let town = case.world.people[who].town;
    case.edit().jobs.get_mut(&who).unwrap().rank = 5;
    let track = case.campaign().jobs[&who].track;
    let deeds = &mut case.edit().fames.deeds;
    let deeds = deeds.entry((town, who)).or_default();
    (deeds.master, deeds.rank) = (90, Some((track, 5)));
    case.turn();
    let told = |case: &Case| {
        let mut fames = case.campaign().fames(town);
        fames.find(|fame| fame.kind == FameKind::Master).cloned()
    };
    assert_eq!(told(&case).unwrap().fact.number, 91);
    case.world.people[who].town = (town + 1) % 5;
    case.turn();
    assert_eq!(told(&case).unwrap().fact.number, 91);
    case.with(|campaign, world| {
        world.people[who].died = Some(world.month);
        campaign.fames.deeds.clear();
    });
    case.turn();
    let fame = told(&case).unwrap();
    assert_eq!((fame.person, fame.fact.number), (who, 91));
}

#[test]
fn a_child_hears_it_once_and_at_home() {
    let mut case = Case::new();
    let (child, grown) = case.child();
    let about = case.adults().into_iter().find(|&id| {
        let lives = &case.campaign().lives;
        lives[id].household != lives[child].household
    });
    let about = about.unwrap();
    case.edit().lives[child].opinions.clear();
    case.deed(about, |deeds| deeds.meals = 200);
    case.turn();
    let fame = case.fame(FameKind::Giver).unwrap();
    let heard = |case: &Case| case.campaign().told_of(child, fame.event).unwrap();
    let first = heard(&case);
    assert!(!first.lived && first.strength < rules().tells.lived);
    let home = case.campaign().lives[child].household;
    let home = &case.campaign().homes[home].members;
    assert!(home.contains(&first.from.unwrap()) && home.contains(&grown));
    assert_eq!(
        case.campaign().opinion_of(child, about),
        rules().effects.bond
    );
    let told = case.campaign().fame_totals().told;
    case.turn();
    let later = heard(&case);
    assert_eq!(later.strength, first.strength - rules().tells.fade);
    assert_eq!((later.told, later.from), (first.told, first.from));
    assert_eq!(
        case.campaign().opinion_of(child, about),
        rules().effects.bond
    );
    assert_eq!(case.campaign().fame_totals().told, told);
}

/// Where nobody at home holds it there is nothing to hear, and it may be heard another year.
#[test]
fn a_child_with_nobody_to_tell_it_hears_nothing_yet() {
    let mut case = Case::new();
    let (child, grown) = case.child();
    let about = case.adults()[0];
    case.deed(about, |deeds| deeds.meals = 200);
    case.turn();
    let event = case.fame(FameKind::Giver).unwrap().event;
    let home = case.campaign().lives[child].household;
    let home = case.campaign().homes[home].members.clone();
    for id in &home {
        case.edit().fames.held.remove(id);
    }
    case.turn();
    assert!(case.campaign().told_of(child, event).is_none());
    let lived = Heard {
        event,
        lived: true,
        from: None,
        told: 1_000,
        strength: 80,
    };
    case.edit().fames.held.insert(grown, vec![lived]);
    case.turn();
    let heard = case.campaign().told_of(child, event).unwrap();
    assert_eq!(heard.from, Some(grown));
}

#[test]
fn a_story_moves_with_whoever_tells_it() {
    let kind = FameKind::Giver;
    assert_eq!(hand_on(1_000, 50, 0, kind), 1_000);
    assert!(hand_on(1_000, 90, 0, kind) > 1_000);
    assert!(hand_on(1_000, 10, 0, kind) < 1_000);
    assert!(hand_on(1_000, 50, 60, kind) > 1_000);
    assert!(hand_on(1_000, 50, -60, kind) < 1_000);
    // Of a bad ruler, whoever hates them tells more.
    assert!(hand_on(1_000, 50, -60, FameKind::BadRuler) > 1_000);
    for (status, opinion) in [(100, 100), (0, -100), (100, -100), (0, 100)] {
        for kind in [kind, FameKind::BadRuler] {
            let mut told = 1_000;
            for _ in 0..200 {
                told = hand_on(told, status, opinion, kind);
                assert!((500..=3_000).contains(&told));
                for number in [1, 12, u32::MAX / 4] {
                    let fact = Fact {
                        unit: Unit::Meals,
                        number,
                        rank: None,
                        event: None,
                        weight: number,
                    };
                    let heard = Heard {
                        event: 0,
                        lived: false,
                        from: None,
                        told,
                        strength: 50,
                    };
                    let said = u64::from(heard.figure(&fact));
                    assert!(said * 2 >= u64::from(number) && said <= u64::from(number) * 3);
                }
            }
        }
    }
}

#[test]
fn it_is_forgotten_when_few_hold_it() {
    let mut case = Case::new();
    let who = case.adults()[0];
    case.deed(who, |deeds| deeds.meals = 200);
    case.turn();
    let fame = case.fame(FameKind::Giver).unwrap();
    case.edit().fames.held.clear();
    case.turn();
    assert!(case.fame(FameKind::Giver).is_none());
    let last = case.campaign().events.last().unwrap();
    assert_eq!((last.kind, last.cause), (EventKind::Fame, Some(fame.event)));
    assert!(!last.text.contains(['{', '}']), "{}", last.text);
    case.turn();
    assert!(
        case.fame(FameKind::Giver).is_none(),
        "not with the same deeds"
    );
}

/// Opinions stop at the limit, both ways, and nobody who thinks more is brought down to it.
#[test]
fn what_is_thought_has_a_limit() {
    let mut case = Case::new();
    let [id, about] = [0, 1].map(|place| case.adults()[place]);
    let to = rules().effects.bond_to;
    for (kind, from, then) in [
        (FameKind::Giver, to - 2, to),
        (FameKind::Giver, to + 20, to + 20),
        (FameKind::BadRuler, 2 - to, -to),
        (FameKind::BadRuler, -to - 20, -to - 20),
        (FameKind::BadRuler, 10, 10 - rules().effects.bond),
    ] {
        case.edit().lives[id].opinions = vec![(about, from)];
        case.with(|campaign, world| campaign.think_of_the_famous(world, id, about, kind));
        assert_eq!(case.campaign().opinion_of(id, about), then, "{kind:?}");
    }
}

/// The pull is for the trade of that master alone, and only for whoever was told of them.
#[test]
fn a_master_pulls_towards_their_trade() {
    let mut case = Case::new();
    let (child, _) = case.child();
    let about = case.adults()[0];
    case.deed(about, |deeds| {
        (deeds.master, deeds.rank) = (90, Some((2, 5)))
    });
    case.edit().jobs.remove(&about);
    let noise = [5, 6, 7, 8];
    assert_eq!(case.campaign().pulled(child, &noise), noise);
    case.turn();
    let fame = case.fame(FameKind::Master).unwrap();
    assert_eq!(fame.person, about);
    let pull = rules().effects.pull;
    assert_eq!(case.campaign().pulled(child, &noise), [5, 6, 7 + pull, 8]);
    assert_eq!(case.campaign().pulled(about, &noise), noise);
    let line = |track| case.campaign().famed_trade(&case.world, child, track);
    assert!(line(2).contains(&case.world.people[about].name(about)));
    // It goes on from a line that has no full stop.
    assert!(line(2).starts_with(". ") && !line(2).ends_with('.'));
    assert_eq!(line(1), "");
}

/// A trade left is still told of, and is not taken for a rule that went wrong.
#[test]
fn a_master_who_changes_trade_is_told_of_for_the_first() {
    let mut case = Case::new();
    let who = case.adults()[0];
    let since = case.campaign().day;
    let job = |track| Job {
        track,
        rank: 5,
        skill: 900,
        since,
    };
    case.edit().jobs.insert(who, job(2));
    case.deed(who, |deeds| (deeds.master, deeds.rank) = (40, Some((2, 5))));
    case.turn();
    let first = case.fame(FameKind::Master).unwrap();
    assert_eq!((first.person, first.fact.number), (who, 41));
    case.edit().jobs.insert(who, job(1));
    for _ in 0..20 {
        case.turn();
    }
    assert_eq!(case.fame(FameKind::Master).unwrap(), first);
    // Once somebody else is told of, the years of the trade they left ask for no more in the new one.
    let other = case.adults()[1];
    case.edit().jobs.insert(other, job(3));
    case.deed(other, |deeds| {
        (deeds.master, deeds.rank) = (60, Some((3, 5)))
    });
    case.turn();
    assert_eq!(case.fame(FameKind::Master).unwrap().person, other);
    let deeds = &case.campaign().fames.deeds[&(TOWN, who)];
    assert_eq!(deeds.spent[FameKind::Master as usize], 0);
}

/// A year at the top is a whole one, and what took them there is known in the next town too.
#[test]
fn years_at_the_top_are_whole_and_keep_their_cause() {
    let mut case = Case::new();
    let who = case.adults()[0];
    let since = case.campaign().day;
    let top = Job {
        track: 2,
        rank: 5,
        skill: 900,
        since,
    };
    case.edit().jobs.insert(who, top);
    case.edit().day = 2 * DAYS_PER_YEAR - 10;
    let rose = case.with(|campaign, _| {
        let event = campaign.event_add(EventKind::Career, Some(TOWN), &[who], None, "".into());
        campaign.fame_ranked(TOWN, who, [4, 5], event);
        event
    });
    case.turn();
    assert_eq!(case.campaign().fames.deeds[&(TOWN, who)].master, 0);
    // Rising further takes no year away, and is not what took them there.
    case.with(|campaign, _| {
        let event = campaign.event_add(EventKind::Career, Some(TOWN), &[who], None, "".into());
        campaign.fame_ranked(TOWN, who, [5, 6], event);
        campaign.fame_ranked(TOWN, who, [6, 5], event);
    });
    case.world.people[who].town = 1;
    case.turn();
    let deeds = &case.campaign().fames.deeds[&(1, who)];
    assert_eq!(deeds.master, 1);
    assert_eq!(deeds.behind[FameKind::Master as usize], Some(rose));
}

/// However long the reign, nobody is told of as both.
#[test]
fn nobody_ruled_both_well_and_badly() {
    let mut case = Case::new();
    let who = case.adults()[0];
    for starved in 0..40 {
        case.deed(who, |deeds| (deeds.ruled, deeds.starved) = (200, starved));
        let earns = |kind| case.campaign().earned(TOWN, who, kind).is_some();
        assert!(!(earns(FameKind::GoodRuler) && earns(FameKind::BadRuler)));
    }
}
