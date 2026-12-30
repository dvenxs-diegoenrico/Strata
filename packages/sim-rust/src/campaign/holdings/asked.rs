//! What the household of the followed life is asked about its property (option `deals`): a tenant
//! who owes rent, the rent it owes, an offer for something it owns and something it could buy.
//! Everybody else does at once what character says. A month of property puts these aside, and the
//! evening shows them (`moments/property.rs`), so holding a seat changes nothing until an answer.
use super::felt::{NO_TIME, TIME};
use super::*;
use crate::campaign::moments::MomentKind;

/// What somebody is asked. Amounts nobody was told (`most`, `least`) never leave the simulation.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Ask {
    /// This household owes the rent of a house of theirs.
    Late { tenant: usize, house: usize },
    /// They owe the rent of this house, and its owner has not decided yet.
    Owing { house: usize },
    /// This household would buy something of theirs, and pay up to `most`. `listed` when character
    /// had put it on sale.
    Sell {
        holding: usize,
        buyer: usize,
        price: u64,
        most: u64,
        listed: bool,
    },
    /// Something on sale they could buy, which would be sold for `least`. `alone` when character
    /// would buy it.
    Buy {
        holding: usize,
        price: u64,
        least: u64,
        alone: bool,
    },
}

/// Printing a game tells nobody how far whoever haggles would go.
impl std::fmt::Debug for Ask {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (name, id) = match self {
            Self::Late { house, .. } => ("Late", house),
            Self::Owing { house } => ("Owing", house),
            Self::Sell { holding, .. } => ("Sell", holding),
            Self::Buy { holding, .. } => ("Buy", holding),
        };
        f.debug_struct(name)
            .field("holding", id)
            .finish_non_exhaustive()
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Haggling {
    more_permille: u64,
    less_permille: u64,
    /// Whoever cares for wealth more than this never pays over the price.
    careful_from: u8,
    patient_days: u32,
    keep_days: u32,
    deal_days: u32,
    rent_days: u32,
    /// How long the time an owner gives lasts.
    time_days: u32,
    ask_opinion: i8,
    owing: OwingLines,
    sell: Left,
    buy: Left,
    town: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OwingLines {
    paid: String,
    time: String,
    no_time: String,
}

#[derive(Deserialize)]
struct Left {
    left: String,
}

fn haggling() -> &'static Haggling {
    static RULES: OnceLock<Haggling> = OnceLock::new();
    RULES.get_or_init(|| {
        let text = include_str!("../../../../../data/people/deals.json");
        let rules: Haggling = serde_json::from_str(text).expect("Strata deals data");
        assert!(rules.more_permille > 1_000 && rules.less_permille < 1_000);
        rules
    })
}

/// What a household keeps of its last answers, by day.
#[derive(Debug, Clone, Default)]
pub(super) struct Asked {
    /// What this month put aside, in order.
    asks: Vec<Ask>,
    /// Things their owner said they would not sell.
    kept: BTreeMap<usize, u32>,
    /// Households that were asked about a deal.
    dealt: BTreeMap<usize, u32>,
    /// Owners who were asked about a tenant: when, and what goes for all who owe them.
    rents: BTreeMap<usize, (u32, Option<Mercy>)>,
    /// Tenants who were asked about what they owe.
    owing: BTreeMap<usize, u32>,
    /// Tenants an owner gave time to, and until when.
    time: BTreeMap<usize, u32>,
}

/// What somebody could spend on a thing, and what they lack.
pub(super) struct Means {
    pub lacks: [bool; 2],
    pub to_use: u64,
    pub to_let: u64,
}

impl Campaign {
    /// Checks the data and switches the option on, before the first day.
    pub(in super::super) fn deals_turn_on(&mut self) {
        haggling();
        self.holdings.deals = true;
    }

    /// Whether the followed life is asked about offers and rent (`CampaignOptions::deals`).
    pub fn deals_enabled(&self) -> bool {
        self.holdings.deals
    }

