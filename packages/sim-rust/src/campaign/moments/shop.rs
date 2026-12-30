//! What whoever runs a workshop is asked (`data/people/shop_cards.json`, option `bosses`), as cards.
//! What each answer does is in `goods/workshops/bosses/asked.rs`: the same as anybody else who runs
//! one does at once. It rolls no dice.
use super::super::goods::{HelpEnds, ShopAsk, ShopMatter};
use super::rules::{check, Choice};
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct Lines {
    situation: String,
    options: [Choice; 3],
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    no_coin: String,
    no_more: String,
    no_till: String,
    nobody: String,
    all_paid: String,
    /// A workshop of one's own, and what one says of itself when it is for sale.
    own: [String; 3],
    gives: String,
    manner: Lines,
    absence: Lines,
    lean: Lines,
    hire: Lines,
}

fn data() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let text = include_str!("../../../../../data/people/shop_cards.json");
        let rules: Rules = serde_json::from_str(text).expect("Strata workshop cards");
        for card in [&rules.manner, &rules.absence, &rules.lean, &rules.hire] {
            check(&card.options);
        }
        let _ = &rules.note;
        rules
    })
}

impl Campaign {
    pub(super) fn own_shop_words(kind: WorkshopKind) -> &'static str {
        &data().own[kind as usize]
    }

    pub(super) fn shop_state() -> &'static String {
        &data().gives
    }

    /// Among the last things of a day: what a month at work put aside for the followed life.
    pub(in super::super) fn shop_evening(&mut self, world: &mut World) {
        for mut ask in self.take_shop_asks() {
            let lean = ask.matter == ShopMatter::Lean;
            if lean {
                ask.other = self.who_would_go(world, &ask);
            }
            let Some(person) = self.followed else {
                if lean {
                    self.count_bad_month(&ask);
                }
                continue;
            };
            let moment = Moment {
                person,
                usual: self.usual_shop(person, &ask),
                about: About::Shop(ask),
            };
            if self.stands(world, &moment) {
                self.arise(world, moment);
            } else if lean {
                self.count_bad_month(&ask);
            }
        }
    }

    pub(super) fn shop_face(&self, world: &World, person: usize, ask: &ShopAsk) -> Face {
        let rule = data();
        let card = match ask.matter {
            ShopMatter::Manner => &rule.manner,
            ShopMatter::Absence => &rule.absence,
            ShopMatter::Lean => &rule.lean,
            ShopMatter::Hire => &rule.hire,
        };
        let name = |id: usize| world.people[id].name(id);
        let days = match self.days_after(person, ask.coins) {
            1 => "1 día".to_string(),
            count => format!("{count} días"),
        };
        let other = ask.other.map_or("Alguien".to_string(), name);
        let why = ask.other.map_or("", |id| self.why_away(id).0);
        let mut words = vec![
            ("{name}", name(person)),
            ("{other}", other),
            ("{what}", Self::shop_words(ask.kind).to_string()),
            ("{town}", TOWN_NAMES[ask.town].to_string()),
            ("{coins}", coins(ask.coins)),
            ("{days}", days),
            ("{why}", why.to_string()),
        ];
        if ask.matter == ShopMatter::Hire {
            let marks = ["{best}", "{cheap}", "{poor}"];
            words.extend(marks.into_iter().zip(ask.picks.map(name)));
        }
        let fill = |text: &str| {
            let mut text = text.to_string();
            for (mark, word) in &words {
                text = text.replace(mark, word);
            }
            let text = crate::campaign::contracted(&text);
            let mut letters = text.chars();
            letters.next().map_or(String::new(), |first| {
                first.to_uppercase().chain(letters).collect()
            })
        };
        let mut costs: Vec<String> = card
            .options
            .iter()
            .map(|option| fill(&option.cost))
            .collect();
        let mut blocked = vec![None; 3];
        match ask.matter {
            ShopMatter::Absence if ask.coins == 0 => costs[0].clone_from(&rule.all_paid),
            ShopMatter::Absence if !self.till_holds(ask) => {
                blocked[0] = Some(rule.no_till.as_str());
            }
            ShopMatter::Lean => {
                blocked[0] = self.help_ends(ask).map(|why| match why {
                    HelpEnds::Coin => rule.no_coin.as_str(),
                    HelpEnds::Months => rule.no_more.as_str(),
                });
                if ask.other.is_none() {
                    blocked[2] = Some(rule.nobody.as_str());
                }
            }
            _ => {}
        }
        Face {
            choices: &card.options,
            situation: fill(&card.situation),
            costs,
            blocked,
            risk: Vec::new(),
        }
    }
}
