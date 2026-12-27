//! The people of a model island, big as the pieces of a board. Each town shows a few of its own,
//! more when it has more, and what they do is what goes on there: they farm, fish and sell; they
//! march when their town is at war, gather at the hall when it is angry, sit by their doors when
//! they are ill and follow their dead. Where each one is depends only on the clock, so nobody
//! has to be moved step by step.
use bevy::math::{Vec2, Vec3};
use strata_panels::lab::news::Sign;
use strata_sim::demo_world::World;

use crate::kit::motion;

use super::pieces::{shown, Happening};
use super::plots::{Plot, Plots};
use super::table;

/// How much bigger than life a person is drawn.
pub const PEOPLE: f32 = 21.0;
/// People for each one shown, and the most and least a town shows.
const FEW: u32 = 13;
const MOST: u32 = 22;
/// Tiles a person walks in a second.
const WALK: f32 = 2.0;

/// What someone on the model does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Task {
    /// Goes from one place to another, works there a while and comes back.
    Goes { from: Vec3, to: Vec3 },
    /// Stays where it is, looking at a point.
    Stays { at: Vec3, facing: Vec3 },
    /// Marches from one town to another and fights there.
    Marches { from: Vec3, to: Vec3, rank: Vec2 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Person {
    pub model: &'static str,
    pub task: Task,
    /// Seconds ahead of the clock, so that nobody keeps step with anybody.
    pub ahead: f32,
    pub size: f32,
}

/// A figure at one moment: which drawing of which model, where, and turned how.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Figure {
    pub model: &'static str,
    pub step: u32,
    pub at: Vec3,
    pub yaw: f32,
    pub scale: f32,
}

/// The kit's figures face +z.
fn toward(way: Vec3) -> f32 {
    way.x.atan2(way.z)
}

impl Person {
    pub fn at(&self, seconds: f32) -> Figure {
        let clock = seconds + self.ahead;
        let loop_step = motion::step_at(clock);
        // The first half of a worker's loop walks and the second half works.
        let half = motion::STEPS / 2;
        let (walks, works) = (loop_step % half, half + loop_step % half);
        let (at, way, step) = match self.task {
            Task::Stays { at, facing } => (at, facing - at, loop_step),
            Task::Goes { from, to } => {
                let way = to - from;
                let trip = (way.length() / WALK).max(0.5);
                let (stay, rest) = (6.0, 2.5);
                let now = clock.rem_euclid(2.0 * trip + stay + rest);
                if now < trip {
                    (from.lerp(to, now / trip), way, walks)
                } else if now < trip + stay {
                    (to, way, works)
                } else if now < 2.0 * trip + stay {
                    let back = (now - trip - stay) / trip;
                    (to.lerp(from, back), -way, walks)
                } else {
                    (from, way, loop_step % half)
                }
            }
            Task::Marches { from, to, rank } => {
                let way = to - from;
                let ahead = way.normalize_or(Vec3::Z);
                let side = Vec3::new(ahead.z, 0.0, -ahead.x);
                let place = side * rank.x - ahead * rank.y;
                let trip = (way.length() / (WALK * 1.4)).max(0.5);
                let now = clock.rem_euclid(trip + 9.0);
                if now < trip {
                    (from.lerp(to, now / trip) + place, way, walks)
                } else {
                    (to + place, way, works)
                }
            }
        };
        Figure {
            model: self.model,
            step,
            at,
            yaw: toward(way),
            scale: PEOPLE * self.size,
        }
    }
}

/// A number from 0 to 1 that is always the same for the same person.
pub(super) fn chance(town: usize, n: u32, what: u32) -> f32 {
    let seed = (town as u32 * 971 + n * 53 + what * 7919) as usize;
    (crate::relief::scatter(seed) % 1000) as f32 / 1000.0
}