    /// Whether this household answers for itself: the followed life speaks for it, and has not left
    /// this kind to character.
    pub(super) fn asks_home(&self, world: &World, home: usize, kind: MomentKind) -> bool {
        self.holdings.deals && self.speaks_for(world, home, kind).is_some()
    }

    /// The followed life leaves one of these kinds to character, whatever it ordered before.
    pub(in super::super) fn leave_property_to_character(&mut self, person: usize) {
        self.holdings.minded.remove(&self.lives[person].household);
    }

    /// Whether somebody decides about a home's property, alone or with their partner.
    pub(in super::super) fn is_head(&self, world: &World, home: usize, person: usize) -> bool {
        !self.homes[home].members.is_empty() && self.heads(world, home).contains(&person)
    }

    /// Whether an owner left what they are owed to character: no order about something else of
    /// theirs makes the tenants wait for them.
    pub(super) fn left_rents(&self, owner: usize) -> bool {
        self.holdings.deals && self.followed() == Some(owner) && self.delegated(MomentKind::Rent)
    }

    /// Lets go of the answers whose time is over.
    pub(super) fn forget_answers(&mut self) {
        let (day, rule) = (self.day, haggling());
        let asked = &mut self.holdings.asked;
        asked.kept.retain(|_, since| day < *since + rule.keep_days);
        asked.dealt.retain(|_, since| day < *since + rule.deal_days);
    }

    /// Whether the time an owner gave this tenant ends today.
    pub(super) fn time_is_up(&mut self, tenant: usize) -> bool {
        let time = &mut self.holdings.asked.time;
        let up = time.get(&tenant).is_some_and(|&until| self.day >= until);
        if up {
            time.remove(&tenant);
        }
        up
    }

    /// What an owner who is asked says to a tenant who owes too much: what they answered lately to
    /// any of them, or nothing until they are asked today and answer.
    pub(super) fn owner_says(&mut self, world: &World, tenant: usize, house: usize) -> Mercy {
        let Some(owner) = self.landlord(house) else {
            return Mercy::Forgive;
        };
        let home = self.home_of(owner);
        let last = self.holdings.asked.rents.get(&home).copied();
        match last.filter(|(since, _)| self.day < since + haggling().rent_days) {
            Some((_, Some(mercy))) => mercy,
            Some((since, None)) if since == self.day => Mercy::Wait,
            // They left it to character that time.
            Some((_, None)) => self.mercy(world, tenant, house),
            None => {
                let asked = &mut self.holdings.asked;
                asked.rents.insert(home, (self.day, None));
                asked.asks.push(Ask::Late { tenant, house });
                Mercy::Wait
            }
        }
    }

    /// The last word of a home about those who owe it rent.
    #[cfg(test)]
    fn rent_word(&self, home: usize) -> Option<Option<Mercy>> {
        self.holdings.asked.rents.get(&home).map(|(_, word)| *word)
    }

    /// The month before an owner decides.
    pub(super) fn ask_tenant(&mut self, world: &World, home: usize, house: usize, months: u32) {
        let last = self.holdings.asked.owing.get(&home);
        if months + 1 == rules().rents.patience
            && last.is_none_or(|since| self.day >= since + haggling().rent_days)
            && self.asks_home(world, home, MomentKind::Rent)
        {
            self.holdings.asked.owing.insert(home, self.day);
            self.holdings.asked.asks.push(Ask::Owing { house });
        }
    }

    /// Whether its owner said they would not sell it.
    pub(super) fn is_kept(&self, holding: usize) -> bool {
        self.holdings.asked.kept.contains_key(&holding)
    }

    /// Whether a home can be asked about another deal: it is a while since the last.
    pub(super) fn is_rested(&self, home: usize) -> bool {
        !self.holdings.asked.dealt.contains_key(&home)
    }

    /// Whether somebody is being asked about it, so that nobody else takes it meanwhile.
    pub(super) fn is_spoken_for(&self, thing: usize) -> bool {
        let mut asks = self.holdings.asked.asks.iter();
        asks.any(|ask| match *ask {
            Ask::Sell { holding, .. } | Ask::Buy { holding, .. } => holding == thing,
            _ => false,
        })
    }

