//! The sound of the island: the sea, the wind, birds by day and crickets by night, the murmur of a
//! town up close, and a call when something happens to the followed life. `synth` makes the sounds,
//! `mix` says how loud each one is, and `speakers` plays them: the browser's own mixer on the web,
//! Bevy's on Windows and Mac. It only reads the world, and no test or capture needs a speaker.
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;

use crate::camera::Orbit;
use crate::game::{self, Game};
use crate::hud::UiFont;
use crate::panels::{self, Base, Panels};
use crate::people::Folk;
use crate::seasons::Season;
use crate::sim::{Sim, SimClock};
use crate::sky::SkyClock;

pub mod mix;
pub mod synth;

#[cfg(any(
    target_os = "windows",
    target_os = "macos",
    all(target_os = "linux", feature = "sonido-linux")
))]
#[path = "speakers_desktop.rs"]
mod speakers;
#[cfg(target_arch = "wasm32")]
#[path = "speakers_web.rs"]
mod speakers;
/// Linux needs a system library to make a sound, so it stays quiet unless it is asked for
/// (`--features sonido-linux`).
#[cfg(not(any(
    target_os = "windows",
    target_os = "macos",
    target_arch = "wasm32",
    all(target_os = "linux", feature = "sonido-linux")
)))]
mod speakers {
    pub const PRESENT: bool = false;
    pub fn plug(_: &mut bevy::prelude::App) {}
}

use mix::{hour_call, hubbub, levels, Ear, Levels, Listener};
use synth::{Bed, Cue};

/// How fast a bed comes and goes, in parts of the way a second.
const FADE: f32 = 1.2;
/// Real seconds between two calls: at full speed a life is born, wed and buried in three.
const REST: f64 = 1.5;
/// How close a staged scene is heard.
const SCENE: f32 = 14.0;
/// What sounds behind the start menu.
const MENU: Levels = [0.30, 0.10, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];

/// What the speakers have to play now.
#[derive(Resource, Debug)]
pub struct Sound {
    pub on: bool,
    /// Loudness of each bed, in the order of [`Bed::ALL`].
    pub levels: Levels,
    /// A call that has not been played yet.
    pub cue: Option<Cue>,
    quiet_until: f64,
}

impl Default for Sound {
    fn default() -> Self {
        Self {
            on: true,
            levels: [0.0; Bed::ALL.len()],
            cue: None,
            quiet_until: 0.0,
        }
    }
}

/// What has to sound.
pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Sound>().add_systems(
            Update,
            (
                sound_key.run_if(panels::not_typing),
                listen,
                draw_switch.run_if(|| speakers::PRESENT),
            )
                .chain(),
        );
        // Before the panels and the island read the press.
        app.add_systems(PreUpdate, press_switch.after(bevy::input::InputSystems));
    }
}

/// What plays it. Apart, because it needs the game's own audio, which a test does not have.
pub struct SpeakersPlugin;

impl Plugin for SpeakersPlugin {
    fn build(&self, app: &mut App) {
        speakers::plug(app);
    }
}

/// M turns the sound off and on.
pub fn sound_key(keys: Res<ButtonInput<KeyCode>>, mut sound: ResMut<Sound>) {
    if keys.just_pressed(KeyCode::KeyM) {
        sound.on = !sound.on;
    }
}

