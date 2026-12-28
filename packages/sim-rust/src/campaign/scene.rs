//! What an onlooker would see and no rule reads: when each house of a town was started and
//! finished, who fell in each disaster and when they are buried, and the herds with their young.
//!
//! The view could only derive these (a house count from the population, lambs from the season),
//! so new houses appeared at once and the dead of a fire showed only as graves. Here they are
//! state: kept by the simulation, rebuilt identically by a replay, read through `Campaign`.
//!
//! By itself nothing in this file changes a person, a coin, an event or another system's rolls
//! (the herds draw from their own stream), so it needs no save flag and saved games replay as
//! they did. Three flagged layers give these records weight: `building` (a household pays for
//! its house works, `building.rs`), `husbandry` (herds feed their town, `husbandry.rs`) and
//! `wounds` (disaster survivors can be hurt, `wounds.rs`). Without those flags a house costs
//! nothing and a herd feeds nobody.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    housing: HousingRules,
    herds: HerdRules,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HousingRules {
    build_days: u32,
    rebuild_days: u32,
    stages: u32,
    people_per_crew: u32,
    abandon_after_days: u32,
    ruin_lasts_days: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HerdRules {
    sheep: KindRules,
    hens: KindRules,
    hunger_cull_permille: u32,
    disaster_loss_permille: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct KindRules {
    people_per_animal: u32,
    min: u32,
    max: u32,
    birth_month: u32,
    birth_permille: u32,
    adult_after_days: u32,
    life_days: u32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/scene.json"))
            .expect("Strata scene data");
        let h = &rules.housing;
        assert!(h.build_days > 0 && h.rebuild_days > 0 && h.stages > 0 && h.people_per_crew > 0);
        for kind in [&rules.herds.sheep, &rules.herds.hens] {
            assert!(kind.people_per_animal > 0 && kind.min <= kind.max && kind.birth_month < 12);
            assert!(kind.birth_permille <= 1_000 && kind.adult_after_days < kind.life_days);
        }
        assert!(rules.herds.hunger_cull_permille <= 1_000);
        assert!(rules.herds.disaster_loss_permille <= 1_000);
        rules
    })
}

/// Why a house no longer stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fall {
    /// Brought down by a disaster on this day; the town rebuilds it.
    Disaster(u32),
    /// Left empty on this day because the town shrank; a returning household repairs it.
    Abandoned(u32),
}

/// What a house looks like on a given day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DwellingState {
    /// Being built or rebuilt: `stage` runs from 1 to `of`.
    Works {
        stage: u32,
        of: u32,
    },
    Standing,
    Ruin,
    Empty,
}

/// One house of a town. Houses are listed oldest first, so the first ones are the old quarter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dwelling {
    /// Day the current works began (0 for the houses the founders arrived to).
    pub started: u32,
    /// Day the current works end; the house stands from then on.
    pub finished: u32,
    pub fallen: Option<Fall>,
    /// Times it was rebuilt or repaired.
    pub rebuilt: u16,
    /// Where it stands: 0 is the town itself, n its nth hamlet (`Campaign::hamlets` of the town,
    /// in order of founding).
    pub place: u8,
    /// Its record of ownership (`Campaign::holdings`), with the property rules.
    pub holding: Option<u32>,
}

impl Dwelling {
    pub fn state(&self, day: u32) -> DwellingState {
        match self.fallen {
            Some(Fall::Disaster(_)) => DwellingState::Ruin,
            Some(Fall::Abandoned(_)) => DwellingState::Empty,
            None if day >= self.finished => DwellingState::Standing,
            None => {
                let of = rules().housing.stages;
                let span = (self.finished - self.started).max(1);
                let done = day.saturating_sub(self.started).min(span - 1);
                DwellingState::Works {
                    stage: done * of / span + 1,
                    of,
                }
            }
        }
    }

