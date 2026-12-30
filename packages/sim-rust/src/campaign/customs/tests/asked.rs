//! What the followed life is asked about customs, and that answering does what a resident does.
use super::*;

impl Case {
    /// Follows somebody, with decisions on.
    fn follow(&mut self, who: usize) {
        self.edit(|campaign, _| {
            campaign.choices_on = true;
            campaign.followed = Some(who);
        });
    }

    fn asked(&self) -> Option<MomentKind> {
        let who = self.campaign().followed.unwrap();
        self.world.moment_kind(who)
    }

    fn card(&self) -> Card {
        let who = self.campaign().followed.unwrap();
        self.world.moment(who).expect("a card")
    }

    fn answer(&mut self, option: Option<usize>) {
        let who = self.campaign().followed.unwrap();
        self.world.answer(who, option).unwrap();
    }

    /// The first adult, followed, could begin one over the death of the second.
    fn could(kind: bool) -> (Self, usize) {
        let mut case = case();
        let (who, dead) = (case.adults[0], case.adults[1]);
        case.starved(dead);
        case.moved(who, dead);
        if !kind {
            case.edit(|campaign, _| campaign.lives[who].traits[KINDNESS] = 0);
        }
        case.follow(who);
        (case, who)
    }

    /// The keeper of a table is gone, and whoever helped to pay for it is followed.
    fn heir() -> (Self, usize) {
        let mut case = Self::begun();
        let (old, next) = (case.adults[0], case.adults[2]);
        let home = case.home(next);
        case.edit(|campaign, world| {
            campaign.customs.kept[0].homes.push((home, 2));
            campaign.customs.kept[0].homes.sort_unstable();
            campaign.die(world, old, DeathCause::OldAge, None);
            let of_year = campaign.day_of_table(&campaign.customs.kept[0]).unwrap();
            campaign.day = DAYS_PER_YEAR + of_year - 1;
            world.month = campaign.day / DAYS_PER_MONTH;
        });
        case.follow(next);
        (case, next)
    }

    fn evening(&mut self) {
        self.edit(|campaign, world| campaign.customs_evening(world));
    }

    fn next_day(&mut self) {
        self.edit(|campaign, world| {
            campaign.settle_moments(world);
            campaign.day += 1;
            campaign.lay_tables(world);
        });
    }
}

#[test]
fn whoever_plays_is_asked_and_nothing_begins_meanwhile() {
    let (mut case, who) = Case::could(true);
    case.begin(28);
    assert_eq!((case.asked(), case.count()), (Some(MomentKind::Custom), 0));
    let card = case.card();
    assert!(card.situation.contains("murió de hambre"));
    assert!(card.options[0].cost.contains("6 días de pan"));
    assert!(card.options[0].cost.contains("moneda"));
    let said = [
        &card.situation,
        &card.options[0].cost,
        &card.options[1].cost,
    ];
    assert!(said.iter().all(|text| !text.contains('{')), "{said:?}");
    case.answer(Some(0));
    assert_eq!((case.custom().keeper, case.custom().founder), (who, who));
}

#[test]
fn playing_it_or_leaving_it_to_character_begins_the_same() {
    let begun = |how: usize| {
        let (mut case, who) = Case::could(true);
        match how {
            0 => case.edit(|campaign, _| campaign.choices_on = false),
            1 => case.world.delegate(who, MomentKind::Custom, true).unwrap(),
            _ => {}
        }
        case.begin(28);
        if how >= 2 {
            case.answer([Some(0), None][how - 2]);
        }
        (case.custom().clone(), case.told().text.clone())
    };
    let resident = begun(0);
    assert!((1..4).all(|how| begun(how) == resident));
}

#[test]
fn whoever_is_not_kind_can_choose_it_but_their_character_does_not() {
    let (mut case, who) = Case::could(false);
    case.begin(28);
    case.answer(None);
    assert_eq!(case.count(), 0);
    let (mut case, _) = Case::could(false);
    case.world.delegate(who, MomentKind::Custom, true).unwrap();
    case.begin(28);
    assert_eq!((case.asked(), case.count()), (None, 0));
    let (mut case, _) = Case::could(false);
    case.begin(28);
    case.answer(Some(0));
    assert_eq!(case.custom().keeper, who);
}