    /// Somebody wants to buy a thing that is on sale. True when an answer has to be waited for.
    pub(super) fn ask_about_sale(
        &mut self,
        world: &World,
        holding: usize,
        home: usize,
        price: u64,
        most: u64,
    ) -> bool {
        let owner = self.holdings.all[holding].parts[0].owner;
        if self.asks_home(world, home, MomentKind::Deal) {
            let alone = !self.holdings.minded.contains_key(&home);
            let least = self.least_taken(holding, price);
            let ask = Ask::Buy {
                holding,
                price,
                least,
                alone,
            };
            self.holdings.asked.dealt.insert(home, self.day);
            self.holdings.asked.asks.push(ask);
            return true;
        }
        let Some(seller) = self.payee(owner) else {
            return false;
        };
        if !self.asks_home(world, seller, MomentKind::Deal) {
            return false;
        }
        self.holdings.asked.asks.push(Ask::Sell {
            holding,
            buyer: home,
            price,
            most,
            listed: true,
        });
        true
    }

    /// The least a seller would take: less than they ask when they are in need or nobody came.
    fn least_taken(&self, holding: usize, price: u64) -> u64 {
        let Some(seller) = self.payee(self.holdings.all[holding].parts[0].owner) else {
            return price;
        };
        let bread = self.bread_cost(seller) * rules().choices.need_days;
        let since = self.holdings.offers.get(&holding);
        let waited = since.is_some_and(|&day| self.day >= day + haggling().patient_days);
        if waited || self.purse(seller) < bread {
            price * haggling().less_permille / 1_000
        } else {
            price
        }
    }

    /// Now and then somebody comes with an offer nobody asked for. Whoever is not in need
    /// says no to it, so only the followed household hears of it.
    pub(super) fn approach(
        &mut self,
        world: &World,
        home: usize,
        things: &[usize],
        register: &super::choices::Register,
    ) {
        if !self.asks_home(world, home, MomentKind::Deal) || !self.is_rested(home) {
            return;
        }
        let offer = things
            .iter()
            .filter(|&&id| {
                let lived_in = self.holdings.all[id].kind == HoldingKind::House;
                !(lived_in && self.uses(home, id))
                    && !self.holdings.offers.contains_key(&id)
                    && !self.is_kept(id)
                    && !self.is_spoken_for(id)
            })
            .find_map(|&id| {
                let owner = self.landlord(id)?;
                let mut buyers = self.buyers(world, id).into_iter();
                buyers.find_map(|(buyer, price)| {
                    let theirs = self.lives[buyer].household;
                    let most = self.would_spend(world, theirs, id, register);
                    let deals = self.opinion_of(buyer, owner) > rules().prices.least_opinion;
                    (deals && most >= price).then_some(Ask::Sell {
                        holding: id,
                        buyer: theirs,
                        price,
                        most,
                        listed: false,
                    })
                })
            });
        if let Some(ask) = offer {
            self.holdings.asked.dealt.insert(home, self.day);
            self.holdings.asked.asks.push(ask);
        }
    }

    /// The most a household would give for a thing, as it would buy one that is on sale.
    fn would_spend(
        &self,
        world: &World,
        home: usize,
        holding: usize,
        register: &super::choices::Register,
    ) -> u64 {
        let means = self.means_to_buy(world, home, register);
        // Somebody lives in any house its owner has not put on sale: it is only for letting.
        let field = self.holdings.all[holding].kind == HoldingKind::Field;
        if field && means.lacks[HoldingKind::Field as usize] {
            means.to_use.max(means.to_let)
        } else {
            means.to_let
        }
    }

    /// What the month put aside, once.
    pub(in super::super) fn take_asks(&mut self) -> Vec<Ask> {
        std::mem::take(&mut self.holdings.asked.asks)
    }

    fn home_of(&self, person: usize) -> usize {
        self.lives[person].household
    }

