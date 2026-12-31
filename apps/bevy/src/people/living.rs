//! The living day on the map: where each place of a planned day stands, how long the walk
//! between two takes, who of a town is shown so that a chain of errands is seen whole, and where
//! a resident is at a minute of their day (`strata_sim::routine`).
//!
//! Nothing here decides what anybody does: the plan does, from the game. This file only turns a
//! stop into a point, a pose and a walk. It never writes to the world.
use std::collections::{BTreeMap, BTreeSet};

use strata_sim::demo_world::World;
use strata_sim::routine::{self, Doing, Ground, Now, Place, Stop, TownDay};
use strata_sim::terrain::Terrain;

use super::{angle_of, around, Act, Errand, Kit, Places, Pose, BENCH, PACE, PLAZA, STALL, WELL};
use crate::relief::scatter;
use crate::scenery::{Houses, Point};
use crate::seasons::Climate;

/// How many times the common pace people cover ground at when their day is lived by the hour.
/// A day seen in three minutes bears a quicker step than a loop watched for as long as one
/// likes: at 1 a tile was an hour and a half of the game's day and a third of everybody's
/// waking day went in walking. The user asked for it faster, "so we can see what they do", and
/// faster still for whoever is in a rush (PROGRESS, 2026-12-30).
pub const STRIDE: f32 = 2.0;
/// How much faster than that somebody late for where they are going covers ground: at a run.
/// The planner allows a late walk two thirds of its time (`hurry` in `routines.json`).
pub const RUSH: f32 = 1.5;
/// Game minutes it takes to walk one map unit: a day is `DAY_SECONDS` long at the living speed.
pub const MINUTES_PER_UNIT: f32 = 1_440.0 / crate::sky::DAY_SECONDS / (PACE * STRIDE);
/// A building farther than this from the plaza is where things are stored, not where people
/// are served: the town's grain is handed out by the hall instead.
const SERVED_WITHIN: f32 = 1.0;
/// How far from where a walk to the graves is measured the farthest of a gathering stands: the
/// step from that point to the graves and the widest of the ring round them.
const GRAVE_RING: f32 = 0.1 + 0.09 + 0.035 * 4.0;
/// The row out to where the boats fish, in game minutes: nobody is seen on the water.
const ROW_OUT: u16 = 20;
/// How far apart the stalls of a town stand round the plaza, in radians.
const STALL_STEP: f32 = 0.27;

fn flat(a: Point, b: Point) -> f32 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

fn toward(from: Point, to: Point, by: f32) -> Point {
    let far = flat(from, to).max(1e-4);
    [
        from[0] + (to[0] - from[0]) / far * by,
        from[1],
        from[2] + (to[2] - from[2]) / far * by,
    ]
}

/// Where the nth stall of a town stands on the edge of its plaza, and where its keeper stands.
/// Whoever draws the stalls sets them down here.
pub fn stall_spot(hall: Point, nth: usize) -> (Point, Point) {
    let angle = STALL + STALL_STEP * nth as f32;
    let edge = crate::dressing::PLAZA_EDGE;
    (around(hall, edge, angle), around(hall, edge + 0.07, angle))
}

/// Where a town buries its dead: just outside the built ground, on the side away from the sea
/// of houses. Whoever draws the graves sets them down here.
pub fn graveyard_spot(hall: Point, chapel: Option<Point>) -> Point {
    match chapel {
        // Behind the chapel, as seen from the plaza.
        Some(chapel) => toward(chapel, hall, -0.32),
        None => around(hall, 0.95, 4.6),
    }
}

/// Where the places of one town stand, for the day its plan was made.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spots {
    pub hall: Point,
    /// The door of each household that lives here.
    doors: BTreeMap<usize, Point>,
    /// The wells of the town's hamlets, in their order.
    hamlets: Vec<Point>,
    /// The drawn fields nearest the hall, nearest first, and the one each holding is worked at:
    /// the nearest to the homes of those who work it.
    fields: Vec<Point>,
    worked: BTreeMap<usize, Point>,
    country: super::Country,
    /// Buildings that stand in the town: where people stand at them, and what they face.
    built: BTreeMap<&'static str, (Point, Point)>,
    /// The dead still on their biers, in the order the plaza shows them.
    biers: Vec<usize>,
    /// The stallholders of the day, in order: the nth has the nth stall.
    pub stalls: Vec<usize>,
    /// Houses going up, by their number in the scene: where a builder stands.
    sites: BTreeMap<usize, Point>,
    /// Which town this is, and where the way to each of the others leaves it.
    town: usize,
    roads: BTreeMap<usize, Point>,
}

/// The models `yard` sets down for the places a day can name.
const BUILDINGS: [(&str, &str); 9] = [
    ("granary", "building_granary"),
    ("school", "building_school"),
    ("chapel", "building_chapel"),
    ("smithy", "building_workshop"),
    ("mill", "building_mill"),
    ("bakery", "building_bakery"),
    ("brewery", "building_brewery"),
    ("bank", "works_bank"),
    ("library", "building_library"),
];