/// Who is on show in every town of an island.
pub fn people(world: &World, plots: &Plots, now: &Happening) -> Vec<Person> {
    let mut out = Vec::new();
    let Some(campaign) = world.campaign() else {
        return out;
    };
    for (town, plot) in plots.towns.iter().enumerate() {
        let people = world.towns().get(town).map_or(0, |state| state.population);
        if people == 0 {
            continue;
        }
        let homes = shown(campaign.dwellings(town).len(), plot.houses.len());
        let count = people.div_ceil(FEW).clamp(3, MOST);
        for n in 0..count {
            let home = match plot.houses.get(n as usize % homes.max(1)) {
                Some(&home) => home + Vec3::new(1.9, 0.0, 1.4),
                None => plot.site + Vec3::new(2.5, 0.0, 2.0),
            };
            let person = in_trouble(town, plot, now, n, home)
                .unwrap_or_else(|| at_work(world, town, plot, n, home));
            // Nobody stands in the sea.
            let task = match person.task {
                Task::Stays { at, facing } => Task::Stays {
                    at: table::ashore(campaign.terrain(), at, plot.site),
                    facing,
                },
                Task::Goes { from, to } => Task::Goes {
                    from,
                    to: table::ashore(campaign.terrain(), to, plot.site),
                },
                marching => marching,
            };
            out.push(Person { task, ..person });
        }
        // The levy of a town at war goes to the other one.
        for war in campaign.wars().iter().filter(|war| war.attacker == town) {
            let Some(other) = plots.towns.get(war.defender) else {
                continue;
            };
            for n in 0..10u32 {
                let ours = n % 2 == 0;
                let (from, to) = if ours {
                    (plot.site, other.site)
                } else {
                    (other.site, plot.site)
                };
                // They meet half way, each side in its own ranks.
                let middle = (from + to) / 2.0;
                let front = middle - (to - from).normalize_or(Vec3::Z) * 1.3;
                let rank = Vec2::new((n / 2) as f32 * 1.5 - 3.0, (n % 4 / 2) as f32 * 1.6);
                out.push(Person {
                    model: "figure_soldier",
                    task: Task::Marches {
                        from,
                        to: front,
                        rank,
                    },
                    ahead: chance(town, n, 3) * 0.6,
                    size: 1.05,
                });
            }
        }
    }
    out
}

/// What the town's troubles make of person `n`, if they reach them.
fn in_trouble(town: usize, plot: &Plot, now: &Happening, n: u32, home: Vec3) -> Option<Person> {
    let lot = chance(town, n, 1);
    let ahead = chance(town, n, 2) * 9.0;
    let ring = |far: f32| {
        let turn = chance(town, n, 4) * std::f32::consts::TAU;
        plot.site + Vec3::new(turn.cos() * far, 0.0, turn.sin().abs() * far + 1.6)
    };
    let stays = |model, at: Vec3, facing| {
        Some(Person {
            model,
            task: Task::Stays { at, facing },
            ahead,
            size: 1.0,
        })
    };
    if now.has(town, Sign::Revolt) && lot < 0.7 {
        let model = if lot < 0.2 {
            "figure_guard"
        } else {
            "figure_rebel"
        };
        return stays(model, ring(3.0 + lot * 4.0), plot.site);
    }
    if now.has(town, Sign::Fire) && lot < 0.4 {
        let burning = plot.houses.get(1).copied().unwrap_or(plot.site);
        let from = plot.shore.unwrap_or(plot.site);
        return Some(Person {
            model: "figure_firefighter",
            task: Task::Goes {
                from,
                to: burning + Vec3::new(1.5, 0.0, 1.5),
            },
            ahead,
            size: 1.0,
        });
    }
    if now.has(town, Sign::Riot) && lot < 0.55 {
        let model = if n.is_multiple_of(2) {
            "pose_arguing"
        } else {
            "figure_rebel"
        };
        return stays(model, ring(3.0 + lot * 3.0), plot.site);
    }
    if now.has(town, Sign::Plague) && lot > 0.55 {
        return stays("pose_sick", home, home + Vec3::Z);
    }
    if now.has(town, Sign::Hunger) && lot > 0.4 {
        // Those who find no bread wait at the hall.
        let model = if n.is_multiple_of(3) {
            "pose_grieving"
        } else {
            "figure_refugee"
        };
        return stays(model, ring(3.2 + lot * 2.0), plot.site);
    }
    None
}