#[test]
fn a_no_is_respected_for_two_years_and_somebody_else_can_begin_it() {
    let (mut case, who) = Case::could(true);
    case.begin(28);
    case.answer(Some(1));
    case.begin(56);
    assert_eq!((case.asked(), case.count()), (None, 0));
    let (other, dead) = (case.adults[2], case.adults[1]);
    case.moved(other, dead);
    case.begin(84);
    assert_eq!(case.custom().keeper, other);
    // Asked again once the time has gone by, if somebody has died since.
    let (mut case, _) = Case::could(true);
    case.begin(28);
    case.answer(Some(1));
    let dead = case.adults[3];
    case.edit(|campaign, _| campaign.day = 28 + 672 - 30);
    case.starved(dead);
    case.moved(who, dead);
    case.begin(28 + 672 - 28);
    assert_eq!(case.asked(), None);
    case.begin(28 + 672);
    assert_eq!(case.asked(), Some(MomentKind::Custom));
}

#[test]
fn nobody_is_asked_what_they_could_not_do() {
    let (mut case, who) = Case::could(true);
    let home = case.home(who);
    case.edit(|campaign, _| campaign.homes[home].coins = 0);
    case.begin(28);
    assert_eq!((case.asked(), case.count()), (None, 0));
}

#[test]
fn the_next_in_line_is_asked_the_evening_before() {
    let (mut case, next) = Case::heir();
    case.edit(|campaign, _| campaign.day -= 1);
    case.evening();
    assert_eq!(case.asked(), None);
    case.edit(|campaign, _| campaign.day += 1);
    case.evening();
    let card = case.card();
    assert_eq!(case.asked(), Some(MomentKind::Custom));
    assert!(card.situation.contains("2 años") && !card.situation.contains('{'));
    case.answer(Some(0));
    case.next_day();
    assert_eq!(case.custom().keeper, next);
}

#[test]
fn a_table_somebody_leaves_passes_to_another_or_ends() {
    let (mut case, next) = Case::heir();
    case.evening();
    case.answer(Some(1));
    case.next_day();
    assert_eq!(case.count(), 0, "nobody else had paid for it");
    let (mut case, _) = Case::heir();
    let other = case.adults[3];
    let home = case.home(other);
    case.edit(|campaign, _| {
        campaign.customs.kept[0].homes.push((home, 1));
        campaign.customs.kept[0].homes.sort_unstable();
    });
    case.evening();
    case.answer(Some(1));
    case.next_day();
    let keeper = case.custom().keeper;
    assert_eq!(case.home(keeper), home);
    assert_ne!(case.home(next), home);
    assert!(case.custom().refused.is_empty());
}

#[test]
fn taking_it_on_by_character_is_what_a_resident_does() {
    let kept = |how: usize| {
        let (mut case, next) = Case::heir();
        match how {
            0 => case.edit(|campaign, _| campaign.choices_on = false),
            1 => case.world.delegate(next, MomentKind::Custom, true).unwrap(),
            _ => {}
        }
        case.evening();
        case.next_day();
        (case.custom().clone(), case.told().text.clone())
    };
    let resident = kept(0);
    assert!((1..3).all(|how| kept(how) == resident));
}

#[test]
fn whoever_plays_is_asked_first_and_a_no_lets_the_other_begin_that_day() {
    let both = || {
        let (mut case, who) = Case::could(false);
        // Another, kind enough, cares for the same dead.
        let (other, dead) = (case.adults[2], case.adults[1]);
        case.moved(other, dead);
        case.edit(|campaign, _| campaign.lives[who].traits[KINDNESS] = 0);
        case.begin(28);
        assert_eq!((case.asked(), case.count()), (Some(MomentKind::Custom), 0));
        (case, who, other)
    };
    let (mut case, who, _) = both();
    case.answer(Some(0));
    assert_eq!((case.custom().founder, case.count()), (who, 1));
    let (mut case, _, other) = both();
    case.answer(Some(1));
    assert_eq!((case.custom().founder, case.count()), (other, 1));
}

/// Somebody who helps with nothing yet is followed, the evening before the table of another's.
fn before_a_table(likes: i8) -> (Case, usize) {
    let mut case = Case::begun();
    let keeper = case.adults[0];
    // Whoever heads another home speaks for it.
    let heads = |&id: &usize| {
        let home = case.home(id);
        home != case.home(keeper) && case.campaign().homes[home].members[0] == id
    };
    let who = case.adults[1..].iter().copied().find(heads).unwrap();
    case.edit(|campaign, world| {
        campaign.lives[who].opinions = vec![(keeper, likes)];
        let of_year = campaign.day_of_table(&campaign.customs.kept[0]).unwrap();
        campaign.day = DAYS_PER_YEAR + of_year - 1;
        world.month = campaign.day / DAYS_PER_MONTH;
    });
    case.follow(who);
    (case, who)
}

