//! Town treasuries and levies (DESIGN §7.7 and §6.3), first slice. Each town keeps a treasury,
//! one more account in the ledger. Three levies fill it (a monthly levy on a household's wealth
//! above an exemption, a levy on large estates, a tariff on merchants' sales) and two uses
//! empty it (alms that buy a ration for a household with no coins, and public works that top up
//! the town firm that pays the wages). Every transfer is between accounts, so `total_coins`
//! never changes, and nothing here is random.
//!
//! Switched on per game (`Campaign::state_enabled`) and recorded in the save header, so games
//! created before it replay exactly as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    wealth_levy: WealthLevy,
    estate_levy: EstateLevy,
    tariff_permille: u64,
    works: Works,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WealthLevy {
    exempt_per_home: u64,
    monthly_basis_points: u64,
}

#[derive(Deserialize)]
struct EstateLevy {
    exempt: u64,
    permille: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Works {
    reserve_per_person: u64,
    monthly_permille: u64,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/state.json"))
            .expect("Strata state data");
        assert!(rules.wealth_levy.monthly_basis_points <= 10_000);
        assert!(rules.estate_levy.permille <= 1_000 && rules.tariff_permille <= 1_000);
        assert!(rules.works.monthly_permille <= 1_000);
        rules
    })
}

