//! The simulation inside Bevy: one `World` in a resource, advanced by the host clock.
//!
//! The world is pure (`strata-sim`); Bevy only passes elapsed time in. View systems read it as
//! `Res<Sim>`. Only `advance_sim` and player commands take `ResMut<Sim>` (CLAUDE.md, rule 9).
use bevy::prelude::*;
use strata_panels::menu::Beginning;
use strata_sim::calendar::Calendar;
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::{World, LONG_END_MONTH};

use crate::sky::DAY_SECONDS;

/// Days per real second at each speed: the same steps as the macroquad campaign, and after them
/// the slow one ([`LIVING`]), where a day lasts as long as the sky takes to turn once.
pub const SPEEDS: [f32; 6] = [0.0, 1.0, 7.0, 28.0, 112.0, 1.0 / DAY_SECONDS];
/// «Vivir el día»: the speed at which the calendar follows the hour, one day at each midnight.
pub const LIVING: usize = 5;
/// The hour a new or loaded game opens at: the hour is not saved.
pub const DAWN: f32 = 6.0;
/// At the living speed, what the followed life has to decide is shown from this hour on: a page
/// or a moment comes in the morning, not at the midnight that brought it.
pub const CARD_HOUR: f32 = 7.0;
/// Hours of the day shown that go by in a real second, at every speed that is not a pause.
const HOURS_A_SECOND: f32 = 24.0 / DAY_SECONDS;
/// At most this many days per frame, so a slow frame never stalls the game.
pub const MAX_DAYS_PER_FRAME: u32 = 12;
/// A frame longer than this counts as this long (a dragged window must not fast-forward a year).
pub const MAX_FRAME: f32 = 0.25;
pub const FOUNDERS: u32 = 1_100;

/// Rules on trial that a new game can add to the ones every game has.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Extras {
    /// Everyone has an inner life, and the sheet of the followed one a page for it (`--mente`).
    pub mind: bool,
}

/// A new game: the generated island, every rule set the game uses, and 200 years to live. A loaded
/// game keeps the length it was started with.
fn new_world(seed: u32, difficulty: Difficulty, extras: Extras) -> World {
    let options = CampaignOptions {
        psyche: extras.mind,
        // The catch with an owner, on trial: `STRATA_PESCA=1` starts a game with it.
        fish_trade: CampaignOptions::GAME.fish_trade || std::env::var_os("STRATA_PESCA").is_some(),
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
        Self::with(seed, Extras::default())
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
    /// The hour of the day shown, from 0 to 24: what the sky and the people are seen at. It runs
    /// at every speed and stands still in a pause. At the living speed the calendar follows it,
    /// and it waits at 24 until that day can be lived. Never saved: a world opens at [`DAWN`].
    pub hour: f32,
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
            hour: DAWN,
        }
    }
}

impl SimClock {
    /// The hour keeps its place whatever the speed; what was owed of a day is dropped when the
    /// living speed comes or goes, since there the hour is the only count.
    pub fn set_speed(&mut self, speed: usize) {
        let speed = speed.min(SPEEDS.len() - 1);
        if (speed == LIVING) != (self.speed == LIVING) {
            self.remainder = 0.0;
        }
        self.speed = speed;
        if self.speed > 0 {
            self.resume = self.speed;
        }
    }

    /// The day is being lived hour by hour: at the living speed, or paused out of it.
    pub fn living(&self) -> bool {
        self.speed == LIVING || (self.speed == 0 && self.resume == LIVING)
    }

    /// The minute of the day shown, 0 to 1439. Held at midnight it is still the last of its day.
    pub fn minute(&self) -> u16 {
        ((self.hour.max(0.0) * 60.0) as u16).min(1439)
    }

    /// Lets `seconds` go by on the hour, a long frame counting as [`MAX_FRAME`]. Pure. A pause
    /// stops it. At the living speed it never crosses midnight by itself: the calendar does
    /// (`advance_sim`), and until a day is lived the hour waits at 24.
    pub fn pass(&mut self, seconds: f32) {
        let living = self.living();
        if living && self.hour >= 24.0 {
            self.hour = 24.0;
            return;
        }
        if self.speed == 0 {
            return;
        }
        self.hour += seconds.clamp(0.0, MAX_FRAME) * HOURS_A_SECOND;
        if !living {
            self.hour = self.hour.rem_euclid(24.0);
        }
    }

    pub fn toggle_pause(&mut self) {
        let next = if self.speed == 0 { self.resume } else { 0 };
        self.set_speed(next);
    }

    /// Stops the days for something the followed life has to decide. What was still due is dropped;
    /// the hour stays.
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
    /// A pause of the player's own stays. The new world opens at dawn.
    fn forget(&mut self) {
        self.release();
        self.call = None;
        self.remainder = 0.0;
        self.hour = DAWN;
    }

