//! The simulation inside Bevy: one `World` in a resource, advanced by the host clock.
//!
//! The world is pure (`strata-sim`); Bevy only passes elapsed time in. View systems read it as
//! `Res<Sim>`. Only `advance_sim` and player commands take `ResMut<Sim>` (CLAUDE.md, rule 9).
use bevy::prelude::*;
use strata_panels::menu::Beginning;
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

/// Rules on trial that a new game can add to the ones every game has.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Extras {
    /// The followed life plans its years and is asked things, surprises,
    /// promotions and the people they know included (`--decisiones`).
    pub choices: bool,
    /// People head each post of a town (`--gobierno`).
    pub govern: bool,
    /// Everyone has an inner life, and the sheet of the followed one a page for it (`--mente`).
    pub mind: bool,
    /// People also follow the ladders of the land and of the posts of a town (`--carreras`).
    pub careers: bool,
    /// Every field and house has an owner (`--propiedad`).
    pub property: bool,
}

/// A new game: the generated island, every rule set the game uses, and 200 years to live. A loaded
/// game keeps the length it was started with.
fn new_world(seed: u32, difficulty: Difficulty, extras: Extras) -> World {
    let options = CampaignOptions {
        choices: extras.choices,
        // On trial with `choices`: five more things people decide, and who rises in a trade.
        surprises: extras.choices,
        promotions: extras.choices,
        posts: extras.govern,
        // Also on trial: being born, and what childhood leaves behind.
        childhood: extras.choices,
        childhood_surprises: extras.choices,
        // Why each thinks what they do of whom they know, which only the inner life keeps.
        psyche: extras.mind || extras.choices,
        land: extras.careers,
        offices: extras.careers,
        holdings: extras.property || CampaignOptions::GAME.holdings,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(seed, FOUNDERS, difficulty, options);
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
    /// What new games add to the usual rules.
    extras: Extras,
}

impl Sim {
    /// A new campaign on the generated world, with every rule set the game uses.
    pub fn new(seed: u32) -> Self {
        Self::with_choices(seed, false)
    }

    /// The same, saying whether the followed life decides (the `choices`, `surprises` and
    /// `promotions` rules).
    pub fn with_choices(seed: u32, choices: bool) -> Self {
        Self::with(
            seed,
            Extras {
                choices,
                ..default()
            },
        )
    }

    /// The same, with the rules on trial that new games are to have.
    pub fn with(seed: u32, extras: Extras) -> Self {
        Self {
            world: new_world(seed, Difficulty::Gentle, extras),
            generation: 0,
            extras,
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
        self.replace(new_world(seed, difficulty, self.extras));
    }

    /// Puerto stands (or the game had no founding): follow one of the first adults if nobody is
    /// followed yet, and build the island again, since founding moves Puerto on the map.
    pub fn founded(&mut self) {
        self.founded_with(Beginning::Grown);
    }

    /// The same, with a first life of the age the player asked for: nobody at all when it is still
    /// to be born.
    pub fn founded_with(&mut self, beginning: Beginning) {
        if self
            .world
            .campaign()
            .is_some_and(|campaign| campaign.followed().is_none())
        {
            let first = match beginning {
                Beginning::Grown => first_adult(&self.world),
                Beginning::Young => first_young(&self.world),
                Beginning::Birth => None,
            };
            if let Some(id) = first {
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

/// Someone of Puerto a few years short of their first trade, or an adult when there is nobody.
fn first_young(world: &World) -> Option<usize> {
    world
        .residents(0)
        .find(|&id| (11..15).contains(&world.person(id).age(world.month())))
        .or_else(|| first_adult(world))
}

/// How fast the host feeds days to the world.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct SimClock {
    pub speed: usize,
    /// Fraction of a day carried to the next frame.
    pub remainder: f32,
    /// Speed to come back to after a pause.
    pub resume: usize,
    /// The world stopped the days because the followed life has something to decide.
    pub held: bool,
    /// Its sheet has to be put on screen.
    pub call: Option<Call>,
}

/// Why the sheet of what waits has to be on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call {
    /// The days have just stopped for it.
    New,
    /// The player pressed play while it waits.
    Again,
}

impl Default for SimClock {
    fn default() -> Self {
        Self {
            speed: 1,
            remainder: 0.0,
            resume: 1,
            held: false,
            call: None,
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

    /// Stops the days for something the followed life has to decide. What was still due is dropped.
    fn hold(&mut self) {
        self.set_speed(0);
        self.remainder = 0.0;
        self.call = Some(if self.held { Call::Again } else { Call::New });
        self.held = true;
    }

    /// What waited is decided: the days go on as they went, if it was the world that stopped them.
    pub fn release(&mut self) {
        if std::mem::take(&mut self.held) {
            self.set_speed(self.resume);
        }
    }

    /// Another world is in play: what the last one was waiting for is no longer anybody's business.
    /// A pause of the player's own stays.
    fn forget(&mut self) {
        self.release();
        self.call = None;
        self.remainder = 0.0;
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

/// A game left with a decision waiting must not hold the days of the next one, new or loaded.
pub fn forget_the_last_world(
    sim: Res<Sim>,
    mut clock: ResMut<SimClock>,
    mut seen: Local<Option<u32>>,
) {
    let now = Some(sim.generation());
    if std::mem::replace(&mut *seen, now).is_some_and(|last| Some(last) != now) {
        clock.forget();
    }
}

pub fn advance_sim(time: Res<Time>, mut clock: ResMut<SimClock>, mut sim: ResMut<Sim>) {
    // Asked before every day, not every frame: no speed runs past a birthday or a moment.
    if clock.speed > 0 && sim.world.waiting() {
        clock.hold();
        return;
    }
    for _ in 0..clock.due(time.delta_secs()) {
        if sim.world.finished() {
            clock.set_speed(0);
            break;
        }
        sim.advance_day();
        clock.held = false;
        if sim.world.waiting() {
            clock.hold();
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_game_shares_hands_and_makes_goods() {
        for govern in [false, true] {
            let sim = Sim::with(
                7,
                Extras {
                    govern,
                    ..default()
                },
            );
            let campaign = sim.world().campaign().unwrap();
            assert!(campaign.goods_enabled() && campaign.hands_enabled());
            assert_eq!(campaign.posts_enabled(), govern);
        }
    }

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
