//! What a holding is worth, and how it changes hands: a sale moves coin from one household to the
//! owners of a thing, by their parts, and makes none.
use super::rent::Mercy;
use super::*;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Prices {
    /// A price is what the owner's part gives in this many months.
    pub field_months: u64,
    pub house_months: u64,
    /// What a plot of plain ground gives its owner in a month, in permille of the median
    /// household's month.
    pub field_permille: u64,
    /// Before anybody has earned anything, a month is the median purse over this.
    pub founding_divisor: u64,
    pub least_permille: u64,
    pub most_permille: u64,
    /// Days of bread a buyer keeps.
    pub buyer_bread_days: u64,
    /// Nobody sells to somebody they think worse of than this.
    pub least_opinion: i8,
    pub field_rent: [u16; 2],
    pub house_rent: [u16; 2],
    pub sold: String,
    pub a_field: String,
    pub a_house: String,
}

const NOT_HERE: &str = "Esa propiedad no existe.";
const NOT_YOURS: &str = "No es tuyo.";

/// The least and the most an owner may ask, in permille (`World::set_rent`).
pub fn rent_limits(kind: HoldingKind) -> [u16; 2] {
    match kind {
        HoldingKind::Field => rules().prices.field_rent,
        HoldingKind::House => rules().prices.house_rent,
        // Nobody rents a workshop yet.
        HoldingKind::Workshop(_) => [1_000; 2],
    }
}

impl Campaign {
    /// What a household of a town earns in a common month.
    fn common_month(&self, town: usize) -> u64 {
        self.holdings.month[town]
    }

    /// What a holding gives its owner in a month, whoever uses it, at what is asked for it.
    pub(super) fn customary(&self, holding: usize) -> u64 {
        self.gives(holding, self.holdings.all[holding].rent_permille)
    }

    fn gives(&self, holding: usize, rent_permille: u16) -> u64 {
        let thing = &self.holdings.all[holding];
        let month = self.common_month(thing.town);
        match thing.kind {
            HoldingKind::House => {
                let custom = month / rules().rents.custom_divisor;
                custom * u64::from(rent_permille) / 1_000
            }
            HoldingKind::Field => {
                month * rules().prices.field_permille * u64::from(self.field_weight(holding))
                    / 1_000_000
                    * u64::from(rent_permille)
                    / u64::from(rules().owner_permille.max(1))
            }
            HoldingKind::Workshop(_) => self.shop_month(holding),
        }
    }

    /// What a holding would sell for: some months of what it gave its owner, or would by custom,
    /// as it is kept and as many want one or have one to sell.
    pub fn price(&self, holding: usize) -> u64 {
        let rule = &rules().prices;
        let thing = &self.holdings.all[holding];
        let given: u64 = thing.earned.iter().map(|&coins| u64::from(coins)).sum();
        let [buyers, sellers] = self.holdings.wanted[thing.town].map(u64::from);
        let wanted =
            (1_000 * (2 + buyers) / (2 + sellers)).clamp(rule.least_permille, rule.most_permille);
        if let HoldingKind::Workshop(kind) = thing.kind {
            let year = self.shop_has_a_year(holding).then_some(given);
            return (self.shop_worth(thing.town, kind, year) * wanted / 1_000).max(1);
        }
        let all_year = thing.earned.iter().filter(|&&coins| coins > 0).count() >= 11;
        let year = if thing.kind == HoldingKind::Field && all_year {
            given
        } else {
            // Whatever its owner asks: nobody pays more for a thing because of that.
            self.gives(holding, usual_rent(thing.kind)) * 12
        };
        let kept = u64::from(thing.condition);
        let months = match thing.kind {
            HoldingKind::Field => rule.field_months,
            HoldingKind::House => rule.house_months,
            HoldingKind::Workshop(_) => unreachable!("priced above"),
        };
        (year * months / 12 * kept / 1_000 * wanted / 1_000).max(1)
    }