impl Spots {
    pub fn of(
        world: &World,
        places: &Places,
        (terrain, climate, houses): (&Terrain, &Climate, &Houses),
        yards: &crate::yard::Yards,
        town: usize,
    ) -> Option<Self> {
        let campaign = world.campaign()?;
        let hall = places.hall[town]?;
        let doors = &places.doors[town];
        // The doors of each hamlet, grouped by its well, in the order the hamlets were founded.
        let mut hamlets: Vec<(Point, Vec<Point>)> = Vec::new();
        for &(door, well) in &places.outlying[town] {
            match hamlets.iter_mut().find(|(at, _)| *at == well) {
                Some((_, doors)) => doors.push(door),
                None => hamlets.push((well, vec![door])),
            }
        }
        let mut homes = BTreeMap::new();
        for id in world.residents(town) {
            let Some(home) = campaign.life(id).map(|life| life.household) else {
                continue;
            };
            homes.entry(home).or_insert_with(|| {
                let outlying = usize::from(routine::hamlet_of(world, home))
                    .checked_sub(1)
                    .and_then(|hamlet| hamlets.get(hamlet))
                    .filter(|(_, doors)| !doors.is_empty());
                match outlying {
                    Some((_, doors)) => doors[home % doors.len()],
                    None if doors.is_empty() => around(hall, 0.35, angle_of(home)),
                    None => doors[home % doors.len()],
                }
            });
        }
        let mut fields = places.fields[town].clone();
        fields.sort_by(|a, b| flat(*a, hall).total_cmp(&flat(*b, hall)));
        // Which drawn field stands for a holding is the view's to say: the one nearest the
        // first of its workers' doors, so that those who share a holding share a field and
        // nobody walks half a day to a furrow.
        let mut worked = BTreeMap::new();
        for id in world.residents(town) {
            let (Some(field), Some(life)) = (campaign.field_of(id), campaign.life(id)) else {
                continue;
            };
            let Some(&door) = homes.get(&life.household) else {
                continue;
            };
            worked.entry(field).or_insert_with(|| {
                let nearest = fields
                    .iter()
                    .copied()
                    .min_by(|a, b| flat(*a, door).total_cmp(&flat(*b, door)));
                nearest.unwrap_or(hall)
            });
        }
        // For whoever works no holding of their own: the nearer half of the fields, three at least.
        fields.truncate((fields.len() / 2).max(3));
        let mut built = BTreeMap::new();
        for (key, model) in BUILDINGS {
            if let Some((at, _)) = crate::yard::stand(terrain, climate, houses, yards, town, model)
            {
                if key == "granary" && flat(at, hall) > SERVED_WITHIN {
                    continue;
                }
                built.insert(key, (toward(at, hall, 0.2), at));
            }
        }
        if let Some(forge) = places.forge[town] {
            built.insert("smithy", forge);
        }
        let biers = campaign
            .unburied(town)
            .take(crate::dressing::MAX_BIERS)
            .map(|casualty| casualty.person)
            .collect();
        // A house going up stands on a lot like any other: the builders are at its door.
        let mut sites = BTreeMap::new();
        if !doors.is_empty() {
            let dwellings = campaign.dwellings(town);
            for (at, _) in dwellings.iter().enumerate() {
                sites.insert(
                    at,
                    doors[at * doors.len() / dwellings.len().max(1) % doors.len()],
                );
            }
        }
        // Out of town towards another: past the plaza's edge, on the line to its hall.
        let out = crate::dressing::PLAZA_EDGE + 0.5;
        let others = places.hall.iter().enumerate();
        let roads = others
            .filter(|&(other, _)| other != town)
            .filter_map(|(other, at)| Some((other, toward(hall, (*at)?, out))))
            .collect();
        Some(Self {
            hall,
            town,
            roads,
            doors: homes,
            hamlets: hamlets.into_iter().map(|(well, _)| well).collect(),
            fields,
            worked,
            country: places.country[town],
            built,
            biers,
            stalls: routine::stalls(world, town),
            sites,
        })
    }

    fn building(&self, key: &str) -> Option<(Point, Point)> {
        self.built.get(key).copied()
    }

    /// Where a place is: a point to stand at and what is faced from it. None for somewhere
    /// nobody is seen (out at sea, on the road, in another town).
    pub fn at(&self, place: Place) -> Option<(Point, Point)> {
        let hall = self.hall;
        let edge = crate::dressing::PLAZA_EDGE;
        let by_hall = |angle: f32| (around(hall, PLAZA + 0.02, angle), hall);
        let land = |spot: Option<(Point, Point)>, angle: f32| {
            spot.unwrap_or((
                around(hall, edge + 0.25, angle),
                around(hall, edge + 0.5, angle),
            ))
        };
        Some(match place {
            Place::Home(home) => {
                let door = self.doors.get(&home).copied()?;
                (door, hall)
            }
            Place::Field(field) => {
                let at = match (self.worked.get(&field), self.fields.len()) {
                    (Some(&at), _) => at,
                    (None, 0) => around(hall, edge + 0.3, 1.0),
                    (None, count) => self.fields[field % count],
                };
                (at, toward(at, hall, -0.2))
            }
            Place::Shore => land(self.country.shore, 0.0),
            Place::Dock => {
                // A few steps along the shore from where the nets are mended.
                let (at, sea) = land(self.country.shore, 0.0);
                let along = [-(sea[2] - at[2]), 0.0, sea[0] - at[0]];
                let long = along[0].hypot(along[2]).max(1e-4);
                let step = |p: Point| {
                    [
                        p[0] + along[0] / long * 0.22,
                        p[1],
                        p[2] + along[2] / long * 0.22,
                    ]
                };
                (step(at), step(sea))
            }
            Place::Sea | Place::Road { .. } | Place::Away(_) => return None,
            Place::Woods => land(self.country.woods, 2.0),
            Place::Rock => land(self.country.rock, 3.0),
            Place::Pasture => land(self.country.grass, 4.0),
            Place::Hall => by_hall(1.9),
            Place::Plaza => (around(hall, PLAZA + 0.05, 5.0), hall),
            Place::Well => (around(hall, edge - 0.07, WELL), around(hall, edge, WELL)),
            Place::Bench => (around(hall, edge, BENCH), hall),
            Place::Stall(keeper) => {
                let nth = self.stalls.iter().position(|&k| k == keeper).unwrap_or(0);
                let (stall, _) = stall_spot(hall, nth);
                (toward(stall, hall, 0.09), stall)
            }
            Place::Granary => self.building("granary").unwrap_or(by_hall(3.2)),
            Place::Library => self
                .building("library")
                // Where the town found no room for its library: by the written stone of the plaza.
                .unwrap_or((around(hall, edge - 0.06, 1.5), around(hall, edge, 1.5))),
            Place::School => self.building("school").unwrap_or(by_hall(2.6)),
            Place::Chapel => self.building("chapel").unwrap_or(by_hall(4.4)),
            Place::Smithy => self.building("smithy").unwrap_or(by_hall(0.2)),
            Place::Mill => self.building("mill").unwrap_or(by_hall(0.9)),
            Place::Bakery => self.building("bakery").unwrap_or(by_hall(1.3)),
            Place::Brewery => self.building("brewery").unwrap_or(by_hall(5.7)),
            Place::Bank => self.building("bank").unwrap_or(by_hall(3.6)),
            Place::Works(site) => match site {
                1_000 => self.building("mill")?,
                1_001 => self.building("bakery")?,
                1_002 => self.building("brewery")?,
                site => (self.sites.get(&site).copied()?, hall),
            },
            Place::Bier(dead) => {
                let nth = self.biers.iter().position(|&d| d == dead).unwrap_or(0);
                let bier = crate::dressing::bier(hall, nth);
                (toward(bier, hall, 0.07), bier)
            }
            Place::Graveyard => {
                let at = graveyard_spot(hall, self.building("chapel").map(|(_, at)| at));
                (toward(at, hall, 0.1), at)
            }
            Place::Rounds => (around(hall, edge + 0.03, 0.0), hall),
            Place::Hamlet(hamlet) => {
                let well = self.hamlets.get(hamlet).copied()?;
                (around(well, 0.08, 1.0), well)
            }
            _ => return None,
        })
    }

    /// The point of a place for measuring walks: where it is, or the plaza when it is nowhere
    /// on this map.
    fn point(&self, place: Place) -> Point {
        let at = match place {
            Place::Sea => self.at(Place::Shore).map(|(at, _)| at),
            Place::Road { .. } => self.leaves(place),
            place => self.at(place).map(|(at, _)| at),
        };
        at.unwrap_or(self.hall)
    }