    fn in_works(&self, day: u32) -> bool {
        self.fallen.is_none() && day < self.finished
    }
}

/// The disaster a person died in. Floods and riots kill nobody in today's rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hazard {
    Fire,
    Volcano,
    /// An epidemic: the outbreak's event is the cause.
    Plague,
    War,
}

/// Someone killed by a disaster: who, where, in which event, and when the family buries them.
/// Between `day` and `burial_day` the dead are not yet in a grave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Casualty {
    pub person: usize,
    pub town: usize,
    pub day: u32,
    pub hazard: Hazard,
    /// The disaster's event in the chronicle.
    pub event: usize,
    /// None when the game has no funerals: the grave is dug the same day.
    pub burial_day: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimalKind {
    Sheep,
    Hen,
}

/// One animal of a town's herd.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Animal {
    pub kind: AnimalKind,
    /// Day it was born; negative for the stock the founders brought.
    pub born: i32,
}

impl Animal {
    pub fn age_days(&self, day: u32) -> u32 {
        (day as i32 - self.born).max(0) as u32
    }
    /// A lamb or a chick: born this year and not yet grown.
    pub fn young(&self, day: u32) -> bool {
        self.age_days(day) < kind_rules(self.kind).adult_after_days
    }
}

fn kind_rules(kind: AnimalKind) -> &'static KindRules {
    match kind {
        AnimalKind::Sheep => &rules().herds.sheep,
        AnimalKind::Hen => &rules().herds.hens,
    }
}

/// Totals for reports.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SceneTotals {
    pub houses_built: u32,
    pub houses_ruined: u32,
    pub houses_rebuilt: u32,
    pub houses_abandoned: u32,
    pub houses_reoccupied: u32,
    pub animals_born: u32,
    pub animals_culled: u32,
    pub animals_lost: u32,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Scene {
    pub(super) houses: [Vec<Dwelling>; MAX_TOWNS],
    surplus_since: [Option<u32>; MAX_TOWNS],
    /// `homes_missing` and hunger deaths as last seen, to notice a disaster or a famine.
    seen_missing: [u32; MAX_TOWNS],
    seen_hunger: [u32; MAX_TOWNS],
    struck: [bool; MAX_TOWNS],
    casualties: Vec<Casualty>,
    herds: [Vec<Animal>; MAX_TOWNS],
    totals: SceneTotals,
}

impl Scene {
    /// A house nobody kept is left to fall.
    pub(super) fn leave_house(&mut self, town: usize, index: usize, day: u32) {
        self.houses[town][index].fallen = Some(Fall::Abandoned(day));
        self.totals.houses_abandoned += 1;
    }

    /// One more house of a town is left empty: in the town or the hamlet that has so far lost the
    /// smallest share of its houses (the town on a tie), the newest there. The last house of a
    /// hamlet is never left. False when there is none to leave.
    fn leave_a_house(&mut self, town: usize, day: u32) -> bool {
        let houses = &mut self.houses[town];
        let last = houses.iter().map(|house| house.place).max().unwrap_or(0);
        let mut best: Option<(u8, usize, usize)> = None;
        for place in 0..=last {
            let there = || houses.iter().filter(|house| house.place == place);
            let stands = |house: &&Dwelling| house.fallen.is_none() && day >= house.finished;
            let (all, standing) = (there().count(), there().filter(stands).count());
            if standing <= usize::from(place > 0) {
                continue;
            }
            let empty = there()
                .filter(|house| matches!(house.fallen, Some(Fall::Abandoned(_))))
                .count();
            // Shares after this loss, compared without dividing.
            if best.is_none_or(|(_, lost, of)| (empty + 1) * of < lost * all) {
                best = Some((place, empty + 1, all));
            }
        }
        let Some((place, _, _)) = best else {
            return false;
        };
        let newest = houses
            .iter_mut()
            .rev()
            .find(|house| house.place == place && house.fallen.is_none() && day >= house.finished);
        if let Some(house) = newest {
            house.fallen = Some(Fall::Abandoned(day));
            self.totals.houses_abandoned += 1;
        }
        true
    }
}