    /// A thing in the middle of a sentence.
    pub(super) fn thing_words(kind: HoldingKind) -> &'static str {
        match kind {
            HoldingKind::Field => &rules().prices.a_field,
            HoldingKind::House => &rules().prices.a_house,
            HoldingKind::Workshop(kind) => Self::shop_words(kind),
        }
    }

    /// What a household owns, at price: its people's parts of everything.
    pub fn holdings_worth(&self, home: usize) -> u64 {
        self.holdings.worth.get(home).copied().unwrap_or(0)
    }

    /// What a household has: its coin, its savings and its holdings.
    pub fn wealth_of_home(&self, home: usize) -> u64 {
        self.means(home) + self.holdings_worth(home)
    }

    /// What a person's parts are worth.
    pub fn holding_value(&self, person: usize) -> u64 {
        let theirs = self.holdings_of(person).into_iter();
        theirs
            .map(|id| self.part_value(id, self.part_of(person, id)))
            .sum()
    }

    fn part_of(&self, person: usize, holding: usize) -> u32 {
        let parts = self.holdings.all[holding].parts.iter();
        parts
            .filter(|part| part.owner == Owner::Person(person))
            .map(|part| u32::from(part.permille))
            .sum()
    }

    pub(super) fn part_value(&self, holding: usize, permille: u32) -> u64 {
        self.price(holding) * u64::from(permille) / 1_000
    }

    /// Prices everything again and adds up what each household owns.
    pub(super) fn count_worth(&mut self) {
        let mut worth = vec![0; self.homes.len()];
        for (id, holding) in self.holdings.all.iter().enumerate() {
            if holding.gone || holding.parts[0].owner == Owner::Common {
                continue;
            }
            let price = self.price(id);
            for part in &holding.parts {
                if let Some(home) = self.payee(part.owner) {
                    worth[home] += price * u64::from(part.permille) / 1_000;
                }
            }
        }
        self.holdings.worth = worth;
    }

    /// The month of a common household of each town.
    pub(super) fn count_months(&mut self) {
        for town in 0..self.town_count {
            let homes = (self.active_homes.iter()).filter(|&&home| self.homes[home].town == town);
            let median = |of: &dyn Fn(usize) -> u64| {
                let mut all: Vec<u64> = homes.clone().map(|&home| of(home)).collect();
                all.sort_unstable();
                all.get(all.len() / 2).copied().unwrap_or(0)
            };
            let earned = median(&|home| self.income(home));
            self.holdings.month[town] = if earned > 0 {
                earned
            } else {
                median(&|home| self.homes[home].coins) / rules().prices.founding_divisor
            };
        }
    }

    /// Coin from a purse to each owner of a holding, by their parts.
    pub(super) fn pay_parts(&mut self, home: usize, holding: usize, coins: u64) {
        let thing = &self.holdings.all[holding];
        let (parts, town) = (thing.parts.clone(), thing.town);
        let mut left = coins;
        for (n, part) in parts.iter().enumerate() {
            let share = if n + 1 == parts.len() {
                left
            } else {
                coins * u64::from(part.permille) / 1_000
            };
            left -= share;
            self.homes[home].coins -= share;
            match self.payee(part.owner) {
                Some(owner) => self.homes[owner].coins += share,
                None => self.treasury[town] += share,
            }
        }
    }

    /// Whether a household can pay a price and still eat.
    pub(super) fn can_pay(&self, home: usize, coins: u64) -> bool {
        let bread = self.bread_cost(home) * rules().prices.buyer_bread_days;
        self.purse(home) >= coins + bread
    }

    /// The households of the town that could buy something, and what each would pay: who holds
    /// most coin first, five at most.
    pub fn buyers(&self, world: &World, holding: usize) -> Vec<(usize, u64)> {
        let price = self.price(holding);
        let town = self.holdings.all[holding].town;
        let mut able: Vec<usize> = (self.active_homes.iter().copied())
            .filter(|&home| self.homes[home].town == town)
            .filter(|&home| self.own_permille(home, &self.holdings.all[holding]) == 0)
            .filter(|&home| self.can_pay(home, price))
            .filter(|&home| self.grown_head(world, home).is_some())
            .collect();
        able.sort_by_key(|&home| (std::cmp::Reverse(self.purse(home)), home));
        able.truncate(5);
        able.into_iter()
            .filter_map(|home| Some((self.grown_head(world, home)?, price)))
            .collect()
    }

    /// Who decides in a household, if anybody there is of age.
    pub(super) fn grown_head(&self, world: &World, home: usize) -> Option<usize> {
        if self.homes[home].members.is_empty() {
            return None;
        }
        let head = self.heads(world, home)[0];
        (world.people[head].age(world.month) >= 16).then_some(head)
    }

    /// A holding changes hands. The buyer's couple owns it by halves.
    pub(in super::super) fn change_hands(
        &mut self,
        world: &World,
        holding: usize,
        home: usize,
        coins: u64,
        cause: Option<usize>,
    ) {
        let heads = self.heads(world, home);
        let thing = &self.holdings.all[holding];
        let town = thing.town;
        let seller = match thing.parts[0].owner {
            Owner::Person(id) => Some(id),
            _ => None,
        };
        let rule = &rules().prices;
        let what = Self::thing_words(thing.kind);
        let text = (rule.sold)
            .replace(
                "{seller}",
                &seller.map_or(TOWN_NAMES[town].to_string(), |id| world.people[id].name(id)),
            )
            .replace("{buyer}", &world.people[heads[0]].name(heads[0]))
            .replace("{what}", what)
            .replace("{coins}", &coins.to_string());
        let sale = self.before_sale(holding, home);
        self.pay_parts(home, holding, coins);
        let actors: Vec<usize> = seller.into_iter().chain(heads.iter().copied()).collect();
        let event = self.event_add(EventKind::Holding, Some(town), &actors, cause, text);
        self.after_sale(event, sale, &heads);
        let thing = &mut self.holdings.all[holding];
        thing.parts = shared(&heads);
        thing.tell(event);
        // The new owner asks what is usual, and gives whoever owes rent time of their own.
        if thing.rent_permille != usual_rent(thing.kind) {
            thing.rent_permille = usual_rent(thing.kind);
            self.rent_house(holding);
        }
        for owed in self.holdings.arrears.values_mut() {
            if owed.house == holding {
                owed.start_again();
            }
        }
        self.holdings.offers.remove(&holding);
        self.holdings.sales += 1;
        if matches!(self.holdings.all[holding].kind, HoldingKind::Workshop(_)) {
            self.name_bosses(world, town);
        }
        self.count_worth();
    }

    fn thinks_of(&self, person: usize, other: usize) -> i8 {
        let mut opinions = self.lives[person].opinions.iter();
        opinions
            .find(|&&(peer, _)| peer == other)
            .map_or(0, |&(_, opinion)| opinion)
    }

    /// Whether whoever lives or works there would rather keep it than have its price.
    fn would_keep(&self, home: usize, holding: usize) -> bool {
        self.uses(home, holding)
            && self.purse(home) >= self.bread_cost(home) * rules().choices.need_days
    }
}