/// An ordinary day of person `n`.
fn at_work(world: &World, town: usize, plot: &Plot, n: u32, home: Vec3) -> Person {
    let campaign = world.campaign();
    let on = |rule: fn(&strata_sim::campaign::Campaign) -> bool| campaign.is_some_and(rule);
    let lot = chance(town, n, 5);
    let ahead = chance(town, n, 2) * 40.0;
    let pick = |from: &[Vec3]| from.get((n as usize * 7) % from.len().max(1)).copied();
    let winter = world.calendar().month >= 9;
    let goes = |model, to: Vec3| Person {
        model,
        task: Task::Goes { from: home, to },
        ahead,
        size: 1.0,
    };
    let field = pick(&plot.fields).unwrap_or(plot.site + Vec3::Z * 3.0);
    let square = plot.site + Vec3::new(lot * 6.0 - 3.0, 0.0, 3.4);
    match n % 8 {
        1 if plot.shore.is_some() => goes("figure_fisher", plot.shore.unwrap_or(field)),
        2 if on(|c| c.trade_enabled()) => goes(
            "figure_merchant",
            plot.common.first().copied().unwrap_or(square) + Vec3::Z * 2.2,
        ),
        3 => match pick(&plot.woods) {
            Some(wood) => goes("figure_woodcutter", wood),
            None => goes("figure_farmer", field),
        },
        4 => Person {
            size: 0.95,
            ..goes("figure_child", square)
        },
        5 if on(|c| c.careers_enabled()) => goes(
            "figure_smith",
            plot.common.last().copied().unwrap_or(square) + Vec3::Z * 2.2,
        ),
        6 if on(|c| c.justice_enabled()) => goes("figure_guard", square),
        7 if on(|c| c.letters_enabled()) && lot < 0.6 => Person {
            model: "pose_reading",
            task: Task::Stays {
                at: square,
                facing: square + Vec3::Z,
            },
            ahead,
            size: 1.0,
        },
        // Nobody hoes in the snow: they carry wood and grain.
        _ if winter => goes("figure_bearer", square),
        _ => goes("figure_farmer", field),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit;
    use crate::seasons::Climate;
    use crate::sim::Sim;

    #[test]
    fn people_move_and_do_what_their_town_goes_through() {
        let sim = Sim::new(42);
        let world = sim.world();
        let plots = Plots::of(world.campaign().unwrap().terrain(), &Climate::of(world));
        let calm = people(world, &plots, &Happening::default());
        assert!(calm.len() >= 5 * 3);
        for person in &calm {
            assert!(kit::find(person.model).is_some(), "{}", person.model);
        }
        let moved = calm
            .iter()
            .filter(|p| p.at(1.0).at.distance(p.at(4.0).at) > 0.5)
            .count();
        assert!(moved * 3 > calm.len(), "{moved} of {}", calm.len());
        for sign in [
            Sign::Revolt,
            Sign::Riot,
            Sign::Plague,
            Sign::Hunger,
            Sign::Fire,
        ] {
            let mut now = Happening::default();
            now.note(0, sign);
            let troubled = people(world, &plots, &now);
            assert_ne!(calm, troubled, "{sign:?} changes what people do");
            for person in &troubled {
                assert!(kit::find(person.model).is_some(), "{}", person.model);
            }
        }
    }

    #[test]
    fn nobody_jumps_from_one_place_to_another() {
        let person = Person {
            model: "figure_farmer",
            task: Task::Goes {
                from: Vec3::ZERO,
                to: Vec3::new(8.0, 0.0, 3.0),
            },
            ahead: 0.0,
            size: 1.0,
        };
        let mut last = person.at(0.0).at;
        for tick in 1..600 {
            let at = person.at(tick as f32 / 12.0).at;
            assert!(at.distance(last) < 0.3, "at {tick}");
            last = at;
        }
    }
}