    /// Where whoever goes somewhere they are not seen is last seen: the shore for the sea, and
    /// for a road the way out of town towards its other end.
    fn leaves(&self, place: Place) -> Option<Point> {
        match place {
            Place::Sea => self.at(Place::Shore).map(|(at, _)| at),
            Place::Road { from, to } => {
                let other = if from == self.town { to } else { from };
                self.roads.get(&other).copied()
            }
            _ => None,
        }
    }
}

impl Ground for Spots {
    fn minutes(&self, from: Place, to: Place) -> u16 {
        if from == to {
            return 0;
        }
        let row = u16::from(from == Place::Sea) + u16::from(to == Place::Sea);
        let far = flat(self.point(from), self.point(to));
        // A gathering stands in a ring round the graves: the farthest of it is that much on.
        let ring = from == Place::Graveyard || to == Place::Graveyard;
        let far = if ring && far > 0.0 {
            far + GRAVE_RING
        } else {
            far
        };
        // A minute over, and two more for whoever stands a step aside from the spot itself.
        let walk = (far * MINUTES_PER_UNIT).ceil() as u16 + if far > 0.0 { 3 } else { 0 };
        walk + row * ROW_OUT
    }
}

/// Whom to show of a town, at most `limit`, so that what one does is seen with whom they do it:
/// whoever is followed and their home, the keepers, those shut in or waiting at a door, then
/// those who meet most people; each brings whoever their day names. The rest of the places go
/// to residents spread over the town, as before.
pub fn cast(day: &TownDay, followed: Option<usize>, home: &[usize], limit: usize) -> Vec<usize> {
    let mut chosen = BTreeSet::new();
    let mut order = Vec::new();
    let mut take = |id: usize, order: &mut Vec<usize>| {
        if day.of(id).is_some() && order.len() < limit && chosen.insert(id) {
            order.push(id);
        }
    };
    let company = |id: usize| -> Vec<usize> {
        let mut with: Vec<usize> = day
            .of(id)
            .into_iter()
            .flatten()
            .filter(|stop| !matches!(stop.because, routine::Because::With(_)))
            .filter_map(|stop| stop.with)
            .collect();
        for handover in &day.handovers {
            if handover.from == id {
                with.push(handover.to);
            } else if handover.to == id {
                with.push(handover.from);
            }
        }
        with.sort_unstable();
        with.dedup();
        with
    };
    if let Some(followed) = followed {
        take(followed, &mut order);
        for &kin in home {
            take(kin, &mut order);
        }
        for peer in company(followed) {
            take(peer, &mut order);
        }
    }
    // Every door that opens has its keeper at it.
    let keepers: BTreeSet<usize> = day.openings.iter().map(|open| open.keeper).collect();
    for &keeper in keepers.iter().take(limit / 2) {
        take(keeper, &mut order);
    }
    // Whoever came from another town for the day, with those they deal with here; and whoever
    // of this town is away on the road, to be seen leaving and coming back.
    for (visitor, _) in &day.visitors {
        take(*visitor, &mut order);
        for peer in company(*visitor) {
            take(peer, &mut order);
        }
    }
    for (id, stops) in &day.people {
        if stops
            .iter()
            .any(|stop| matches!(stop.place, Place::Road { .. }))
        {
            take(*id, &mut order);
        }
    }
    // Then whoever has most to do with others, each with one of those they deal with.
    let mut busy: Vec<(usize, usize)> = day
        .people
        .iter()
        .map(|(id, stops)| {
            let caught = stops
                .iter()
                .filter(|stop| matches!(stop.doing, Doing::Locked | Doing::Wait))
                .count();
            // (A child carried about all day meets nobody of their own.)
            let carried = |stop: &&Stop| matches!(stop.because, routine::Because::With(_));
            let met = stops
                .iter()
                .filter(|stop| stop.with.is_some() && !carried(stop))
                .count();
            let hands = day
                .handovers
                .iter()
                .filter(|h| h.from == *id || h.to == *id)
                .count();
            (caught * 20 + met * 4 + hands, *id)
        })
        .filter(|(score, _)| *score > 0)
        .collect();
    busy.sort_by_key(|&(score, id)| (std::cmp::Reverse(score), id));
    // Keep a third of the places for ordinary lives.
    let spread = limit / 3;
    for (_, id) in busy {
        if order.len() + spread >= limit {
            break;
        }
        take(id, &mut order);
        if let Some(&peer) = company(id).iter().find(|peer| !keepers.contains(peer)) {
            take(peer, &mut order);
        }
    }
    let rest: Vec<usize> = day.people.iter().map(|(id, _)| *id).collect();
    let left = limit.saturating_sub(order.len());
    for k in 0..left {
        take(rest[k * rest.len() / left.max(1)], &mut order);
    }
    order
}

/// A step aside for each person at a place, so that several there do not stand as one.
fn aside(id: usize, (at, facing): (Point, Point)) -> (Point, Point) {
    let (x, z) = (facing[0] - at[0], facing[2] - at[2]);
    let long = x.hypot(z).max(1e-3);
    let side = 0.045 * ((scatter(id * 7 + 1) % 5) as f32 - 2.0);
    let back = 0.03 * (scatter(id * 11 + 3) % 3) as f32;
    let shift = |p: Point| {
        [
            p[0] - z / long * side - x / long * back,
            p[1],
            p[2] + x / long * side - z / long * back,
        ]
    };
    (shift(at), shift(facing))
}

/// Where someone stands alone at a place: a step aside of their own, and what they face.
fn alone(spots: &Spots, place: Place, id: usize) -> Option<(Point, Point)> {
    let spot = spots.at(place)?;
    Some(match place {
        // Behind their own stall, facing the plaza.
        Place::Stall(keeper) if keeper == id => (toward(spot.1, spots.hall, -0.07), spots.hall),
        Place::Plaza | Place::Hamlet(_) => (
            around(spot.0, 0.05 + 0.03 * (id % 4) as f32, angle_of(id)),
            spots.hall,
        ),
        // A gathering stands round the graves, not in a heap.
        Place::Graveyard => {
            let ring = 0.09 + 0.035 * (id % 5) as f32;
            let at = around(spot.1, ring, angle_of(id));
            // On the far side of the graves from the chapel, whose walls are on the plaza's.
            let at = if flat(at, spots.hall) < flat(spot.1, spots.hall) {
                around(spot.1, ring, angle_of(id) + std::f32::consts::PI)
            } else {
                at
            };
            (at, spot.1)
        }
        _ => aside(id, spot),
    })
}

