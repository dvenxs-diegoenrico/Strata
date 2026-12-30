//! What a scene is made of: a ground or a room, the things that stand in it and the people who
//! are there, each at a place and doing something. A scene is plain data worked out from the
//! world, so it can be tested without a window; `shape` turns each part into a model.
use std::f32::consts::TAU;

use bevy::math::{Vec3, Vec4};

use crate::kit::figures::{self, Arms, Hold, Pose, Villager};
use crate::kit::labors::{self, Labor};
use crate::kit::{self, gestures, motion};
use crate::palette::Palette;
use crate::relief::ReliefMesh;
use crate::scenery::{self, Builder, Point};
use crate::seasons::Season;

use super::ground::{self, Ground};
use super::{furniture::Thing, room, terrace, PLACE, SCALE};

/// The drawings of a loop.
const STEPS: u32 = motion::STEPS;

/// What someone in a scene is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    Idle,
    /// Quite still, for those who are only seen from afar.
    Stand,
    Talk,
    Listen,
    Eat,
    Grieve,
    Argue,
    /// A hand on the shoulder of whoever is before them.
    Reach,
    /// Leaning to an ear with a hand by the mouth.
    Whisper,
    /// Asking for something, hands together and head low.
    Plead,
    /// Holding out a few flowers.
    Woo,
    /// On the knees with a ring.
    Propose,
    /// Arms crossed and the face turned away.
    Sulk,
    Cheer,
    Pray,
    Read,
    Ail,
    Rest,
    Buy,
    Preach,
    Sleep,
    /// At a piece of work, whatever their trade.
    Work,
    /// At their own trade, as its era works it (`labors`).
    Ply,
    /// The same on foot, for whoever goes from one place to another.
    Walk,
    Carry,
    /// Sitting at a table or on a bench.
    Sit,
    SitEat,
    SitRead,
    SitTalk,
    SitGrieve,
    /// Sitting with the head down over nothing to eat.
    SitHungry,
}

impl Gesture {
    /// Drawings a second.
    fn rate(self) -> f32 {
        match self {
            Self::Stand => 0.0,
            Self::Sulk | Self::Propose | Self::Idle | Self::Rest | Self::Sit | Self::SitHungry => {
                1.5
            }
            Self::Read | Self::SitRead | Self::Pray => 2.0,
            Self::Sleep | Self::Ail | Self::Listen => 3.0,
            Self::Reach | Self::Whisper | Self::Plead | Self::Woo => 3.0,
            Self::Grieve | Self::SitGrieve => 4.0,
            Self::Eat | Self::SitEat | Self::Buy | Self::Talk | Self::SitTalk | Self::Preach => 5.0,
            Self::Argue => 9.0,
            Self::Cheer | Self::Work | Self::Ply | Self::Walk | Self::Carry => 12.0,
        }
    }

    /// The drawing of the loop on show, each person at their own point of it.
    pub fn step(self, seconds: f32, id: usize) -> u32 {
        ((seconds.max(0.0) * self.rate()) as usize + id * 5) as u32 % STEPS
    }

