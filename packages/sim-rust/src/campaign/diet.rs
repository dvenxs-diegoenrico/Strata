//! Diet (`data/world/diet.json`, DESIGN §4.1). Every ration used to be the same food: fish, cheese
//! and bread all just stilled hunger. Here each person keeps what share of their food is animal
//! food (fish, milk, eggs, meat) over about a year, and the body answers to it: how easily they
//! fall ill, how many small children die, how often couples conceive, how long the old last.
//!
//! **Fish** is the day's catch, shared as before. **The herds'** food still enters the market as
//! grain (`husbandry.rs`), but it is also the town's *table*: households that buy their bread and
//! have some coin eat it beside the bread, so the poor live on bread alone. Fodder crops, cold
//! storage, cheap feed and better breeds lay more on it. A child at the breast eats what its
//! mother eats. So diets are good on a young, empty island, turn to bread as it fills, and come
//! back with what the late eras know.
//!
//! **Childhood stays in the body**: the average fare and the hungry months up to eighteen set an
//! adult's height and their share of the wages. A generation raised while the fishing grounds
//! were closed (`ecology.rs`) is shorter and paid less thirty years later.
//!
//! No dice are rolled and no coin or grain moves: other systems' rolls keep their number and
//! order, only their odds change. Switched on per game (`CampaignOptions::diet`, layout-2 extra
//! flag 28), so earlier saves replay as they did.
use super::*;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    memory_months: u32,
    table_coins: u64,
    side_permille: u32,
    herd_table: u32,
    inland_permille: u32,
    coast_grounds: u32,
    techniques: BTreeMap<String, u32>,
    wean_months: u32,
    poor_permille: i32,
    good_permille: i32,
    start_permille: u32,
    sickness_permille: i32,
    child_death_permille: i32,
    old_age_permille: i32,
    births_permille: i32,
    grown_months: u32,
    hunger_growth_loss: i32,
    strength_permille: i32,
    base_height_mm: [i32; 2],
    height_mm: i32,
    tell_poor: i32,
    tell_good: i32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/diet.json"))
            .expect("Strata diet data");
        assert!(
            rules.memory_months > 0
                && rules.side_permille <= 1_000
                && rules.coast_grounds > 0
                && rules.poor_permille < rules.good_permille
                && rules.start_permille <= 1_000
                && rules.grown_months > 0
                && rules.tell_poor < rules.tell_good
                && [
                    rules.sickness_permille,
                    rules.child_death_permille,
                    rules.old_age_permille,
                    rules.births_permille,
                    rules.strength_permille,
                ]
                .iter()
                .all(|swing| (0..=900).contains(swing)),
            "diet data out of range"
        );
        let known = technique_ids();
        assert!(
            rules
                .techniques
                .keys()
                .all(|id| known.contains(&id.as_str())),
            "diet names a technique that does not exist"
        );
        let _ = &rules.note;
        rules
    })
}

/// What one person has been eating.
#[derive(Debug, Clone, Copy)]
struct Plate {
    /// This month's food, and the part of it that was animal food.
    eaten: u32,
    animal: u32,
    /// Share of animal food over about a year, in thousandths of a permille: a yearly average of
    /// whole permilles would stall before reaching either end.
    share: u32,
    /// Fare summed over the months of childhood, and how many.
    growth: i32,
    months: i32,
}

impl Plate {
    fn new() -> Self {
        Self {
            eaten: 0,
            animal: 0,
            share: rules().start_permille * 1_000,
            growth: 0,
            months: 0,
        }
    }

    fn fare(&self) -> i32 {
        level(self.share / 1_000)
    }

    /// The body childhood left, on the same scale as fare; 0 for founders who came grown.
    fn body(&self) -> i32 {
        if self.months == 0 {
            0
        } else {
            (self.growth / self.months).clamp(-1_000, 1_000)
        }
    }
}

/// A share of animal food as a level from -1000 (bread alone) to 1000 (plenty).
fn level(share: u32) -> i32 {
    let rule = rules();
    let span = rule.good_permille - rule.poor_permille;
    ((share as i32 - rule.poor_permille) * 2_000 / span - 1_000).clamp(-1_000, 1_000)
}

/// `amount` moved by up to `swing` permille as `level` goes from -1000 to 1000.
fn moved(amount: u32, level: i32, swing: i32) -> u32 {
    (i64::from(amount) * (1_000_000 + i64::from(level) * i64::from(swing)) / 1_000_000) as u32
}