    /// Whether what they are asked can still happen.
    pub(in super::super) fn ask_stands(&self, world: &World, person: usize, ask: &Ask) -> bool {
        let home = self.home_of(person);
        let theirs = |id: usize| {
            let thing = &self.holdings.all[id];
            !thing.gone && self.payee(thing.parts[0].owner) == Some(home)
        };
        let owes = |tenant: usize, house: usize| {
            // A home whose last member is gone keeps its roof until the month is over.
            !self.homes[tenant].members.is_empty()
                && self.roof(tenant) == Roof::Rented(house)
                && self.owed(tenant) > 0
        };
        match *ask {
            Ask::Late { tenant, house } => theirs(house) && owes(tenant, house),
            Ask::Owing { house } => owes(home, house) && self.landlord(house).is_some(),
            Ask::Sell {
                holding,
                buyer,
                price,
                ..
            } => {
                theirs(holding)
                    && self.homes[buyer].town == self.holdings.all[holding].town
                    && self.own_permille(buyer, &self.holdings.all[holding]) == 0
                    && self.grown_head(world, buyer).is_some()
                    && self.can_pay(buyer, price)
            }
            Ask::Buy { holding, price, .. } => {
                let thing = &self.holdings.all[holding];
                !thing.gone
                    && thing.town == self.homes[home].town
                    && self.own_permille(home, thing) == 0
                    && self.asked(holding).is_some()
                    && self.grown_head(world, home).is_some()
                    && self.can_pay(home, price)
            }
        }
    }

    /// The option character takes, in the order of the cards.
    pub(in super::super) fn usual_ask(&self, world: &World, ask: &Ask) -> usize {
        match *ask {
            Ask::Late { tenant, house } => self.mercy(world, tenant, house) as usize,
            Ask::Owing { .. } => 2,
            Ask::Sell { listed: true, .. } | Ask::Buy { alone: true, .. } => 0,
            Ask::Sell { .. } | Ask::Buy { .. } => 2,
        }
    }

    /// Who else has to do with it, if it is somebody and not a town.
    pub(in super::super) fn ask_other(&self, world: &World, ask: &Ask) -> Option<usize> {
        match *ask {
            Ask::Late { tenant: home, .. } | Ask::Sell { buyer: home, .. } => {
                self.head_of(world, home)
            }
            Ask::Owing { house: id } | Ask::Buy { holding: id, .. } => self.landlord(id),
        }
    }

    /// What whoever haggles names.
    pub(in super::super) fn haggled(&self, ask: &Ask) -> u64 {
        match *ask {
            Ask::Sell { price, .. } => price * haggling().more_permille / 1_000,
            Ask::Buy { price, .. } => (price * haggling().less_permille / 1_000).max(1),
            _ => 0,
        }
    }

    /// Months of rent a household owes.
    pub(in super::super) fn months_owed(&self, home: usize) -> u32 {
        let arrears = self.holdings.arrears.get(&home);
        arrears.map_or(0, |arrears| arrears.months)
    }

    /// What a thing gives its owner in a month.
    pub(in super::super) fn month_of(&self, holding: usize) -> u64 {
        self.customary(holding)
    }

    /// Whether a household of the followed life works or lives in it.
    pub(in super::super) fn in_use(&self, person: usize, holding: usize) -> bool {
        self.uses(self.home_of(person), holding)
    }

    /// Days of bread a home has after spending this.
    pub(in super::super) fn days_after(&self, person: usize, coins: u64) -> u64 {
        let home = self.home_of(person);
        self.purse(home).saturating_sub(coins) / self.bread_cost(home).max(1)
    }