fn helps(case: &Case, who: usize) -> bool {
    let gives = case.campaign().what_homes_give(&case.world, case.custom());
    gives.iter().any(|&(home, _)| home == case.home(who))
}

#[test]
fn whether_your_home_helps_is_asked_once_for_each_keeper() {
    // What they think of the keeper is what a resident does; the answer is theirs either way.
    for (likes, option) in [(60, 0), (60, 1), (0, 0), (0, 1)] {
        let (mut case, who) = before_a_table(likes);
        case.evening();
        assert_eq!(case.asked(), Some(MomentKind::Custom), "{likes}");
        let card = case.card();
        assert!(card.situation.contains("ayudar a pagarla") && !card.situation.contains('{'));
        case.answer(Some(option));
        assert_eq!(helps(&case, who), option == 0, "{likes} {option}");
        case.evening();
        assert_eq!(case.asked(), None, "it has been said already");
    }
}

#[test]
fn left_to_character_a_home_helps_who_it_thinks_well_of() {
    for likes in [60, 0] {
        let (mut case, who) = before_a_table(likes);
        case.world.delegate(who, MomentKind::Custom, true).unwrap();
        case.evening();
        assert_eq!((case.asked(), helps(&case, who)), (None, likes == 60));
        assert!(case.custom().said.is_empty());
        let (mut case, who) = before_a_table(likes);
        case.evening();
        case.answer(None);
        assert_eq!(helps(&case, who), likes == 60);
    }
}

#[test]
fn a_home_without_bread_to_spare_is_not_asked_to_help() {
    let (mut case, who) = before_a_table(60);
    let home = case.home(who);
    case.edit(|campaign, _| campaign.homes[home].coins = 0);
    case.evening();
    assert_eq!(case.asked(), None);
}

#[test]
fn nobody_dead_keeps_a_town_from_beginning_customs() {
    let (mut case, who) = Case::could(true);
    let other = case.adults[2];
    let dead = case.adults[1];
    case.moved(other, dead);
    case.leave(who);
    case.begin(28);
    assert_eq!((case.count(), case.custom().founder), (1, other));
}

#[test]
fn whoever_says_yes_has_the_table_whatever_changes_overnight() {
    let (mut case, next) = Case::heir();
    let other = case.adults[3];
    let home = case.home(other);
    case.evening();
    case.answer(Some(0));
    case.edit(|campaign, _| {
        campaign.customs.kept[0].homes.push((home, 9));
        campaign.customs.kept[0].homes.sort_unstable();
    });
    case.next_day();
    assert_eq!((case.custom().keeper, case.custom().heir), (next, None));
}

#[test]
fn whoever_would_have_begun_one_and_has_moved_does_not_begin_it_elsewhere() {
    let (mut case, who) = Case::could(false);
    let (other, dead) = (case.adults[2], case.adults[1]);
    case.moved(other, dead);
    case.edit(|campaign, _| campaign.lives[who].traits[KINDNESS] = 0);
    case.begin(28);
    case.edit(|_, world| world.people[other].town = TOWN + 1);
    case.answer(Some(1));
    assert_eq!(case.campaign().customs.kept.len(), 0);
}

#[test]
fn what_character_answers_does_not_bind_the_home() {
    let (mut case, who) = before_a_table(0);
    case.evening();
    case.answer(None);
    assert!(!helps(&case, who));
    case.evening();
    assert_eq!(case.asked(), None, "nobody is asked the same every year");
    let keeper = case.adults[0];
    case.edit(|campaign, _| campaign.lives[who].opinions = vec![(keeper, 60)]);
    assert!(helps(&case, who), "they think well of them now");
}

#[test]
fn only_whoever_heads_a_home_offers_its_coins() {
    let (mut case, who) = before_a_table(60);
    let home = case.home(who);
    // Somebody else heads it, and is not their partner.
    let head = case.adults[4];
    case.edit(|campaign, _| campaign.homes[home].members.insert(0, head));
    case.evening();
    assert_eq!(case.asked(), None);
}