/// Which optional rule sets a game starts with. Trade needs careers (merchants are a track).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CampaignOptions {
    pub careers: bool,
    pub trade: bool,
    pub state: bool,
    pub justice: bool,
    pub rumors: bool,
    pub unrest: bool,
    pub polity: bool,
    pub council: bool,
    pub rebellion: bool,
    pub diplomacy: bool,
    pub migration: bool,
    pub funerals: bool,
    pub floods: bool,
    pub spoilage: bool,
    pub epidemics: bool,
    pub volcano: bool,
    pub fire: bool,
    pub damage: bool,
    pub aftermath: bool,
    pub economy: bool,
    pub traits: bool,
    /// Era rule bundle: laws, faction events and world modifiers (`data/era_rules`). Needs the council.
    pub era_rules: bool,
    /// Discovery layer: techniques held by each town and eras named after them
    /// (`data/world/discoveries.json`). Needs careers.
    pub discoveries: bool,
    pub codes: bool,
    /// Land careers (`data/world/careers_land.json`): farmer, herder, fisher, forester and miner
    /// ladders beside the four of `careers.json`, chosen with the town's terrain. Needs careers.
    pub land: bool,
    /// State and Force ladders (`data/world/careers_offices.json`): guards raise the watch, tax
    /// collectors catch evaders. Needs land (their indices follow the land ladders).
    pub offices: bool,
    /// Later eras (`late` techniques of `data/world/discoveries.json`): printing, steam, banking,
    /// electricity and on, and the requirements of eras 4 to 7. Does nothing without discoveries.
    pub later_eras: bool,
    /// Letters ladder (`data/world/letters.json`): tallies to paper, who reads, readers raising
    /// the letters field, ranks that need reading, records that burn, gazettes against false
    /// tales. Does nothing without discoveries.
    pub letters: bool,
    /// Politics: with no problem to answer, the ruler moves a statute a step towards their
    /// own group's favourite when it would pass without a majority against it, so who governs
    /// shapes a town's laws. Needs the council.
    pub politics: bool,
    /// Learned health (`letters.json` health): readers add to the island's medical knowledge, and
    /// mothers who read lose fewer small children and die less in childbirth. Needs the letters
    /// ladder.
    pub learned_health: bool,
    /// Treasury rules: popular unrest counts only the levy the street pays (not the richest fifth's).
    /// Needs the state.
    pub treasury: bool,
    /// Municipal granaries (`data/world/posito.json`): each town holds grain back in good months and
    /// feeds, free, those who cannot buy bread.
    pub posito: bool,
    /// Hamlets (`data/world/hamlets.json`): a crowded town founds a hamlet on its free land and
    /// gains housing.
    pub hamlets: bool,
    /// Building costs (`data/world/building.json`): a household pays the town firm for its first
    /// house, and for the repair of an empty one.
    pub building: bool,
    /// Husbandry (`data/world/husbandry.json`): herds give food every month and meat in famines.
    pub husbandry: bool,
    /// Wounds (`data/world/wounds.json`): survivors of a fire or an eruption can be wounded.
    pub wounds: bool,
    /// Accession largesse (`data/world/largesse.json`): a ruler seated by inheritance or
    /// appointment opens the pósito, remits the street's levy for a season and gains legitimacy.
    pub largesse: bool,
    /// Town charters (`data/world/charters.json`): a grown hamlet becomes a town of its own, up to
    /// `MAX_TOWNS`. Needs hamlets.
    pub charters: bool,
    /// Districts (`data/world/districts.json`): a town and the towns chartered out of it keep the
    /// peace, share hazard chances by head and pass on their laws. Needs charters.
    pub districts: bool,
    /// Houses of the hamlets stand empty too when a town shrinks, each place losing its share;
    /// without it only the town's own do (`scene.rs`). Needs hamlets.
    pub empty_hamlets: bool,
    /// Indexation (`data/world/indexation.json`): the bread price floor, levy exemptions, riot
    /// thresholds and house costs follow the coin per living resident. Needs the state and the
    /// economy layer.
    pub indexation: bool,
    /// Living ecology (`data/world/ecology.json`): fish stocks and woods that regrow and can be
    /// over-harvested.
    pub ecology: bool,
    /// Minting (`data/world/mint.json`): rulers strike coin from the island's vault for relief, and
    /// prices rise with the coin in circulation. Needs the state and the economy layer.
    pub mint: bool,
    /// Price signal (`data/world/economy.json`, `priceSignal`): the grain quote follows the days of
    /// grain left in store, with its own ceiling. Needs the economy layer.
    pub price_signal: bool,
    /// Disease ecology (`data/world/diseases.json`, needs epidemics): named diseases, each with
    /// its own cause, spread and immunity.
    pub diseases: bool,
    /// Climate cycles (`data/world/climate.json`): the island's rain follows an irregular cycle
    /// that ends in dry years, so droughts come together.
    pub climate: bool,
    /// Diet (`data/world/diet.json`): how much fish, milk and meat each person eats moves their
    /// health, births and children's growth.
    pub diet: bool,
    /// Credit and debt (`data/world/credit.json`): hungry households borrow for bread from the
    /// rich and the treasury, repay with interest or default.
    pub credit: bool,
    /// Decisions (`data/people/years.json`, `data/people/moments.json`): each year and each
    /// crossroads is decided by a person, and the player answers for the one they follow.
    pub choices: bool,
    /// Necessity (`data/world/necessity.json`): people feel their household's hunger when they
    /// choose what to do.
    pub necessity: bool,
    /// Hands (`data/world/hands.json`): each town's workers are shared among fields, sea, woods,
    /// works and watch, and its ruler moves them.
    pub hands: bool,
    /// Posts (`data/world/posts.json`): a named person runs each of those areas (needs `hands`).
    pub posts: bool,
    /// Goods (`data/world/goods_rules.json`): homes and towns learn to make bread, flour and beer,
    /// each in its own time.
    pub goods: bool,
    /// Promotions (`data/world/promotions.json`): a free seat of a trade is given by whoever ranks
    /// highest in it, by merit and by what they and the workmates think. Needs careers.
    pub promotions: bool,
    /// Surprises (`data/people/surprises.json`, needs `choices`): suspicion, the levy, hungry
    /// neighbours, leaving town and risings are decided person by person.
    pub surprises: bool,
    /// Greed and prudence (`data/world/temper.json`, needs `credit`): bread is not lent when the
    /// granary is low, and people lend and ask by their character.
    pub temper: bool,
    /// Provision (`data/world/provision.json`, needs `state` and `polity`): a town short of grain
    /// buys it from others, as its rulers see fit.
    pub provision: bool,
    /// The inner life of every resident (`campaign/psyche.rs`): character, feelings and memories
    /// moved by what happens to them.
    pub psyche: bool,
    /// Childhood (`data/people/childhood.json`): the followed life can begin at birth, and children
    /// make friends and rivals by playing. Needs choices, careers and letters.
    pub childhood: bool,
    /// Surprises of childhood (`data/people/childhood_surprises.json`, needs `childhood`): an ill
    /// parent, the blame for what a sibling did, a dare, a bully and a friend who leaves.
    pub childhood_surprises: bool,
    /// Drive (`data/world/drive.json`): need and ambition say what people do with their week, and
    /// comfort only lifts their mood.
    pub drive: bool,
    /// Era steps (`eraYears` in `data/world/discoveries.json`): the island climbs one era at a time and
    /// lives each for some years before the next. Needs discoveries.
    pub era_steps: bool,
    /// Property (`data/world/holdings.json`): every field and house has an owner. Turns on `hands`,
    /// `building` and `ecology`.
    pub holdings: bool,
    /// Offers and late rent (`data/people/deals.json`, needs `holdings` and `choices`): the followed
    /// life is asked about them. Nobody else's days change.
    pub deals: bool,
    /// Days of remembrance (`data/world/remembrance.json`): a town keeps the day of its worst calamities
    /// while somebody remembers them.
    pub remembrance: bool,
    /// Customs (`data/world/customs.json`): somebody who saw hunger close by lays a table every year, and
    /// the homes that think well of them pay for its bread.
    pub customs: bool,
    /// How a very old rent debt ends (`data/world/landlords.json`, needs `holdings`): each owner who
    /// would go on waiting ends it as they are and as they have lived.
    pub landlords: bool,
    /// Whoever lodges is counted in the house their hosts move to (needs `holdings`). Without it a
    /// third family could be let into a house that was full.
    pub lodgers: bool,
    /// Bosses (`data/world/bosses.json`, needs `goods` and `holdings`): families can own a workshop, and
    /// each boss runs theirs as they are and as they have lived.
    pub bosses: bool,
    /// Daily bread (`data/world/daily_bread.json`): a town's business keeps back by the size of the town
    /// before it pays wages, whoever is well works when the home starves, and no rent of a field takes
    /// the day's bread.
    pub daily_bread: bool,
    /// Ties (`data/people/ties.json`): people visit whoever is closest to them until they are friends,
    /// warmth fades slowly, and a visit is something done together.
    pub ties: bool,
    /// Fending for oneself (`data/people/survival.json`): everyone knows something of finding food,
    /// by their genes, gifts, practice and character, and goes out for it when the home cannot pay.
    pub survival: bool,
    /// Shelter (`data/world/refuge.json`, needs `state` and `polity`): family, neighbours and the
    /// town's house take in those with nobody to keep them.
    pub refuge: bool,
    /// Lore (`data/world/lore.json`): the land and office trades teach their town too. Needs
    /// discoveries and one of `land` or `offices`.
    pub lore: bool,
    /// Fish with an owner (`data/world/fish_trade.json`): the catch belongs to the boats that land
    /// it, who eat it, sell it at the landing and, once a town keeps stalls, to its traders.
    pub fish_trade: bool,
    /// Fish by road (`data/world/fish_road.json`, needs `fish_trade`): a town that keeps stalls and
    /// accounts sends a stallholder to buy at the landing of a town of its island where fish is
    /// cheaper, and sells it at home the next day.
    pub fish_road: bool,
    /// Children and the law (`data/world/minors.json`, needs `justice` and `rumors`): some steal
    /// something small for a reason that is told, and are judged by their age.
    pub minors: bool,
}

