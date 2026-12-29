//! When a decision is on the stage: while its card is open, each option in its turn or the one the
//! cursor is on; and once it is answered, what was chosen, with what came of it in words. The page
//! of a year shows in the same way what is marked on it.
use strata_panels::{year, Action, Command, View};
use strata_sim::campaign::{Card, Concern};
use strata_sim::demo_world::World;

use super::{caption, card, reel, set, Matter, Scene};
use crate::library::Library;
use crate::seasons::Season;
use crate::seats::life::{self, Seen};
use crate::seats::set::Set;
use crate::seats::{put_on, Act, Stage, TURN};

/// What the scene is worked out for, beside the day: apart from those of a draft (`draft_key`).
const ASKED: u8 = 200;
const DONE: u8 = 201;
const MARKED: u8 = 100;

/// A card as it was when it opened. Its scenes are laid out then: once it is answered the world is
/// another, and what was chosen is still to be seen.
pub(in crate::seats) struct Question {
    person: usize,
    day: u32,
    concern: Concern,
    card: Card,
    scenes: Vec<(Scene, Set)>,
    season: Season,
    /// The last answer given from the panel before this one.
    before: Option<(u32, usize)>,
    /// What was chosen and what came of it.
    done: Option<(Scene, String)>,
}

impl Question {
    fn new(seen: &Seen, card: Card, concern: Concern, before: Option<(u32, usize)>) -> Self {
        let scenes = reel(&card, &concern).into_iter();
        Self {
            person: seen.id,
            day: seen.campaign.day(),
            concern,
            card,
            scenes: scenes
                .map(|scene| (scene, set(seen, &concern, scene.option)))
                .collect(),
            season: seen.season,
            before,
            done: None,
        }
    }

    fn acts(&self) -> Vec<Act> {
        let scenes = self.scenes.iter();
        scenes.map(|(scene, _)| Act::Choice(*scene)).collect()
    }

    fn set(&self, scene: Scene) -> Option<Set> {
        let mut scenes = self.scenes.iter();
        scenes
            .find(|(other, _)| *other == scene)
            .map(|(_, set)| set.clone())
    }
}

/// Shows the card that is open, or the answer just given. False when there is neither.
pub(in crate::seats) fn direct(
    stage: &mut Stage,
    world: &World,
    view: Option<&View>,
    pointed: Option<Action>,
    who: usize,
    passed: f32,
    library: &mut Library,
) -> bool {
    let Some(view) = view.filter(|_| stage.billed.is_none()) else {
        return false;
    };
    let mut question = stage.question.take().filter(|asked| asked.person == who);
    let open = view.draft.card.then(|| card(world, who)).flatten();
    let concern = world.concern(who);
    let on = if let Some((card, concern)) = open.zip(concern) {
        let day = world.campaign().map_or(0, |campaign| campaign.day());
        let same = question.as_ref().is_some_and(|asked| {
            asked.done.is_none() && (asked.day, &asked.concern) == (day, &concern)
        });
        if !same {
            let Some(seen) = Seen::of(world, who) else {
                return false;
            };
            question = Some(Question::new(&seen, card, concern, view.draft.answered));
        }
        let Some(asked) = &question else {
            return false;
        };
        let mut acts = asked.acts();
        let pointed =
            match pointed {
                Some(Action::Run(
                    Command::Card(id, option) | Command::Answer(id, Some(option)),
                )) if id == who => Some(Act::Choice(Scene {
                    matter: Matter::of(&concern),
                    option: Some(option),
                })),
                _ => None,
            };
        if let Some(only) = stage.only.filter(|only| acts.contains(only)) {
            acts = vec![only];
        } else if let Some(act) = pointed.filter(|act| acts.contains(act)) {
            // It stays under the cursor and moves on once the cursor has left.
            if stage.on != Some(act) {
                stage.on = Some(act);
                stage.held = false;
            }
            stage.since = stage.since.min(TURN - 2.0);
        }
        stage.direct(acts, passed);
        ASKED
    } else {
        let Some(asked) = &mut question else {
            return false;
        };
        if asked.done.is_none() {
            let answer = view
                .draft
                .answered
                .filter(|_| view.draft.answered != asked.before);
            // Put off, or left to character: nothing of it was chosen here.
            let Some((_, option)) = answer else {
                return false;
            };
            let scene = Scene {
                matter: Matter::of(&asked.concern),
                option: Some(option),
            };
            let told = view.notice.as_ref().map(|(text, _)| text.clone());
            let told = told.unwrap_or_else(|| caption(&asked.card, Some(option)));
            asked.done = Some((scene, told));
            if stage.on != Some(Act::Choice(scene)) {
                stage.on = Some(Act::Choice(scene));
                stage.since = 0.0;
            }
            // Seen for a while, however long it was on before.
            stage.since = stage.since.min(TURN / 2.0);
            stage.reel = vec![Act::Choice(scene)];
        }
        stage.since += passed;
        if stage.since > TURN {
            return false;
        }
        DONE
    };
    if let (Some(Act::Choice(scene)), Some(asked)) = (stage.on, &question) {
        let key = Some((asked.day, Act::Choice(scene), Some(on)));
        if stage.seen != key {
            if let Some(set) = asked.set(scene) {
                let done = asked.done.as_ref().map(|(_, told)| told.clone());
                let words = done.unwrap_or_else(|| caption(&asked.card, scene.option));
                put_on(stage, key, set, words, asked.season, library);
            }
        }
    }
    stage.question = question;
    true
}

