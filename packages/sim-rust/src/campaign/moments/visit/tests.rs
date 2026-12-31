use super::*;
use crate::replay;

struct Case {
    world: World,
    /// The followed life.
    id: usize,
    visitor: usize,
}

fn case() -> Case {
    let options = CampaignOptions {
        ties: true,
        choices: true,
        psyche: true,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
    let grown =
        |&id: &usize| (25..45).contains(&world.people[id].age(0)) && world.people[id].town == 0;
    let mut ids = world.living.iter().copied().filter(grown);
    let id = ids.next().unwrap();
    let campaign = world.campaign.as_ref().unwrap();
    let home = |id: usize| campaign.lives[id].household;
    let visitor = ids.find(|&other| home(other) != home(id)).unwrap();
    world.follow(id).unwrap();
    world.begin_year(id).unwrap();
    Case { world, id, visitor }
}

impl Case {
    fn edit(&mut self) -> &mut Campaign {
        self.world.campaign.as_mut().unwrap()
    }

    fn campaign(&self) -> &Campaign {
        self.world.campaign.as_ref().unwrap()
    }

    fn theirs(&self) -> i8 {
        self.campaign().opinion_of(self.visitor, self.id)
    }

    /// Has the visitor think this of the followed life, with a fever if they are a friend.
    fn thinking(mut self, opinion: i8) -> Self {
        let (id, visitor) = (self.id, self.visitor);
        let life = &mut self.edit().lives[visitor];
        life.opinions = vec![(id, opinion)];
        if opinion > 0 {
            life.condition = Some(Condition::Fever);
            life.illness_until = 10_000;
        }
        self.edit()
            .homes
            .iter_mut()
            .for_each(|home| home.coins += 1_000);
        self
    }

    /// Their week brings them to the followed life.
    fn come(&mut self, activity: Activity) -> bool {
        let mut campaign = self.world.campaign.take().unwrap();
        let comes = campaign.comes_to(&self.world, self.visitor, self.id, activity);
        campaign.daily_visits(&mut self.world);
        self.world.campaign = Some(campaign);
        comes
    }
}

#[test]
fn a_friend_in_trouble_comes_and_nobody_else() {
    let mut case = case().thinking(55);
    assert!(case.come(Activity::Socialize));
    assert_eq!(case.world.moment_kind(case.id), Some(MomentKind::Visit));
    let card = case.world.moment(case.id).unwrap();
    let name = case.world.people[case.visitor].name(case.visitor);
    assert!(card.situation.contains(&name) && !card.situation.contains('{'));
    assert!(card.options.iter().all(|option| !option.cost.contains('{')));
    // Not twice in a season.
    case.world.answer(case.id, Some(SECOND)).unwrap();
    assert!(!case.come(Activity::Socialize));
    case.edit().day += 90;
    assert!(case.come(Activity::Socialize));

    let mut cool = self::case().thinking(49);
    assert!(!cool.come(Activity::Socialize));
    let mut well = self::case().thinking(55);
    let visitor = well.visitor;
    well.edit().lives[visitor].condition = None;
    well.edit().lives[visitor].hunger = 0;
    assert!(!well.come(Activity::Socialize));
    let mut cross = self::case().thinking(-49);
    assert!(!cross.come(Activity::Quarrel));
}

#[test]
fn each_answer_moves_what_it_says() {
    for (option, change) in [(STAY, 12), (SECOND, 12), (LEAVE, -6)] {
        let mut case = case().thinking(55);
        case.come(Activity::Socialize);
        let total = case.campaign().total_coins();
        case.world.answer(case.id, Some(option)).unwrap();
        assert_eq!(case.theirs(), 55 + change, "{option}");
        assert_eq!(case.campaign().total_coins(), total);
        let event = case.campaign().events().last().unwrap();
        assert_eq!(event.kind, EventKind::Talk, "{option}: {}", event.text);
    }
}

#[test]
fn a_rival_is_faced_heard_or_left() {
    for (option, change) in [(STAY, -14), (SECOND, 4), (LEAVE, 0)] {
        let mut case = case().thinking(-60);
        assert!(case.come(Activity::Quarrel));
        case.world.answer(case.id, Some(option)).unwrap();
        assert_eq!(case.theirs(), -60 + change);
    }
}

/// The answer of the player and that of character leave the same behind.
#[test]
fn the_same_answer_leaves_the_same_state() {
    for (opinion, activity) in [(55, Activity::Socialize), (-60, Activity::Quarrel)] {
        for option in [STAY, SECOND, LEAVE] {
            let mut asked = case().thinking(opinion);
            asked.come(activity);
            let mut alone = asked.world.clone();
            asked.world.answer(asked.id, Some(option)).unwrap();
            let mut campaign = alone.campaign.take().unwrap();
            let moment = campaign.moments.waiting.remove(0);
            campaign.act(&mut alone, &moment, option, false);
            let after = asked.campaign();
            for id in [asked.id, asked.visitor] {
                assert_eq!(after.lives[id].needs, campaign.lives[id].needs);
                assert_eq!(after.lives[id].opinions, campaign.lives[id].opinions);
            }
            assert!(after.events().eq(campaign.events()));
            assert!(after
                .homes
                .iter()
                .zip(&campaign.homes)
                .all(|(a, b)| a.coins == b.coins));
        }
    }
}

#[test]
fn a_visitor_who_dies_withdraws_it() {
    let mut case = case().thinking(55);
    case.come(Activity::Socialize);
    case.world.people[case.visitor].died = Some(0);
    assert!(case.world.moment(case.id).is_none());
    assert!(case.world.answer(case.id, Some(STAY)).is_err());
}

fn story(world: &World) -> Vec<Event> {
    world.campaign().unwrap().events().cloned().collect()
}

/// The day, kind, town, people and words of an event.
type Told = (u32, EventKind, Option<usize>, Vec<usize>, String);

/// What happened, without the side the followed life took in a rising: the only thing that is told of
/// whoever is followed and of nobody else. It moves the numbers of the events after it, left out too.
fn shared_story(world: &World, id: usize) -> Vec<Told> {
    let sides = [
        "se une al alzamiento de",
        "se pone del lado del gobierno en",
        "se mantiene al margen del alzamiento de",
    ];
    let mut events = story(world);
    events.retain(|e| {
        !(e.actors == [id]
            && e.kind == EventKind::Choice
            && sides.iter().any(|s| e.text.contains(s)))
    });
    let parts = |e: Event| (e.day, e.kind, e.town, e.actors, e.text);
    events.into_iter().map(parts).collect()
}

/// Ten years left to character are those of an island where nobody is followed.
#[test]
fn left_to_character_history_is_the_same_as_without_a_seat() {
    let years = |seed: u32| {
        let options = CampaignOptions {
            ties: true,
            choices: true,
            // With it island 4 has a rising, and the side a followed life takes is told as nobody else's is
            // (`tests/surprises_delegated.rs`).
            remembrance: false,
            customs: false,
            ..CampaignOptions::GAME
        };
        let mut alone = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
        let mut seat = alone.clone();
        let month = seat.month;
        let mut ids = seat.living.iter().copied();
        let id = ids.find(|&id| seat.people[id].age(month) >= 20).unwrap();
        seat.follow(id).unwrap();
        // Every kind the game asks about, visits among them.
        for kind in seat.campaign().unwrap().moment_kinds() {
            seat.delegate(id, kind, true).unwrap();
        }
        for _ in 0..10 * DAYS_PER_YEAR {
            alone.advance_day();
            seat.advance_day();
        }
        assert_eq!(
            shared_story(&alone, id),
            shared_story(&seat, id),
            "seed {seed}"
        );
        let came = |world: &World| {
            let events = world.campaign().unwrap().events();
            events.filter(|event| event.kind == EventKind::Talk).count()
        };
        assert!(came(&alone) > 0);
    };
    std::thread::scope(|scope| {
        for seed in 1..=4 {
            scope.spawn(move || years(seed));
        }
    });
}

/// Real years: visits are waited for, saved and answered after loading.
#[test]
fn a_waiting_visit_survives_a_save() {
    let mut found = false;
    'seeds: for seed in 1..=6 {
        let options = CampaignOptions {
            ties: true,
            choices: true,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
        let grown = |id: &usize| (18..25).contains(&world.people[*id].age(0));
        let id = world.living.iter().copied().find(grown).unwrap();
        world.follow(id).unwrap();
        for _ in 0..25 * DAYS_PER_YEAR {
            if !world.alive(id) {
                continue 'seeds;
            }
            if world.moment_kind(id) == Some(MomentKind::Visit) {
                found = true;
                let (mut back, fidelity) =
                    replay::restore_checked(&replay::encode(&world)).unwrap();
                assert_eq!(fidelity, replay::Fidelity::Verified);
                assert_eq!(back.moment(id), world.moment(id));
                for world in [&mut world, &mut back] {
                    world.answer(id, Some(LEAVE)).unwrap();
                    world.delegate(id, MomentKind::Visit, true).unwrap();
                    world.advance_day();
                }
                assert_eq!(story(&world), story(&back));
                let (again, fidelity) = replay::restore_checked(&replay::encode(&world)).unwrap();
                assert_eq!(fidelity, replay::Fidelity::Verified);
                assert!(again.campaign().unwrap().delegated(MomentKind::Visit));
                break 'seeds;
            }
            world.advance_day();
        }
    }
    assert!(found, "nobody came");
}

#[test]
fn whoever_was_comforted_that_same_day_no_longer_asks() {
    let mut case = case().thinking(55);
    let (id, visitor) = (case.id, case.visitor);
    let mut campaign = case.world.campaign.take().unwrap();
    assert!(campaign.comes_to(&case.world, visitor, id, Activity::Socialize));
    // Their own week took the followed life to the visitor before the day was over.
    campaign.after(&case.world, id, visitor, Act::Comfort, None);
    campaign.daily_visits(&mut case.world);
    case.world.campaign = Some(campaign);
    assert!(case.world.moment(id).is_none());
}