    /// Does what was answered. Only an answer of the player's goes for the next ones: character
    /// looks at each again.
    pub(in super::super) fn act_ask(
        &mut self,
        world: &World,
        person: usize,
        ask: &Ask,
        option: usize,
        chosen: bool,
    ) {
        let home = self.home_of(person);
        let day = self.day;
        match (*ask, option) {
            (Ask::Late { tenant, house }, _) => {
                let mercy = [Mercy::Wait, Mercy::Forgive, Mercy::PutOut][option];
                if chosen {
                    self.holdings.asked.rents.insert(home, (day, Some(mercy)));
                    self.settle_arrears(world, tenant, house, mercy);
                } else {
                    self.judge_debt(world, tenant, house);
                }
            }
            (Ask::Owing { house }, 0) => {
                self.pay_arrears(world, home, house, &haggling().owing.paid);
            }
            (Ask::Owing { house }, 1) => self.ask_for_time(world, person, house),
            (Ask::Owing { .. }, _) => {}
            (
                Ask::Sell {
                    holding,
                    buyer,
                    price,
                    most,
                    ..
                },
                0 | 1,
            ) => {
                let more = self.haggled(ask);
                let price = if option == 0 { price } else { more };
                let head = self.head_of(world, buyer);
                let careful =
                    head.is_some_and(|id| self.lives[id].values[0] > haggling().careful_from);
                if option == 0 || !careful && more <= most && self.can_pay(buyer, more) {
                    self.change_hands(world, holding, buyer, price, None);
                } else {
                    // What was on sale still is.
                    self.tell_no_deal(world, holding, buyer, more, &haggling().sell.left);
                }
            }
            (Ask::Sell { holding, .. }, _) => {
                if chosen {
                    self.keep(holding, day);
                }
            }
            (
                Ask::Buy {
                    holding,
                    price,
                    least,
                    ..
                },
                0 | 1,
            ) => {
                let less = self.haggled(ask);
                if option == 0 {
                    self.change_hands(world, holding, home, price, None);
                } else if least <= less {
                    self.change_hands(world, holding, home, less, None);
                } else {
                    self.tell_no_deal(world, holding, home, less, &haggling().buy.left);
                }
            }
            (Ask::Buy { .. }, _) => {}
        }
    }

    fn keep(&mut self, holding: usize, day: u32) {
        self.holdings.offers.remove(&holding);
        self.holdings.asked.kept.insert(holding, day);
    }

    /// The owner says now what they would have said when the wait was over, and keeps to it.
    pub(super) fn ask_for_time(&mut self, world: &World, person: usize, house: usize) {
        let home = self.home_of(person);
        let Some(owner) = self.landlord(house) else {
            return;
        };
        self.move_opinion(owner, person, haggling().ask_opinion);
        let lines = &haggling().owing;
        match self.mercy(world, home, house) {
            Mercy::Forgive => self.settle_arrears(world, home, house, Mercy::Forgive),
            // A debt that is very old by then is not given more time.
            Mercy::Wait if self.end_old_debt(world, home, house) => {}
            Mercy::Wait => {
                self.answered(home, Mercy::Wait);
                let until = self.day + haggling().time_days;
                self.holdings.asked.time.insert(home, until);
                self.tell_rent(world, home, house, &lines.time, None, Some(TIME));
            }
            Mercy::PutOut => {
                self.tell_rent(world, home, house, &lines.no_time, None, Some(NO_TIME));
            }
        }
    }

    fn tell_no_deal(
        &mut self,
        world: &World,
        holding: usize,
        buyer: usize,
        price: u64,
        line: &str,
    ) {
        let what = match self.holdings.all[holding].kind {
            HoldingKind::Field => &rules().prices.a_field,
            HoldingKind::House => &rules().prices.a_house,
        };
        let seller = self.landlord(holding);
        let Some(buyer) = self.head_of(world, buyer) else {
            return;
        };
        let name = |id: usize| world.people[id].name(id);
        let text = line
            .replace("{seller}", &seller.map_or(haggling().town.clone(), name))
            .replace("{buyer}", &name(buyer))
            .replace("{what}", what)
            .replace("{coins}", &crate::campaign::moments::amount(price));
        let town = Some(self.holdings.all[holding].town);
        let actors: Vec<usize> = seller.into_iter().chain([buyer]).collect();
        let event = self.event_add(EventKind::Holding, town, &actors, None, text);
        self.holdings.all[holding].tell(event);
    }
}

#[cfg(test)]
mod tests;
