//! The sky: a sun, a moon, planets and stars that move as they do, and the light they give.
//!
//! The astronomy is worked out from the island's date. The year has 336 days and the month 28,
//! so the moon is new on the first of every month and full in the middle of it. The island lies
//! in the southern half of its world: the sun crosses the north of the sky, high in summer and
//! low in winter, and the stars turn round the south pole.
//!
//! What it decides, everything else follows. The one directional light is the sun by day and
//! the moon by night, so shadows, relief, highlights, rims, the light through leaves, caustics
//! and shafts in the fog turn with it; and the light's color and the color of the shade go to
//! the shader through the light itself and the ambient light. The sea mirrors the dome.
//!
//! A game day lasts a second or less, and a sky that kept that time would flash. So the sky has
//! a slow day (`DAY_SECONDS`), whose hour the game's clock keeps (`SimClock::hour`): at the
//! faster speeds it goes by on its own, and at the living speed it is the day being lived, so the
//! date turns at the sky's midnight. Its season follows the island's date smoothly, and at each
//! of its noons it takes the moon of the date it is.
use std::f32::consts::{PI, TAU};

use bevy::asset::embedded_asset;
use bevy::light::{GlobalAmbientLight, NotShadowCaster};
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use crate::camera::Orbit;
use crate::hd2d::HdLook;
use crate::sim::{Sim, SimClock};

const YEAR: f32 = 336.0;
const MONTH: f32 = 28.0;
/// The island's latitude, south.
const LATITUDE: f32 = -0.66;
/// The tilt of the world's axis, and of the moon's path against the sun's: twice the real one,
/// since discs drawn this large would otherwise cross every few months.
const TILT: f32 = 0.409;
const MOON_TILT: f32 = 0.19;
/// The moon's path turns round once in this many years, which is what spaces eclipses out.
const NODE_YEARS: f32 = 18.6;
/// Radius of the sun and the moon as drawn, in radians: larger than life, to be read in art
/// pixels.
pub const SUN_SIZE: f32 = 0.026;
pub const MOON_SIZE: f32 = 0.028;
/// Real seconds in one day of the sky while the game runs.
pub const DAY_SECONDS: f32 = 180.0;
/// The light of a clear morning, as the view had it before there was a sky: for the catalog and
/// for the plain look.
const STEADY: Vec3 = Vec3::new(-30.0, 40.0, -18.0);

/// Planets: size of the orbit (the island's world is 1), years to go round it, color.
const PLANETS: [(f32, f32, Vec3); 3] = [
    (0.72, 0.615, Vec3::new(1.0, 0.98, 0.90)),
    (1.52, 1.88, Vec3::new(1.0, 0.62, 0.42)),
    (5.20, 11.86, Vec3::new(1.0, 0.90, 0.74)),
];

/// The sky at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    /// Towards the sun and the moon, whether they are up or not (x east, y up, z south).
    pub sun: Vec3,
    pub moon: Vec3,
    pub planets: [Vec3; 3],
    /// Turns a direction among the stars into one over the island.
    pub stars: Mat3,
    /// How much of the moon's face is lit, 0 new to 1 full.
    pub lit_moon: f32,
    /// How much of the sun the moon covers.
    pub eclipse: f32,
}

/// The light the sky gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    /// Towards what gives it: the sun, or the moon at night.
    pub from: Vec3,
    /// Color of what it falls on, and of what lies in the shade.
    pub sunlit: Vec3,
    pub shade: Vec3,
    /// How much the light tells from the shade: 1 at noon, 0 when neither sun nor moon is up.
    pub direct: f32,
}

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A point of the ecliptic (longitude, latitude) among the stars.
fn ecliptic(longitude: f32, latitude: f32) -> Vec3 {
    let (sl, cl) = longitude.sin_cos();
    let (sb, cb) = latitude.sin_cos();
    let (st, ct) = TILT.sin_cos();
    let (x, y, z) = (cb * cl, cb * sl, sb);
    Vec3::new(x, y * ct - z * st, y * st + z * ct)
}

/// Which way the sun stands along the ecliptic on a day: spring in the south begins at half a
/// turn.
fn sun_longitude(day: f32) -> f32 {
    PI + TAU * (day / YEAR).rem_euclid(1.0)
}