    /// Whole days due this frame. Pure: elapsed time in, days out, nothing else read. None at the
    /// living speed, where a day is due at each midnight of the hour.
    pub fn due(&mut self, seconds: f32) -> u32 {
        if self.speed == 0 || self.speed == LIVING {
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

/// The hour of the day shown goes by. It is not the game's alone: it runs behind the menu, the
/// welcome and a load as the sky always did, so nothing gates it.
pub fn keep_hour(time: Res<Time>, mut clock: ResMut<SimClock>) {
    clock.pass(time.delta_secs());
}

/// At the living speed the calendar follows the hour: one day at each midnight, and none while
/// something waits.
fn live_by_the_hour(clock: &mut SimClock, sim: &mut ResMut<Sim>) {
    if sim.world.waiting() {
        // What a midnight brought is asked in the morning. Until then the hours go by, and no
        // day can: the next one is a midnight away.
        if clock.hour >= CARD_HOUR {
            clock.hold();
        }
        return;
    }
    if clock.hour < 24.0 {
        return;
    }
    if sim.world.finished() {
        clock.set_speed(0);
        return;
    }
    sim.advance_day();
    clock.hour -= 24.0;
    clock.held = false;
}

pub fn advance_sim(time: Res<Time>, mut clock: ResMut<SimClock>, mut sim: ResMut<Sim>) {
    if clock.speed == LIVING {
        live_by_the_hour(&mut clock, &mut sim);
        return;
    }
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
    fn every_game_shares_hands_names_people_and_has_owners() {
        let sim = Sim::new(7);
        let campaign = sim.world().campaign().unwrap();
        assert!(campaign.goods_enabled() && campaign.hands_enabled());
        assert!(campaign.posts_enabled() && campaign.holdings_enabled());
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

    /// The days a frame owed before the clock had an hour, to tell that the faster speeds kept
    /// theirs.
    fn due_before(speed: usize, remainder: &mut f32, seconds: f32) -> u32 {
        if speed == 0 {
            return 0;
        }
        *remainder += [0.0, 1.0, 7.0, 28.0, 112.0][speed] * seconds.clamp(0.0, 0.25);
        let days = (*remainder as u32).min(12);
        *remainder -= days as f32;
        if days == 12 {
            *remainder = remainder.fract();
        }
        days
    }

    #[test]
    fn the_faster_speeds_count_the_days_they_counted() {
        let frames = [0.016, 0.25, 0.1, 5.0, 0.033, -1.0, 0.2, 0.0167];
        for speed in 0..=4 {
            let mut clock = SimClock::default();
            clock.set_speed(speed);
            let mut remainder = 0.0;
            for turn in 0..4_000 {
                let seconds = frames[turn % frames.len()];
                clock.pass(seconds);
                assert_eq!(
                    clock.due(seconds),
                    due_before(speed, &mut remainder, seconds),
                    "speed {speed}, frame {turn}"
                );
                assert_eq!(clock.remainder, remainder);
            }
        }
    }

    #[test]
    fn the_hour_goes_round_in_three_minutes_at_every_speed() {
        assert_eq!(SPEEDS[LIVING] * DAY_SECONDS, 1.0);
        for speed in 1..SPEEDS.len() {
            let mut clock = SimClock::default();
            clock.set_speed(speed);
            assert_eq!((clock.hour, clock.minute()), (DAWN, 360), "dawn");
            // A minute and a half of frames: twelve hours.
            for _ in 0..360 {
                let before = clock.hour;
                clock.pass(0.25);
                assert!((clock.hour - before - 1.0 / 30.0).abs() < 1e-4, "no jump");
            }
            assert!((clock.hour - 18.0).abs() < 0.01, "{}", clock.hour);
            assert!((1079..=1080).contains(&clock.minute()));
            if speed == LIVING {
                continue;
            }
            // The faster speeds go through midnight by themselves: the days are not the hour's.
            for _ in 0..360 {
                clock.pass(0.25);
                assert!((0.0..24.0).contains(&clock.hour));
            }
            assert!((clock.hour - 6.0).abs() < 0.01, "{}", clock.hour);
        }
        // A long frame counts as the longest one, and time never runs back.
        let mut clock = SimClock::default();
        clock.pass(60.0);
        assert!((clock.hour - DAWN - MAX_FRAME * 24.0 / DAY_SECONDS).abs() < 1e-4);
        let before = clock.hour;
        clock.pass(-3.0);
        assert_eq!(clock.hour, before);
    }

    #[test]
    fn a_pause_stops_the_hour_and_play_takes_it_up_where_it_was() {
        for speed in 1..SPEEDS.len() {
            let mut clock = SimClock::default();
            clock.set_speed(speed);
            for _ in 0..40 {
                clock.pass(0.25);
            }
            clock.toggle_pause();
            let stopped = clock.hour;
            assert!(stopped > DAWN + 1.0);
            for _ in 0..400 {
                clock.pass(0.25);
            }
            assert_eq!(clock.hour, stopped);
            assert_eq!(
                clock.living(),
                speed == LIVING,
                "a pause keeps the kind of day"
            );
            clock.toggle_pause();
            clock.pass(0.25);
            assert!(clock.hour > stopped && clock.hour - stopped < 0.04);
        }
    }

    #[test]
    fn at_the_living_speed_no_day_is_due_and_the_hour_waits_at_midnight() {
        let mut clock = SimClock::default();
        clock.set_speed(LIVING);
        assert!(clock.living());
        // Nobody lives the day here: four minutes of frames, and it is still that day's midnight.
        for _ in 0..960 {
            assert_eq!(clock.due(0.25), 0);
            clock.pass(0.25);
            assert!(clock.hour < 24.04);
        }
        assert_eq!((clock.hour, clock.minute()), (24.0, 1439));
        assert_eq!(clock.remainder, 0.0);
        clock.toggle_pause();
        clock.pass(0.25);
        assert_eq!((clock.hour, clock.living()), (24.0, true));
        // A faster speed has days of its own, and takes the hour on.
        clock.set_speed(1);
        assert!(!clock.living());
        clock.pass(0.25);
        assert!(clock.hour > 0.0 && clock.hour < 0.04, "{}", clock.hour);
    }

    #[test]
    fn the_living_speed_comes_and_goes_without_moving_the_hour() {
        let mut clock = SimClock::default();
        clock.set_speed(2);
        clock.pass(0.1);
        assert_eq!(clock.due(0.1), 0);
        assert!(clock.remainder > 0.5);
        let hour = clock.hour;
        clock.set_speed(LIVING);
        assert_eq!((clock.hour, clock.remainder), (hour, 0.0));
        clock.set_speed(3);
        assert_eq!((clock.hour, clock.remainder), (hour, 0.0));
        // Between two of the faster speeds what was owed of a day is kept, as it was.
        clock.due(0.01);
        let owed = clock.remainder;
        clock.set_speed(2);
        assert_eq!(clock.remainder, owed);
    }

    #[test]
    fn the_hour_outlives_a_card_and_a_new_world_opens_at_dawn() {
        let mut clock = SimClock::default();
        clock.set_speed(LIVING);
        for _ in 0..100 {
            clock.pass(0.25);
        }
        let hour = clock.hour;
        clock.hold();
        assert_eq!((clock.speed, clock.hour, clock.living()), (0, hour, true));
        clock.pass(0.25);
        clock.release();
        assert_eq!((clock.speed, clock.hour), (LIVING, hour));
        clock.forget();
        assert_eq!(
            (clock.speed, clock.hour, clock.minute()),
            (LIVING, DAWN, 360)
        );
    }

    /// The clock and a world alone, a quarter of a second a frame.
    fn app(seed: u32) -> App {
        let mut app = App::new();
        let frame = std::time::Duration::from_millis(250);
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(frame))
            .insert_resource(Sim::new(seed))
            .insert_resource(SimClock::default())
            .add_systems(Update, (keep_hour, advance_sim).chain());
        // The first frame has no length yet.
        app.update();
        app
    }

    #[test]
    fn a_lived_day_takes_three_minutes_and_turns_at_midnight() {
        let mut app = app(7);
        app.world_mut().resource_mut::<SimClock>().set_speed(LIVING);
        let day = |app: &App| app.world().resource::<Sim>().calendar().day_index;
        let mut turned = Vec::new();
        for frame in 0..2_160 {
            let (today, before) = (day(&app), *app.world().resource::<SimClock>());
            app.update();
            let clock = *app.world().resource::<SimClock>();
            if day(&app) == today {
                let gone = clock.hour - before.hour;
                assert!((gone - 1.0 / 30.0).abs() < 1e-4, "frame {frame}: {gone}");
                assert!(
                    clock.hour < 24.0,
                    "a day is lived the frame its midnight comes"
                );
                continue;
            }
            assert_eq!(day(&app), today + 1, "one day at each midnight");
            assert!(before.hour > 23.96, "frame {frame}: {}", before.hour);
            assert!((0.0..0.04).contains(&clock.hour), "{}", clock.hour);
            assert!(clock.minute() < 3);
            assert_eq!((clock.speed, clock.remainder), (LIVING, 0.0));
            turned.push(frame);
        }
        // From dawn the first midnight is eighteen hours away, and then one every three minutes.
        assert_eq!(turned.len(), 3, "{turned:?}");
        assert!((538..=541).contains(&turned[0]), "{turned:?}");
        for pair in turned.windows(2) {
            assert!((719..=721).contains(&(pair[1] - pair[0])), "{turned:?}");
        }
    }
}
