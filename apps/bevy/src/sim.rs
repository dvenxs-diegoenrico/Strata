//! The simulation inside Bevy: one `World` in a resource, advanced by the host clock.
//!
//! The world is pure (`strata-sim`); Bevy only passes elapsed time in. View systems read it as
//! `Res<Sim>`. Only `advance_sim` and player commands take `ResMut<Sim>` (CLAUDE.md, rule 9).
use bevy::prelude::*;
use strata_sim::calendar::Calendar;
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::{World, LONG_END_MONTH};

/// Days per real second at each speed, the same steps as the macroquad campaign.
pub const SPEEDS: [f32; 5] = [0.0, 1.0, 7.0, 28.0, 112.0];
/// At most this many days per frame, so a slow frame never stalls the game.
pub const MAX_DAYS_PER_FRAME: u32 = 12;
/// A frame longer than this counts as this long (a dragged window must not fast-forward a year).
pub const MAX_FRAME: f32 = 0.25;
pub const FOUNDERS: u32 = 1_100;

/// A new game: the generated island, every rule set the game uses, and 200 years to live. A loaded
/// game keeps the length it was started with.
fn new_world(seed: u32, difficulty: Difficulty) -> World {
    let mut world = World::new_seeded_campaign(seed, FOUNDERS, difficulty, CampaignOptions::GAME);
    world
        .use_end_month(LONG_END_MONTH)
        .expect("a campaign at day 0 takes a known length");
    world
}

#[derive(Resource)]
pub struct Sim {
    world: World,
    /// Counts the worlds this game has had: a new game or a loaded one is a new world, and the 3D
    /// island is rebuilt for it.
    generation: u32,
}

impl Sim {
    /// A new campaign on the generated world, with every rule set the game uses.
    pub fn new(seed: u32) -> Self {
        Self {
            world: new_world(seed, Difficulty::Gentle),
            generation: 0,
        }
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    /// The world for a player's order. Only orders and the clock change it (CLAUDE.md, rule 9).
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    pub fn generation(&self) -> u32 {
        self.generation
    }

    /// A new game from the menu: a new island on `seed`, following one of its first adults, as
    /// the macroquad game does.
    ///
    /// The life is followed once Puerto is founded ([`Sim::founded`]): following is an order, and
    /// Puerto can only be founded before the first one.
    pub fn start(&mut self, seed: u32, difficulty: Difficulty) {
        self.replace(new_world(seed, difficulty));
    }

    /// Puerto stands (or the game had no founding): follow one of the first adults if nobody is
    /// followed yet, and build the island again, since founding moves Puerto on the map.
    pub fn founded(&mut self) {
        if self
            .world
            .campaign()
            .is_some_and(|campaign| campaign.followed().is_none())
        {
            if let Some(id) = first_adult(&self.world) {
                let _ = self.world.follow(id);
            }
        }
        self.generation += 1;
    }

    /// Play on `world` from now on: a loaded game or a new one.
    pub fn replace(&mut self, world: World) {
        self.world = world;
        self.generation += 1;
    }

    pub fn calendar(&self) -> Calendar {
        self.world.calendar()
    }

    fn advance_day(&mut self) {
        self.world.advance_day();
    }

    /// Lets the world live `days` days at once, as the clock would. For previews and captures.
    pub fn skip_days(&mut self, days: u32) {
        for _ in 0..days {
            self.advance_day();
        }
    }

    /// Where a town's hall stands in the 3D world, on top of its tile.
    pub fn town_point(&self, town: usize) -> Option<Vec3> {
        let terrain = self.world.campaign()?.terrain();
        let tile = terrain.towns.get(town)?.tile;
        let [x, z] = crate::relief::center(terrain, tile % terrain.width, tile / terrain.width);
        Some(Vec3::new(x, crate::relief::height(terrain, tile), z))
    }
}

/// The first grown-up of the first town, the life a new game follows.
pub fn first_adult(world: &World) -> Option<usize> {
    world
        .residents(0)
        .find(|&id| (18..65).contains(&world.person(id).age(world.month())))
        .or_else(|| world.villager(0, None))
}

/// How fast the host feeds days to the world.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct SimClock {
    pub speed: usize,
    /// Fraction of a day carried to the next frame.
    pub remainder: f32,
    /// Speed to come back to after a pause.
    pub resume: usize,
}

impl Default for SimClock {
    fn default() -> Self {
        Self {
            speed: 1,
            remainder: 0.0,
            resume: 1,
        }
    }
}

impl SimClock {
    pub fn set_speed(&mut self, speed: usize) {
        self.speed = speed.min(SPEEDS.len() - 1);
        if self.speed > 0 {
            self.resume = self.speed;
        }
    }

    pub fn toggle_pause(&mut self) {
        let next = if self.speed == 0 { self.resume } else { 0 };
        self.set_speed(next);
    }

    /// Whole days due this frame. Pure: elapsed time in, days out, nothing else read.
    pub fn due(&mut self, seconds: f32) -> u32 {
        if self.speed == 0 {
            return 0;
        }
        self.remainder += SPEEDS[self.speed] * seconds.clamp(0.0, MAX_FRAME);
        let days = (self.remainder as u32).min(MAX_DAYS_PER_FRAME);
        self.remainder -= days as f32;
        if days == MAX_DAYS_PER_FRAME {
            // A backlog past the cap is dropped, never paid back in a later burst.
            self.remainder = self.remainder.fract();
        }
        days
    }
}

pub fn advance_sim(time: Res<Time>, mut clock: ResMut<SimClock>, mut sim: ResMut<Sim>) {
    for _ in 0..clock.due(time.delta_secs()) {
        if sim.world.finished() {
            clock.set_speed(0);
            break;
        }
        sim.advance_day();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_follow_speed_and_carry_fractions() {
        let mut clock = SimClock::default();
        for _ in 0..3 {
            assert_eq!(clock.due(0.25), 0);
        }
        assert_eq!(clock.due(0.25), 1);
        assert_eq!(clock.due(5.0), 0, "a long frame counts as MAX_FRAME");
        let mut clock = SimClock::default();
        clock.set_speed(2);
        assert_eq!(clock.due(0.25), 1);
        assert!((clock.remainder - 0.75).abs() < 1e-6);
    }

    #[test]
    fn slow_frames_are_capped_and_the_backlog_dropped() {
        let mut clock = SimClock::default();
        clock.set_speed(4);
        assert_eq!(clock.due(10.0), MAX_DAYS_PER_FRAME);
        assert!(clock.remainder < 1.0);
        assert_eq!(clock.due(-3.0), 0);
    }

    #[test]
    fn pause_resumes_the_last_speed() {
        let mut clock = SimClock::default();
        clock.set_speed(3);
        clock.toggle_pause();
        assert_eq!(clock.speed, 0);
        assert_eq!(clock.due(1.0), 0);
        clock.toggle_pause();
        assert_eq!(clock.speed, 3);
        clock.set_speed(99);
        assert_eq!(clock.speed, SPEEDS.len() - 1);
    }
}