impl Sky {
    /// The sky over the island: `season` is the day of the year (it may run past one) and
    /// `moon_day` the day the moon is taken from; both from 0. `hour` runs 0 to 24.
    pub fn at(season: f32, moon_day: f32, hour: f32) -> Self {
        let sun_at = sun_longitude(season);
        // The stars overhead: the sun's own place, turned by the hours since noon.
        let turn = sun_at + (hour - 12.0) / 24.0 * TAU;
        let (st, ct) = turn.sin_cos();
        let (sl, cl) = LATITUDE.sin_cos();
        // For a star (x, y, z): how far it is past the meridian to the west, and along it.
        let along = Vec3::new(ct, st, 0.0);
        let west = Vec3::new(st, -ct, 0.0);
        let pole = Vec3::Z;
        let up = along * cl + pole * sl;
        let south = along * sl - pole * cl;
        let stars = Mat3::from_cols(-west, up, south).transpose();

        let age = TAU * (moon_day / MONTH).rem_euclid(1.0);
        let moon_at = sun_at + age;
        // Set so that no game opens in the dark of an eclipse.
        let node = 1.4 - TAU * moon_day / (YEAR * NODE_YEARS);
        let moon = ecliptic(moon_at, MOON_TILT * (moon_at - node).sin());
        let sun = ecliptic(sun_at, 0.0);
        let years = season / YEAR;
        let home = Vec2::from_angle(sun_at + PI);
        let planets = PLANETS.map(|(size, period, _)| {
            let there = Vec2::from_angle(TAU * years / period + size * 2.0) * size;
            let seen = there - home;
            stars * ecliptic(seen.y.atan2(seen.x), 0.0)
        });
        let apart = sun.angle_between(moon);
        Self {
            sun: stars * sun,
            moon: stars * moon,
            planets,
            stars,
            lit_moon: (1.0 - age.cos()) / 2.0,
            eclipse: 1.0 - smooth((MOON_SIZE - SUN_SIZE).abs(), MOON_SIZE + SUN_SIZE, apart),
        }
    }

    /// The light it gives: white by day, copper with the sun low, blue under the moon.
    pub fn light(&self) -> Light {
        let high = self.sun.y;
        let night = Vec3::new(0.20, 0.27, 0.46);
        let dusk = Vec3::new(0.62, 0.55, 0.68);
        let day = (1.0 - 0.75 * self.eclipse) * Vec3::ONE;
        let shade = if high < -0.03 {
            night.lerp(dusk, smooth(-0.24, -0.03, high))
        } else {
            dusk.lerp(day.max(night), smooth(-0.03, 0.26, high))
        };
        let copper = Vec3::new(1.18, 0.68, 0.38);
        let sunlight = copper.lerp(Vec3::ONE, smooth(0.0, 0.34, high)) * day;
        let by_sun = smooth(-0.02, 0.09, high) * (1.0 - 0.95 * self.eclipse);
        // The moon only counts once the sun is well down.
        let by_moon = smooth(0.0, 0.16, self.moon.y) * self.lit_moon * smooth(-0.03, -0.14, high);
        let (from, sunlit, direct) = if high > -0.03 {
            (self.sun, sunlight, by_sun)
        } else {
            let moonlight = shade + Vec3::new(0.30, 0.36, 0.44);
            (self.moon, moonlight, by_moon * 0.9)
        };
        // A light at the very horizon would throw shadows without end: it is held a little up.
        let from = Vec3::new(from.x, from.y.max(0.17), from.z).normalize();
        Light {
            from,
            sunlit: shade.lerp(sunlit, direct),
            shade,
            direct,
        }
    }
}

impl Light {
    /// The even morning light of the catalog and the plain look.
    pub fn steady() -> Self {
        Self {
            from: STEADY.normalize(),
            sunlit: Vec3::ONE,
            shade: Vec3::ONE,
            direct: 1.0,
        }
    }
}

/// The time the sky keeps.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct SkyClock {
    pub hour: f32,
    /// Day the season is taken from, drawn smoothly after the island's date.
    pub season: f32,
    /// Day the moon is taken from, renewed each noon of the sky.
    pub moon_day: f32,
    /// Held at its hour, for captures (`--hora`).
    pub held: bool,
    started: bool,
}

impl Default for SkyClock {
    fn default() -> Self {
        Self {
            hour: 9.0,
            season: 0.0,
            moon_day: 0.0,
            held: false,
            started: false,
        }
    }
}

