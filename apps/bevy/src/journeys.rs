//! The families on the road. The simulation moves a household that leaves a town in crisis (or
//! that the player helps out of a drought) from one town to another the day it decides, and says
//! so in the chronicle (`EventKind::Relocation`): from that day its people live where they went.
//! What is shown is their way there: the same people, with what they could load, walking the
//! road between the two towns for as many days as it is long. While they are on it they are not
//! drawn in the town they go to.
use std::collections::BTreeSet;

use bevy::prelude::*;
use strata_sim::campaign::{Campaign, Event, EventKind};
use strata_sim::demo_world::{World, TOWN_NAMES};
use strata_sim::terrain::Terrain;

use crate::dressing::troupe::{Form, Pose, Stage, Stand, Troupe};
use crate::dressing::Coat;
use crate::kit::{forms, motion, stages};
use crate::look::ToonMaterial;
use crate::march::Way;
use crate::palette::Palette;
use crate::people::{Act, Errand, Kit, Plan};
use crate::roads::{Paths, Roads};
use crate::scenery::Point;
use crate::sim::{Sim, SimClock};
use crate::Shown;

/// How far a loaded family gets in a day, and the least and the most days it is on the road.
const DAILY: f32 = 0.4;
const DAYS: (f32, f32) = (8.0, 40.0);
/// It sets out from the edge of one plaza and is home at the edge of the other.
const PLAZA: f32 = 0.42;
/// How far behind whoever pulls it the cart is, then the first of the family, then each pair.
const CART: f32 = 0.125;
const REST: f32 = 0.235;
const PAIR: f32 = 0.075;
/// Between two families that leave the same day.
const APART: f32 = 0.75;

/// Where a household went from and to, as its event tells it.
fn route(event: &Event) -> Option<(usize, usize)> {
    if event.kind != EventKind::Relocation {
        return None;
    }
    let to = event.town?;
    let told = [" emigra de ", " se trasladó de "]
        .iter()
        .find_map(|verb| event.text.split_once(verb))?
        .1;
    let from = TOWN_NAMES.iter().position(|name| {
        told.strip_prefix(name)
            .is_some_and(|rest| rest.starts_with(" a "))
    })?;
    (from != to).then_some((from, to))
}

/// A family on the road.
#[derive(Clone, Debug)]
pub struct Party {
    /// Its event in the chronicle.
    event: usize,
    pub to: usize,
    /// Who goes, whoever pulls the cart first.
    pub people: Vec<(usize, Kit)>,
    way: Way,
    left: f32,
    lasts: f32,
    /// How far behind the first family of that day it goes.
    after: f32,
    look: u8,
}

impl Party {
    /// The place `behind` whoever leads and `aside` of the middle of the road, and which way
    /// they face there; nothing before they set out or once they are in.
    fn place(&self, now: f32, behind: f32, aside: f32) -> Option<(Point, f32)> {
        let (first, last) = (PLAZA, self.way.length() - PLAZA);
        let gone = (now - self.left) / self.lasts;
        // The way is over when the last of them is in.
        let tail = REST + PAIR * (self.people.len() / 2) as f32;
        let far = first + (last - first + self.after + tail) * gone - self.after - behind;
        if !(first..=last).contains(&far) {
            return None;
        }
        let (at, yaw) = self.way.at(far);
        let (s, c) = yaw.sin_cos();
        Some(([at[0] + aside * c, at[1], at[2] + aside * s], yaw))
    }

    fn is_on_the_road(&self, now: f32) -> bool {
        (0.0..self.lasts).contains(&(now - self.left))
    }

    /// How much of the way is behind them, from 0 to 1.
    pub fn progress(&self, now: f32) -> f32 {
        ((now - self.left) / self.lasts).clamp(0.0, 1.0)
    }

    pub fn cart(&self, roads: &Roads, terrain: &Terrain, now: f32) -> Option<(Point, f32)> {
        let (at, yaw) = self.place(now, CART, 0.0)?;
        Some((roads.stand(terrain, at), yaw))
    }

    /// Everyone of the family where they are at this moment.
    fn walkers<'a>(
        &'a self,
        roads: &'a Roads,
        terrain: &'a Terrain,
        now: f32,
    ) -> impl Iterator<Item = Plan> + 'a {
        self.people
            .iter()
            .enumerate()
            .filter_map(move |(n, &(id, kit))| {
                let (behind, aside) = match n.checked_sub(1) {
                    None => (0.0, 0.0),
                    Some(n) => {
                        let side = if n % 2 == 0 { -0.034 } else { 0.034 };
                        (REST + PAIR * (n / 2) as f32 + 0.02 * (n % 2) as f32, side)
                    }
                };
                let (at, yaw) = self.place(now, behind, aside)?;
                Some(Plan {
                    id,
                    town: self.to,
                    kit,
                    errand: Errand::Walks {
                        at: roads.stand(terrain, at),
                        heading: [-yaw.sin(), 0.0, yaw.cos()],
                    },
                    act: Act::Plain,
                })
            })
    }
}

