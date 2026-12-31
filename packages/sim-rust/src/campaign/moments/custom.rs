//! Customs, as cards (`data/people/tables.json`, option `customs`): to begin a table, and to take one
//! on when its keeper is gone. What each answer does is in `customs/asked.rs`. It rolls no dice.
use super::super::customs::{Asked, CustomKind};
use super::rules::{check, Choice};
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct Rules {
    begin: Begin,
    join: Take,
    take: Take,
}

#[derive(Deserialize)]
struct Begin {
    situation: String,
    own: String,
    hungry: String,
    died: String,
    options: [Choice; 2],
}

#[derive(Deserialize)]
struct Take {
    situation: String,
    options: [Choice; 2],
}

fn data() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let text = include_str!("../../../../../data/people/tables.json");
        let rules: Rules = serde_json::from_str(text).expect("Strata tables data");
        check(&rules.begin.options);
        check(&rules.join.options);
        check(&rules.take.options);
        rules
    })
}

impl Campaign {
    /// Asks the followed life about a custom, or lets its character answer at once.
    pub(in super::super) fn custom_arises(
        &mut self,
        world: &mut World,
        person: usize,
        usual: usize,
        ask: Asked,
    ) {
        let about = About::Custom(ask);
        let moment = Moment {
            person,
            usual,
            about,
        };
        self.arise(world, moment);
    }

    pub(super) fn custom_concern(&self, ask: Asked) -> Option<Concern> {
        Some(match ask {
            Asked::Begin { cause, .. } => Concern::Custom {
                other: self.events[cause].actors[0],
                table: TableCard::Begin,
            },
            Asked::Join { event } => Concern::Custom {
                other: self.custom_begun(event)?.keeper,
                table: TableCard::Join,
            },
            Asked::Take { event } => Concern::Custom {
                other: self.custom_begun(event)?.keeper,
                table: TableCard::Take,
            },
        })
    }

    pub(super) fn custom_face(&self, world: &World, person: usize, ask: Asked) -> Face {
        let rule = data();
        let name = |id: usize| world.people[id].name(id);
        let (situation, options, kind, other): (_, _, CustomKind, usize) = match ask {
            Asked::Begin { kind, cause, .. } => {
                let other = self.events[cause].actors[0];
                (&rule.begin.situation, &rule.begin.options, kind, other)
            }
            Asked::Join { event } | Asked::Take { event } => {
                let custom = self.custom_begun(event).expect("a card that stands");
                let (kind, keeper) = (custom.kind, custom.keeper);
                let card = if matches!(ask, Asked::Take { .. }) {
                    &rule.take
                } else {
                    &rule.join
                };
                (&card.situation, &card.options, kind, keeper)
            }
        };
        let saw = match ask {
            Asked::Begin { .. } if other == person => &rule.begin.own,
            Asked::Begin { cause, .. } if self.events[cause].kind == EventKind::Death => {
                &rule.begin.died
            }
            _ => &rule.begin.hungry,
        };
        let home = self.lives[person].household;
        let years = match self.years_of_table(ask, home) {
            1 => "1 año".to_owned(),
            many => format!("{many} años"),
        };
        let (days, cost) = self.most_given(home);
        let fill = |text: &str| {
            text.replace("{saw}", saw)
                .replace("{name}", &name(person))
                .replace("{other}", &name(other))
                .replace("{town}", TOWN_NAMES[world.people[person].town])
                .replace("{table}", kind.name())
                .replace("{years}", &years)
                .replace("{days}", &days.to_string())
                .replace("{cost}", &coins(cost))
        };
        Face {
            choices: options,
            situation: fill(situation),
            costs: options.iter().map(|option| fill(&option.cost)).collect(),
            blocked: vec![None; options.len()],
            risk: Vec::new(),
        }
    }
}