    pub fn pose(self, step: u32) -> Pose {
        let step = step % STEPS;
        let turn = step as f32 / STEPS as f32;
        let part = step as usize / 2;
        let quiet = Pose {
            bob: [0.0, 0.07, 0.14, 0.14, 0.07, 0.0][part],
            look: [0.0, 0.0, 0.35, 0.35, 0.0, -0.3][part],
            shut: step == 7,
            ..Pose::REST
        };
        let word = [0.0, 0.6, 0.2, 1.0, 0.4, 0.0][part];
        let speech = Pose {
            arms: Arms::Gesture,
            swing: word,
            nod: 0.1 * word,
            turn: 0.08,
            look: 0.0,
            ..quiet
        };
        let seated = |pose: Pose| Pose {
            perch: true,
            bob: 1.0,
            ..pose
        };
        match self {
            Self::Idle | Self::Stand => quiet,
            Self::Talk => speech,
            Self::Listen => Pose {
                nod: [0.0, 0.14, 0.0, 0.16, 0.0, 0.0][part],
                look: 0.0,
                ..quiet
            },
            Self::Eat => gestures::eating(step),
            Self::Grieve => gestures::grieving(step),
            Self::Argue => gestures::arguing(step),
            Self::Reach => gestures::consoling(step),
            Self::Whisper => gestures::whispering(step),
            Self::Plead => gestures::pleading(step),
            Self::Woo => gestures::courting(step),
            Self::Propose => gestures::proposing(step),
            Self::Sulk => gestures::sulking(step),
            Self::Cheer => gestures::celebrating(step),
            Self::Pray => gestures::praying(step),
            Self::Read => gestures::reading(step),
            Self::Ail => gestures::ailing(step),
            Self::Rest => gestures::resting(step),
            Self::Buy => gestures::buying(step),
            Self::Preach => Pose {
                arms: Arms::BothUp,
                swing: 0.4 * word,
                nod: -0.16,
                look: [0.3, 0.3, 0.0, -0.3, -0.3, 0.0][part],
                ..quiet
            },
            Self::Sleep => gestures::asleep(step),
            // How they work depends on who they are: `figure` asks `labors`.
            Self::Work | Self::Ply => Labor::Strike.pose(step),
            Self::Walk => Pose::walking(turn),
            Self::Carry => gestures::laden(Pose::walking(turn)),
            Self::Sit => seated(quiet),
            Self::SitEat => seated(gestures::eating(step)),
            Self::SitRead => seated(Pose {
                sit: false,
                ..gestures::reading(step)
            }),
            Self::SitTalk => seated(speech),
            Self::SitGrieve => seated(gestures::grieving(step)),
            Self::SitHungry => seated(Pose {
                bow: 0.2,
                nod: [0.3, 0.32, 0.34, 0.34, 0.32, 0.3][part],
                look: 0.0,
                ..quiet
            }),
        }
    }

    fn seated(self) -> bool {
        matches!(
            self,
            Self::Sit
                | Self::SitEat
                | Self::SitRead
                | Self::SitTalk
                | Self::SitGrieve
                | Self::SitHungry
        )
    }
}

/// Someone of the island, where they are in the scene and what they do there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Actor {
    pub id: usize,
    pub who: Villager,
    pub gesture: Gesture,
    pub at: Point,
    /// Which way they face: 0 looks at the camera, a quarter turn looks to the right.
    pub yaw: f32,
    /// Where they walk to and back from, and in how many seconds.
    pub path: Option<(Point, f32)>,
    /// Where they go to and stay, what they do once there and which way they face.
    pub goes: Option<(Point, Gesture, f32)>,
}

/// How far someone goes in a second.
const PACE: f32 = 0.045;

/// How high a seat is for a grown person: a child on the same bench sits as high.
const HIP: f32 = 0.0175;

impl Actor {
    /// The drawing of their loop on show: each trade works at its own pace.
    pub fn step(&self, seconds: f32) -> u32 {
        match self.gesture {
            Gesture::Work | Gesture::Ply => {
                let drawings = (seconds.max(0.0) * labor(self).rate()) as usize;
                (drawings + self.id * 5) as u32 % STEPS
            }
            other => other.step(seconds, self.id),
        }
    }

    pub fn new(id: usize, who: Villager, gesture: Gesture, at: Point, yaw: f32) -> Self {
        let lift = if gesture.seated() {
            HIP * (1.0 - who.size)
        } else {
            0.0
        };
        Self {
            id,
            who,
            gesture,
            at: [at[0], at[1] + lift, at[2]],
            yaw,
            path: None,
            goes: None,
        }
    }

    /// Goes to `to` as the scene begins, and is then seen doing `there`.
    pub fn going(mut self, to: Point, there: Gesture, yaw: f32) -> Self {
        let lift = if there.seated() {
            HIP * (1.0 - self.who.size)
        } else {
            0.0
        };
        self.goes = Some(([to[0], to[1] + lift, to[2]], there, yaw));
        self
    }

    /// What they are doing `seconds` into the scene.
    pub fn doing(&self, seconds: f32) -> Gesture {
        match self.goes {
            Some((to, there, _)) if seconds >= self.long(to) => there,
            _ => self.gesture,
        }
    }