/// The layer's state (`Campaign::diet`). Every question returns its input with the layer off.
#[derive(Clone, Debug, Default)]
pub(super) struct Diet {
    on: bool,
    /// By person id.
    plates: Vec<Plate>,
    /// Animal food from the herds still to be eaten, and how much of it a day.
    table: [u32; MAX_TOWNS],
    daily: [u32; MAX_TOWNS],
    today: [u32; MAX_TOWNS],
    /// Average fare of the town at the last month's end.
    town: [i32; MAX_TOWNS],
    poor: [bool; MAX_TOWNS],
    event: [Option<usize>; MAX_TOWNS],
}

impl Diet {
    pub(super) fn turn_on(&mut self) {
        self.on = true;
    }

    fn plate(&self, id: usize) -> Option<&Plate> {
        self.on.then(|| self.plates.get(id)).flatten()
    }

    fn fare(&self, id: usize) -> i32 {
        self.plate(id).map_or(0, Plate::fare)
    }

    /// A new day: what the table offers.
    pub(super) fn morning(&mut self, people: usize) {
        if self.on {
            self.plates.resize(people, Plate::new());
            self.today = std::array::from_fn(|town| self.daily[town].min(self.table[town]));
        }
    }

    /// Someone ate fish.
    pub(super) fn ate_fish(&mut self, id: usize, need: u32) {
        if self.on {
            self.plates[id].eaten += need;
            self.plates[id].animal += need;
        }
    }

    /// Someone ate from the granary; `coins` is what their household holds if it bought the meal.
    pub(super) fn ate_bread(&mut self, id: usize, town: usize, need: u32, coins: Option<u64>) {
        if !self.on {
            return;
        }
        let rule = rules();
        self.plates[id].eaten += need;
        if coins.is_some_and(|coins| coins >= rule.table_coins) {
            let side = (need * rule.side_permille)
                .div_ceil(1_000)
                .min(self.today[town]);
            self.today[town] -= side;
            self.table[town] -= side;
            self.plates[id].animal += side;
        }
    }

    pub(super) fn sickness(&self, id: usize, chance: u32) -> u32 {
        moved(chance, -self.fare(id), rules().sickness_permille)
    }

    pub(super) fn child_death(&self, id: usize, risk: u32) -> u32 {
        moved(risk, -self.fare(id), rules().child_death_permille)
    }

    pub(super) fn old_age(&self, id: usize, risk: u32) -> u32 {
        moved(risk, -self.fare(id), rules().old_age_permille)
    }

    pub(super) fn births(&self, id: usize, chance: u32) -> u32 {
        moved(chance, self.fare(id), rules().births_permille)
    }

    /// A grown person's share of the wages, by the body their childhood gave them; `age` in years.
    /// Like rank, it never moves the pool or the harvest: when it did, a town without fish worked
    /// less, reaped less and starved.
    pub(super) fn strength(&self, id: usize, age: u32, share: u32) -> u32 {
        match self.plate(id) {
            Some(plate) if age * 12 >= rules().grown_months => {
                moved(share, plate.body(), rules().strength_permille)
            }
            _ => share,
        }
    }
}

impl Campaign {
    pub fn diet_enabled(&self) -> bool {
        self.diet.on
    }

    /// Share of a person's food that is animal food over about a year, in permille.
    pub fn animal_share(&self, id: usize) -> Option<u32> {
        self.diet.plate(id).map(|plate| plate.share / 1_000)
    }

    /// A person's fare, from -1000 (bread alone) to 1000 (plenty of fish, milk and meat).
    pub fn fare(&self, id: usize) -> Option<i32> {
        self.diet.plate(id).map(Plate::fare)
    }

    /// A town's average fare at the last month's end.
    pub fn town_fare(&self, town: usize) -> Option<i32> {
        self.diet.on.then(|| self.diet.town[town])
    }

    /// The height of someone who grew up on the island, in millimetres, once grown.
    pub fn grown_height(&self, world: &World, id: usize) -> Option<u32> {
        let (rule, person) = (rules(), world.people.get(id)?);
        let plate = self.diet.plate(id)?;
        // Only those raised here from the start: a founder's childhood was elsewhere.
        let grown = plate.months + 1 >= rule.grown_months as i32;
        grown.then(|| {
            (rule.base_height_mm[usize::from(person.female)]
                + plate.body() * rule.height_mm / 1_000) as u32
        })
    }