/// Where someone stands at a stop. Two who are together stand as a pair: the one with the lower
/// number stays where they were and the other comes up to them.
fn standing(spots: &Spots, stop: &Stop, id: usize) -> Option<(Point, Point)> {
    let together = matches!(
        stop.doing,
        Doing::Talk
            | Doing::Quarrel
            | Doing::Visit
            | Doing::Comfort
            | Doing::Court
            | Doing::Tell
            | Doing::Heal
            | Doing::Lend
            | Doing::Collect
            | Doing::Beg
            | Doing::Give
    );
    let Some(with) = stop.with.filter(|_| together) else {
        return alone(spots, stop.place, id);
    };
    let (host, _) = alone(spots, stop.place, id.min(with))?;
    // The one who comes up stands on the plaza's side of the other, two steps off.
    let guest = toward(host, spots.hall, 0.064);
    Some(if id < with {
        (host, guest)
    } else {
        (guest, host)
    })
}

/// How someone at a stop is drawn: standing, at their work, going round, or not at all (asleep
/// indoors, out at sea).
fn at_stop(
    spots: &Spots,
    stops: &[Stop],
    stop: &Stop,
    id: usize,
    kit: &Kit,
    minute: f32,
) -> Option<(Errand, Act)> {
    let (mut at, facing) = standing(spots, stop, id)?;
    if stop.place == Place::Rounds && !rounds(stop) {
        // A meal on the round is eaten where the round had got to.
        at = round(spots.hall, false, walked(stops, stop)).0;
    }
    let stay = |pose| Errand::Stay { at, pose, facing };
    let hall = spots.hall;
    Some(match stop.doing {
        Doing::Sleep | Doing::Wake | Doing::Travel => return None,
        // Out in the boat: nobody is drawn on the water.
        Doing::Fish | Doing::Sail if stop.place == Place::Sea => return None,
        // Out for food with whatever hands they have: not at their trade, nor with its tool.
        Doing::Forage | Doing::Offer => (stay(Pose::Idle), Act::Plain),
        Doing::Fish if matches!(stop.because, routine::Because::Fends { .. }) => {
            (stay(Pose::Idle), Act::Plain)
        }
        // Asking is not buying: no coin held out, nothing eaten.
        Doing::Beg if stop.with.is_some() => (stay(Pose::Social), Act::Converse),
        Doing::Beg => (stay(Pose::Idle), Act::Plain),
        Doing::Ail => (stay(Pose::Ill), Act::Plain),
        Doing::Eat => (stay(Pose::Eat), Act::Plain),
        Doing::Cook | Doing::Keep | Doing::Collect | Doing::Parley => {
            (stay(Pose::Idle), Act::Plain)
        }
        Doing::Wait => (stay(Pose::Idle), Act::Plain),
        // At the door, from the inside, calling to be let out.
        Doing::Locked => (
            Errand::Stay {
                at,
                pose: Pose::Argue,
                facing: hall,
            },
            Act::Plain,
        ),
        Doing::Fetch => (stay(Pose::Idle), Act::Fetch),
        Doing::Carry | Doing::Queue => {
            let act = stop.carrying.and_then(held).map_or(Act::Plain, Act::Bears);
            (stay(Pose::Carry), act)
        }
        Doing::Farm => {
            let a = angle_of(id);
            (
                Errand::Rows {
                    centre: at,
                    along: [a.sin() * 0.1, 0.0, -a.cos() * 0.1],
                },
                Act::Plain,
            )
        }
        Doing::Fish
        | Doing::Sail
        | Doing::Herd
        | Doing::Fell
        | Doing::Mine
        | Doing::Forge
        | Doing::Build
        | Doing::Mill
        | Doing::Bake
        | Doing::Brew
        | Doing::Heal
        | Doing::Nurse => (stay(Pose::Idle), Act::Craft),
        Doing::Sell | Doing::Lend | Doing::Dun | Doing::Give => (stay(Pose::Idle), Act::Sell),
        Doing::Buy => (stay(Pose::Eat), Act::Buy),
        Doing::Teach | Doing::Preach | Doing::Govern => (stay(Pose::Idle), Act::Preach),
        Doing::Learn | Doing::Read | Doing::Write | Doing::Judge => (stay(Pose::Idle), Act::Read),
        // The round and the drill are walked by the minute, from where they came on to it.
        Doing::Guard | Doing::Drill if rounds(stop) => {
            let on = walked(stops, stop) + (minute - f32::from(stop.from)).max(0.0);
            let (at, heading) = round(hall, stop.doing == Doing::Drill, on);
            (
                Errand::Goes {
                    at,
                    heading,
                    pose: Pose::Walk,
                },
                Act::Plain,
            )
        }
        // Standing guard at a door.
        Doing::Guard | Doing::Drill => (stay(Pose::Idle), Act::Craft),
        Doing::Pray => (stay(Pose::Idle), Act::Kneel),
        Doing::Play if kit.child => (
            Errand::Circle {
                centre: at,
                radius: 0.05 + 0.012 * (id % 3) as f32,
                pace: if id.is_multiple_of(2) { 2.0 } else { -2.0 },
            },
            Act::Run,
        ),
        Doing::Play => (stay(Pose::Social), Act::Converse),
        Doing::Talk | Doing::Visit | Doing::Comfort | Doing::Court | Doing::Tell => {
            (stay(Pose::Social), Act::Converse)
        }
        Doing::Quarrel => (stay(Pose::Argue), Act::Quarrel),
        // Their back to whoever they will not meet.
        Doing::Avoid => (
            Errand::Stay {
                at,
                pose: Pose::Idle,
                facing: toward(at, facing, -0.1),
            },
            Act::Plain,
        ),
        Doing::Rest => (stay(Pose::Idle), Act::Sit),
        Doing::Loaf if stop.place == Place::Bench => (stay(Pose::Idle), Act::Perch),
        Doing::Loaf => (stay(Pose::Idle), Act::Sit),
        Doing::Grieve | Doing::Bury | Doing::Remember => (stay(Pose::Grieve), Act::Plain),
        Doing::Recount => (stay(Pose::Idle), Act::Preach),
        Doing::Celebrate => (
            Errand::Circle {
                centre: at,
                radius: 0.06,
                pace: 0.7,
            },
            Act::Dance,
        ),
        Doing::Protest | Doing::Rise => (stay(Pose::Argue), Act::Plain),
        _ => (stay(Pose::Idle), Act::Plain),
    })
}

/// What `carried.rs` hangs beside whoever carries a good of the plan across the map: the same
/// table as the stage's. Water goes in the bucket of `Act::Fetch`, and what somebody found for
/// their table in a sack on their back.
fn held(good: routine::Good) -> Option<crate::kit::carry::Good> {
    match good {
        routine::Good::Water | routine::Good::Found => None,
        good => crate::seats::hour::in_hand(good),
    }
}

/// Whether a stop is walked round the plaza: the watch on its round, the militia at drill.
fn rounds(stop: &Stop) -> bool {
    matches!(stop.doing, Doing::Guard | Doing::Drill)
        && matches!(stop.place, Place::Rounds | Place::Plaza)
}