#[allow(clippy::too_many_arguments)]
pub fn listen(
    time: Res<Time<Real>>,
    sim: Res<Sim>,
    game: Res<Game>,
    folk: Res<Folk>,
    panels: Res<Panels>,
    sky: Option<Res<SkyClock>>,
    clock: Option<Res<SimClock>>,
    cameras: Query<&Orbit>,
    mut sound: ResMut<Sound>,
    mut ears: Local<Listener>,
    mut struck: Local<u16>,
) {
    let world = sim.world();
    let (Some(campaign), Some(orbit)) = (world.campaign(), cameras.iter().next()) else {
        return;
    };
    let want = if game.title.open {
        MENU
    } else {
        // The scenes of a life are staged out at sea (`seats`): what is heard is that life's town.
        let staged = campaign.followed().filter(|_| panels.staged);
        let home = staged.and_then(|id| *folk.places.hall.get(world.person(id).town)?);
        let (at, far) = home.map_or(([orbit.focus.x, orbit.focus.z], orbit.distance), |hall| {
            ([hall[0], hall[2]], SCENE)
        });
        let halls = folk.places.hall.iter().enumerate();
        let town = halls
            .filter_map(|(town, hall)| {
                let hall = (*hall)?;
                let far = Vec2::new(hall[0] - at[0], hall[2] - at[1]).length();
                let people = world.towns().get(town)?.population;
                Some((far, people, town))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        // What the nearest town is doing, if it is living its day.
        let hour = town.zip(clock).and_then(|((_, _, town), clock)| {
            let lived = folk.lived.get(&town)?;
            let month = (world.month() % 12) as usize;
            let (dawn, _) = strata_sim::routine::daylight(month);
            let look = crate::scenery::look_shown(campaign.era_index());
            Some(hubbub(&lived.plan, clock.minute(), dawn, look <= 2))
        });
        let ear = Ear {
            at,
            far,
            sun: sky.map_or(1.0, |sky| sky.sky().sun.y),
            town: town.map(|(far, people, _)| (far, people)),
            hour,
        };
        // The town's timepiece, near enough to hear.
        if let Some(hour) = ear.hour.filter(|_| far < 20.0) {
            let look = crate::scenery::look_shown(campaign.era_index());
            if let Some(cue) = hour_call(look, *struck, hour.minute) {
                sound.cue = Some(cue);
            }
            *struck = hour.minute;
        }
        levels(campaign.terrain(), Season::at(world.month()), ear)
    };
    let part = (time.delta_secs() * FADE).min(1.0);
    for (level, want) in sound.levels.iter_mut().zip(want) {
        *level += (want - *level) * part;
    }
    let now = time.elapsed_secs_f64();
    if let Some(cue) = ears.hear(world, sim.generation()) {
        // A death is never swallowed by what came just before it.
        if now >= sound.quiet_until || cue == Cue::Bell {
            sound.cue = Some(cue);
            sound.quiet_until = now + REST;
        }
    }
}

/// The switch at the foot of the screen, for whoever plays without a keyboard.
#[derive(Component)]
pub struct Switch;

/// Draws the switch again when what it says changes; it hides under anything that covers the island.
pub fn draw_switch(
    mut commands: Commands,
    sound: Res<Sound>,
    game: Res<Game>,
    panels: Res<Panels>,
    font: Option<Res<UiFont>>,
    switches: Query<Entity, With<Switch>>,
    mut drawn: Local<Option<bool>>,
) {
    let covered = game.title.open
        || game.lab
        || game.founding
        || game.tour.is_some()
        || game.loading().is_some()
        || panels.is_open();
    let want = (!covered).then_some(sound.on);
    if want == *drawn {
        return;
    }
    *drawn = want;
    for switch in &switches {
        commands.entity(switch).despawn();
    }
    let Some(on) = want else {
        return;
    };
    let font = font.map(|font| font.0.clone()).unwrap_or_default();
    let (label, ink) = if on {
        ("Sonido: sí", game::TEXT)
    } else {
        ("Sonido: no", game::MUTED)
    };
    commands.spawn((
        Switch,
        Base(game::PANEL),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(16),
            left: px(16),
            padding: UiRect::axes(px(14), px(9)),
            border: UiRect::all(px(1)),
            ..default()
        },
        BackgroundColor(game::PANEL),
        BorderColor::all(game::EDGE),
        children![game::words(&font, label, 16.0, ink)],
    ));
}

/// A press on the switch. It takes the press, so the island behind does not get it too.
pub fn press_switch(
    mut buttons: ResMut<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    switches: Query<(&ComputedNode, &UiGlobalTransform), With<Switch>>,
    mut sound: ResMut<Sound>,
) {
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let cursor = windows
        .iter()
        .next()
        .and_then(Window::physical_cursor_position);
    let hit = |at| {
        let mut nodes = switches.iter();
        nodes.any(|(node, transform)| node.contains_point(*transform, at))
    };
    if cursor.is_some_and(hit) {
        buttons.clear_just_pressed(MouseButton::Left);
        sound.on = !sound.on;
    }
}
