//! What homes and towns make, and when they learn to (`data/world/goods_rules.json`).
//!
//! An island starts with nobody selling anything. A town climbs from the home to the good hand and to
//! the workshops as it holds what each step takes to know, and comes down when it forgets. Knowing is
//! only permission: ovens, bakers and workshops still have to be made by somebody. No dice.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[cfg(test)]
mod tests;

/// How far a town has come in making things for others. Stable order.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum GoodsStep {
    /// Every family makes what it needs.
    #[default]
    Home,
    /// A neighbour who does it better does it for others.
    GoodHand,
    /// The town can keep its own oven, mill and brewery.
    Workshops,
}

impl GoodsStep {
    const ALL: [Self; 3] = [Self::Home, Self::GoodHand, Self::Workshops];
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Step {
    /// For whoever reads the data; the order of the list is what counts.
    #[serde(default)]
    id: String,
    needs: Vec<String>,
    rises: String,
    falls: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    rise_months: u32,
    steps: Vec<Step>,
}

fn parse(text: &str) -> Result<Rules, String> {
    let rules: Rules = serde_json::from_str(text).map_err(|error| error.to_string())?;
    let _ = &rules.note;
    if rules.steps.len() != GoodsStep::ALL.len() || !rules.steps[0].needs.is_empty() {
        return Err("three steps, and the home needs nothing".into());
    }
    let known = discoveries::technique_ids();
    for step in &rules.steps {
        for id in &step.needs {
            if !known.contains(&id.as_str()) {
                return Err(format!("step {}: unknown technique {id}", step.id));
            }
        }
    }
    Ok(rules)
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        parse(include_str!("../../../../data/world/goods_rules.json")).expect("Strata goods data")
    })
}

/// The highest step whose needs, and those of every step before it, are all held.
fn allowed(held: &[&str]) -> GoodsStep {
    let steps = GoodsStep::ALL.into_iter().zip(&rules().steps);
    steps
        .take_while(|(_, step)| step.needs.iter().all(|id| held.contains(&id.as_str())))
        .last()
        .map_or(GoodsStep::Home, |(step, _)| step)
}

/// Where a town stands.
#[derive(Debug, Clone, Copy, Default)]
struct Place {
    /// It has been looked at once: before that, it simply starts at what it knows.
    seen: bool,
    step: GoodsStep,
    /// Months in a row it has known enough for the next step.
    ready: u32,
}

/// The layer's state.
#[derive(Debug, Clone, Default)]
pub(super) struct Goods {
    pub on: bool,
    places: [Place; MAX_TOWNS],
}

impl Campaign {
    pub fn goods_enabled(&self) -> bool {
        self.goods.on
    }

    /// How far a town has come in making things for others.
    pub fn goods_step(&self, town: usize) -> GoodsStep {
        self.goods.places[town].step
    }

    /// Days the grain in store would feed the whole town.
    pub fn grain_days(&self, world: &World, town: usize) -> u32 {
        let day = world.towns[town].population * intervention::GRAIN_PER_DAY;
        self.markets[town].grain.checked_div(day).unwrap_or(0)
    }

    /// The month's look at what each town can make.
    pub(super) fn monthly_goods(&mut self, world: &mut World) {
        if !self.goods.on {
            return;
        }
        for town in 0..self.town_count {
            if world.towns[town].population > 0 {
                self.settle_step(world, town);
            }
        }
    }

    fn settle_step(&mut self, world: &mut World, town: usize) {
        let allowed = allowed(&self.techniques(town));
        let place = &mut self.goods.places[town];
        if !place.seen {
            *place = Place {
                seen: true,
                step: allowed,
                ready: 0,
            };
            return;
        }
        let before = place.step;
        if allowed < before {
            place.step = allowed;
            place.ready = 0;
        } else if allowed > before {
            place.ready += 1;
            if place.ready < rules().rise_months {
                return;
            }
            place.step = GoodsStep::ALL[before as usize + 1];
            place.ready = 0;
        } else {
            place.ready = 0;
            return;
        }
        let now = place.step;
        let line = &rules().steps[now as usize];
        let line = if now > before {
            &line.rises
        } else {
            &line.falls
        };
        let text = line.replace("{town}", TOWN_NAMES[town]);
        let cause = self
            .events
            .iter()
            .rev()
            .find(|e| e.kind == EventKind::Discovery && e.town == Some(town))
            .map(|e| e.id);
        self.event_add(EventKind::Goods, Some(town), &[], cause, text.clone());
        world.log(text);
    }
}