impl Campaign {
    /// The houses of a town, oldest first.
    pub fn dwellings(&self, town: usize) -> &[Dwelling] {
        &self.scene.houses[town]
    }

    /// Everyone killed by a disaster so far, in order of death.
    pub fn casualties(&self) -> &[Casualty] {
        &self.scene.casualties
    }

    /// The dead of disasters in a town who are not yet buried today.
    pub fn unburied(&self, town: usize) -> impl Iterator<Item = &Casualty> {
        let day = self.day;
        self.scene
            .casualties
            .iter()
            .rev()
            .take_while(move |c| day < c.day + 60)
            .filter(move |c| c.town == town && c.burial_day.is_some_and(|burial| day < burial))
    }

    /// The animals of a town, oldest first within each kind.
    pub fn herd(&self, town: usize) -> &[Animal] {
        &self.scene.herds[town]
    }

    pub fn scene_totals(&self) -> SceneTotals {
        self.scene.totals
    }

    fn occupied_homes(&self, town: usize) -> usize {
        self.active_homes
            .iter()
            .filter(|&&home| self.homes[home].town == town && !self.homes[home].members.is_empty())
            .count()
    }

    /// The houses the founders arrive to (one per household, already standing) and their animals.
    pub(super) fn scene_found(&mut self, world: &World) {
        self.stock_herds(world);
        for town in 0..self.town_count {
            let homes = self.occupied_homes(town);
            self.scene.houses[town] = vec![
                Dwelling {
                    started: 0,
                    finished: 0,
                    fallen: None,
                    rebuilt: 0,
                    place: 0,
                    holding: None,
                };
                homes
            ];
        }
    }

    /// A hamlet was founded: its founders start their houses there at once, with their own hands.
    pub(super) fn scene_hamlet(&mut self, town: usize, place: u8, households: usize) {
        let day = self.day;
        for _ in 0..households {
            self.scene.houses[town].push(Dwelling {
                started: day,
                finished: day + rules().housing.build_days,
                fallen: None,
                rebuilt: 0,
                place,
                holding: None,
            });
            self.scene.totals.houses_built += 1;
        }
    }

    /// The `place`th hamlet of `parent` became the town `town`: its houses are that town's now,
    /// the parent's later hamlets move up one place, and the herd is shared by head.
    pub(super) fn scene_charter(&mut self, parent: usize, place: u8, town: usize, permille: u64) {
        let houses = std::mem::take(&mut self.scene.houses[parent]);
        for mut house in houses {
            if house.place == place {
                house.place = 0;
                self.scene.houses[town].push(house);
            } else {
                if house.place > place {
                    house.place -= 1;
                }
                self.scene.houses[parent].push(house);
            }
        }
        let herd = std::mem::take(&mut self.scene.herds[parent]);
        for kind in [AnimalKind::Sheep, AnimalKind::Hen] {
            let animals: Vec<Animal> = herd.iter().copied().filter(|a| a.kind == kind).collect();
            // The youngest go with the new town; the parent keeps its old breeders.
            let leaving = (animals.len() as u64 * permille / 1_000) as usize;
            let keep = animals.len() - leaving;
            self.scene.herds[parent].extend(&animals[..keep]);
            self.scene.herds[town].extend(&animals[keep..]);
        }
        self.scene.surplus_since[town] = None;
        self.scene.seen_missing[town] = 0;
        self.scene.seen_hunger[town] = self.deaths_by_town[town].hunger;
    }