    /// How long they take to get to a place.
    fn long(&self, to: Point) -> f32 {
        Vec3::from_array(self.at).distance(Vec3::from_array(to)) / PACE
    }

    /// Goes to `to` and comes back, for ever.
    pub fn walking(mut self, to: Point, seconds: f32) -> Self {
        self.path = Some((to, seconds.max(0.5)));
        self
    }

    /// Nothing in the hands: at home, at table or in tears nobody holds a hammer.
    pub fn bare(mut self) -> Self {
        self.who.holds = Hold::Nothing;
        self
    }

    /// Where they are `seconds` into the scene, and which way they face.
    pub fn place(&self, seconds: f32) -> (Point, f32) {
        if let Some((to, _, yaw)) = self.goes {
            let part = seconds / self.long(to).max(0.1);
            if part >= 1.0 {
                return (to, yaw);
            }
            let at = std::array::from_fn(|k| self.at[k] + (to[k] - self.at[k]) * part.max(0.0));
            return (at, toward(self.at, to));
        }
        let Some((to, long)) = self.path else {
            return (self.at, self.yaw);
        };
        let round = (seconds / long + (self.id % 7) as f32 / 7.0).rem_euclid(2.0);
        let (from, to, part) = if round < 1.0 {
            (self.at, to, round)
        } else {
            (to, self.at, round - 1.0)
        };
        let at = std::array::from_fn(|k| from[k] + (to[k] - from[k]) * part);
        (at, (to[0] - from[0]).atan2(to[2] - from[2]))
    }
}

/// What has happened to a house.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Blow {
    /// The fire left its walls.
    Charred,
    /// The ash of the mountain lies on it.
    Ashen,
}

