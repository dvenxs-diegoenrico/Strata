//! The moment of a visit (option `ties`): someone's own week brings them to the door of a person
//! they know. A friend in trouble looks for comfort; a rival comes to argue. Whoever is visited
//! answers, and the same answer leaves the same for everyone.
use super::super::ties::Act;
use super::rules::{check, Choice};
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

/// Answers, in the order of the cards.
const STAY: usize = 0;
const SECOND: usize = 1;
const LEAVE: usize = 2;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    rest_days: u32,
    visitor_opinion: i8,
    min_age: u32,
    steady_permille: u32,
    per_trait: u32,
    comfort: Comfort,
    quarrel: Quarrel,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Comfort {
    situation: String,
    grief: String,
    illness: String,
    hunger: String,
    listen_needs: [i32; 5],
    later_opinion: i8,
    no_coin: String,
    later: String,
    gave: String,
    options: [Choice; 3],
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Quarrel {
    situation: String,
    listen_opinion: i8,
    listen_needs: [i32; 5],
    stood: String,
    heard: String,
    left: String,
    options: [Choice; 3],
}

fn data() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../../data/people/visits.json"))
                .expect("Strata visits data");
        check(&rules.comfort.options);
        check(&rules.quarrel.options);
        assert!(!rules.note.is_empty() && rules.visitor_opinion > 0);
        rules
    })
}

fn fill(world: &World, text: &str, person: usize, visitor: usize) -> String {
    text.replace("{name}", &world.people[person].name(person))
        .replace("{other}", &world.people[visitor].name(visitor))
}

impl Campaign {
    /// Whether this week of `visitor` with `person` is one of those that ask for an answer. It is
    /// put aside until the day is over; the pair then rests for a season.
    pub(in super::super) fn comes_to(
        &mut self,
        world: &World,
        visitor: usize,
        person: usize,
        activity: Activity,
    ) -> bool {
        let rule = data();
        let grown = |id: usize| world.people[id].age(world.month) >= rule.min_age;
        if !self.ties_enabled()
            || self.lives[visitor].household == self.lives[person].household
            || !(grown(visitor) && grown(person))
        {
            return false;
        }
        let thinks = self.opinion_of(visitor, person);
        let quarrel = activity == Activity::Quarrel;
        let comes = if quarrel {
            thinks <= -50
        } else {
            activity == Activity::Socialize
                && thinks >= rule.visitor_opinion
                && self.can_comfort(person, visitor)
        };
        if !comes || !self.ties.may_come([visitor, person], self.day) {
            return false;
        }
        let until = self.day + rule.rest_days;
        self.ties.came([visitor, person], until, quarrel);
        true
    }

    /// Among the last things of a day, so that the followed life, who answers once it is over,
    /// finds everything as residents did. One throw of `campaign.ties` for each visit, whoever is
    /// visited.
    pub(in super::super) fn daily_visits(&mut self, world: &mut World) {
        for ([visitor, person], quarrel) in self.ties.at_the_door() {
            let own = world.rng.stream("campaign.ties");
            let dice = roll(own.expect("ties stream"), 1_000);
            let rule = data();
            let kind = u32::from(self.lives[person].traits[3]) * rule.per_trait / 255;
            let steady = dice < rule.steady_permille + kind;
            let moment = Moment {
                person,
                // The kind listen to a friend and walk away from a rival.
                usual: if steady != quarrel { STAY } else { LEAVE },
                about: About::Visit { visitor, quarrel },
            };
            if self.stands(world, &moment) {
                self.arise(world, moment);
            }
        }
    }

    /// While both live in the same town, and not together. A friend, while the trouble lasts
    /// and nothing else of this day has comforted them.
    pub(super) fn visit_stands(
        &self,
        world: &World,
        person: usize,
        visitor: usize,
        quarrel: bool,
    ) -> bool {
        let other = &world.people[visitor];
        other.died.is_none()
            && other.town == world.people[person].town
            && self.lives[person].household != self.lives[visitor].household
            && (quarrel || self.can_comfort(person, visitor))
    }