impl World {
    fn property(&self, holding: usize) -> Result<(&Campaign, usize), &'static str> {
        let campaign = self.campaign().ok_or("La isla no tiene propiedad.")?;
        if !campaign.holdings.on {
            return Err("La isla no tiene propiedad.");
        }
        let thing = campaign.holdings.all.get(holding).ok_or(NOT_HERE)?;
        // Both must fit an order of the replay log.
        if thing.gone || holding > usize::from(u16::MAX) {
            return Err(NOT_HERE);
        }
        if self.finished() {
            return Err("La historia de la isla ya terminó.");
        }
        if campaign.inputs.len() >= MAX_INPUTS {
            return Err("Se alcanzó el límite de órdenes.");
        }
        let followed = campaign.followed.ok_or("No sigues a nadie.")?;
        if self.people[followed].died.is_some() {
            return Err("Esa vida ya terminó.");
        }
        Ok((campaign, campaign.lives[followed].household))
    }

    /// As `property`, for what the followed household decides about.
    fn own_property(&self, holding: usize) -> Result<(&Campaign, usize), &'static str> {
        let (campaign, home) = self.property(holding)?;
        let owner = campaign.landlord(holding).ok_or(NOT_YOURS)?;
        if campaign.lives[owner].household != home {
            return Err(NOT_YOURS);
        }
        Ok((campaign, home))
    }

    fn check_buyer(&self, holding: usize, buyer: usize, coins: u64) -> Result<usize, &'static str> {
        let campaign = self.campaign().ok_or(NOT_HERE)?;
        let person = self.people.get(buyer).ok_or("Esa persona no existe.")?;
        if person.died.is_some() || buyer > usize::from(u16::MAX) {
            return Err("Esa persona ya no vive.");
        }
        if person.age(self.month) < 16 {
            return Err("Es menor de edad.");
        }
        let home = campaign.lives[buyer].household;
        if campaign.own_permille(home, &campaign.holdings.all[holding]) > 0 {
            return Err("Ya es de su casa.");
        }
        if !campaign.can_pay(home, coins) {
            return Err("No puede pagarlo y seguir comiendo.");
        }
        Ok(home)
    }

    /// Whether the followed household can sell something to somebody now.
    pub fn can_sell(&self, holding: usize, buyer: usize) -> Result<(), &'static str> {
        let (campaign, _) = self.own_property(holding)?;
        self.check_buyer(holding, buyer, campaign.price(holding))?;
        let owner = campaign.landlord(holding).ok_or(NOT_YOURS)?;
        if campaign.thinks_of(buyer, owner) <= rules().prices.least_opinion {
            return Err("No quiere tratos contigo.");
        }
        Ok(())
    }

    pub fn sell_holding(&mut self, holding: usize, buyer: usize) -> Result<(), &'static str> {
        self.can_sell(holding, buyer)?;
        let price = self.campaign().map_or(0, |c| c.price(holding));
        self.trade(holding, buyer, price);
        self.property_order(|tick| Input::Sell {
            tick,
            holding,
            buyer,
        });
        Ok(())
    }

    /// Whether somebody of the followed household can buy something now.
    pub fn can_buy(&self, holding: usize, buyer: usize) -> Result<(), &'static str> {
        let (campaign, home) = self.property(holding)?;
        if self.check_buyer(holding, buyer, campaign.cost_of(holding))? != home {
            return Err("No es de tu casa.");
        }
        match campaign.holdings.all[holding].parts[0].owner {
            Owner::Common => Err("Es tierra de todos."),
            Owner::Town(_) => Ok(()),
            Owner::Person(owner) => {
                let theirs = campaign.lives[owner].household;
                if campaign.thinks_of(owner, buyer) <= rules().prices.least_opinion {
                    Err("No quiere tratos contigo.")
                } else if campaign.would_keep(theirs, holding) {
                    Err("Le hace más falta que el dinero.")
                } else {
                    Ok(())
                }
            }
        }
    }

    pub fn buy_holding(&mut self, holding: usize, buyer: usize) -> Result<(), &'static str> {
        self.can_buy(holding, buyer)?;
        let price = self.campaign().map_or(0, |c| c.cost_of(holding));
        self.trade(holding, buyer, price);
        self.property_order(|tick| Input::Buy {
            tick,
            holding,
            buyer,
        });
        Ok(())
    }

    fn trade(&mut self, holding: usize, buyer: usize, price: u64) {
        let mut campaign = self.campaign.take().expect("validated property");
        let home = campaign.lives[buyer].household;
        campaign.change_hands(self, holding, home, price, None);
        self.campaign = Some(campaign);
    }

    /// What the followed household asks for something it lets: a field's part of what is earned on
    /// it, or a house's rent against the custom, both in permille.
    pub fn set_rent(&mut self, holding: usize, rent: u16) -> Result<(), &'static str> {
        let (campaign, _) = self.own_property(holding)?;
        let kind = campaign.holdings.all[holding].kind;
        if matches!(kind, HoldingKind::Workshop(_)) {
            return Err("Un taller no se alquila.");
        }
        let [least, most] = rent_limits(kind);
        if !(least..=most).contains(&rent) {
            return Err("Nadie aceptaría ese alquiler.");
        }
        let campaign = self.campaign.as_mut().expect("validated property");
        campaign.holdings.all[holding].rent_permille = rent;
        campaign.rent_house(holding);
        self.property_order(|tick| Input::Rent {
            tick,
            holding,
            rent,
        });
        Ok(())
    }

    /// Whether the followed household can say so now to a tenant who owes it rent.
    pub fn can_answer(&self, holding: usize, answer: Mercy) -> Result<(), &'static str> {
        self.debtor(holding, answer).map(|_| ())
    }

    fn debtor(&self, holding: usize, answer: Mercy) -> Result<usize, &'static str> {
        let (campaign, _) = self.own_property(holding)?;
        let owing = campaign.owing(holding).into_iter().next();
        let owing = owing.ok_or("Nadie te debe ese alquiler.")?;
        if answer == Mercy::PutOut && owing.months < rules().rents.patience {
            return Err("Todavía es pronto: por costumbre se esperan tres meses.");
        }
        Ok(owing.household)
    }

    /// What the followed household does about a tenant who owes it rent.
    pub fn answer_arrears(&mut self, holding: usize, answer: Mercy) -> Result<(), &'static str> {
        let tenant = self.debtor(holding, answer)?;
        let mut campaign = self.campaign.take().expect("validated property");
        campaign.answered(tenant, answer);
        campaign.settle_arrears(self, tenant, holding, answer);
        self.campaign = Some(campaign);
        self.property_order(|tick| Input::Arrears {
            tick,
            holding,
            answer,
        });
        Ok(())
    }

    /// Notes an order down. A household that gives one looks after its own things for a year.
    fn property_order(&mut self, input: impl FnOnce(u32) -> Input) {
        let tick = self.tick();
        let campaign = self.campaign.as_mut().expect("validated property");
        let followed = campaign.followed.expect("validated property");
        let home = campaign.lives[followed].household;
        campaign.holdings.minded.insert(home, campaign.day);
        // Nothing of theirs is sold any more unless they say so.
        let mut offers = std::mem::take(&mut campaign.holdings.offers);
        offers.retain(|&id, _| {
            campaign.payee(campaign.holdings.all[id].parts[0].owner) != Some(home)
        });
        campaign.holdings.offers = offers;
        campaign.inputs.push(input(tick));
    }
}

#[cfg(test)]
mod tests;