    /// The herds' food reaches the town's table, with what the town knows about raising and
    /// keeping it.
    pub(super) fn lay_table(&mut self, town: usize, food: u32) {
        if !self.diet.on || food == 0 {
            return;
        }
        let more: u32 = self
            .techniques(town)
            .iter()
            .filter_map(|&id| rules().techniques.get(id))
            .sum();
        // Where there is little sea, people live from more animals.
        let rule = rules();
        let grounds = self.terrain.towns.get(town).map_or(0, |s| s.yields.fish);
        let missing = rule.coast_grounds.saturating_sub(grounds);
        let inland = rule.inland_permille * missing / rule.coast_grounds;
        let food = u64::from(food * rule.herd_table) * u64::from(1_000 + inland) / 1_000;
        self.diet.table[town] += (food * u64::from(1_000 + more) / 1_000) as u32;
    }

    /// Month's end: the month's plates join the year's, children grow, and towns notice.
    pub(super) fn monthly_diet(&mut self, world: &World) {
        if !self.diet.on {
            return;
        }
        let rule = rules();
        self.diet.plates.resize(world.people.len(), Plate::new());
        let (mut sum, mut people) = ([0i64; MAX_TOWNS], [0i64; MAX_TOWNS]);
        for &id in &world.living {
            let person = &world.people[id];
            let age = (self.day / DAYS_PER_MONTH) as i32 - person.born;
            let mother = person.parents.map(|[mother, _]| mother).filter(|&mother| {
                age < rule.wean_months as i32 && world.people[mother].died.is_none()
            });
            // A mother's id is lower than her child's, so her own month is already counted.
            let share = mother.map(|mother| self.diet.plates[mother].share);
            let plate = &mut self.diet.plates[id];
            if let Some(share) = share {
                plate.share = share;
            } else if let Some(month) = (plate.animal * 1_000_000).checked_div(plate.eaten) {
                let memory = rule.memory_months;
                plate.share = (plate.share * (memory - 1) + month) / memory;
            }
            (plate.eaten, plate.animal) = (0, 0);
            // Founders who came as children grow the rest of the way here.
            if age < rule.grown_months as i32 {
                let hungry = self.lives[id].hunger >= 40;
                plate.growth += plate.fare() - i32::from(hungry) * rule.hunger_growth_loss;
                plate.months += 1;
            }
            sum[person.town] += i64::from(plate.fare());
            people[person.town] += 1;
        }
        for town in 0..self.town_count {
            self.diet.daily[town] = self.diet.table[town].div_ceil(DAYS_PER_MONTH);
            if people[town] == 0 {
                continue;
            }
            let fare = (sum[town] / people[town]) as i32;
            self.diet.town[town] = fare;
            self.town_fare_news(town, fare);
        }
    }

    fn town_fare_news(&mut self, town: usize, fare: i32) {
        let rule = rules();
        let name = TOWN_NAMES[town];
        let (poor, cause, text) = if !self.diet.poor[town] && fare < rule.tell_poor {
            // A closed season is the reason the town knows, when there is one.
            let closed =
                self.fish_event[town].filter(|_| self.fish_state(town) == StockState::Spent);
            (
                true,
                closed.or(self.diet.event[town]),
                format!("En {name} casi no se ve pescado, leche ni carne: la gente vive de pan."),
            )
        } else if self.diet.poor[town] && fare > rule.tell_good {
            (
                false,
                self.diet.event[town],
                format!("Vuelven el pescado, la leche y los huevos a las mesas de {name}."),
            )
        } else {
            return;
        };
        self.diet.poor[town] = poor;
        self.diet.event[town] = Some(self.event_add(EventKind::Diet, Some(town), &[], cause, text));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fare_runs_from_bread_alone_to_plenty() {
        assert_eq!(level(0), -1_000);
        assert_eq!(level(20), -1_000);
        assert_eq!(level(90), 0);
        assert_eq!(level(160), 1_000);
        assert_eq!(level(1_000), 1_000);
    }

    #[test]
    fn odds_move_by_their_swing_at_the_ends_and_not_in_the_middle() {
        assert_eq!(moved(1_000, 0, 250), 1_000);
        assert_eq!(moved(1_000, 1_000, 250), 1_250);
        assert_eq!(moved(1_000, -1_000, 250), 750);
    }

    #[test]
    fn with_the_layer_off_every_question_returns_its_input() {
        let mut diet = Diet::default();
        diet.morning(3);
        diet.ate_fish(2, 8);
        diet.ate_bread(2, 0, 8, Some(9_000));
        assert!(diet.plates.is_empty() && diet.table[0] == 0);
        assert_eq!(diet.sickness(2, 77), 77);
        assert_eq!(diet.births(2, 77), 77);
        assert_eq!(diet.strength(2, 400, 77), 77);
    }
}