/// What a thing of the scene is drawn with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum What {
    /// A model of the kit.
    Kit(&'static str),
    /// Something indoors, as an era makes it.
    Thing(Thing, u8),
    /// Four walls (the near one is left out) as an era builds them.
    Room(room::Room),
    Ground(Ground),
    /// A building of the kit so many of `stages::PARTS` of the way up.
    Raised(&'static str, u8),
    /// A house of the kit after a fire or under the ash of the mountain.
    Struck(&'static str, Blow),
    /// The smoke of a hearth.
    Smoke,
    /// A flat stone to step on.
    Step,
    /// A step of the hill of a family, the wall that holds it, and the path from someone to a
    /// child so many thousandths to the side on the next one.
    Terrace,
    Wall,
    Path(i16),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prop {
    pub what: What,
    pub at: Point,
    pub yaw: f32,
    pub scale: f32,
}

impl Prop {
    pub fn new(what: What, at: Point, yaw: f32) -> Self {
        Self {
            what,
            at,
            yaw,
            scale: 1.0,
        }
    }

    pub fn kit(id: &'static str, at: Point, yaw: f32) -> Self {
        Self::new(What::Kit(id), at, yaw)
    }

    pub fn sized(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }
}

/// What the camera takes in: a point and the width and height round it that must be seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub at: Point,
    pub wide: f32,
    pub tall: f32,
    /// How far down it looks, in radians.
    pub pitch: f32,
    pub yaw: f32,
}

/// A scene ready to be shown.
#[derive(Clone, Debug, PartialEq)]
pub struct Set {
    pub props: Vec<Prop>,
    pub actors: Vec<Actor>,
    pub eye: Eye,
    /// Under a roof: no snow settles here.
    pub indoors: bool,
    /// Who is who, where it is told: a name, and a line under it.
    pub names: Vec<(Point, String)>,
}

/// The name of what a prop is drawn with, for the library of shapes. What is the same all year
/// has one drawing for all of it, or a room would be emptied and filled again with each season.
pub fn name(what: &What, season: Season, step: Option<u32>) -> String {
    if turns(what) {
        format!("seat/{what:?}/{season:?}/{step:?}")
    } else {
        format!("seat/{what:?}/{step:?}")
    }
}

/// Flowers and vegetables, which winter dries.
fn blooms(id: &str) -> bool {
    matches!(id, "nature_flowers" | "nature_vegetables")
}

/// Whether a prop looks different from one season to another: leaves and the ground.
pub fn turns(what: &What) -> bool {
    match what {
        // Pines, palms and the jungle are green all year, here as on the island.
        What::Kit(id) => {
            let ever = ["pine", "jungle", "palm"]
                .iter()
                .any(|kind| id.contains(kind));
            (scenery::is_tree(id) && !ever) || id.contains("bush") || blooms(id)
        }
        What::Ground(_) | What::Terrace => true,
        _ => false,
    }
}

/// The drawings of a scene that still serve in what it has become, so nothing that stays is
/// missing while the rest is drawn: those of the same things and of the same people.
pub fn carried<T: Clone>(old: &Set, last: &[Option<T>], new: &Set) -> Vec<Option<T>> {
    let mut last: Vec<Option<T>> = last.to_vec();
    last.resize(old.props.len() + old.actors.len(), None);
    let (mut things, mut people) = {
        let people = last.split_off(old.props.len());
        (last, people)
    };
    let props = new.props.iter().map(|prop| {
        let mut same = old.props.iter().zip(&mut things);
        same.find_map(|(was, slot)| (was.what == prop.what).then(|| slot.take())?)
    });
    let mut out: Vec<Option<T>> = props.collect();
    out.extend(new.actors.iter().map(|actor| {
        let mut same = old.actors.iter().zip(&mut people);
        same.find_map(|(was, slot)| (was.id == actor.id).then(|| slot.take())?)
    }));
    out
}

/// The name of a person's drawing: everything about them that shows, and not who they are.
pub fn figure_name(actor: &Actor, step: u32) -> String {
    format!("seat/{:?}/{:?}/{step}", actor.who, actor.gesture)
}

/// How somebody at work is working.
fn labor(actor: &Actor) -> Labor {
    match actor.gesture {
        Gesture::Ply => labors::labor(actor.who.trade, actor.who.era),
        _ => labors::chore(&actor.who),
    }
}

pub fn figure(actor: &Actor, step: u32, palette: &Palette) -> ReliefMesh {
    let mut b = Builder::new(palette);
    let pose = match actor.gesture {
        Gesture::Ail => gestures::ill_with(step, actor.who.ill),
        Gesture::Work | Gesture::Ply => labor(actor).pose(step),
        // Only the healthy sleep soundly.
        Gesture::Sleep => gestures::in_bed(step, actor.who.ill),
        other => other.pose(step),
    };
    figures::villager(&mut b, &actor.who, pose);
    b.mesh
}

pub fn shape(what: &What, season: Season, step: Option<u32>, palette: &Palette) -> ReliefMesh {
    let mut b = Builder::new(palette);
    b.step = step;
    match *what {
        What::Kit(id) => {
            let id = scenery::drawn_from(id, turns(what), season);
            let Some(model) = kit::find(id) else {
                return ReliefMesh::default();
            };
            let mut mesh = match step {
                Some(step) => motion::build_at(model, palette, step),
                None => kit::build(model, palette).0,
            };
            if turns(what) {
                let coat = if blooms(id) {
                    scenery::garden(season)
                } else {
                    scenery::foliage(season)
                };
                kit::repaint(&mut mesh, palette, coat);
            }
            return mesh;
        }
        What::Raised(id, part) => {
            let Some(model) = kit::find(id) else {
                return ReliefMesh::default();
            };
            let whole = kit::build(model, palette).0;
            return kit::stages::raised(&whole, part, palette);
        }
        What::Struck(id, blow) => {
            let Some(model) = kit::find(id) else {
                return ReliefMesh::default();
            };
            let whole = kit::build(model, palette).0;
            return match blow {
                Blow::Charred => kit::scorched::charred(&whole, palette),
                Blow::Ashen => kit::scorched::ashen(&whole, palette),
            };
        }
        What::Smoke => return crate::life::wisp(palette, step.unwrap_or(0)),
        What::Step => ground::stone(&mut b),
        What::Thing(thing, look) => thing.draw(&mut b, look),
        What::Room(room) => room.draw(&mut b),
        What::Wall => terrace::wall(&mut b),
        What::Path(dx) => terrace::path(&mut b, dx),
        What::Ground(_) | What::Terrace => {
            match *what {
                What::Ground(ground) => ground.draw(&mut b, season),
                _ => terrace::grass(&mut b, season),
            }
            // The shader takes it for ground: no light round its edges, and snow lies on it.
            b.mesh.uvs = vec![[0.0; 2]; b.mesh.positions.len()];
            let kind = match *what {
                What::Ground(Ground::Plaza) => crate::relief::TRODDEN,
                _ => crate::relief::OPEN,
            };
            b.mesh.ground = vec![[1.0, kind]; b.mesh.positions.len()];
        }
    }
    b.mesh
}

/// Whether a prop has a loop of its own to play.
pub fn moves(what: &What) -> bool {
    match what {
        What::Smoke => true,
        What::Thing(thing, _) => thing.moves(),
        What::Kit(id) => {
            motion::sways(id)
                || id.starts_with("animal_")
                || id.starts_with("tool_banner")
                || [
                    "prop_campfire",
                    "prop_brazier",
                    "prop_laundry",
                    "prop_torch",
                ]
                .contains(id)
        }
        What::Room(_) | What::Ground(_) | What::Step => false,
        What::Raised(..) | What::Struck(..) => false,
        What::Terrace | What::Wall | What::Path(_) => false,
    }
}

/// Whether it stands up when a scene opens; the ground, the room and the walls are there first.
pub fn stands(what: &What) -> bool {
    !matches!(
        what,
        What::Room(_)
            | What::Ground(_)
            | What::Step
            | What::Terrace
            | What::Wall
            | What::Path(_)
            | What::Smoke
    )
}

/// The point at `turn` of the way round a circle, for those who stand in a ring.
pub fn round(centre: Point, radius: [f32; 2], turn: f32) -> Point {
    let a = turn * TAU;
    [
        centre[0] + radius[0] * a.sin(),
        centre[1],
        centre[2] + radius[1] * a.cos(),
    ]
}

/// Which way someone at `from` looks to face `to`.
pub fn toward(from: Point, to: Point) -> f32 {
    (to[0] - from[0]).atan2(to[2] - from[2])
}

/// Whether this is the lamp of the streets in any era.
fn is_lamp(name: &str) -> bool {
    kit::forms::FORMS
        .iter()
        .any(|(thing, forms)| *thing == "prop_lamp" && forms.contains(&name))
}

impl Set {
    /// The light people are gathered by after dark, in the world: the lamp over a room, or the
    /// one standing in the street. The last number is how far it reaches.
    pub fn lamp(&self) -> Vec4 {
        let (at, reach) = if self.indoors {
            ([0.04, 0.1, 0.0], 0.34)
        } else {
            let lamp = self
                .props
                .iter()
                .find(|prop| matches!(prop.what, What::Kit(name) if is_lamp(name)));
            let Some(lamp) = lamp else {
                return Vec4::ZERO;
            };
            ([lamp.at[0], lamp.at[1] + 0.12, lamp.at[2] + 0.02], 0.36)
        };
        (PLACE + Vec3::from_array(at) * SCALE).extend(reach * SCALE)
    }
}

/// The colors a prop asks for that the palette does not have, for the tests.
#[cfg(test)]
pub fn missing(what: &What, season: Season, palette: &Palette) -> Vec<String> {
    let mut b = Builder::new(palette);
    match *what {
        What::Thing(thing, look) => thing.draw(&mut b, look),
        What::Room(room) => room.draw(&mut b),
        What::Ground(ground) => ground.draw(&mut b, season),
        What::Terrace => terrace::grass(&mut b, season),
        What::Wall => terrace::wall(&mut b),
        What::Path(dx) => terrace::path(&mut b, dx),
        // The kit has a test of its own.
        What::Kit(_) | What::Raised(..) | What::Struck(..) | What::Smoke | What::Step => {}
    }
    b.missing.take()
}