/// The minutes of the round already walked when a stop begins: those of the stops just before
/// it in the same place, so that a meal on the round is eaten where the round had got to.
fn walked(stops: &[Stop], stop: &Stop) -> f32 {
    let Some(at) = stops.iter().position(|other| std::ptr::eq(other, stop)) else {
        return 0.0;
    };
    let mut minutes = 0.0;
    for pair in stops[..=at].windows(2).rev() {
        if pair[0].place != pair[1].place || pair[0].until != pair[1].from {
            break;
        }
        if rounds(&pair[0]) {
            minutes += f32::from(pair[0].until - pair[0].from);
        }
    }
    minutes
}

/// Where the watch is on its round after so many minutes of it: about the plaza at a walk, from
/// the point of the round where they came on to it. The drill goes the other way, nearer the hall.
fn round(hall: Point, drill: bool, minutes: f32) -> (Point, Point) {
    let (radius, turn) = if drill {
        (PLAZA + 0.05, -1.0)
    } else {
        (crate::dressing::PLAZA_EDGE + 0.03, 0.7)
    };
    let angle = turn * minutes.max(0.0) / (MINUTES_PER_UNIT * radius);
    let at = around(hall, radius, angle);
    (at, [-angle.sin() * turn, 0.0, angle.cos() * turn])
}

/// Where someone is at a minute of a stop, for a walk to begin or end there.
fn post(spots: &Spots, stops: &[Stop], stop: &Stop, id: usize, minute: f32) -> Option<Point> {
    if stop.place == Place::Rounds || rounds(stop) {
        let on = if rounds(stop) {
            (minute - f32::from(stop.from)).max(0.0)
        } else {
            0.0
        };
        let drill = stop.doing == Doing::Drill;
        return Some(round(spots.hall, drill, walked(stops, stop) + on).0);
    }
    standing(spots, stop, id).map(|(at, _)| at)
}

/// The way from one point to another that does not go through the hall: straight, or round it.
fn way(hall: Point, from: Point, to: Point) -> [Point; 3] {
    let (dx, dz) = (to[0] - from[0], to[2] - from[2]);
    let long = dx.hypot(dz).max(1e-4);
    // The point of the straight line nearest the hall.
    let t = (((hall[0] - from[0]) * dx + (hall[2] - from[2]) * dz) / (long * long)).clamp(0.0, 1.0);
    let near = [from[0] + dx * t, from[1], from[2] + dz * t];
    let clear = PLAZA - 0.02;
    if flat(near, hall) >= clear || t <= 0.0 || t >= 1.0 {
        return [from, [from[0] + dx * 0.5, from[1], from[2] + dz * 0.5], to];
    }
    // Round the corner of the hall, on the side the line already leans to.
    let out = if flat(near, hall) < 1e-3 {
        [-dz / long, 0.0, dx / long]
    } else {
        let far = flat(near, hall);
        [(near[0] - hall[0]) / far, 0.0, (near[2] - hall[2]) / far]
    };
    let via = [
        hall[0] + out[0] * (PLAZA + 0.06),
        from[1] + (to[1] - from[1]) * t,
        hall[2] + out[2] * (PLAZA + 0.06),
    ];
    [from, via, to]
}

fn along(way: [Point; 3], part: f32) -> (Point, Point) {
    let first = flat(way[0], way[1]);
    let whole = (first + flat(way[1], way[2])).max(1e-4);
    let far = part.clamp(0.0, 1.0) * whole;
    let (a, b, t) = if far <= first {
        (way[0], way[1], far / first.max(1e-4))
    } else {
        (way[1], way[2], (far - first) / (whole - first).max(1e-4))
    };
    let at = [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ];
    (at, [b[0] - a[0], 0.0, b[2] - a[2]])
}

/// How a resident is drawn at a minute of their day (with its fraction): at a stop, on the way
/// to the next, or not at all. They stay where they are until it is time to leave, then walk at
/// the common pace and arrive on the minute. When the next place is a step farther than the
/// plan allowed for (each stands a little aside of the place itself), they set off that much
/// before the stop ends rather than run.
pub fn seen(
    spots: &Spots,
    stops: &[Stop],
    id: usize,
    kit: &Kit,
    minute: f32,
) -> Option<(Errand, Act)> {
    let whole = (minute.max(0.0) as u16).min(routine::DAY_MINUTES - 1);
    let at = stops
        .partition_point(|stop| stop.from <= whole)
        .checked_sub(1)?;
    let (from, next) = (&stops[at], stops.get(at + 1));
    let leg = next.and_then(|to| {
        let start = post(spots, stops, from, id, f32::from(from.until));
        let end = post(spots, stops, to, id, f32::from(to.from));
        // Out at sea or on the road, or bound for either: they are seen as far as the shore,
        // or as the way out of town.
        let start = start.or_else(|| spots.leaves(from.place));
        let end = end.or_else(|| spots.leaves(to.place));
        let way = way(spots.hall, start?, end?);
        let far = flat(way[0], way[1]) + flat(way[1], way[2]);
        // Never before half the stop is done: it was come to for something.
        let half = f32::from(from.from) + f32::from(from.until - from.from) / 2.0;
        let arrive = f32::from(to.from);
        let need = far * MINUTES_PER_UNIT;
        // Short of time they run before they leave early: they go when the stop ends if a run
        // gets them there, and sooner only when not even that does.
        let ends = f32::from(from.until);
        let depart = if arrive - need >= ends {
            arrive - need
        } else {
            ends.min(arrive - need / RUSH)
        };
        let depart = depart.max(half).min(arrive - 1e-3);
        let running = need > (arrive - depart) * 1.15;
        let part = (minute - depart) / (arrive - depart);
        (far > 0.02 && minute >= depart).then_some((to, way, part, running))
    });
    let Some((to, way, part, running)) = leg else {
        // Not yet time to go, or nowhere to go: where they are, at what they are doing.
        return at_stop(
            spots,
            stops,
            from,
            id,
            kit,
            minute.min(f32::from(from.until)),
        );
    };
    let (at, heading) = along(way, part);
    // A load is what can be seen: water in its bucket, a good in the hand. Coin is neither.
    let water = to.carrying == Some(routine::Good::Water);
    let found = to.carrying == Some(routine::Good::Found);
    let bears = to.carrying.and_then(held);
    let pose = if water || found || bears.is_some() {
        Pose::Carry
    } else {
        Pose::Walk
    };
    let act = match bears {
        _ if water => Act::Fetch,
        Some(good) => Act::Bears(good),
        // Late, and showing it.
        None if running => Act::Run,
        None => Act::Plain,
    };
    Some((Errand::Goes { at, heading, pose }, act))
}

/// One town's day as the view holds it: the plan, where its places are, and who is shown.
#[derive(Clone, Debug)]
pub struct Lived {
    pub plan: TownDay,
    pub spots: Spots,
    pub cast: Vec<(usize, Kit)>,
}