    /// Records a death as a disaster's when the event that caused it is one.
    pub(super) fn scene_death(&mut self, person: usize, town: usize, cause: Option<usize>) {
        let Some(event) = cause else { return };
        let hazard = match self.event(event).map(|e| e.kind) {
            Some(EventKind::Fire) => Hazard::Fire,
            Some(EventKind::Volcano) => Hazard::Volcano,
            Some(EventKind::Epidemic) => Hazard::Plague,
            Some(EventKind::War) => Hazard::War,
            _ => return,
        };
        let burial_day = self
            .funerals
            .last()
            .filter(|&&(_, who, _)| who == person)
            .map(|&(day, _, _)| day);
        self.scene.casualties.push(Casualty {
            person,
            town,
            day: self.day,
            hazard,
            event,
            burial_day,
        });
    }

    /// Runs at the end of every day: houses weekly, herds monthly.
    pub(super) fn scene_day(&mut self, world: &mut World) {
        // A town that empties loses its herd that day (the island may end before the month does).
        for town in 0..self.town_count {
            if world.towns[town].population == 0 {
                self.scene.herds[town].clear();
            }
        }
        if self.day.is_multiple_of(DAYS_PER_WEEK) {
            for town in 0..self.town_count {
                self.weekly_houses(world, town);
            }
        }
        if self.day.is_multiple_of(DAYS_PER_MONTH) {
            self.monthly_herds(world);
        }
    }

    pub fn empty_hamlets_enabled(&self) -> bool {
        self.empty_hamlets_on
    }

    /// Where the next new house goes: on the plot of a hamlet's house that was left and wore away,
    /// if hamlet houses can be, else in the town.
    fn free_plot(&self, town: usize) -> u8 {
        if !self.empty_hamlets_on {
            return 0;
        }
        let own = self.hamlets.iter().filter(|hamlet| hamlet.town == town);
        (1u8..)
            .zip(own)
            .find(|(place, hamlet)| {
                let there = self.scene.houses[town].iter();
                there.filter(|house| house.place == *place).count() < hamlet.households as usize
            })
            .map_or(0, |(place, _)| place)
    }

    /// Crews of a town with no house on their hands.
    pub(super) fn free_crews(&self, world: &World, town: usize) -> usize {
        let people = world.towns[town].population;
        let crews = 1 + (people / rules().housing.people_per_crew) as usize;
        let works = self.scene.houses[town].iter();
        let busy = works.filter(|house| house.in_works(self.day)).count();
        crews.saturating_sub(busy)
    }

    /// Starts a new house where there is a plot for it. Returns its place in the list.
    pub(super) fn start_house(&mut self, town: usize) -> usize {
        let place = self.free_plot(town);
        self.scene.houses[town].push(Dwelling {
            started: self.day,
            finished: self.day + rules().housing.build_days,
            fallen: None,
            rebuilt: 0,
            place,
            holding: None,
        });
        self.scene.totals.houses_built += 1;
        self.scene.houses[town].len() - 1
    }