impl CampaignOptions {
    /// Goods bring the hands that make them, what towns know and the woods and coin they take;
    /// posts the hands they run, and hands the layers whose work they share.
    fn with_needs(mut self) -> Self {
        if self.goods {
            self.careers = true;
            self.discoveries = true;
            self.letters = true;
            self.economy = true;
        }
        self.hands |= self.posts | self.goods | self.holdings;
        self.building |= self.holdings;
        if self.hands {
            self.state = true;
            self.justice = true;
            self.polity = true;
            self.ecology = true;
        }
        self
    }

    /// Every rule set a new game starts with. The Bevy game uses it, and `strata-report` mirrors it, so
    /// a game and a headless run simulate the same world.
    pub const GAME: Self = Self {
        careers: true,
        trade: true,
        state: true,
        justice: true,
        rumors: true,
        unrest: true,
        polity: true,
        council: true,
        rebellion: true,
        diplomacy: true,
        migration: true,
        funerals: true,
        floods: true,
        spoilage: true,
        epidemics: true,
        volcano: true,
        fire: true,
        damage: true,
        aftermath: true,
        economy: true,
        traits: true,
        codes: true,
        discoveries: true,
        later_eras: true,
        letters: true,
        politics: true,
        learned_health: true,
        treasury: true,
        posito: true,
        hamlets: true,
        building: true,
        husbandry: true,
        wounds: true,
        largesse: true,
        empty_hamlets: true,
        indexation: true,
        ecology: true,
        diseases: true,
        climate: true,
        diet: true,
        credit: true,
        temper: true,
        provision: true,
        necessity: true,
        drive: true,
        era_steps: true,
        hands: true,
        goods: true,
        choices: true,
        surprises: true,
        promotions: true,
        childhood: true,
        childhood_surprises: true,
        holdings: true,
        deals: true,
        landlords: true,
        lodgers: true,
        remembrance: true,
        bosses: true,
        daily_bread: true,
        customs: true,
        fish_trade: true,
        posts: true,
        psyche: true,
        ties: true,
        survival: true,
        refuge: true,
        land: true,
        offices: true,
        lore: true,
        charters: true,
        districts: true,
        mint: true,
        era_rules: true,
        ..Self::NONE
    };
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StateTotals {
    pub wealth_levy: u64,
    pub estate_levy: u64,
    pub tariff: u64,
    pub alms: u64,
    pub works: u64,
}

impl Campaign {
    pub fn state_enabled(&self) -> bool {
        self.state
    }

