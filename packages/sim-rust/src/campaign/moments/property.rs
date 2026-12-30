//! Offers and late rent (`data/people/deals.json`, option `deals`), as cards. What each answer does
//! is in `holdings/asked.rs`: the same as residents do at once, plus haggling and asking for time,
//! which only somebody who is asked can do. It rolls no dice.
use super::super::holdings::{Ask, HoldingKind, Owner, Roof};
use super::rules::{check, Choice};
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    field: String,
    house: String,
    own_field: String,
    let_field: String,
    let_house: String,
    town: String,
    worn_below: u16,
    land: String,
    tired: String,
    #[serde(rename = "let")]
    rented: String,
    home: String,
    empty: String,
    worn: String,
    late: Lines<Late>,
    owing: Lines<Owing>,
    sell: Lines<Sell>,
    buy: Lines<Buy>,
}

#[derive(Deserialize)]
struct Lines<T> {
    situation: String,
    options: [Choice; 3],
    #[serde(flatten)]
    more: T,
}

#[derive(Deserialize)]
struct Late {}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Owing {
    no_coin: String,
}

#[derive(Deserialize)]
struct Sell {}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Buy {
    no_haggling: String,
}

fn data() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let text = include_str!("../../../../../data/people/deals.json");
        let rules: Rules = serde_json::from_str(text).expect("Strata deals data");
        check(&rules.late.options);
        check(&rules.owing.options);
        check(&rules.sell.options);
        check(&rules.buy.options);
        let (Late {}, Sell {}) = (&rules.late.more, &rules.sell.more);
        rules
    })
}

fn days(count: u64) -> String {
    match count {
        1 => "1 día".into(),
        _ => format!("{count} días"),
    }
}

impl Campaign {
    /// The followed life, when it speaks for this home about what it owns and owes and is asked
    /// about this kind: the one who decides there (`heads`), or who speaks for the home in
    /// everything else.
    pub(in super::super) fn speaks_for(
        &self,
        world: &World,
        home: usize,
        kind: MomentKind,
    ) -> Option<usize> {
        let decides = || {
            let id = self.followed.filter(|&id| self.has_seat(id))?;
            let grown = world.people[id].died.is_none() && world.people[id].age(world.month) >= 16;
            (grown && self.is_head(world, home, id)).then_some(id)
        };
        self.seat_in(world, home)
            .or_else(decides)
            .filter(|&id| self.is_asked(id, kind))
    }

    /// Among the last things of a day: what a month of property put aside for the followed life.
    pub(in super::super) fn property_evening(&mut self, world: &mut World) {
        for ask in self.take_asks() {
            let Some(person) = self.followed else {
                return;
            };
            let moment = Moment {
                person,
                usual: self.usual_ask(world, &ask),
                about: About::Property(ask),
            };
            if self.stands(world, &moment) {
                self.arise(world, moment);
            }
        }
    }

    pub(super) fn property_concern(&self, world: &World, ask: &Ask) -> Option<Concern> {
        let other = self.ask_other(world, ask);
        Some(match *ask {
            Ask::Late { house, .. } => Concern::Rent {
                other: other?,
                owed: true,
                house,
            },
            Ask::Owing { house } => Concern::Rent {
                other: other?,
                owed: false,
                house,
            },
            Ask::Sell { holding, .. } | Ask::Buy { holding, .. } => Concern::Deal {
                other,
                holding,
                sells: matches!(ask, Ask::Sell { .. }),
            },
        })
    }

    /// What whoever looks at a thing sees: what it gives, who is in it and how it is kept.
    fn state_of(&self, holding: usize) -> String {
        let rule = data();
        let thing = &self.holdings()[holding];
        let worn = thing.condition < rule.worn_below;
        let (says, flaw) = match thing.kind {
            HoldingKind::Field => (&rule.land, &rule.tired),
            HoldingKind::House => {
                let homes = self.households_in(holding);
                let rents = |&home: &usize| self.roof(home) == Roof::Rented(holding);
                let says = if homes.iter().any(rents) {
                    &rule.rented
                } else if homes.is_empty() {
                    &rule.empty
                } else {
                    &rule.home
                };
                (says, &rule.worn)
            }
            HoldingKind::Workshop(_) => (Self::shop_state(), &rule.worn),
        };
        let flaw = if worn { flaw } else { "" };
        let text = says.replace("{gives}", &coins(self.month_of(holding)));
        format!("{text}{flaw}.")
    }