impl SkyClock {
    pub fn held_at(hour: f32) -> Self {
        Self {
            hour: hour.rem_euclid(24.0),
            held: true,
            ..Self::default()
        }
    }

    /// Lets `seconds` go by, with the island on day `today`. Paused, the sky stands still too.
    pub fn pass(&mut self, seconds: f32, today: f32, paused: bool) {
        // The first look, another game or a held hour: the sky of that very date.
        if !self.started || self.held || today < self.season - 60.0 {
            self.started = true;
            (self.season, self.moon_day) = (today, today);
            return;
        }
        if paused {
            return;
        }
        let seconds = seconds.clamp(0.0, 0.25);
        self.season += (today - self.season) * (seconds / 3.0);
        let before = self.hour;
        self.hour += seconds * 24.0 / DAY_SECONDS;
        if before < 12.0 && self.hour >= 12.0 {
            self.moon_day = today;
        }
        self.hour = self.hour.rem_euclid(24.0);
    }

    /// The same, with the hour kept by the game's clock (`SimClock::hour`) instead of counted
    /// here: season and moon follow as in [`SkyClock::pass`], and the moon is renewed when that
    /// hour goes through noon.
    pub fn follow(&mut self, hour: f32, seconds: f32, today: f32, paused: bool) {
        let before = self.hour;
        self.pass(seconds, today, paused);
        // Waiting at midnight for its day to be lived, the game's hour reads 24.
        let hour = hour.rem_euclid(24.0);
        if before < 12.0 && hour >= 12.0 {
            self.moon_day = today;
        }
        self.hour = hour;
    }

    pub fn sky(&self) -> Sky {
        // In steps, like the rest of the motion, so that shadows do not crawl every frame.
        let hour = (self.hour * 40.0).floor() / 40.0;
        Sky::at(self.season, self.moon_day, hour)
    }
}

/// Uniforms of `sky.wesl`.
#[derive(Clone, Copy, Debug, ShaderType)]
pub struct Dome {
    /// Turns a direction over the island into one among the stars, by columns.
    pub to_stars: [Vec4; 3],
    /// xyz: towards it, w: its radius.
    pub sun: Vec4,
    pub moon: Vec4,
    /// xyz: towards each planet, and its color.
    pub planets: [Vec4; 3],
    pub planet_colors: [Vec4; 3],
    /// rgb: light of the shade, w: how far eclipsed the sun is.
    pub shade: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct SkyMaterial {
    #[uniform(0)]
    pub dome: Dome,
}

impl Material for SkyMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://strata_bevy/shaders/sky.wesl".into()
    }

    // The ink reads an empty depth behind every silhouette, as it did before there was a sky.
    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Seen from inside, and in the mirror from the other side.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

impl Dome {
    fn of(sky: &Sky, light: &Light) -> Self {
        let back = sky.stars.transpose();
        Self {
            to_stars: [back.x_axis, back.y_axis, back.z_axis].map(|axis| axis.extend(0.0)),
            sun: sky.sun.extend(SUN_SIZE),
            moon: sky.moon.extend(MOON_SIZE),
            planets: sky.planets.map(|at| at.extend(0.0)),
            planet_colors: PLANETS.map(|(_, _, color)| color.extend(1.0)),
            shade: light.shade.extend(sky.eclipse),
        }
    }
}

/// The dome over the island; it goes where the camera goes.
#[derive(Component)]
pub struct SkyDome;

pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/sky.wesl");
        app.add_plugins(MaterialPlugin::<SkyMaterial>::default())
            .init_resource::<SkyClock>()
            .add_systems(Startup, raise_dome)
            // After the clock, so that the date turns at the very midnight the sky shows; before
            // the people, who in a capture are seen at the hour its sky is held at.
            .add_systems(
                Update,
                (keep_time, shine)
                    .chain()
                    .after(crate::sim::advance_sim)
                    .before(crate::people::show_people),
            )
            .add_systems(PostUpdate, carry_dome);
    }
}

fn raise_dome(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SkyMaterial>>,
) {
    let sky = SkyClock::default().sky();
    commands.spawn((
        SkyDome,
        Mesh3d(meshes.add(Sphere::new(800.0).mesh().uv(48, 24))),
        MeshMaterial3d(materials.add(SkyMaterial {
            dome: Dome::of(&sky, &sky.light()),
        })),
        NotShadowCaster,
        Transform::default(),
    ));
}