    pub fn treasury(&self, town: usize) -> u64 {
        self.treasury.get(town).copied().unwrap_or(0)
    }

    pub fn state_totals(&self) -> StateTotals {
        self.state_totals
    }

    /// Tax on what a merchant is paid; the rest is the merchant's.
    pub(super) fn tariff(&mut self, town: usize, paid: u64) -> u64 {
        if !self.state {
            return 0;
        }
        let rate = self
            .statute(town, council::TARIFF)
            .unwrap_or(rules().tariff_permille);
        let tariff = paid * rate / 1_000;
        self.treasury[town] += tariff;
        self.state_totals.tariff += tariff;
        tariff
    }

    /// Levy on a dead person's share of the household, taken before it is divided. What they owned
    /// counts too (holdings), and what the coin cannot pay the first heir owes.
    pub(super) fn levy_estate(
        &mut self,
        household: usize,
        town: usize,
        (estate, dead, heir): (u64, usize, Option<usize>),
    ) -> u64 {
        if !self.state {
            return 0;
        }
        let rule = &rules().estate_levy;
        let exempt = self.indexed(rule.exempt);
        let levy = estate.saturating_sub(exempt) * rule.permille / 1_000;
        let left = exempt.saturating_sub(estate);
        let owned = self.holdings_levy(dead, left, rule.permille);
        // The heirs owe what the holdings owe, and pay it once they have their bread.
        let now = match heir {
            Some(heir) => {
                self.owe_town(heir, owned);
                0
            }
            None => owned.min(estate - levy),
        };
        let levy = levy + now;
        self.homes[household].coins -= levy;
        self.treasury[town] += levy;
        self.state_totals.estate_levy += levy;
        levy
    }

    /// Month's end: levy the hoards, then spend the treasury on works.
    /// Coins per resident the council keeps back from works spending.
    pub(super) fn works_reserve_per_person() -> u64 {
        rules().works.reserve_per_person
    }

    /// What a town keeps back before its works spend.
    pub(super) fn works_reserve(&self, world: &World, town: usize) -> u64 {
        self.indexed(u64::from(world.towns[town].population) * rules().works.reserve_per_person)
    }