impl Lived {
    /// Plans a town's day on its real ground and picks who is shown.
    pub fn of(
        world: &World,
        places: &Places,
        land: (&Terrain, &Climate, &Houses),
        yards: &crate::yard::Yards,
        town: usize,
        limit: usize,
    ) -> Option<Self> {
        let spots = Spots::of(world, places, land, yards, town)?;
        let plan = routine::town_day_on(world, town, &spots);
        let campaign = world.campaign()?;
        let followed = campaign.followed().filter(|&id| plan.of(id).is_some());
        let home: Vec<usize> = followed
            .and_then(|id| campaign.life(id))
            .and_then(|life| campaign.household(life.household))
            .map(|home| home.members.clone())
            .unwrap_or_default();
        let cast = cast(&plan, followed, &home, limit)
            .into_iter()
            .map(|id| (id, Kit::of(world, id)))
            .collect();
        Some(Self { plan, spots, cast })
    }

    /// The town's day in words, for whoever reads a capture: what is open and shut, the longest
    /// chain of hands a thing went through, and what each person shown is at this minute
    /// (set `STRATA_DIA` to have it printed when a day is planned).
    pub fn told(&self, world: &World, minute: f32) -> String {
        use std::fmt::Write;
        let name = |id: usize| {
            world
                .try_person(id)
                .map_or_else(|| format!("#{id}"), |person| person.name(id))
        };
        let mut text = format!(
            "== Pueblo {} · día {} · {} · {} vecinos, {} a la vista\n",
            self.plan.town + 1,
            self.plan.day,
            routine::clock(minute as u16),
            self.plan.people.len(),
            self.cast.len()
        );
        for open in &self.plan.openings {
            let _ = writeln!(
                text,
                "  abre {} · {} · {}-{}",
                open.place.told(world),
                name(open.keeper),
                routine::clock(open.from),
                routine::clock(open.until)
            );
        }
        for closed in &self.plan.closed {
            let keeper = closed.keeper.map_or_else(|| "nadie".to_owned(), name);
            let _ = writeln!(
                text,
                "  cerrado {} · {}",
                closed.place.told(world),
                closed.why.told(&keeper)
            );
        }
        for place in [
            Place::Granary,
            Place::Chapel,
            Place::Smithy,
            Place::Mill,
            Place::Bakery,
            Place::Brewery,
            Place::School,
            Place::Library,
            Place::Shore,
            Place::Dock,
            Place::Woods,
            Place::Pasture,
            Place::Field(0),
            Place::Graveyard,
        ] {
            // The tile is for aiming a capture at it: `--casilla N`.
            let tile = self.spots.at(place).and_then(|(at, _)| {
                let terrain = world.campaign()?.terrain();
                crate::relief::tile_at(terrain, at[0], at[2])
            });
            let _ = writeln!(
                text,
                "  de la plaza a {}: {} min{}",
                place.told(world),
                self.spots.minutes(Place::Plaza, place),
                tile.map_or_else(String::new, |tile| format!(" (casilla {tile})"))
            );
        }
        let mut homes: Vec<u16> = self
            .spots
            .doors
            .keys()
            .map(|&home| self.spots.minutes(Place::Plaza, Place::Home(home)))
            .collect();
        homes.sort_unstable();
        if !homes.is_empty() {
            let _ = writeln!(
                text,
                "  de la plaza a las casas: {} min la más cercana, {} la del medio, {} la más lejana",
                homes[0],
                homes[homes.len() / 2],
                homes[homes.len() - 1]
            );
        }
        // How much of the waking day goes in walking.
        let (mut walking, mut awake) = (0u32, 0u32);
        for (_, stops) in &self.plan.people {
            for pair in stops.windows(2) {
                walking += u32::from(pair[1].from - pair[0].until);
            }
            let asleep: u32 = stops
                .iter()
                .filter(|stop| stop.doing == Doing::Sleep)
                .map(|stop| u32::from(stop.until - stop.from))
                .sum();
            awake += 1_440 - asleep;
        }
        let _ = writeln!(
            text,
            "  de cada cien minutos despiertos, {} son de camino (paso × {STRIDE})",
            walking * 100 / awake.max(1)
        );
        let longest = (0..self.plan.handovers.len()).max_by_key(|&at| self.plan.trace(at).len());
        for step in longest.map(|at| self.plan.trace(at)).unwrap_or_default() {
            let _ = writeln!(
                text,
                "  de mano en mano {} · {}: {} → {} en {}",
                routine::clock(step.minute),
                step.good.name(),
                name(step.from),
                name(step.to),
                step.place.told(world)
            );
        }
        // Every fish that changed hands, with whether both ends are among those shown.
        let shown = |id: usize| self.cast.iter().any(|&(cast, _)| cast == id);
        for step in &self.plan.handovers {
            if step.good != routine::Good::Fish {
                continue;
            }
            let _ = writeln!(
                text,
                "  pescado {} · {} → {} en {}{}",
                routine::clock(step.minute),
                name(step.from),
                name(step.to),
                step.place.told(world),
                if shown(step.from) && shown(step.to) {
                    " (se les ve)"
                } else {
                    ""
                }
            );
        }
        let whole = (minute.max(0.0) as u16).min(routine::DAY_MINUTES - 1);
        for &(id, _) in &self.cast {
            let line = match self
                .plan
                .of(id)
                .and_then(|stops| routine::now(stops, whole))
            {
                Some(Now::At(stop)) => format!("{} {}", stop.told(world), stop.because.told(world)),
                Some(Now::Between { to, .. }) => format!(
                    "De camino a {} (llega a las {}). {}",
                    to.place.told(world),
                    routine::clock(to.from),
                    to.because.told(world)
                ),
                None => continue,
            };
            let _ = writeln!(text, "  {} · {line}", name(id));
        }
        text
    }