/// One hour for all that is seen: the sky shows the game's, so that at the living speed the date
/// turns at the sky's midnight. A sky held at its hour (a capture's `--hora`) gives it to the game
/// instead, and people are seen at that hour too.
fn keep_time(
    time: Res<Time>,
    sim: Res<Sim>,
    mut game: ResMut<SimClock>,
    mut clock: ResMut<SkyClock>,
) {
    let today = sim.calendar().day_index as f32;
    let paused = game.speed == 0;
    if clock.held {
        clock.pass(time.delta_secs(), today, paused);
        if game.hour != clock.hour {
            game.hour = clock.hour;
        }
    } else {
        clock.follow(game.hour, time.delta_secs(), today, paused);
    }
}

/// Hands the light of the sky to the scene. The color of what is lit travels in the light's own
/// color, that of the shade in the ambient light's, and how strong the light is in its alpha.
fn shine(
    clock: Res<SkyClock>,
    look: Res<HdLook>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut lights: Query<(&mut DirectionalLight, &mut Transform)>,
    domes: Query<&MeshMaterial3d<SkyMaterial>>,
    mut materials: ResMut<Assets<SkyMaterial>>,
    mut last: Local<Option<(Sky, Light)>>,
) {
    let sky = clock.sky();
    let light = if look.enabled {
        sky.light()
    } else {
        Light::steady()
    };
    for (mut lamp, mut at) in &mut lights {
        let color = Color::linear_rgb(light.sunlit.x, light.sunlit.y, light.sunlit.z);
        if lamp.color != color || lamp.illuminance != 1.0 {
            lamp.color = color;
            lamp.illuminance = 1.0;
        }
        let want = Transform::from_translation(light.from * 50.0).looking_at(Vec3::ZERO, Vec3::Y);
        if *at != want {
            *at = want;
        }
    }
    if *last == Some((sky, light)) {
        return;
    }
    *last = Some((sky, light));
    let s = light.shade;
    ambient.color = Color::linear_rgba(s.x, s.y, s.z, light.direct);
    ambient.brightness = 1.0;
    for dome in &domes {
        if let Some(mut material) = materials.get_mut(&dome.0) {
            material.dome = Dome::of(&sky, &light);
        }
    }
}

type OnlyDome = (With<SkyDome>, Without<Orbit>);