    pub(super) fn property_face(&self, world: &World, person: usize, ask: &Ask) -> Face {
        let rule = data();
        let (situation, options) = match ask {
            Ask::Late { .. } => (&rule.late.situation, &rule.late.options),
            Ask::Owing { .. } => (&rule.owing.situation, &rule.owing.options),
            Ask::Sell { .. } => (&rule.sell.situation, &rule.sell.options),
            Ask::Buy { .. } => (&rule.buy.situation, &rule.buy.options),
        };
        let home = self.lives[person].household;
        let other = self.ask_other(world, ask);
        let mut words = vec![
            ("{name}", world.people[person].name(person)),
            (
                "{other}",
                other.map_or(rule.town.clone(), |id| world.people[id].name(id)),
            ),
            ("{asked}", coins(self.haggled(ask))),
        ];
        let mut blocked = vec![None; 3];
        match *ask {
            Ask::Late { tenant: debtor, .. } | Ask::Owing { house: debtor } => {
                let debtor = if matches!(ask, Ask::Late { .. }) {
                    debtor
                } else {
                    home
                };
                let owed = self.owed(debtor);
                words.push(("{owed}", coins(owed)));
                words.push(("{months}", self.months_owed(debtor).to_string()));
                words.push(("{days}", days(self.days_after(person, owed))));
                if matches!(ask, Ask::Owing { .. }) && self.purse(home) < owed {
                    blocked[0] = Some(rule.owing.more.no_coin.as_str());
                }
            }
            Ask::Sell { holding, price, .. } | Ask::Buy { holding, price, .. } => {
                let thing = &self.holdings()[holding];
                let mine = price * u64::from(self.household_part(person, holding)) / 1_000;
                let what = match (thing.kind, ask) {
                    (HoldingKind::Workshop(kind), Ask::Buy { .. }) => {
                        format!("{} de {}", Self::shop_words(kind), TOWN_NAMES[thing.town])
                    }
                    (HoldingKind::Workshop(kind), _) => Self::own_shop_words(kind).to_string(),
                    (HoldingKind::Field, Ask::Buy { .. }) => rule.field.clone(),
                    (HoldingKind::House, Ask::Buy { .. }) => rule.house.clone(),
                    (HoldingKind::Field, _) if self.in_use(person, holding) => {
                        rule.own_field.clone()
                    }
                    (HoldingKind::Field, _) => rule.let_field.clone(),
                    (HoldingKind::House, _) => rule.let_house.clone(),
                };
                words.push(("{what}", what));
                words.push(("{price}", coins(price)));
                words.push(("{mine}", coins(mine)));
                words.push(("{state}", self.state_of(holding)));
                words.push(("{days}", days(self.days_after(person, price))));
                let public = matches!(thing.parts[0].owner, Owner::Town(_));
                if public && matches!(ask, Ask::Buy { .. }) {
                    blocked[1] = Some(rule.buy.more.no_haggling.as_str());
                }
            }
        }
        let fill = |text: &str| {
            let mut text = text.to_string();
            for (mark, word) in &words {
                text = text.replace(mark, word);
            }
            text
        };
        let haggles = matches!(ask, Ask::Sell { .. } | Ask::Buy { .. } | Ask::Owing { .. });
        Face {
            choices: options,
            situation: fill(situation),
            costs: options.iter().map(|option| fill(&option.cost)).collect(),
            blocked,
            // Whoever hears no may be left with nothing.
            risk: haggles.then_some((1, Risk::Medium)).into_iter().collect(),
        }
    }
}