/// The families that left lately and are still on the road, the last to leave first. `known`
/// are those already found, so that nobody's way is looked for twice.
fn parties(world: &World, shown: &Shown, roads: &Roads, known: &mut Vec<Party>) -> Vec<Party> {
    let Some(campaign) = world.campaign() else {
        return Vec::new();
    };
    let (terrain, today) = (campaign.terrain(), campaign.day());
    let mut out: Vec<Party> = Vec::new();
    // How many have left by each road each day.
    let mut leaving: Vec<(u32, usize, usize)> = Vec::new();
    for event in recent(campaign) {
        let Some((from, to)) = route(event) else {
            continue;
        };
        let before = leaving
            .iter()
            .filter(|&&l| l == (event.day, from, to))
            .count();
        leaving.push((event.day, from, to));
        if let Some(n) = known.iter().position(|party| party.event == event.id) {
            out.push(known.swap_remove(n));
            continue;
        }
        let Some(way) = roads.between(terrain, from, to) else {
            continue;
        };
        if way.length() < 2.0 * PLAZA + REST {
            continue;
        }
        let mut people: Vec<(usize, Kit)> = event
            .actors
            .iter()
            .filter(|&&id| world.person(id).died.is_none())
            .map(|&id| (id, Kit::of(world, id)))
            .collect();
        if people.is_empty() {
            continue;
        }
        // The strongest pulls: the eldest of those between sixteen and sixty.
        people.sort_by_key(|&(id, kit)| {
            let able = (16..=60).contains(&kit.age);
            (!able, std::cmp::Reverse(kit.age), id)
        });
        out.push(Party {
            event: event.id,
            to,
            people,
            lasts: (way.length() / DAILY).clamp(DAYS.0, DAYS.1),
            way,
            left: event.day as f32,
            after: before as f32 * APART,
            look: shown.houses.land[from],
        });
    }
    out.retain(|party| party.is_on_the_road(today as f32));
    out
}

fn recent(campaign: &Campaign) -> impl Iterator<Item = &Event> {
    let today = campaign.day();
    campaign
        .events()
        .rev()
        .take_while(move |event| event.day + DAYS.1 as u32 >= today)
        .filter(|event| event.kind == EventKind::Relocation)
}

/// Where a family is half way on its road today, if one is.
pub fn on_the_road(world: &World) -> Option<Point> {
    let campaign = world.campaign()?;
    recent(campaign).next()?;
    let shown = Shown::of(world);
    let terrain = campaign.terrain();
    let roads = Roads::of(terrain, &shown.climate);
    let now = campaign.day() as f32;
    parties(world, &shown, &roads, &mut Vec::new())
        .iter()
        .filter(|party| (0.4..0.6).contains(&party.progress(now)))
        .find_map(|party| party.cart(&roads, terrain, now))
        .map(|(at, _)| at)
}

/// The families on the road today.
#[derive(Resource, Default)]
pub struct Journeys {
    read: Option<(u32, u32)>,
    parties: Vec<Party>,
    away: BTreeSet<usize>,
    roads: std::sync::Arc<Roads>,
}

impl Journeys {
    /// Whether this person is on the road, and so not to be seen in their town.
    pub fn is_away(&self, id: usize) -> bool {
        self.away.contains(&id)
    }

    /// Everyone on the road where they are now, `now` in days.
    pub fn walkers<'a>(
        &'a self,
        terrain: &'a Terrain,
        now: f32,
    ) -> impl Iterator<Item = Plan> + 'a {
        let roads = &*self.roads;
        self.parties
            .iter()
            .flat_map(move |party| party.walkers(roads, terrain, now))
    }
}

/// The moment of the island in days, with the hours gone since its last day.
pub fn moment(day: u32, clock: Option<&SimClock>) -> f32 {
    day as f32
        + clock.map_or(0.0, |clock| {
            if clock.living() {
                // A day lived by the hour: the hour says how far into it the island is.
                (clock.hour / 24.0).clamp(0.0, 1.0)
            } else {
                clock.remainder.clamp(0.0, 1.0)
            }
        })
}

/// Reads the chronicle once a day for who has left.
pub fn follow(
    sim: Res<Sim>,
    shown: Option<Res<Shown>>,
    mut paths: ResMut<Paths>,
    mut journeys: ResMut<Journeys>,
) {
    let world = sim.world();
    let (Some(campaign), Some(shown)) = (world.campaign(), shown) else {
        return;
    };
    let read = (sim.generation(), campaign.day());
    // Another island is read a frame before its roads are known.
    if journeys.read == Some(read) && !shown.is_changed() {
        return;
    }
    if journeys.read.is_some_and(|(game, _)| game != read.0) {
        journeys.parties.clear();
    }
    journeys.read = Some(read);
    if journeys.parties.is_empty() && recent(campaign).next().is_none() {
        journeys.away.clear();
        return;
    }
    let roads = paths.of(read.0, campaign.terrain(), &shown.climate);
    let mut known = std::mem::take(&mut journeys.parties);
    journeys.parties = parties(world, &shown, &roads, &mut known);
    let people = journeys.parties.iter().flat_map(|party| &party.people);
    journeys.away = people.map(|&(id, _)| id).collect();
    journeys.roads = roads;
}