/// Shows what is marked on the page of the year: where those weeks would be spent. False when the
/// page is not open or nothing is marked.
pub(in crate::seats) fn direct_year(
    stage: &mut Stage,
    seen: &Seen,
    view: Option<&View>,
    pointed: Option<Action>,
    passed: f32,
    library: &mut Library,
) -> bool {
    let quiet = stage.billed.is_none() && stage.only.is_none();
    let Some(view) = view.filter(|view| quiet && view.draft.year) else {
        return false;
    };
    let Some(page) = seen.world.year_page(seen.id) else {
        return false;
    };
    let picks = view.draft.leanings.unwrap_or_else(|| year::chosen(&page));
    let over = match pointed {
        Some(Action::Lean(leaning)) => Some(leaning),
        _ => None,
    };
    let mut marked: Vec<(Act, usize, String)> = Vec::new();
    let mut looked = None;
    for option in &page.options {
        let shown = over == Some(option.index);
        if picks >> option.index & 1 == 0 && !shown {
            continue;
        }
        // At a parent's work, it is their trade.
        let trade = match seen.world.trade_at_home(seen.id).filter(|_| option.at_work) {
            Some((_, track)) => super::board::trade_of(track),
            None => seen.trade(seen.id),
        };
        let activity = if option.at_work {
            strata_sim::campaign::Activity::Work
        } else {
            option.activity
        };
        let act = Act::Life(life::Scene::of_activity(activity, trade));
        let words = format!("{}: {}.", option.label, option.gives);
        if shown {
            looked = Some(act);
        }
        match marked.iter_mut().find(|(other, ..)| *other == act) {
            // Two ways to spend the weeks in the same place.
            Some(same) if shown => *same = (act, option.index, words),
            Some(_) => {}
            None => marked.push((act, option.index, words)),
        }
    }
    if marked.is_empty() {
        return false;
    }
    if let Some(act) = looked {
        if stage.on != Some(act) {
            stage.on = Some(act);
            stage.held = false;
        }
        stage.since = stage.since.min(TURN - 2.0);
    }
    stage.direct(marked.iter().map(|(act, ..)| *act).collect(), passed);
    let on = marked.into_iter().find(|(act, ..)| Some(*act) == stage.on);
    let Some((Act::Life(scene), index, words)) = on else {
        return false;
    };
    let key = Some((
        seen.campaign.day(),
        Act::Life(scene),
        Some(MARKED + index as u8),
    ));
    if stage.seen != key {
        put_on(
            stage,
            key,
            life::set(seen, scene),
            words,
            seen.season,
            library,
        );
    }
    true
}