    pub(super) fn monthly_state(&mut self, world: &mut World) {
        if !self.state {
            return;
        }
        let (levy, works) = (&rules().wealth_levy, &rules().works);
        let mut collected = [0u64; MAX_TOWNS];
        let mut fined = [0u64; MAX_TOWNS];
        let mut felt = [0u64; MAX_TOWNS];
        let rich_line: [u64; MAX_TOWNS] = std::array::from_fn(|town| {
            let mut coins: Vec<u64> = self
                .active_homes
                .iter()
                .filter(|&&h| self.homes[h].town == town)
                .map(|&h| self.wealth_of_home(h))
                .collect();
            coins.sort_unstable();
            coins.get(coins.len() * 4 / 5).copied().unwrap_or(u64::MAX)
        });
        let homes = self.active_homes.clone();
        let exempt_per_home = self.indexed(levy.exempt_per_home);
        for id in homes {
            let home = &self.homes[id];
            // Savings in the bank are wealth too, where the rules see them (credit).
            let means = self.wealth_of_home(id);
            let due = means.saturating_sub(exempt_per_home)
                * levy.monthly_basis_points
                * self.levy_law(home.town)
                / 10_000_000;
            // Land pays no levy by itself: what is owed for it comes out of the purse.
            let due = due.min(self.beyond_bread(id));
            // A new ruler's remission: the street pays nothing for a season.
            let (town, street) = (home.town, means < rich_line[home.town]);
            let due = if street && self.levy_remitted(town) {
                0
            } else {
                due
            };
            let filing = if self.justice && due > 0 {
                let levy = moments::Levy {
                    home: id,
                    town,
                    due,
                    street,
                    day: self.day,
                    noticed: false,
                };
                self.file_levy(world, levy)
            } else {
                justice::Filing::Honest
            };
            let (paid, fine) = filing.takes(due);
            // What the bank cannot hand over is not collected.
            let taken = self.charge(id, paid + fine);
            let (paid, fine) = (paid.min(taken), taken - paid.min(taken));
            if street {
                felt[town] += paid;
            }
            collected[town] += paid;
            fined[town] += fine;
        }
        for town in 0..self.town_count {
            self.treasury[town] += collected[town] + fined[town];
            self.state_totals.wealth_levy += collected[town];
            // With the treasury rules the street resents only the levy it pays: a levy on the
            // richest fifth that buys bread for the poor no longer counts against the town's mood.
            self.levied[town] = if self.treasury_rules {
                felt[town]
            } else {
                collected[town]
            } + std::mem::take(&mut self.late_levy[town]);
            if self.justice {
                self.monthly_watch_town(&*world, town);
            }
            let reserve = self.works_reserve(world, town);
            let spent = self.treasury[town].saturating_sub(reserve)
                * self
                    .statute(town, council::WORKS)
                    .unwrap_or(works.monthly_permille)
                / 1_000;
            self.treasury[town] -= spent;
            self.markets[town].firm += spent;
            self.state_totals.works += spent;
            self.relief[town] += self.worked(town, Area::Works, spent);
            if collected[town] > 0 || spent > 0 {
                let text = format!(
                    "{} recaudó {} monedas de gravámenes y destinó {} a obras que pagan jornales.",
                    TOWN_NAMES[town], collected[town], spent
                );
                self.event_add(EventKind::Levy, Some(town), &[], None, text);
            }
        }
    }
}

impl World {
    /// A campaign with the chosen optional rule sets. Trade implies careers.
    pub fn new_campaign_with_options(
        seed: u32,
        founders: u32,
        difficulty: Difficulty,
        options: CampaignOptions,
    ) -> Self {
        Self::campaign_with_map_and_options(seed, founders, difficulty, MapRules::Original, options)
    }

    /// A campaign using the generated world and the chosen optional rule sets.
    pub fn new_seeded_campaign(
        seed: u32,
        founders: u32,
        difficulty: Difficulty,
        options: CampaignOptions,
    ) -> Self {
        Self::campaign_with_map_and_options(
            seed,
            founders,
            difficulty,
            MapRules::Settlement,
            options,
        )
    }