    fn gift_of(&self, person: usize) -> u64 {
        let coins = self.homes[self.lives[person].household].coins;
        Act::Gift.activity().coins_spent(coins)
    }

    pub(super) fn act_visit(
        &mut self,
        world: &World,
        person: usize,
        visitor: usize,
        quarrel: bool,
        option: usize,
    ) {
        if quarrel {
            self.act_quarrel(world, person, visitor, option);
            return;
        }
        let rule = &data().comfort;
        // Whoever would give and cannot any more leaves it for another day.
        let poor = option == SECOND && self.gift_of(person) == 0;
        match option {
            STAY => {
                self.feel(person, rule.listen_needs);
                self.after(world, person, visitor, Act::Comfort, None);
            }
            SECOND if !poor => {
                let trouble = self.trouble(visitor).flatten();
                let given = self.gain(person, visitor, Act::Gift);
                let text = fill(world, &rule.gave, person, visitor);
                let text = text.replace("{coins}", &coins(given));
                let event = self.tell_visit(world, [person, visitor], trouble, text, 1);
                self.after(world, person, visitor, Act::Gift, Some(event));
            }
            _ => {
                let trouble = self.trouble(visitor).flatten();
                let text = fill(world, &rule.later, person, visitor);
                let event = self.tell_visit(world, [person, visitor], trouble, text, -1);
                let thinks = [rule.later_opinion, 0];
                self.befriend(world, person, visitor, thinks, Some(event));
            }
        }
    }

    fn act_quarrel(&mut self, world: &World, person: usize, visitor: usize, option: usize) {
        let rule = &data().quarrel;
        let text = match option {
            STAY => &rule.stood,
            SECOND => &rule.heard,
            _ => &rule.left,
        };
        let text = fill(world, text, person, visitor);
        let cause = self.opinion_reason(visitor, person);
        let event = self.told(world, &[person, visitor], cause, text);
        match option {
            STAY => {
                let [hurt, _] = Act::Argue.opinions();
                self.befriend(world, person, visitor, [hurt, hurt], Some(event));
            }
            SECOND => {
                self.feel(person, rule.listen_needs);
                let thinks = [rule.listen_opinion, 0];
                self.befriend(world, person, visitor, thinks, Some(event));
            }
            _ => {}
        }
    }

    fn tell_visit(
        &mut self,
        world: &World,
        who: [usize; 2],
        cause: Option<usize>,
        text: String,
        tone: i8,
    ) -> usize {
        let town = Some(world.people[who[0]].town);
        let event = self.event_add(EventKind::Talk, town, &who, cause, text);
        self.psyche_tone(event, tone);
        event
    }

    pub(super) fn visit_face(
        &self,
        world: &World,
        person: usize,
        visitor: usize,
        quarrel: bool,
    ) -> Face {
        let rule = data();
        let given = coins(self.gift_of(person));
        let trouble = if self.mourns(visitor) {
            &rule.comfort.grief
        } else if self.lives[visitor].condition.is_some() {
            &rule.comfort.illness
        } else {
            &rule.comfort.hunger
        };
        let (situation, options) = if quarrel {
            (&rule.quarrel.situation, &rule.quarrel.options)
        } else {
            (&rule.comfort.situation, &rule.comfort.options)
        };
        let regard = rules().matches.regard.of(self.opinion_of(visitor, person));
        let no_coin = !quarrel && self.gift_of(person) == 0;
        Face {
            choices: options,
            situation: fill(world, situation, person, visitor)
                .replace("{trouble}", trouble)
                .replace("{regard}", regard),
            costs: options
                .iter()
                .map(|option| option.cost.replace("{coins}", &given))
                .collect(),
            blocked: vec![None, no_coin.then_some(&*rule.comfort.no_coin), None],
            risk: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests;