    fn weekly_houses(&mut self, world: &World, town: usize) {
        let rule = &rules().housing;
        let day = self.day;
        let need = self.occupied_homes(town);
        let missing = self.damage[town].homes_missing;
        let capacity = world.towns[town].capacity;
        if missing > self.scene.seen_missing[town] {
            self.scene.struck[town] = true;
        }
        self.scene.seen_missing[town] = missing;
        let scene = &mut self.scene;
        let houses = &mut scene.houses[town];
        // Ruins of abandoned houses wear away in the end.
        houses.retain(|house| {
            let worn = matches!(house.fallen, Some(Fall::Abandoned(since)) if day >= since + rule.ruin_lasts_days);
            if let Some(holding) = house.holding.filter(|_| worn) {
                self.holdings.end(holding as usize);
            }
            !worn
        });
        // Disaster: the share of housing the damage layer says is down lies in ruins, newest
        // houses first; as the town pays to rebuild, the oldest ruins go back into works.
        let built = houses
            .iter()
            .filter(|house| !matches!(house.fallen, Some(Fall::Abandoned(_))))
            .count() as u64;
        let all = u64::from(capacity) + u64::from(missing);
        let target = if all == 0 {
            0
        } else {
            (built * u64::from(missing)).div_ceil(all) as usize
        };
        let ruins = houses
            .iter()
            .filter(|house| matches!(house.fallen, Some(Fall::Disaster(_))))
            .count();
        if ruins < target {
            let mut left = target - ruins;
            for house in houses.iter_mut().rev() {
                if left == 0 {
                    break;
                }
                if house.fallen.is_none() && day >= house.finished {
                    house.fallen = Some(Fall::Disaster(day));
                    scene.totals.houses_ruined += 1;
                    left -= 1;
                }
            }
        } else {
            let mut left = ruins - target;
            for house in houses.iter_mut() {
                if left == 0 {
                    break;
                }
                if matches!(house.fallen, Some(Fall::Disaster(_))) {
                    *house = Dwelling {
                        started: day,
                        finished: day + rule.rebuild_days,
                        fallen: None,
                        rebuilt: house.rebuilt + 1,
                        ..*house
                    };
                    scene.totals.houses_rebuilt += 1;
                    left -= 1;
                }
            }
        }
        if self.holdings.on {
            let crews = self.free_crews(world, town);
            return self.weekly_roofs(world, town, crews);
        }
        // Households without a house: repair an empty one, else a crew starts a new one.
        let homes = houses
            .iter()
            .filter(|house| !matches!(house.fallen, Some(Fall::Abandoned(_))))
            .count();
        if need > homes {
            self.scene.surplus_since[town] = None;
            // With building costs, each of these works waits for its household's payment.
            let mut wanted = need - homes;
            let empty: Vec<usize> = (0..self.scene.houses[town].len())
                .rev()
                .filter(|&i| matches!(self.scene.houses[town][i].fallen, Some(Fall::Abandoned(_))))
                .take(wanted)
                .collect();
            for i in empty {
                if !self.pay_for_house(town, true) {
                    return;
                }
                let house = &mut self.scene.houses[town][i];
                *house = Dwelling {
                    started: day,
                    finished: day + rule.rebuild_days,
                    fallen: None,
                    rebuilt: house.rebuilt + 1,
                    ..*house
                };
                self.scene.totals.houses_reoccupied += 1;
                wanted -= 1;
            }
            for _ in 0..wanted.min(self.free_crews(world, town)) {
                if !self.wood_for_houses(town) || !self.pay_for_house(town, false) {
                    return;
                }
                self.start_house(town);
            }
        } else if homes > need {
            // More houses than households for a long time: the newest are left empty.
            let since = *scene.surplus_since[town].get_or_insert(day);
            if day >= since + rule.abandon_after_days {
                let mut left = homes - need;
                if self.empty_hamlets_on {
                    while left > 0 && scene.leave_a_house(town, day) {
                        left -= 1;
                    }
                    scene.surplus_since[town] = None;
                    return;
                }
                for house in houses.iter_mut().rev() {
                    if left == 0 {
                        break;
                    }
                    // The town's own houses empty first: a hamlet's are where its founders went.
                    if house.place == 0 && house.fallen.is_none() && day >= house.finished {
                        house.fallen = Some(Fall::Abandoned(day));
                        scene.totals.houses_abandoned += 1;
                        left -= 1;
                    }
                }
                scene.surplus_since[town] = None;
            }
        } else {
            scene.surplus_since[town] = None;
        }
    }

    fn herd_size(kind: &KindRules, people: u32) -> usize {
        if people == 0 {
            0
        } else {
            (people / kind.people_per_animal).clamp(kind.min, kind.max) as usize
        }
    }