    pub(crate) fn campaign_with_map_and_options(
        seed: u32,
        founders: u32,
        difficulty: Difficulty,
        map_rules: MapRules,
        options: CampaignOptions,
    ) -> Self {
        let mut world = Self::campaign_with_map(seed, founders, difficulty, map_rules);
        let seed = world.seed();
        let options = options.with_needs();
        if let Some(campaign) = world.campaign.as_mut() {
            campaign.careers = options.careers
                || options.trade
                || options.discoveries
                || options.land
                || options.offices;
            campaign.land = options.land || options.offices;
            campaign.offices = options.offices;
            campaign.trade = options.trade;
            campaign.state = options.state
                || options.era_rules
                || options.justice
                || options.rumors
                || options.unrest
                || options.polity
                || options.council
                || options.rebellion
                || options.diplomacy;
            campaign.unrest_on = options.unrest
                || options.era_rules
                || options.polity
                || options.council
                || options.rebellion
                || options.diplomacy;
            campaign.polity = options.polity
                || options.council
                || options.rebellion
                || options.diplomacy
                || options.era_rules;
            campaign.diplomacy_on = options.diplomacy;
            campaign.migration_on = options.migration;
            campaign.funerals_on = options.funerals;
            campaign.floods_on = options.floods;
            campaign.spoilage_on = options.spoilage;
            campaign.epidemics_on = options.epidemics;
            campaign.volcano_on = options.volcano;
            campaign.fire_on = options.fire;
            campaign.damage_on = options.damage;
            campaign.aftermath_on = options.aftermath;
            campaign.economy_on = options.economy;
            campaign.traits_on = options.traits;
            campaign.codes_on = options.codes;
            campaign.trait_ids = traits::assign(seed);
            if options.traits {
                for (town, place) in world.towns.iter_mut().enumerate().take(TOWN_COUNT) {
                    let percent = traits::rules().traits[campaign.trait_ids[town]].capacity_percent;
                    place.capacity = place.capacity * percent / 100;
                }
            }
            campaign.council = options.council || options.rebellion || options.era_rules;
            campaign.politics = options.politics && campaign.council;
            campaign.treasury_rules = options.treasury && campaign.state;
            campaign.posito_on = options.posito;
            campaign.hamlets_on = options.hamlets;
            campaign.building_on = options.building;
            campaign.husbandry_on = options.husbandry;
            campaign.wounds_on = options.wounds;
            campaign.largesse_on = options.largesse && campaign.polity;
            campaign.charters_on = options.charters && options.hamlets;
            campaign.districts_on = options.districts && campaign.charters_on;
            campaign.empty_hamlets_on = options.empty_hamlets && options.hamlets;
            campaign.ecology_on = options.ecology;
            campaign.mint_on = options.mint && options.economy && campaign.polity;
            campaign.mint_found(founders);
            campaign.indexation_on = options.indexation && options.economy && campaign.state;
            campaign.price_signal_on = options.price_signal && options.economy;
            campaign.climate_on = options.climate;
            if options.diet {
                campaign.diet.turn_on();
            }
            if options.credit {
                campaign.credit_turn_on();
                if options.temper {
                    campaign.temper_turn_on();
                }
            }
            if options.provision {
                campaign.provision_turn_on();
            }
            if options.survival {
                campaign.survival_turn_on();
            }
            if options.refuge {
                campaign.refuge_turn_on();
            }
            campaign.choices_on = options.choices;
            if options.surprises && options.choices {
                campaign.surprises_turn_on();
            }
            if options.necessity {
                campaign.necessity_turn_on();
            }
            campaign.daily_bread_on = options.daily_bread;
            campaign.hands_on = options.hands;
            campaign.posts_on = options.posts;
            campaign.goods.on = options.goods;
            campaign.drive_on = options.drive;
            campaign.era_steps_on = options.era_steps && options.discoveries;
            campaign.ties.on = options.ties;
            campaign.remembrance.on = options.remembrance;
            // The boats are of the fisher ladder: without the land ladders there are none.
            campaign.fish.on = options.fish_trade && options.land;
            campaign.fish.road.on = campaign.fish.on && options.fish_road;
            campaign.customs.on = options.customs;
            campaign.lore_on =
                options.lore && options.discoveries && (options.land || options.offices);
            campaign.promotions.on = options.promotions && options.careers;
            if options.psyche {
                campaign.psyche_turn_on();
            }
            campaign.childhood.on =
                options.childhood && options.choices && options.careers && options.letters;
            if options.childhood_surprises && campaign.childhood.on {
                campaign.young_turn_on();
            }
            campaign.diseases_on = options.diseases && campaign.epidemics_on;
            if campaign.diseases_on {
                campaign.diseases_found();
            }
            campaign.learned_health =
                options.learned_health && options.letters && options.discoveries;
            if options.era_rules {
                campaign.era = Some(Box::new(era_layer::EraState::new(era_rules::embedded())));
            }
            if options.discoveries {
                campaign.discovery = Some(Box::new(discoveries::DiscoveryState::new(
                    options.later_eras,
                    options.letters,
                )));
            }
            campaign.rebellion_on = options.rebellion;
            campaign.justice = options.justice || options.rumors;
            campaign.rumors = options.rumors;
            if options.minors && options.rumors {
                campaign.minors_turn_on();
            }
            if campaign.justice {
                campaign.watch = Campaign::base_watch();
            }
            campaign.holdings.on = options.holdings;
            if options.deals && options.holdings && options.choices {
                campaign.deals_turn_on();
            }
            if options.landlords && options.holdings {
                campaign.landlords_turn_on();
            }
            if options.lodgers && options.holdings {
                campaign.lodgers_turn_on();
            }
            if options.bosses && options.holdings && options.goods {
                campaign.bosses_turn_on();
            }
        }
        if options.holdings {
            if let Some(mut campaign) = world.campaign.take() {
                campaign.holdings_found(&world);
                world.campaign = Some(campaign);
            }
        }
        world
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settled() -> World {
        let options = CampaignOptions {
            state: true,
            ..CampaignOptions::NONE
        };
        let mut world = World::new_campaign_with_options(42, 1_100, Difficulty::Gentle, options);
        for _ in 0..DAYS_PER_MONTH * 3 {
            world.advance_day();
        }
        world
    }

    #[test]
    fn small_estates_pay_nothing_and_large_ones_pay_the_excess() {
        let mut world = settled();
        let mut campaign = world.campaign.take().unwrap();
        let home = campaign.lives[0].household;
        campaign.homes[home].coins = 1_000_000;
        let (coins, held) = (campaign.total_coins(), campaign.treasury(0));
        let exempt = rules().estate_levy.exempt;
        assert_eq!(campaign.levy_estate(home, 0, (exempt, 0, None)), 0);
        let levy = campaign.levy_estate(home, 0, (exempt + 10_000, 0, None));
        assert_eq!(levy, 10_000 * rules().estate_levy.permille / 1_000);
        assert_eq!(campaign.treasury(0), held + levy);
        assert_eq!(campaign.homes[home].coins, 1_000_000 - levy);
        assert_eq!(campaign.total_coins(), coins);
    }

    #[test]
    fn a_tariff_is_a_share_of_the_sale_and_stays_in_the_town() {
        let mut world = settled();
        let mut campaign = world.campaign.take().unwrap();
        let before = campaign.treasury(2);
        let tariff = campaign.tariff(2, 10_000);
        assert_eq!(tariff, 10_000 * rules().tariff_permille / 1_000);
        assert_eq!(campaign.treasury(2), before + tariff);
        campaign.state = false;
        assert_eq!(campaign.tariff(2, 10_000), 0);
    }

    #[test]
    fn the_monthly_levy_taxes_only_the_excess_and_keeps_a_works_reserve() {
        let mut world = settled();
        let mut campaign = world.campaign.take().unwrap();
        let home = campaign.lives[0].household;
        let town = campaign.homes[home].town;
        let exempt = rules().wealth_levy.exempt_per_home;
        // A hoard and a poor home; money is moved, not made, so the total is the check.
        campaign.homes[home].coins = exempt * 10;
        let coins = campaign.total_coins();
        let before = campaign.homes[home].coins;
        campaign.monthly_state(&mut world);
        let due = (before - exempt) * rules().wealth_levy.monthly_basis_points / 10_000;
        assert_eq!(campaign.homes[home].coins, before - due);
        assert!(campaign.state_totals.wealth_levy >= due);
        assert_eq!(campaign.total_coins(), coins);
        // Works spend only what is above the reserve, and only a share of that.
        let reserve = u64::from(world.towns[town].population) * rules().works.reserve_per_person;
        campaign.treasury[town] = reserve * 10;
        let (firm, levied) = (
            campaign.markets[town].firm,
            campaign.state_totals.wealth_levy,
        );
        campaign.monthly_state(&mut world);
        let spent = campaign.markets[town].firm - firm;
        let collected = campaign.state_totals.wealth_levy - levied;
        assert!(spent > 0);
        assert!(spent <= (reserve * 9 + collected) * rules().works.monthly_permille / 1_000);
        assert!(campaign.treasury(town) >= reserve);
    }

    #[test]
    fn alms_feed_a_household_with_no_coins_from_the_treasury() {
        let mut world = settled();
        let mut campaign = world.campaign.take().unwrap();
        // Town 0's households are broke; their coins go to its firm, so nothing is destroyed.
        for home in &mut campaign.homes {
            if home.town == 0 {
                campaign.markets[0].firm += std::mem::take(&mut home.coins);
            }
        }
        campaign.treasury[0] = 5_000;
        let (coins, alms) = (campaign.total_coins(), campaign.state_totals.alms);
        world.campaign = Some(campaign);
        world.advance_day();
        let campaign = world.campaign().unwrap();
        assert!(campaign.state_totals().alms > alms, "no one was fed");
        assert!(campaign.treasury(0) < 5_000);
        assert_eq!(campaign.total_coins(), coins);
    }
}
