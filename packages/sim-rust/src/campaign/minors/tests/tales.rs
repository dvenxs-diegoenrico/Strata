//! The stories of thefts leave children out: no traitor, no feud, and no name for who did it.
use super::*;
use crate::stories::{self, Story};

impl Case {
    /// Somebody takes something from somebody, and the one robbed suspects `blamed`. Gives back
    /// the theft and the suspicion.
    fn robbed(&mut self, [thief, victim, blamed]: [usize; 3], young: bool) -> [usize; 2] {
        let campaign = self.campaign();
        let text = "un hurto".to_owned();
        let crime = campaign.event_add(EventKind::Crime, Some(0), &[thief, victim], None, text);
        if young {
            campaign.minors.thefts.insert(crime, Reason::Wanting);
        }
        let (text, who) = ("sospecha".to_owned(), [victim, blamed]);
        let blame = campaign.event_add(EventKind::Rumor, Some(0), &who, Some(crime), text);
        [crime, blame]
    }

    fn story(&self, pattern: &str) -> Option<Story> {
        let mut all = stories::sift(&self.world, usize::MAX).into_iter();
        all.find(|story| story.pattern == pattern)
    }
}

#[test]
fn a_child_who_takes_something_from_a_friend_is_no_traitor() {
    for young in [true, false] {
        let mut case = case();
        let [child, friend] = [case.child, case.friends[0]];
        let text = "amistad".to_owned();
        (case.campaign()).event_add(EventKind::Bond, None, &[child, friend], None, text);
        case.robbed([child, friend, child], young);
        assert_eq!(case.story("Traición").is_some(), !young, "young: {young}");
    }
}

#[test]
fn a_theft_each_way_is_a_story_only_between_the_grown() {
    for (first, second) in [(true, false), (false, true), (true, true), (false, false)] {
        let mut case = case();
        let [one, other] = [case.child, case.friends[0]];
        case.robbed([one, other, one], first);
        case.robbed([other, one, other], second);
        assert_eq!(
            case.story("Robo de ida y vuelta").is_some(),
            !first && !second,
            "young: {first}, {second}"
        );
    }
}

/// The innocent keeps the story, which says nothing of a child: neither the name, nor whose.
#[test]
fn whoever_was_blamed_for_a_child_is_cleared_without_naming_them() {
    for young in [true, false] {
        let mut case = case();
        // Blamed for what a child of their own home did.
        let [child, blamed, victim] = [case.child, case.grown, case.friends[0]];
        let [crime, blame] = case.robbed([child, victim, blamed], young);
        let campaign = case.campaign();
        let text = "se habla".to_owned();
        let talk = campaign.event_add(EventKind::Rumor, Some(0), &[blamed], Some(blame), text);
        let text = "perdió la confianza del pueblo y bajó".to_owned();
        let fall = campaign.event_add(EventKind::Career, Some(0), &[blamed], Some(talk), text);
        let story = case.story("El inocente señalado").unwrap();
        let name = |id: usize| case.world.people[id].name(id);
        assert_eq!(story.title, format!("{} no fue", name(blamed)));
        let ends = story.summary.ends_with(" No había tenido nada que ver.");
        assert_eq!(ends, young, "{}", story.summary);
        assert_eq!(story.summary.contains(&name(child)), !young);
        if young {
            assert_eq!(story.cast, [blamed, victim]);
            assert_eq!(story.events, [blame, talk, fall]);
        } else {
            assert_eq!(story.cast, [blamed, child, victim]);
            assert_eq!(story.events, [crime, blame, talk, fall]);
        }
    }
}
