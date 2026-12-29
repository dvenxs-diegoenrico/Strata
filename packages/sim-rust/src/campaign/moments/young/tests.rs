//! Each surprise put in place by hand, so what an answer leaves can be told to the last point.
use super::acts::*;
use super::*;

const AWAY: usize = 2;
const TAKE: usize = 2;

/// A game with the layer, two months in.
fn island(psyche: bool) -> World {
    let options = CampaignOptions {
        psyche,
        choices: true,
        childhood: true,
        childhood_surprises: true,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(5, 1_100, Difficulty::Gentle, options);
    for _ in 0..40 {
        world.advance_day();
    }
    let campaign = world.campaign.as_mut().unwrap();
    for life in &mut campaign.lives {
        life.opinions.clear();
        life.condition = None;
    }
    campaign.moments.young.rest.clear();
    world
}

/// A child with a brother or sister who is a child too, and both parents at home; the sibling, the
/// mother, and a child of another home of the same town.
struct Case {
    world: World,
    child: usize,
    sibling: usize,
    mother: usize,
    other: usize,
}

fn case() -> Case {
    case_of(island(false))
}

fn case_of(mut world: World) -> Case {
    let campaign = world.campaign.as_ref().unwrap();
    let age = |id: usize| world.people[id].age(world.month);
    // Founders came without saying whose children were whose.
    let [mother, father, sibling, child] = (campaign.active_homes.iter())
        .find_map(|&home| {
            let members = &campaign.homes[home].members;
            let mut grown = members.iter().copied().filter(|&id| age(id) >= 25);
            let young = |id: &usize| campaign.is_young(&world, *id);
            let mut young = members.iter().copied().filter(young);
            Some([grown.next()?, grown.next()?, young.next()?, young.next()?])
        })
        .unwrap();
    for id in [sibling, child] {
        world.people[id].parents = Some([mother, father]);
    }
    let campaign = world.campaign.as_ref().unwrap();
    let young: Vec<usize> = (world.living.iter().copied())
        .filter(|&id| campaign.is_young(&world, id))
        .collect();
    let home = |id: usize| campaign.lives[id].household;
    let town = world.people[child].town;
    let other = *young
        .iter()
        .find(|&&id| home(id) != home(child) && world.people[id].town == town)
        .unwrap();
    world.follow(child).unwrap();
    Case {
        world,
        child,
        sibling,
        mother,
        other,
    }
}

impl Case {
    fn campaign(&mut self) -> &mut Campaign {
        self.world.campaign.as_mut().unwrap()
    }

    fn opinion(&self, of: usize, about: usize) -> i8 {
        self.world.campaign().unwrap().opinion_of(of, about)
    }

    fn think(&mut self, of: usize, about: usize, opinion: i8) {
        self.campaign().lives[of].opinions = vec![(about, opinion)];
    }

    /// Puts the question to the followed child.
    fn ask(&mut self, what: Young) {
        let person = self.child;
        self.campaign().moments.waiting.push(Moment {
            person,
            usual: 0,
            about: About::Young(what),
        });
        assert_eq!(self.world.moment_kind(person), Some(what.kind()));
    }

    fn answer(&mut self, what: Young, option: usize) {
        self.ask(what);
        self.world.answer(self.child, Some(option)).unwrap();
    }

    fn needs(&self) -> [u8; 5] {
        self.world.campaign().unwrap().lives[self.child].needs
    }

    /// The evening's list, without the dice.
    fn gathered(
        &mut self,
        find: impl Fn(&Campaign, &World, &mut Vec<(usize, Young)>),
    ) -> Vec<(usize, Young)> {
        let mut happened = Vec::new();
        find(self.world.campaign().unwrap(), &self.world, &mut happened);
        happened
    }

    fn last_text(&self) -> &str {
        &self
            .world
            .campaign()
            .unwrap()
            .events()
            .next_back()
            .unwrap()
            .text
    }

    /// The mother falls ill today, for `days`.
    fn mother_ill(&mut self, days: u32) {
        let mother = self.mother;
        let campaign = self.campaign();
        let until = campaign.day + days;
        let event =
            campaign.event_add(EventKind::Illness, None, &[mother], None, "Enferma.".into());
        campaign.injure(mother, until, event);
    }
}

#[test]
fn a_parent_who_falls_ill_today_reaches_their_children_at_home() {
    let mut case = case();
    let (child, sibling, mother) = (case.child, case.sibling, case.mother);
    assert!(case.gathered(Campaign::sick_parents).is_empty());
    case.mother_ill(9);
    let told = case.gathered(Campaign::sick_parents);
    let what = Young::SickParent { parent: mother };
    assert!(told.contains(&(child, what)) && told.contains(&(sibling, what)));
    assert!(told.iter().all(|(_, other)| *other == what), "{told:?}");
    case.campaign().day += 1;
    assert!(
        case.gathered(Campaign::sick_parents).is_empty(),
        "only that day"
    );
}

#[test]
fn caring_shortens_the_illness_and_costs_the_child() {
    let rule = &young().sick_parent;
    for (days, left) in [(9, 9 - rule.care_days), (2, 1), (1, 1)] {
        let mut case = case();
        case.mother_ill(days);
        let what = Young::SickParent {
            parent: case.mother,
        };
        let (day, before) = (case.campaign().day, case.needs());
        case.answer(what, CARE);
        let mother = case.mother;
        assert_eq!(case.campaign().lives[mother].illness_until, day + left);
        assert_eq!(case.opinion(mother, case.child), rule.care_opinion);
        let now = case.needs();
        assert!(now[1] < before[1] && now[2] < before[2]);
    }
}

#[test]
fn going_on_with_ones_own_changes_nothing_but_what_the_parent_thinks() {
    let mut case = case();
    case.mother_ill(9);
    let (mother, before) = (case.mother, case.needs());
    let until = case.campaign().lives[mother].illness_until;
    case.answer(Young::SickParent { parent: mother }, 1);
    assert_eq!(case.campaign().lives[mother].illness_until, until);
    assert_eq!(case.needs(), before);
    let rule = &young().sick_parent;
    assert_eq!(case.opinion(mother, case.child), rule.neglect_opinion);
}

#[test]
fn a_sibling_is_blamed_only_with_a_parent_at_home() {
    let mut case = case();
    let (sibling, mother) = (case.sibling, case.mother);
    let blamed = |case: &Case| {
        let campaign = case.world.campaign().unwrap();
        campaign.wrongly_blamed(&case.world, case.sibling, case.other)
    };
    let (child, what) = blamed(&case).unwrap();
    assert_eq!(child, case.child);
    assert_eq!(what.other(), sibling);
    let father = case.world.people[sibling].parents.unwrap()[1];
    for parent in [mother, father] {
        case.campaign().lives[parent].household = usize::MAX;
    }
    assert!(blamed(&case).is_none());
}

#[test]
fn each_answer_to_a_blame_moves_what_the_card_says() {
    let rule = &young().blamed;
    let expected = [
        // The sibling of the child, the parent of the child, the parent of the sibling.
        (TELL, [rule.tell_sibling, 0, rule.tell_parent]),
        (QUIET, [0, rule.quiet_parent, 0]),
        (TAKE, [rule.take_sibling, rule.take_parent, 0]),
    ];
    for (option, opinions) in expected {
        let mut case = case();
        let (child, sibling, parent) = (case.child, case.sibling, case.mother);
        let mate = case.other;
        case.answer(
            Young::Blamed {
                sibling,
                mate,
                parent,
            },
            option,
        );
        let now = [(sibling, child), (parent, child), (parent, sibling)];
        assert_eq!(now.map(|(of, about)| case.opinion(of, about)), opinions);
    }
}

#[test]
fn a_dare_can_leave_a_wound_that_hangs_from_it() {
    for hurt in [None, Some(8)] {
        let mut case = case();
        let (child, mate) = (case.child, case.other);
        let before = case.campaign().young_totals().hurt;
        case.answer(Young::Dare { mate, hurt }, ACCEPT);
        assert_eq!(case.opinion(mate, child), young().dare.accept_opinion);
        let day = case.campaign().day;
        let life = &case.campaign().lives[child];
        assert_eq!(life.condition, hurt.map(|_| Condition::Wound));
        if let Some(days) = hurt {
            assert_eq!(life.illness_until, day + days);
            let event = life.illness_event().unwrap();
            let campaign = case.campaign();
            let cause = campaign.events[event].cause.unwrap();
            assert_eq!(campaign.events[cause].kind, EventKind::Choice);
            assert_eq!(campaign.young_totals().hurt, before + 1);
        }
    }
}

#[test]
fn whoever_is_ill_already_gets_no_second_illness() {
    let mut case = case();
    let (child, mate) = (case.child, case.other);
    let campaign = case.campaign();
    campaign.lives[child].condition = Some(Condition::Pox);
    campaign.lives[child].illness_until = campaign.day + 30;
    let until = campaign.day + 30;
    case.answer(
        Young::Dare {
            mate,
            hurt: Some(8),
        },
        ACCEPT,
    );
    let life = &case.campaign().lives[child];
    assert_eq!(
        (life.condition, life.illness_until),
        (Some(Condition::Pox), until)
    );
}

#[test]
fn laughing_a_dare_off_hurts_nobody() {
    let mut case = case();
    let (child, mate) = (case.child, case.other);
    case.answer(
        Young::Dare {
            mate,
            hurt: Some(8),
        },
        1,
    );
    assert_eq!(case.opinion(mate, child), young().dare.laugh_opinion);
    assert_eq!(case.campaign().lives[child].condition, None);
}

#[test]
fn neither_the_card_nor_a_print_says_how_it_would_end() {
    let shown = [None, Some(8)].map(|hurt| {
        let mut case = case();
        let mate = case.other;
        case.think(mate, case.child, -60);
        case.ask(Young::Dare { mate, hurt });
        let dare = case.world.moment(case.child);
        let printed = format!("{:?}", case.campaign().moments);
        case.campaign().moments.waiting.clear();
        case.ask(Young::Bully { rival: mate, hurt });
        (dare, printed, case.world.moment(case.child))
    });
    assert_eq!(shown[0], shown[1]);
}

#[test]
fn whoever_cannot_stand_a_child_bullies_them_unless_they_are_the_kinder() {
    let mut case = case();
    let (child, rival) = (case.child, case.other);
    let offset = case.campaign().lives[child].offset;
    while !case.campaign().day.is_multiple_of(DAYS_PER_WEEK) {
        case.campaign().day += 1;
    }
    case.campaign().day += offset;
    case.think(child, rival, -50);
    case.think(rival, child, -50);
    case.campaign().lives[rival].traits[3] = 20;
    case.campaign().lives[child].traits[3] = 40;
    let told = case.gathered(Campaign::bullied);
    assert_eq!(told, [(child, Young::Bully { rival, hurt: None })]);
    case.campaign().lives[rival].traits[3] = 41;
    assert!(case
        .gathered(Campaign::bullied)
        .iter()
        .all(|&(id, _)| id != child));
    case.campaign().lives[rival].traits[3] = 20;
    case.think(rival, child, young().bully.from_opinion + 1);
    assert!(
        case.gathered(Campaign::bullied).is_empty(),
        "a grudge is not enough"
    );
}

#[test]
fn nobody_is_waited_for_in_the_street_by_someone_of_their_own_home() {
    let mut case = case();
    let (child, sibling) = (case.child, case.sibling);
    case.think(sibling, child, -60);
    let what = Young::Bully {
        rival: sibling,
        hurt: None,
    };
    assert!(!(case.world.campaign().unwrap()).young_stands(&case.world, child, what));
}

#[test]
fn facing_a_bully_wins_respect_or_a_wound() {
    let rule = &young().bully;
    for (hurt, change) in [(None, rule.face_opinion), (Some(8), rule.lose_opinion)] {
        let mut case = case();
        let (child, rival) = (case.child, case.other);
        case.think(rival, child, -60);
        case.answer(Young::Bully { rival, hurt }, FACE);
        assert_eq!(case.opinion(rival, child), -60 + change);
        let condition = case.campaign().lives[child].condition;
        assert_eq!(condition, hurt.map(|_| Condition::Wound));
    }
}

#[test]
fn an_older_bully_is_a_greater_risk() {
    let mut case = case();
    let (child, rival) = (case.child, case.other);
    let mut risks = Vec::new();
    for years in [0, 1, 2] {
        case.world.people[rival].born = case.world.people[child].born - 12 * years;
        let campaign = case.world.campaign().unwrap();
        risks.push(campaign.young_risk(&case.world, child, Young::Bully { rival, hurt: None }));
    }
    assert!(risks.is_sorted_by(|a, b| a < b), "{risks:?}");
}

#[test]
fn telling_at_home_eases_it_and_friends_mind() {
    let mut case = case();
    let (child, rival, friend) = (case.child, case.other, case.sibling);
    case.think(rival, child, -60);
    case.think(friend, child, 60);
    case.campaign().lives[child].opinions = vec![(friend, 60), (rival, -60)];
    case.answer(Young::Bully { rival, hurt: None }, TELL_HOME);
    let rule = &young().bully;
    assert_eq!(case.opinion(rival, child), -60 + rule.tell_opinion);
    assert_eq!(case.opinion(friend, child), 60 + rule.tell_friends);
}

#[test]
fn with_no_grown_up_at_home_nobody_can_be_told() {
    let mut case = case();
    let (child, rival) = (case.child, case.other);
    case.think(rival, child, -60);
    let home = case.campaign().lives[child].household;
    case.campaign().homes[home].members = vec![child, case.sibling];
    let what = Young::Bully { rival, hurt: None };
    case.ask(what);
    let refused = case.world.answer(child, Some(TELL_HOME));
    assert_eq!(refused, Err(young().bully.nobody.as_str()));
    let before = case.needs();
    case.world.answer(child, Some(AWAY)).unwrap();
    assert!(case.needs()[2] < before[2]);
    assert_eq!(
        case.opinion(rival, child),
        -60,
        "nothing changes between them"
    );
}

/// The home of the other child has gone to the next town.
fn gone(case: &mut Case) -> Young {
    let (child, friend) = (case.child, case.other);
    case.think(child, friend, 60);
    case.think(friend, child, 60);
    let (home, from) = (
        case.campaign().lives[friend].household,
        case.world.people[child].town,
    );
    let to = (from + 1) % 3;
    let mut campaign = case.world.campaign.take().unwrap();
    campaign.migrate(&mut case.world, home, to, 1);
    case.world.campaign = Some(campaign);
    Young::Goodbye { friend, from, to }
}

fn letters(case: &mut Case, read: bool) {
    for id in [case.child, case.other] {
        let home = case.campaign().lives[id].household;
        for member in case.campaign().homes[home].members.clone() {
            case.campaign().letters_teach(member, read);
        }
    }
}

#[test]
fn whoever_loses_a_friend_to_a_move_is_told_that_evening() {
    let mut case = case();
    let what = gone(&mut case);
    let left = case.campaign().moments.young.left.clone();
    assert_eq!(left.len(), 1);
    let told = case.gathered(|campaign, world, list| campaign.left_behind(world, &left[0], list));
    assert_eq!(told, [(case.child, what)]);
}

#[test]
fn each_goodbye_leaves_its_mark_on_both() {
    let rule = &young().goodbye;
    let expected = [
        (BYE, [rule.bye_opinion; 2]),
        (WRITE, [rule.write_opinion.min(40); 2]),
        (AWAY, [0, rule.away_opinion]),
    ];
    for (option, change) in expected {
        let mut case = case();
        let what = gone(&mut case);
        letters(&mut case, true);
        case.answer(what, option);
        let (child, friend) = (case.child, case.other);
        let now = [case.opinion(child, friend), case.opinion(friend, child)];
        assert_eq!(now, change.map(|change| 60 + change));
        let campaign = case.world.campaign().unwrap();
        let told = campaign.events().next_back().unwrap();
        let cause = campaign.event(told.cause.unwrap()).unwrap();
        assert_eq!(cause.kind, EventKind::Relocation);
    }
}

#[test]
fn nobody_promises_letters_that_cannot_be_written() {
    let mut case = case();
    let what = gone(&mut case);
    letters(&mut case, false);
    case.ask(what);
    let child = case.child;
    let refused = case.world.answer(child, Some(WRITE));
    assert_eq!(refused, Err(young().goodbye.no_letters.as_str()));
    // Character does what it can instead.
    case.campaign().moments.waiting[0].usual = WRITE;
    case.world.answer(child, None).unwrap();
    assert!(
        case.last_text().contains("salió a despedir"),
        "{}",
        case.last_text()
    );
}

#[test]
fn a_kind_rests_after_it_comes_and_always_takes_three_throws() {
    let mut case = case();
    let (child, parent) = (case.child, case.mother);
    let mut campaign = case.world.campaign.take().unwrap();
    let mut state = Vec::new();
    for came in [true, false] {
        let what = Young::SickParent { parent };
        let moment = campaign.young_moment(&mut case.world, child, what);
        assert_eq!(moment.is_some(), came);
        state.push(case.world.rng.stream("campaign.young").unwrap().state());
    }
    let mut fresh = World::new_seeded_campaign(5, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
    let own = fresh.rng.stream("campaign.young").unwrap();
    // Until this case nothing had thrown them but the days of the island.
    while own.state() != state[0] {
        roll(own, 1_000);
    }
    for _ in 0..3 {
        roll(own, 1_000);
    }
    assert_eq!(own.state(), state[1]);
}

#[test]
fn character_leans_with_its_trait() {
    let mut case = case();
    let child = case.child;
    let (_, _, chances, _) = young().of(MomentKind::Dare);
    let accepted = |case: &mut Case, openness: u8| {
        case.campaign().lives[child].traits[0] = openness;
        let campaign = case.world.campaign().unwrap();
        (0..1_000)
            .filter(|&dice| campaign.usual_young(child, chances, dice) == ACCEPT)
            .count()
    };
    assert_eq!(accepted(&mut case, 50), chances[0].permille as usize);
    assert!(accepted(&mut case, 20) < accepted(&mut case, 80));
}

#[test]
fn what_is_no_longer_so_is_not_asked() {
    let mut case = case();
    let (child, mate, mother) = (case.child, case.other, case.mother);
    case.mother_ill(5);
    case.ask(Young::SickParent { parent: mother });
    case.campaign().lives[mother].condition = None;
    assert!(case.world.moment(child).is_none());
    case.campaign().moments.waiting.clear();
    case.ask(Young::Dare { mate, hurt: None });
    case.world.people[mate].town += 1;
    assert!(case.world.moment(child).is_none());
}

impl Case {
    fn reads(&mut self, what: Young) -> String {
        self.ask(what);
        self.world.moment(self.child).unwrap().situation
    }
}

#[test]
fn no_two_dares_in_a_row_are_the_same_and_all_carry_the_same_risk() {
    let mut case = case();
    let what = Young::Dare {
        mate: case.other,
        hurt: None,
    };
    let mut before = String::new();
    let mut risk = None;
    for turn in 0..14 {
        let now = case.reads(what);
        let card = case.world.moment(case.child).unwrap();
        assert_eq!(card.situation, now, "it reads the same twice");
        assert_ne!(now, before);
        assert!(now.contains(" reta a ") && !now.contains('{'), "{now}");
        assert_eq!(
            card.options[0].risk,
            *risk.get_or_insert(card.options[0].risk)
        );
        case.world.answer(case.child, Some(turn % 2)).unwrap();
        before = now;
    }
}

#[test]
fn blame_and_a_parent_ill_remember_the_last_answer() {
    let mut case = case();
    let blamed = Young::Blamed {
        sibling: case.sibling,
        mate: case.other,
        parent: case.mother,
    };
    let ill = Young::SickParent {
        parent: case.mother,
    };
    let mother = case.mother;
    case.campaign().lives[mother].condition = Some(Condition::Wound);
    for (what, endings) in [
        (
            blamed,
            &["dijiste quién fue", "callaste", "cargaste con"][..],
        ),
        (ill, &["te quedaste a cuidar", "seguiste con lo tuyo"][..]),
    ] {
        let mut before = case.reads(what);
        assert!(!before.contains("La otra vez"), "{before}");
        assert!(!before.contains("  "), "{before}");
        for turn in 0..7 {
            let answer = turn % endings.len();
            case.world.answer(case.child, Some(answer)).unwrap();
            let now = case.reads(what);
            assert!(now.contains(endings[answer]), "{now}");
            assert_ne!(now, before);
            before = now;
        }
        case.world.answer(case.child, Some(0)).unwrap();
        case.campaign().lives[mother].condition = Some(Condition::Wound);
    }
}

/// What a child decides is felt by whoever it is done to, and in the end of that day, not before:
/// left alone when ill, they were failed by one of theirs. Whoever did fight and is told on is
/// angry, and nobody has betrayed them: it is the truth.
#[test]
fn what_a_child_decides_is_felt_by_whoever_it_is_done_to() {
    let felt = |option: usize, what: fn(&Case) -> Young, whom: fn(&Case) -> usize| {
        let mut case = case_of(island(true));
        case.mother_ill(9);
        let (child, whom) = (case.child, whom(&case));
        case.campaign().psyche_forget(&[child, whom]);
        let what = what(&case);
        case.answer(what, option);
        let mut campaign = case.world.campaign.take().unwrap();
        campaign.psyche_day(&case.world);
        let memory = |id: usize| {
            let kept = &campaign.mind(id).unwrap().memories;
            let kept = kept
                .iter()
                .rev()
                .find(|memory| campaign.events[memory.event].kind == EventKind::Choice);
            kept.map(|memory| (memory.feeling, memory.blame, memory.is_betrayal()))
        };
        (memory(child), memory(whom))
    };
    let blamed = |case: &Case| Young::Blamed {
        sibling: case.sibling,
        mate: case.other,
        parent: case.mother,
    };
    let sick = |case: &Case| Young::SickParent {
        parent: case.mother,
    };
    let (sibling, mother) = (|case: &Case| case.sibling, |case: &Case| case.mother);
    let by = |whom: Option<(Feeling, Blame, bool)>| {
        whom.map(|(feeling, blame, dear)| (feeling, matches!(blame, Blame::Person(_)), dear))
    };
    let told_on = by(felt(TELL, blamed, sibling).1);
    assert_eq!(told_on, Some((Feeling::Anger, true, false)));
    let covered = by(felt(TAKE, blamed, sibling).1);
    assert_eq!(covered, Some((Feeling::Gratitude, true, false)));
    assert_eq!(by(felt(QUIET, blamed, sibling).1), None);
    let cared = by(felt(CARE, sick, mother).1);
    assert_eq!(cared, Some((Feeling::Gratitude, true, false)));
    let left = by(felt(1, sick, mother).1);
    assert_eq!(left, Some((Feeling::Anger, true, true)));
    let dare = |case: &Case| Young::Dare {
        mate: case.other,
        hurt: None,
    };
    let mate = |case: &Case| case.other;
    let dared = felt(ACCEPT, dare, mate);
    assert_eq!(by(dared.0), Some((Feeling::Joy, false, false)));
    assert_eq!(by(felt(1, dare, mate).0), None);
}

/// A goodbye grieves both; whoever was not seen off was failed by a friend.
#[test]
fn a_goodbye_is_grieved_by_both_and_a_missed_one_is_a_betrayal() {
    for (option, both) in [(BYE, true), (AWAY, false)] {
        let mut case = case_of(island(true));
        let what = gone(&mut case);
        let (child, friend) = (case.child, case.other);
        case.campaign().psyche_forget(&[child, friend]);
        case.answer(what, option);
        let mut campaign = case.world.campaign.take().unwrap();
        campaign.psyche_day(&case.world);
        let grief = [child, friend]
            .map(|id| campaign.mind(id).unwrap().feelings[Feeling::Grief as usize] > 0);
        assert_eq!(grief, [both; 2]);
        let betrayed = campaign.mind(friend).unwrap().memories.iter();
        assert_eq!(
            betrayed.filter(|memory| memory.is_betrayal()).count() == 1,
            !both
        );
    }
}