    /// Everyone shown of this town at a minute, as plans the crowd can draw.
    pub fn plans(&self, minute: f32) -> impl Iterator<Item = super::Plan> + '_ {
        self.cast.iter().filter_map(move |&(id, kit)| {
            let stops = self.plan.of(id)?;
            let (errand, act) = seen(&self.spots, stops, id, &kit, minute)?;
            Some(super::Plan {
                id,
                town: self.plan.town,
                kit,
                errand,
                act,
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_sim::campaign::{CampaignOptions, Difficulty};

    fn lived(seed: u32, days: u32) -> (World, Vec<Lived>) {
        lived_until(seed, days, |_| true)
    }

    /// The towns of an island on the first day, from this one on, that has what is looked for.
    fn lived_until(seed: u32, days: u32, has: impl Fn(&World) -> bool) -> (World, Vec<Lived>) {
        lived_with(CampaignOptions::GAME, seed, days, has)
    }

    fn lived_with(
        options: CampaignOptions,
        seed: u32,
        days: u32,
        has: impl Fn(&World) -> bool,
    ) -> (World, Vec<Lived>) {
        let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
        for _ in 0..days {
            world.advance_day();
        }
        while !has(&world) {
            assert!(!world.finished(), "it never comes");
            world.advance_day();
        }
        let campaign = world.campaign().unwrap();
        let (climate, houses) = (Climate::of(&world), Houses::of(&world));
        let yards = crate::yard::Yards::of(&world);
        let terrain = campaign.terrain();
        let places =
            Places::of(terrain, &climate, &houses).with_yards(terrain, &climate, &houses, &yards);
        let towns = (0..world.town_count())
            .filter_map(|town| {
                Lived::of(
                    &world,
                    &places,
                    (terrain, &climate, &houses),
                    &yards,
                    town,
                    40,
                )
            })
            .collect();
        (world, towns)
    }

    /// The point a moment of someone's day is drawn about: where they stand, or what they go
    /// round or up and down.
    fn about(errand: Errand) -> Point {
        match errand {
            Errand::Stay { at, .. } | Errand::Goes { at, .. } | Errand::Walks { at, .. } => at,
            Errand::Rows { centre, .. } | Errand::Circle { centre, .. } => centre,
            Errand::Shuttle { from, .. } => from,
        }
    }

    #[test]
    fn whoever_is_out_for_food_is_drawn_as_what_they_do() {
        // Island 5, the first day after two years when homes short of bread have their people out
        // (`fending.rs`).
        // Nobody who asks is drawn eating or holding out a coin, nobody who forages is drawn
        // at their trade, and a good is in the hand exactly when the plan says it is carried.
        let fends = |stop: &Stop| matches!(stop.because, routine::Because::Fends { .. });
        let (_, towns) = lived_until(5, 672, |world| {
            (0..world.town_count()).any(|town| {
                let plan = routine::town_day(world, town);
                let mut stops = plan.people.iter().flat_map(|(_, stops)| stops);
                stops.any(fends)
            })
        });
        let (mut out, mut bearing) = (0, 0);
        for town in &towns {
            let kit = town.cast[0].1;
            for (id, stops) in &town.plan.people {
                for (at, stop) in stops.iter().enumerate() {
                    if fends(stop) {
                        out += 1;
                        let minute = f32::from(stop.from) + 0.5;
                        let Some((errand, act)) = seen(&town.spots, stops, *id, &kit, minute)
                        else {
                            continue;
                        };
                        let Errand::Stay { pose, .. } = errand else {
                            panic!("{id} at a stop is drawn standing: {errand:?}");
                        };
                        assert_ne!(pose, Pose::Eat, "{id} asks or seeks: nothing is eaten");
                        assert!(!matches!(act, Act::Buy | Act::Craft), "{id}: {act:?}");
                    }
                    // On the way to every stop: what is carried is what is held.
                    let Some(to) = stops.get(at + 1) else {
                        continue;
                    };
                    let (left, arrive) = (f32::from(stop.until), f32::from(to.from));
                    if arrive - left < 4.0 {
                        continue;
                    }
                    let minute = arrive - 1.0;
                    if let Some((Errand::Goes { pose, .. }, act)) =
                        seen(&town.spots, stops, *id, &kit, minute)
                    {
                        let bears = to.carrying.and_then(held);
                        let water = to.carrying == Some(routine::Good::Water);
                        assert_eq!(matches!(act, Act::Bears(_)), bears.is_some() && !water);
                        let found = to.carrying == Some(routine::Good::Found);
                        assert_eq!(
                            pose == Pose::Carry,
                            bears.is_some() || water || found,
                            "{id}"
                        );
                        bearing += usize::from(bears.is_some());
                    }
                }
            }
        }
        assert!(out > 0, "nobody went out for food that day");
        assert!(bearing > 0, "nobody carried anything that day");
    }

    #[test]
    fn a_baby_taken_along_to_gather_is_drawn_there_beside_whoever_carries_it() {
        // Where nobody else can mind it, a baby goes to the woods with whoever looks for food
        // there (`meet.rs`, `carry`): it is drawn there and nowhere else.
        let taken = |world: &World| {
            (0..world.town_count()).any(|town| {
                let plan = routine::town_day(world, town);
                let mut stops = plan.people.iter().flat_map(|(_, stops)| stops);
                stops.any(|stop| {
                    stop.place == Place::Woods && matches!(stop.because, routine::Because::With(_))
                })
            })
        };
        // Island 6 has such days from its first spring.
        let mut world =
            World::new_seeded_campaign(6, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        let days = (1..=2 * 336).filter(|_| {
            world.advance_day();
            taken(&world)
        });
        let mut along = 0;
        for day in days.take(3).collect::<Vec<u32>>() {
            let (_, towns) = lived(6, day);
            for town in &towns {
                let kit = town.cast[0].1;
                for (id, stops) in &town.plan.people {
                    for stop in stops {
                        let routine::Because::With(minder) = stop.because else {
                            continue;
                        };
                        if stop.place != Place::Woods {
                            continue;
                        }
                        along += 1;
                        let minute = f32::from(stop.from) + 0.5;
                        let theirs = town.plan.of(minder).expect("the one who carries it");
                        let place = |id: usize, stops: &[Stop]| {
                            let (errand, _) = seen(&town.spots, stops, id, &kit, minute)?;
                            Some(about(errand))
                        };
                        let baby = place(*id, stops).expect("the baby is drawn");
                        let minder = place(minder, theirs).expect("so is whoever carries it");
                        assert!(flat(baby, minder) < 0.4, "{id}: {baby:?} {minder:?}");
                    }
                }
            }
        }
        assert!(along > 0, "no baby was taken along in two years");
    }

    #[test]
    fn whoever_fetches_fish_by_road_is_seen_leaving_one_town_and_buying_in_the_other() {
        // A stallholder who goes to another town's landing (`fish_road`): on the real ground
        // both days can be lived, they are among those shown in both towns, they walk out by
        // the side of the other town and nobody jumps on the way.
        const ROAD: CampaignOptions = CampaignOptions {
            fish_road: true,
            ..CampaignOptions::GAME
        };
        let trip = |world: &World| {
            let campaign = world.campaign().unwrap();
            let mut towns = 0..world.town_count();
            towns.find_map(|town| campaign.fish_trips(town).first().copied())
        };
        let (world, towns) = lived_with(ROAD, 42, 44 * 336, |world| trip(world).is_some());
        let trip = trip(&world).unwrap();
        let road = Place::Road {
            from: trip.town,
            to: trip.to,
        };
        let stride = RUSH * 1.2 / MINUTES_PER_UNIT + 0.13;
        let mut seen_in = 0;
        for lived in towns
            .iter()
            .filter(|lived| [trip.town, trip.to].contains(&lived.plan.town))
        {
            let faults = routine::faults(&world, &lived.plan, &lived.spots);
            assert!(faults.is_empty(), "town {}: {faults:#?}", lived.plan.town);
            let Some(stops) = lived.plan.of(trip.carrier) else {
                continue;
            };
            if !stops.iter().any(|stop| stop.place == road) {
                continue;
            }
            seen_in += 1;
            let kit = lived.cast.iter().find(|(id, _)| *id == trip.carrier);
            let kit = kit.expect("whoever is on the road is among those shown").1;
            // The way out is on the side of the other town.
            let other = if lived.plan.town == trip.town {
                trip.to
            } else {
                trip.town
            };
            let out = lived.spots.leaves(road).expect("a way out of town");
            let hall = towns.iter().find(|lived| lived.plan.town == other);
            let hall = hall.expect("the other town").spots.hall;
            assert!(flat(out, hall) < flat(lived.spots.hall, hall));
            // On the road they are not drawn; off it, never a jump.
            let (mut before, mut shown): (Option<Point>, u32) = (None, 0);
            for minute in 0..routine::DAY_MINUTES {
                let now = seen(&lived.spots, stops, trip.carrier, &kit, f32::from(minute));
                let at = now.map(|(errand, _)| about(errand));
                if let (Some(a), Some(b)) = (before, at) {
                    assert!(flat(a, b) <= stride, "jumps {} at {minute}", flat(a, b));
                }
                shown += u32::from(at.is_some());
                before = at;
            }
            assert!(
                shown > 20,
                "seen for {shown} minutes in town {}",
                lived.plan.town
            );
        }
        assert_eq!(
            seen_in, 2,
            "seen in the town they left and in the one they went to"
        );
    }

    #[test]
    fn the_hours_of_the_planner_are_those_of_the_sky() {
        // Dawn and dusk of each month, against the sun the game draws.
        for month in 0..12 {
            let day = (month * 28 + 14) as f32;
            let (rise, set) = routine::daylight(month);
            let up = |minute: u16| {
                crate::sky::Sky::at(day, day, f32::from(minute) / 60.0)
                    .sun
                    .y
                    > 0.0
            };
            assert!(
                !up(rise - 30) && up(rise + 30),
                "month {month}: sunrise at {rise}"
            );
            assert!(
                up(set - 30) && !up(set + 30),
                "month {month}: sunset at {set}"
            );
        }
    }

    #[test]
    fn a_walk_is_as_long_as_the_clock_says() {
        // One map unit at the pace of the living day, in the minutes of a day of three real
        // minutes: twice the pace of the loops, by the user's choice of 2026-12-30.
        let seconds = 1.0 / (PACE * STRIDE);
        let minutes = seconds / crate::sky::DAY_SECONDS * 1_440.0;
        assert!((minutes - MINUTES_PER_UNIT).abs() < 1e-3);
        assert!((MINUTES_PER_UNIT - 44.4).abs() < 0.1);
        // The view runs as fast as the planner lets the late hurry.
        assert!((RUSH - 100.0 / 67.0).abs() < 0.01);
    }

    #[test]
    fn a_town_lives_its_day_on_its_own_ground() {
        // Two islands: one young, one with workshops, stalls and readers.
        let young = lived(4, 2 * 336 + 10);
        let grown = lived(9, 9 * 336 + 27);
        let mut walked = 0;
        for (world, lived) in [&young, &grown]
            .into_iter()
            .flat_map(|(world, towns)| towns.iter().map(move |lived| (world, lived)))
        {
            // The plan holds on the real distances: time for every walk, keepers at their doors.
            let faults = routine::faults(world, &lived.plan, &lived.spots);
            assert!(
                faults.is_empty(),
                "town {}: {:#?}",
                lived.plan.town,
                &faults[..faults.len().min(6)]
            );
            assert!(lived.cast.len() <= 40);
            // Every door that opens today has its keeper among those shown.
            let shown: BTreeSet<usize> = lived.cast.iter().map(|(id, _)| *id).collect();
            let keepers: BTreeSet<usize> = lived.plan.openings.iter().map(|o| o.keeper).collect();
            assert!(keepers.iter().take(20).all(|keeper| shown.contains(keeper)));
            // Nobody jumps: from one minute to the next a person is where a walk could take them.
            // (At a run when late.)
            let stride = RUSH * 1.2 / MINUTES_PER_UNIT + 0.13;
            for &(id, kit) in &lived.cast {
                let stops = lived.plan.of(id).unwrap();
                let mut before: Option<Point> = None;
                for minute in 0..routine::DAY_MINUTES {
                    let now = seen(&lived.spots, stops, id, &kit, f32::from(minute));
                    let at = now.map(|(errand, _)| about(errand));
                    if let (Some(a), Some(b)) = (before, at) {
                        assert!(
                            flat(a, b) <= stride,
                            "{id} jumps {} at minute {minute} in town {}",
                            flat(a, b),
                            lived.plan.town
                        );
                    }
                    walked += usize::from(matches!(now, Some((Errand::Goes { .. }, _))));
                    before = at;
                }
            }
        }
        assert!(walked > 500, "hardly anybody walks: {walked} minutes");
    }

    #[test]
    fn nobody_walks_through_the_hall() {
        let hall = [10.0, 0.5, 10.0];
        let (from, to) = (
            around(hall, 0.45, 0.3),
            around(hall, 0.45, 0.3 + std::f32::consts::PI),
        );
        for step in 0..=40 {
            let (at, _) = along(way(hall, from, to), step as f32 / 40.0);
            assert!(
                flat(at, hall) >= PLAZA - 0.03,
                "inside the hall at step {step}"
            );
        }
        // A way that never came near it stays straight.
        let (a, b) = (around(hall, 1.0, 0.0), around(hall, 1.2, 0.4));
        let (middle, _) = along(way(hall, a, b), 0.5);
        assert!(flat(middle, [(a[0] + b[0]) / 2.0, 0.0, (a[2] + b[2]) / 2.0]) < 1e-3);
    }

    #[test]
    fn whoever_is_followed_is_shown_with_their_home_and_whom_they_meet() {
        let (world, towns) = lived(4, 2 * 336 + 10);
        let lived = &towns[0];
        // Someone whose day names somebody else.
        let (id, with) = lived
            .plan
            .people
            .iter()
            .find_map(|(id, stops)| {
                stops
                    .iter()
                    .find_map(|stop| stop.with)
                    .map(|with| (*id, with))
            })
            .expect("somebody meets somebody");
        let home = world.campaign().unwrap().life(id).unwrap().household;
        let members = world
            .campaign()
            .unwrap()
            .household(home)
            .unwrap()
            .members
            .clone();
        let shown = cast(&lived.plan, Some(id), &members, 18);
        assert_eq!(shown[0], id);
        assert!(shown.contains(&with));
        assert!(members
            .iter()
            .filter(|m| lived.plan.of(**m).is_some())
            .all(|m| shown.contains(m)));
        assert!(shown.len() <= 18);
        let unique: BTreeSet<usize> = shown.iter().copied().collect();
        assert_eq!(unique.len(), shown.len());
    }
}