    /// The grown animals the founders bring, of mixed ages. Its own stream, split from the seed
    /// like the founders' (the world's streams are not running yet).
    fn stock_herds(&mut self, world: &World) {
        let mut streams = RngStreams::new(world.seed.into()).expect("campaign seed");
        let rng = streams
            .stream("campaign.herds.stock")
            .expect("stock stream");
        for town in 0..self.town_count {
            let people = world.towns[town].population;
            for kind in [AnimalKind::Sheep, AnimalKind::Hen] {
                let rule = kind_rules(kind);
                for _ in 0..Self::herd_size(rule, people) {
                    let span = u64::from(rule.life_days / 2 - rule.adult_after_days / 2).max(1);
                    let age = rule.adult_after_days + roll(rng, span);
                    self.scene.herds[town].push(Animal {
                        kind,
                        born: -(age as i32),
                    });
                }
            }
            self.scene.herds[town].sort_by_key(|animal| (animal.kind as u8, animal.born));
        }
    }

    fn monthly_herds(&mut self, world: &mut World) {
        let rule = &rules().herds;
        let day = self.day;
        let month = (day / DAYS_PER_MONTH) % 12;
        // What each herd gives this month, for the husbandry layer.
        let mut food = Vec::new();
        let rng = world.rng.stream("campaign.herds").expect("herd stream");
        for town in 0..self.town_count {
            let people = world.towns[town].population;
            let hunger = self.deaths_by_town[town].hunger;
            let famine = hunger > self.scene.seen_hunger[town];
            self.scene.seen_hunger[town] = hunger;
            let struck = std::mem::take(&mut self.scene.struck[town]);
            let scene = &mut self.scene;
            let herd = &mut scene.herds[town];
            if people == 0 {
                herd.clear();
                continue;
            }
            for kind in [AnimalKind::Sheep, AnimalKind::Hen] {
                let kind_rule = kind_rules(kind);
                let mut animals: Vec<Animal> =
                    herd.iter().copied().filter(|a| a.kind == kind).collect();
                // Old age.
                animals.retain(|a| a.age_days(day) < kind_rule.life_days);
                // A disaster kills part of the herd: one draw per animal, in order.
                let before = animals.len();
                animals.retain(|_| {
                    let draw = roll(rng, 1_000);
                    !(struck && draw < rule.disaster_loss_permille)
                });
                scene.totals.animals_lost += (before - animals.len()) as u32;
                // A month with deaths from hunger: the town eats the oldest animals.
                let mut eaten = 0;
                if famine {
                    // The breeding stock is the last thing a town eats.
                    let spare = animals.len().saturating_sub(kind_rule.min as usize);
                    let cull = ((animals.len() as u32 * rule.hunger_cull_permille).div_ceil(1_000)
                        as usize)
                        .min(spare);
                    animals.drain(..cull);
                    scene.totals.animals_culled += cull as u32;
                    eaten = cull as u32;
                }
                // Spring: grown animals bear young while the pasture has room. The draws
                // happen whatever the outcome, so the stream never shifts.
                let room = Self::herd_size(kind_rule, people);
                let grown = animals.iter().filter(|a| !a.young(day)).count();
                food.push((town, kind == AnimalKind::Sheep, grown as u32, eaten));
                let mut births = 0;
                for _ in 0..grown {
                    let lucky = roll(rng, 1_000) < kind_rule.birth_permille;
                    if lucky && month == kind_rule.birth_month && !famine {
                        births += 1;
                    }
                }
                // A town left with too few buys a pair at the spring fair.
                if month == kind_rule.birth_month && !famine {
                    births = births.max((kind_rule.min as usize).saturating_sub(animals.len()));
                }
                for _ in 0..births.min(room.saturating_sub(animals.len())) {
                    animals.push(Animal {
                        kind,
                        born: day as i32,
                    });
                    scene.totals.animals_born += 1;
                }
                herd.retain(|a| a.kind != kind);
                herd.extend(animals);
            }
            herd.sort_by_key(|animal| (animal.kind as u8, animal.born));
        }
        for (town, sheep, grown, eaten) in food {
            self.herd_food(town, sheep, grown, eaten);
        }
    }
}