fn carry_dome(eyes: Query<&Transform, With<Orbit>>, mut domes: Query<&mut Transform, OnlyDome>) {
    let Ok(eye) = eyes.single() else {
        return;
    };
    for mut dome in &mut domes {
        let at = Vec3::new(eye.translation.x, 0.0, eye.translation.z);
        if dome.translation != at {
            dome.translation = at;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noon(day: f32) -> Sky {
        Sky::at(day, day, 12.0)
    }

    #[test]
    fn the_sun_rises_in_the_east_and_crosses_the_north() {
        let hours = |h: f32| Sky::at(0.0, 0.0, h).sun;
        // An equinox: up at six in the east, down at six in the west, whatever the latitude.
        assert!(hours(6.0).y.abs() < 0.02 && hours(6.0).x > 0.95);
        assert!(hours(18.0).y.abs() < 0.02 && hours(18.0).x < -0.95);
        assert!(hours(12.0).y > 0.7 && hours(12.0).z < -0.5, "noon is north");
        assert!(hours(0.0).y < -0.7, "midnight has no sun");
        for h in 0..48 {
            assert!((hours(h as f32 / 2.0).length() - 1.0).abs() < 1e-4);
        }
    }

    #[test]
    fn summer_days_are_high_and_long_and_winter_ones_low_and_short() {
        let daylight = |day: f32| {
            (0..240)
                .filter(|&k| Sky::at(day, day, k as f32 / 10.0).sun.y > 0.0)
                .count() as f32
                / 10.0
        };
        // The year begins with spring: midsummer a quarter in, midwinter at three quarters.
        assert!(noon(84.0).sun.y > noon(0.0).sun.y && noon(0.0).sun.y > noon(252.0).sun.y);
        assert!(daylight(84.0) > 14.0 && daylight(252.0) < 10.0);
        assert!((daylight(0.0) - 12.0).abs() < 0.5 && (daylight(168.0) - 12.0).abs() < 0.5);
    }

    #[test]
    fn the_moon_goes_through_its_phases_once_a_month() {
        assert!(noon(0.0).lit_moon < 0.01, "new on the first");
        assert!(noon(14.0).lit_moon > 0.99, "full in the middle");
        assert!((noon(7.0).lit_moon - 0.5).abs() < 0.01);
        // A full moon stands against the sun: it rises as the sun sets.
        let dusk = Sky::at(14.0, 14.0, 18.0);
        assert!(dusk.sun.dot(dusk.moon) < -0.98);
        assert!(
            Sky::at(14.0, 14.0, 0.0).moon.y > 0.5,
            "and is high at midnight"
        );
        // A new one goes with the sun.
        assert!(noon(28.0).sun.dot(noon(28.0).moon) > 0.98);
    }

    #[test]
    fn eclipses_come_at_new_moon_and_not_at_every_one() {
        let years = 19;
        let covered: Vec<f32> = (0..years * 12)
            .map(|m| noon(m as f32 * MONTH).eclipse)
            .collect();
        let deep = covered.iter().filter(|&&c| c > 0.8).count();
        assert!(
            deep > 0 && deep < covered.len() / 3,
            "{deep} of {}",
            covered.len()
        );
        assert_eq!(covered[0], 0.0, "no game opens in an eclipse");
        for day in 0..YEAR as u32 {
            let sky = noon(day as f32);
            assert!(sky.eclipse == 0.0 || sky.lit_moon < 0.05, "day {day}");
        }
    }

    #[test]
    fn stars_keep_their_places_and_turn_a_little_further_each_night() {
        let sky = Sky::at(40.0, 40.0, 22.0);
        assert!(
            (sky.stars.determinant() - 1.0).abs() < 1e-4,
            "it turns, it does not flip"
        );
        // The south pole of the sky stands still, as high as the island is far south.
        let pole = |hour: f32| Sky::at(40.0, 40.0, hour).stars * Vec3::NEG_Z;
        assert!(pole(1.0).distance(pole(13.0)) < 1e-4);
        assert!((pole(1.0).y - LATITUDE.abs().sin()).abs() < 1e-3 && pole(1.0).z > 0.0);
        // The same hour half a year on shows the other half of the sky.
        let there = Sky::at(208.0, 208.0, 22.0).stars * Vec3::X;
        assert!((sky.stars * Vec3::X).with_y(0.0).dot(there.with_y(0.0)) < 0.0);
        // Planets keep near the path of the sun.
        for planet in sky.planets {
            let among = sky.stars.transpose() * planet;
            assert!(among.z.abs() <= TILT.sin() + 1e-3);
        }
    }

    #[test]
    fn the_light_follows_the_sky_without_jumps() {
        let bright = Sky::at(84.0, 98.0, 12.0).light();
        assert!(bright.direct > 0.99 && (bright.sunlit - Vec3::ONE).length() < 0.05);
        assert!(
            (bright.shade - Vec3::ONE).length() < 0.05,
            "noon is the look as it was"
        );
        let set = Sky::at(0.0, 0.0, 17.4).light();
        assert!(
            set.sunlit.x > set.sunlit.z * 1.5,
            "copper at sunset: {set:?}"
        );
        let full = Sky::at(14.0, 14.0, 0.0).light();
        let new = Sky::at(0.0, 0.0, 0.0).light();
        assert!(full.direct > 0.7 && new.direct < 0.05);
        assert!(full.sunlit.z > full.sunlit.x && full.sunlit.x > new.sunlit.x);
        assert!(
            new.shade.min_element() > 0.15,
            "a dark night can still be read"
        );
        for day in [0.0, 7.0, 14.0, 84.0, 252.0] {
            let mut last = Sky::at(day, day, 0.0).light();
            for k in 1..=960 {
                let now = Sky::at(day, day, k as f32 / 40.0).light();
                assert!(
                    (now.shade - last.shade).length() < 0.05,
                    "day {day} step {k}"
                );
                assert!(
                    (now.sunlit - last.sunlit).length() < 0.12,
                    "day {day} step {k}"
                );
                // It passes from the sun to the moon while neither casts a shadow.
                if now.from.dot(last.from) < 0.9 {
                    assert!(now.direct < 0.05 && last.direct < 0.05);
                }
                assert!(now.from.y >= 0.16 && now.from.is_finite());
                last = now;
            }
        }
    }

    #[test]
    fn the_sky_keeps_a_slow_day_whatever_the_speed_of_the_game() {
        let mut clock = SkyClock::default();
        clock.pass(0.1, 500.0, false);
        assert_eq!(
            (clock.season, clock.moon_day),
            (500.0, 500.0),
            "it opens on the date"
        );
        // A minute at sixty days a second: a third of a day of sky, and no step to be seen.
        let mut today = 500.0;
        let from = clock.hour;
        for _ in 0..600 {
            today += 6.0;
            let before = clock.hour;
            clock.pass(0.1, today, false);
            assert!((clock.hour - before).rem_euclid(24.0) < 0.02);
        }
        assert!(((clock.hour - from) - 8.0).abs() < 0.1);
        assert!(today - clock.season < 200.0, "the season keeps up");
        assert!(
            clock.moon_day > 500.0,
            "a noon went by, and took a new moon"
        );
        let paused = clock;
        clock.pass(5.0, today, true);
        assert_eq!(clock, paused);
        // Another game starts from its own date; a held hour stays.
        clock.pass(0.1, 3.0, false);
        assert_eq!(clock.season, 3.0);
        let mut held = SkyClock::held_at(23.0);
        held.pass(9.0, 77.0, false);
        held.pass(9.0, 78.0, false);
        assert_eq!((held.hour, held.season), (23.0, 78.0));
    }

    /// The game's clock, a world and the sky alone, a quarter of a second a frame.
    fn app(sky: SkyClock) -> App {
        use crate::sim::{advance_sim, keep_hour};
        let mut app = App::new();
        let frame = std::time::Duration::from_millis(250);
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(frame))
            .insert_resource(Sim::new(7))
            .insert_resource(SimClock::default())
            .insert_resource(sky)
            .add_systems(Update, (keep_hour, advance_sim, keep_time).chain());
        // The first frame has no length yet.
        app.update();
        app
    }

    fn clocks(app: &App) -> (SimClock, SkyClock) {
        let world = app.world();
        (*world.resource::<SimClock>(), *world.resource::<SkyClock>())
    }

    #[test]
    fn the_sky_shows_the_hour_of_the_game_at_every_speed_and_never_jumps() {
        use crate::sim::{DAWN, LIVING, SPEEDS};
        let mut app = app(SkyClock::default());
        let (game, sky) = clocks(&app);
        assert!((game.hour - DAWN).abs() < 0.04, "a game opens at dawn");
        assert_eq!(sky.hour, game.hour);
        let day = |app: &App| app.world().resource::<Sim>().calendar().day_index;
        // Each speed in turn, the living one last and through two of its midnights.
        for speed in (1..SPEEDS.len()).chain([0, LIVING]) {
            let frames = if speed == LIVING { 800 } else { 30 };
            app.world_mut().resource_mut::<SimClock>().set_speed(speed);
            for _ in 0..frames {
                let (today, before) = (day(&app), clocks(&app).1);
                app.update();
                let (game, sky) = clocks(&app);
                assert_eq!(sky.hour, game.hour.rem_euclid(24.0), "speed {speed}");
                let gone = (sky.hour - before.hour).rem_euclid(24.0);
                if speed == 0 {
                    assert_eq!(gone, 0.0, "a pause holds the sky");
                } else {
                    assert!((gone - 1.0 / 30.0).abs() < 1e-3, "speed {speed}: {gone}");
                }
                if speed == LIVING {
                    // The date turns as the sky goes through midnight, and at no other hour.
                    assert_eq!(day(&app) > today, sky.hour < before.hour);
                }
            }
        }
        let (game, sky) = clocks(&app);
        assert!(day(&app) > 300, "the faster speeds lived their days");
        assert!(sky.moon_day > 300.0, "noons went by, and took a new moon");
        assert!(game.hour > 1.0 && game.hour < 24.0);
    }

    #[test]
    fn a_sky_held_at_its_hour_gives_it_to_the_game() {
        use crate::sim::LIVING;
        let mut app = app(SkyClock::held_at(15.5));
        assert_eq!(clocks(&app).0.hour, 15.5);
        let today = app.world().resource::<Sim>().calendar().day_index;
        app.world_mut().resource_mut::<SimClock>().set_speed(LIVING);
        // Four minutes at the living speed: the hour stays, and so does the day.
        for _ in 0..960 {
            app.update();
            let (game, sky) = clocks(&app);
            assert_eq!((game.hour, sky.hour, game.minute()), (15.5, 15.5, 930));
        }
        assert_eq!(app.world().resource::<Sim>().calendar().day_index, today);
    }
}
