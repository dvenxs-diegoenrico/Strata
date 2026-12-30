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

use super::{around, angle_of, Act, Errand, Kit, Places, Pose, BENCH, DANCE, PACE, PLAZA, STALL, WELL};
use crate::relief::scatter;
use crate::scenery::{Houses, Point};
use crate::seasons::Climate;

/// Game minutes it takes to walk one map unit: a day is `DAY_SECONDS` long at the living speed.
pub const MINUTES_PER_UNIT: f32 = 1_440.0 / crate::sky::DAY_SECONDS / PACE;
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
    /// The drawn fields nearest the hall, nearest first.
    fields: Vec<Point>,
    country: super::Country,
    /// Buildings that stand in the town: where people stand at them, and what they face.
    built: BTreeMap<&'static str, (Point, Point)>,
    /// The dead still on their biers, in the order the plaza shows them.
    biers: Vec<usize>,
    /// The stallholders of the day, in order: the nth has the nth stall.
    pub stalls: Vec<usize>,
    /// Houses going up, by their number in the scene: where a builder stands.
    sites: BTreeMap<usize, Point>,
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
    ("library", "works_press"),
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
        // Nobody walks half a day to a furrow: the nearer half of the fields, three at least.
        fields.truncate((fields.len() / 2).max(3));
        let mut built = BTreeMap::new();
        for (key, model) in BUILDINGS {
            if let Some((at, _)) =
                crate::yard::stand(terrain, climate, houses, yards, town, model)
            {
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
                sites.insert(at, doors[at * doors.len() / dwellings.len().max(1) % doors.len()]);
            }
        }
        Some(Self {
            hall,
            doors: homes,
            hamlets: hamlets.into_iter().map(|(well, _)| well).collect(),
            fields,
            country: places.country[town],
            built,
            biers,
            stalls: Vec::new(),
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
            spot.unwrap_or((around(hall, edge + 0.25, angle), around(hall, edge + 0.5, angle)))
        };
        Some(match place {
            Place::Home(home) => {
                let door = self.doors.get(&home).copied()?;
                (door, hall)
            }
            Place::Field(field) => {
                let at = match self.fields.len() {
                    0 => around(hall, edge + 0.3, 1.0),
                    count => self.fields[field % count],
                };
                (at, toward(at, hall, -0.2))
            }
            Place::Shore => land(self.country.shore, 0.0),
            Place::Dock => {
                // A few steps along the shore from where the nets are mended.
                let (at, sea) = land(self.country.shore, 0.0);
                let along = [-(sea[2] - at[2]), 0.0, sea[0] - at[0]];
                let long = along[0].hypot(along[2]).max(1e-4);
                let step = |p: Point| [p[0] + along[0] / long * 0.22, p[1], p[2] + along[2] / long * 0.22];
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
                // Before a press or a library is drawn: by the written stone of the plaza.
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
        match place {
            Place::Sea => self.at(Place::Shore),
            place => self.at(place),
        }
        .map_or(self.hall, |(at, _)| at)
    }
}

impl Ground for Spots {
    fn minutes(&self, from: Place, to: Place) -> u16 {
        if from == to {
            return 0;
        }
        let row = u16::from(from == Place::Sea) + u16::from(to == Place::Sea);
        let far = flat(self.point(from), self.point(to));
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
    // Then whoever has most to do with others, each with one of those they deal with.
    let mut busy: Vec<(usize, usize)> = day
        .people
        .iter()
        .map(|(id, stops)| {
            let caught = stops
                .iter()
                .filter(|stop| matches!(stop.doing, Doing::Locked | Doing::Wait))
                .count();
            let met = stops.iter().filter(|stop| stop.with.is_some()).count();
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

/// Where someone stands at a stop: the place, a step aside of their own; two who are together
/// stand as a pair, each facing the other.
fn standing(spots: &Spots, stop: &Stop, id: usize) -> Option<(Point, Point)> {
    let spot = spots.at(stop.place)?;
    let open = matches!(stop.place, Place::Plaza | Place::Hamlet(_));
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
    );
    match stop.with.filter(|_| together) {
        Some(with) => {
            // The pair shares a point of its own, found from the lower of the two numbers.
            let pair = id.min(with);
            let centre = if open {
                around(spot.0, 0.06 + 0.02 * (pair % 4) as f32, angle_of(pair))
            } else {
                aside(pair, spot).0
            };
            let angle = angle_of(pair * 3 + 1);
            let side = if id < with { -0.032 } else { 0.032 };
            let along = [-angle.sin() * side, 0.0, angle.cos() * side];
            Some((
                [centre[0] + along[0], centre[1], centre[2] + along[2]],
                [centre[0] - along[0], centre[1], centre[2] - along[2]],
            ))
        }
        None if open => {
            let at = around(spot.0, 0.05 + 0.03 * (id % 4) as f32, angle_of(id));
            Some((at, spots.hall))
        }
        None => Some(aside(id, spot)),
    }
}

/// How someone at a stop is drawn: standing, at their work, going round, or not at all (asleep
/// indoors, out at sea).
fn at_stop(spots: &Spots, stop: &Stop, id: usize, kit: &Kit) -> Option<(Errand, Act)> {
    let (at, facing) = standing(spots, stop, id)?;
    let stay = |pose| Errand::Stay { at, pose, facing };
    let hall = spots.hall;
    let edge = crate::dressing::PLAZA_EDGE;
    Some(match stop.doing {
        Doing::Sleep | Doing::Wake | Doing::Travel => return None,
        // Out in the boat: nobody is drawn on the water.
        Doing::Fish | Doing::Sail if stop.place == Place::Sea => return None,
        Doing::Ail => (stay(Pose::Ill), Act::Plain),
        Doing::Eat => (stay(Pose::Eat), Act::Plain),
        Doing::Cook | Doing::Keep | Doing::Collect | Doing::Parley => (stay(Pose::Idle), Act::Plain),
        Doing::Wait => (stay(Pose::Idle), Act::Plain),
        Doing::Locked => (
            // At the door, from the inside, calling to be let out.
            Errand::Stay {
                at: facing,
                pose: Pose::Argue,
                facing: at,
            },
            Act::Plain,
        ),
        Doing::Fetch => (stay(Pose::Idle), Act::Fetch),
        Doing::Carry | Doing::Queue => (stay(Pose::Carry), Act::Plain),
        Doing::Farm => {
            let a = angle_of(id);
            (
                Errand::Rows {
                    centre: around(at, 0.14, a),
                    along: [a.sin() * 0.12, 0.0, -a.cos() * 0.12],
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
        Doing::Sell | Doing::Lend | Doing::Dun => match stop.place {
            // Behind their own stall, facing the plaza.
            Place::Stall(_) => (
                Errand::Stay {
                    at: toward(facing, hall, -0.07),
                    pose: Pose::Idle,
                    facing: hall,
                },
                Act::Sell,
            ),
            _ => (stay(Pose::Idle), Act::Sell),
        },
        Doing::Buy => (stay(Pose::Eat), Act::Buy),
        Doing::Teach | Doing::Preach | Doing::Govern => (stay(Pose::Idle), Act::Preach),
        Doing::Learn | Doing::Read | Doing::Write | Doing::Judge => (stay(Pose::Idle), Act::Read),
        Doing::Guard => (
            Errand::Circle {
                centre: hall,
                radius: edge + 0.03,
                pace: 0.7,
            },
            Act::Plain,
        ),
        Doing::Drill => (
            Errand::Circle {
                centre: hall,
                radius: PLAZA + 0.05,
                pace: -1.0,
            },
            Act::Plain,
        ),
        Doing::Pray => (stay(Pose::Idle), Act::Kneel),
        Doing::Play if kit.child => (
            Errand::Circle {
                centre: around(at, 0.02, angle_of(id.min(stop.with.unwrap_or(id)))),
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
        Doing::Grieve | Doing::Bury => (stay(Pose::Grieve), Act::Plain),
        Doing::Celebrate => (
            Errand::Circle {
                centre: match stop.place {
                    Place::Plaza => around(hall, PLAZA + 0.04, DANCE),
                    _ => at,
                },
                radius: 0.075,
                pace: 0.7,
            },
            Act::Dance,
        ),
        Doing::Protest | Doing::Rise => (stay(Pose::Argue), Act::Plain),
        _ => (stay(Pose::Idle), Act::Plain),
    })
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
/// between two, or not at all. On the way they stay where they were until it is time to leave,
/// then walk at the common pace and arrive on the minute.
pub fn seen(spots: &Spots, stops: &[Stop], id: usize, kit: &Kit, minute: f32) -> Option<(Errand, Act)> {
    let whole = (minute.max(0.0) as u16).min(routine::DAY_MINUTES - 1);
    match routine::now(stops, whole)? {
        Now::At(stop) => at_stop(spots, stop, id, kit),
        Now::Between { from, to, .. } => {
            let start = standing(spots, from, id).map(|(at, _)| at);
            let end = standing(spots, to, id).map(|(at, _)| at);
            // Out at sea, or bound for it: they are seen as far as the shore.
            let shore = spots.at(Place::Shore).map(|(at, _)| at);
            let (start, end) = (start.or(shore)?, end.or(shore)?);
            let way = way(spots.hall, start, end);
            let far = flat(way[0], way[1]) + flat(way[1], way[2]);
            let gap = f32::from(to.from - from.until).max(1.0);
            let walk = (far * MINUTES_PER_UNIT).min(gap);
            let left = f32::from(to.from) - minute;
            if left > walk {
                // Not yet time to go: still where they were, at what they were doing.
                return at_stop(spots, from, id, kit);
            }
            let (at, heading) = along(way, 1.0 - left / walk.max(1e-3));
            let pose = if to.carrying.is_some() { Pose::Carry } else { Pose::Walk };
            let act = match to.carrying {
                Some(routine::Good::Water) => Act::Fetch,
                _ => Act::Plain,
            };
            Some((Errand::Goes { at, heading, pose }, act))
        }
    }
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
        let mut spots = Spots::of(world, places, land, yards, town)?;
        let plan = routine::town_day_on(world, town, &spots);
        let mut stalls: Vec<usize> = plan
            .openings
            .iter()
            .filter_map(|open| match open.place {
                Place::Stall(keeper) => Some(keeper),
                _ => None,
            })
            .collect();
        stalls.sort_unstable();
        stalls.dedup();
        spots.stalls = stalls;
        let campaign = world.campaign()?;
        let followed = campaign
            .followed()
            .filter(|&id| plan.of(id).is_some());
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