/// Marks what the families take with them.
#[derive(Component, Clone)]
pub struct Baggage;

fn show(
    mut stage: Stage,
    sim: Res<Sim>,
    clock: Option<Res<SimClock>>,
    journeys: Res<Journeys>,
    shown: Option<Res<Shown>>,
    mut troupe: Local<Troupe>,
    mut drawn: Local<Option<(u32, u32, u32)>>,
) {
    let (Some(campaign), Some(shown), true) =
        (sim.world().campaign(), shown, stage.paints.is_some())
    else {
        return;
    };
    troupe.work(&mut stage);
    let step = motion::step_at(stage.time.elapsed_secs());
    let moment_now = (sim.generation(), campaign.day(), step);
    if drawn.replace(moment_now) == Some(moment_now) {
        return;
    }
    let now = moment(campaign.day(), clock.as_deref());
    let stands: Vec<Stand> = journeys
        .parties
        .iter()
        .filter_map(|party| {
            let (at, yaw) = party.cart(&journeys.roads, campaign.terrain(), now)?;
            Some(Stand {
                form: Form {
                    model: forms::in_look("prop_moving_cart", party.look),
                    coat: Coat::Grown,
                    life: (stages::PARTS, 0),
                    moves: true,
                    centred: false,
                },
                at,
                // It goes towards its own +x.
                yaw: yaw + std::f32::consts::FRAC_PI_2,
                scale: 1.0,
                beat: party.event as u32 * 5,
            })
        })
        .collect();
    if stands.is_empty() && troupe.is_empty() {
        return;
    }
    let matte = |palette: &Palette| {
        let cool = palette.get("muted_blue").unwrap_or(palette.ink);
        ToonMaterial::new(Vec4::ONE, palette.ink, cool).without_snow()
    };
    troupe.dye(&mut stage, shown.climate.season, matte);
    troupe.set(&mut stage, stands);
    troupe.draw(&mut stage, &Baggage, |_, stand: &Stand| Pose {
        step: (step + stand.beat) % motion::STEPS,
        at: stand.at,
        yaw: stand.yaw,
    });
}

pub struct JourneysPlugin;

impl Plugin for JourneysPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Journeys>()
            .init_resource::<Paths>()
            .add_systems(Update, (follow, show).chain());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::until::Until;

    #[test]
    fn a_family_that_leaves_walks_its_road_with_all_its_people() {
        let mut sim = Sim::new(42);
        let place = Until::Moving.seek(&mut sim).expect("some family moves");
        let place = place.to_array();
        let world = sim.world();
        let campaign = world.campaign().unwrap();
        let terrain = campaign.terrain();
        // Every move the chronicle tells of is understood.
        for event in campaign
            .events()
            .filter(|e| e.kind == EventKind::Relocation)
        {
            let (from, to) = route(event).unwrap_or_else(|| panic!("{}", event.text));
            assert_ne!(from, to);
            assert_eq!(event.town, Some(to));
            assert!(event.text.contains(TOWN_NAMES[from]) && event.text.contains(TOWN_NAMES[to]));
        }
        let shown = Shown::of(world);
        let roads = Roads::of(terrain, &shown.climate);
        let found = parties(world, &shown, &roads, &mut Vec::new());
        let now = campaign.day() as f32;
        let party = found
            .iter()
            .find(|party| party.cart(&roads, terrain, now).map(|c| c.0) == Some(place))
            .unwrap();
        // All of them that live are there, on the road and not in the sea or in each other.
        let walkers: Vec<Plan> = party.walkers(&roads, terrain, now).collect();
        assert_eq!(walkers.len(), party.people.len());
        for (n, walker) in walkers.iter().enumerate() {
            let at = walker.at(0.0).at;
            assert!(ground_of(terrain, at) > 0.0);
            assert!((at[0] - place[0]).hypot(at[2] - place[2]) < 1.0);
            for other in &walkers[n + 1..] {
                let b = other.at(0.0).at;
                assert!(
                    (at[0] - b[0]).hypot(at[2] - b[2]) > 0.03,
                    "they walk in one another"
                );
            }
            assert_eq!(world.person(walker.id).town, party.to);
        }
        // They never leap, and at the end of it they are home.
        let mut last = party.cart(&roads, terrain, now).unwrap().0;
        for hour in 1..24 * DAYS.1 as u32 {
            let Some((at, _)) = party.cart(&roads, terrain, now + hour as f32 / 24.0) else {
                break;
            };
            assert!((at[0] - last[0]).hypot(at[2] - last[2]) < 0.15);
            last = at;
        }
        let after = party.left + party.lasts + 0.1;
        assert!(!party.is_on_the_road(after));
        assert_eq!(party.walkers(&roads, terrain, after).count(), 0);
        let hall = crate::scenery::tile_point(terrain, terrain.towns[party.to].tile);
        assert!((last[0] - hall[0]).hypot(last[2] - hall[2]) < 1.0);
    }

    fn ground_of(terrain: &Terrain, at: Point) -> f32 {
        crate::ground::level(terrain, at[0], at[2])
    }
}
