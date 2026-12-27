//! The seat the player plays from, seen up close. The island is where everyone lives; the seat
//! shows what the player is playing: for a life, the scene that life is in now. A small stage out
//! at sea holds one scene at a time (`set`), worked out from the world by whoever plays (`life`),
//! and the camera sits before it beside the panel. A new scene is one more function that returns
//! a `Set`: nothing here has to change for it.
//! Only the presentation is here: the stage reads the world and never writes it.
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;
use strata_panels::{Kind, View};

use crate::camera::{self, Orbit, FIELD_OF_VIEW};
use crate::game::Game;
use crate::hd2d::HdLook;
use crate::kit::motion;
use crate::library::{Cast, Copy, Library};
use crate::look::ToonMaterial;
use crate::panels::Panels;
use crate::seasons::Season;
use crate::sim::Sim;
use crate::{lab, Paints};

mod caption;
pub mod furniture;
pub mod ground;
pub mod life;
pub mod room;
pub mod set;

pub use caption::{CaptionRoot, Pick};
use life::{Scene, Seen};
use set::{Eye, Prop, Set, What};

/// Where the stage stands: open sea, with the island behind the camera.
pub const PLACE: Vec3 = Vec3::new(0.0, 0.14, -170.0);
/// How much bigger than on the island everything is: a person is half a unit tall, and the
/// camera can come as near as it needs.
pub const SCALE: f32 = 6.0;
/// Seconds a scene is seen before the next one takes its turn.
pub const TURN: f32 = 14.0;
/// Shapes made for the first time in one frame.
const AT_ONCE: usize = 6;
/// Shapes made before those of scenes gone by are let go.
const KEPT: usize = 400;
/// The panel and its margins, and the strip for the caption::caption, in pixels.
const PANEL: f32 = 466.0;
const CAPTION: f32 = 96.0;
const TOP: f32 = 44.0;

/// What is on the stage.
#[derive(Resource, Default)]
pub struct Stage {
    open: bool,
    /// Where the camera was on the island.
    away: Option<Orbit>,
    generation: u32,
    who: Option<usize>,
    /// The scenes of these days and which is on.
    reel: Vec<Scene>,
    on: Option<Scene>,
    /// The player chose it: it stays until its days are over.
    held: bool,
    /// Seconds it has been on.
    since: f32,
    /// What the scene was last worked out for.
    seen: Option<(u32, Scene, Option<u8>)>,
    set: Option<Set>,
    caption: String,
    season: Option<Season>,
    /// A scene to show whatever the life is doing, for captures (`--escena`).
    pub only: Option<Scene>,
    paint: Option<[Handle<ToonMaterial>; 2]>,
    /// The drawing each prop and each person last had, to keep while the next is made.
    last: Vec<Option<Handle<Mesh>>>,
    casts: [Cast; 3],
    made: usize,
    tick: Option<u32>,
}

impl Stage {
    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn set(&self) -> Option<&Set> {
        self.set.as_ref()
    }

    pub fn scene(&self) -> Option<Scene> {
        self.on
    }

    pub fn reel(&self) -> &[Scene] {
        &self.reel
    }

    /// Shows a scene and stays on it.
    pub fn choose(&mut self, scene: Scene) {
        self.held = true;
        if self.on != Some(scene) {
            self.on = Some(scene);
            self.since = 0.0;
        }
    }

    /// Takes the scenes of today and moves on to the next when its time is up. What has just
    /// begun to happen is shown first.
    fn direct(&mut self, reel: Vec<Scene>, passed: f32) {
        self.since += passed;
        let fresh = reel
            .iter()
            .copied()
            .find(|scene| *scene != Scene::Home && !self.reel.contains(scene));
        let gone = self.on.is_none_or(|on| !reel.contains(&on));
        if gone {
            self.held = false;
        }
        let next = if self.held {
            None
        } else if let Some(fresh) = fresh {
            Some(fresh)
        } else if gone {
            reel.first().copied()
        } else if self.since >= TURN && reel.len() > 1 {
            let now = reel.iter().position(|scene| Some(*scene) == self.on);
            now.map(|now| reel[(now + 1) % reel.len()])
        } else {
            None
        };
        if let Some(next) = next {
            self.on = Some(next);
            self.since = 0.0;
        }
        self.reel = reel;
    }
}

/// Something on the stage.
#[derive(Component, Clone)]
pub struct Staged;

pub struct SeatsPlugin;

impl Plugin for SeatsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Stage>().add_systems(
            Update,
            (
                open_and_close,
                clicks,
                direct,
                draw,
                caption::caption,
                hold_camera,
            )
                .chain()
                .after(crate::keep_focus_on_ground)
                .before(crate::panels::draw_panels),
        );
    }
}

/// Whose life the open panel is about, when there is one to show.
fn seat(game: &Game, view: Option<&View>, sim: &Sim) -> Option<usize> {
    let quiet = !game.title.open && !game.lab && !game.founding && game.loading().is_none();
    view.filter(|view| quiet && view.kind == Kind::Life)?;
    let campaign = sim.world().campaign()?;
    campaign
        .followed()
        .filter(|&id| campaign.life(id).is_some())
}

#[allow(clippy::too_many_arguments)]
fn open_and_close(
    mut commands: Commands,
    mut stage: ResMut<Stage>,
    game: Res<Game>,
    sim: Res<Sim>,
    mut panels: ResMut<Panels>,
    look: Option<ResMut<HdLook>>,
    mut library: ResMut<Library>,
    mut cameras: Query<(&mut Orbit, &mut Transform)>,
) {
    let who = seat(&game, panels.view.as_ref(), &sim);
    if stage.open && stage.generation != sim.generation() {
        // Another island came while the stage was up: the camera goes back to its middle.
        stage.away = cameras.iter().next().map(|(orbit, _)| *orbit);
    }
    if stage.who != who || stage.generation != sim.generation() {
        let only = stage.only;
        stage.who = who;
        stage.generation = sim.generation();
        stage.reel.clear();
        stage.on = None;
        stage.held = false;
        stage.seen = None;
        stage.only = only;
    }
    if who.is_some() == stage.open {
        return;
    }
    stage.open = who.is_some();
    panels.staged = stage.open;
    if let Some(mut look) = look {
        look.weather = !stage.open;
    }
    if stage.open {
        stage.away = cameras.iter().next().map(|(orbit, _)| *orbit);
        return;
    }
    if let Some(away) = stage.away.take() {
        for (mut orbit, mut transform) in &mut cameras {
            *orbit = away;
            *transform = orbit.transform();
        }
    }
    for cast in &mut stage.casts {
        cast.clear(&mut commands);
    }
    stage.set = None;
    stage.last.clear();
    stage.made = 0;
    library.tidy();
}

/// A click on the button of a scene.
fn clicks(
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    picks: Query<(&Pick, &ComputedNode, &UiGlobalTransform)>,
    mut stage: ResMut<Stage>,
) {
    if !stage.open || !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let Some(cursor) = windows
        .iter()
        .next()
        .and_then(Window::physical_cursor_position)
    else {
        return;
    };
    let hit = picks
        .iter()
        .find(|(_, node, transform)| node.contains_point(**transform, cursor));
    if let Some((pick, ..)) = hit {
        stage.choose(pick.0);
    }
}

/// Works out which scene is on and what is in it. A scene is read again each day.
fn direct(
    mut stage: ResMut<Stage>,
    sim: Res<Sim>,
    panels: Res<Panels>,
    time: Res<Time<Real>>,
    mut library: ResMut<Library>,
) {
    let Some(who) = stage.who.filter(|_| stage.open) else {
        return;
    };
    let Some(seen) = Seen::of(sim.world(), who) else {
        return;
    };
    let mut reel = life::reel(&seen);
    // What the player is about to choose is shown before they do.
    let draft = panels.view.as_ref().and_then(|view| view.draft.activity);
    let tried = draft
        .filter(|_| seen.life.death.is_none())
        .map(|activity| Scene::of_activity(activity, seen.trade(who)));
    if let Some(only) = stage.only {
        reel = vec![only];
    } else if let Some(tried) = tried {
        if !reel.contains(&tried) {
            reel.insert(0, tried);
        }
        if stage.on != Some(tried) && stage.seen.map(|(_, _, d)| d) != Some(draft_key(draft)) {
            stage.on = Some(tried);
            stage.since = 0.0;
        }
    }
    let stage = &mut *stage;
    stage.direct(reel, time.delta_secs());
    let Some(on) = stage.on else {
        return;
    };
    let key = Some((seen.campaign.day(), on, draft_key(draft)));
    if stage.seen == key {
        return;
    }
    let turned = stage.seen.is_none_or(|(_, before, _)| before != on);
    stage.seen = key;
    let set = life::set(&seen, on);
    stage.caption = life::caption(&seen, on);
    stage.season = Some(seen.season);
    if turned || stage.set.as_ref().is_none_or(|old| !same_parts(old, &set)) {
        stage.last.clear();
        if stage.made > KEPT {
            stage.made = 0;
            library.tidy();
        }
    }
    stage.set = Some(set);
}

fn draft_key(draft: Option<strata_sim::campaign::Activity>) -> Option<u8> {
    draft.map(|activity| activity as u8)
}

/// Whether two sets have the same things and people, so each can keep its drawing.
fn same_parts(a: &Set, b: &Set) -> bool {
    a.props.len() == b.props.len()
        && a.props.iter().zip(&b.props).all(|(a, b)| a.what == b.what)
        && a.actors.len() == b.actors.len()
        && a.actors
            .iter()
            .zip(&b.actors)
            .all(|(a, b)| a.who == b.who && a.gesture == b.gesture)
}

/// Whether a prop is under the roof of a scene indoors, where no snow falls.
fn sheltered(set: &Set, prop: &Prop) -> bool {
    set.indoors
        && !matches!(prop.what, What::Ground(_))
        && prop.at[0].abs() < 0.3
        && prop.at[2] > -0.3
}

/// Draws the stage in held drawings, twelve a second, like everything that moves in the game.
#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    mut stage: ResMut<Stage>,
    mut library: ResMut<Library>,
    paints: Res<Paints>,
    time: Res<Time<Real>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
) {
    let stage = &mut *stage;
    let (Some(set), Some(season)) = (&stage.set, stage.season) else {
        return;
    };
    let seconds = time.elapsed_secs();
    let tick = (seconds * motion::PER_SECOND) as u32;
    let missing = stage.last.len() != set.props.len() + set.actors.len()
        || stage.last.iter().any(Option::is_none);
    if stage.tick == Some(tick) && !missing {
        return;
    }
    stage.tick = Some(tick);
    let palette = &paints.0;
    let [open, dry] = stage
        .paint
        .get_or_insert_with(|| {
            let snow = palette.get("water_foam").unwrap_or(palette.ink);
            let open = lab::table::material(palette).with_snow(snow);
            let dry = lab::table::material(palette).without_snow();
            [materials.add(open), materials.add(dry)]
        })
        .clone();
    for paint in [&open, &dry] {
        if let Some(mut material) = materials.get_mut(paint) {
            material.set_season(season);
            material.look.lamp = set.lamp();
        }
    }
    stage.last.resize(set.props.len() + set.actors.len(), None);
    let mut left = AT_ONCE;
    let mut shape = |name: String, slot: &mut Option<Handle<Mesh>>, make: &dyn Fn() -> _| {
        if library.has(&name) || left > 0 {
            if !library.has(&name) {
                left -= 1;
                stage.made += 1;
            }
            *slot = library.shape(&mut meshes, &name, make);
        }
        slot.clone()
    };
    let (mut outside, mut inside, mut walls) = (Vec::new(), Vec::new(), Vec::new());
    let (props, actors) = stage.last.split_at_mut(set.props.len());
    for (n, (prop, slot)) in set.props.iter().zip(props).enumerate() {
        let step = set::moves(&prop.what).then(|| (tick + n as u32 * 5) % motion::STEPS);
        let Some(shape) = shape(set::name(&prop.what, season, step), slot, &|| {
            set::shape(&prop.what, season, step, palette)
        }) else {
            continue;
        };
        let place = on_stage(prop.at, prop.yaw, prop.scale);
        if matches!(prop.what, What::Room(_)) {
            walls.push(Copy { shape, place });
        } else if sheltered(set, prop) {
            inside.push(Copy { shape, place });
        } else {
            outside.push(Copy { shape, place });
        }
    }
    for (actor, slot) in set.actors.iter().zip(actors) {
        let step = actor.gesture.step(seconds, actor.id);
        let Some(shape) = shape(set::figure_name(actor, step), slot, &|| {
            set::figure(actor, step, palette)
        }) else {
            continue;
        };
        let (at, yaw) = actor.place(tick as f32 / motion::PER_SECOND);
        let place = on_stage(at, yaw, 1.0);
        if set.indoors {
            inside.push(Copy { shape, place });
        } else {
            outside.push(Copy { shape, place });
        }
    }
    stage.casts[0].show(&mut commands, &Staged, &open, outside);
    stage.casts[1].show(&mut commands, &Staged, &dry, inside);
    // The walls let the sun through, or the people between them would live in the dark.
    stage.casts[2].show(&mut commands, &NotShadowCaster, &dry, walls);
}

/// A place of a scene in the world.
pub fn on_stage(at: crate::scenery::Point, yaw: f32, scale: f32) -> Transform {
    Transform::from_translation(PLACE + Vec3::from_array(at) * SCALE)
        .with_rotation(Quat::from_rotation_y(yaw))
        .with_scale(Vec3::splat(scale * SCALE))
}

/// Where the camera stands to have what the eye asks for in the part of the window that the
/// panel and the caption leave free.
pub fn view(eye: &Eye, window: Vec2, bounds: Vec2) -> Orbit {
    let lens = (FIELD_OF_VIEW / 2.0).tan();
    let panel = PANEL.min(window.x * 0.6);
    let free = Vec2::new(window.x - panel, window.y - CAPTION - TOP).max(Vec2::splat(120.0));
    let [wide, tall] = [eye.wide * SCALE, eye.tall * SCALE];
    let distance = (wide * window.y / free.x).max(tall * window.y / free.y) / (2.0 * lens);
    let distance = distance.clamp(camera::MIN_DISTANCE, 40.0);
    let unit = 2.0 * distance * lens / window.y;
    // The middle of the free part is to the left of the window's, and a little over it.
    let aside = panel / 2.0 * unit;
    let down = (CAPTION - TOP) / 2.0 * unit / eye.pitch.cos();
    let right = Vec3::new(eye.yaw.cos(), 0.0, -eye.yaw.sin());
    Orbit {
        focus: PLACE + Vec3::from_array(eye.at) * SCALE + right * aside - Vec3::Y * down,
        yaw: eye.yaw,
        distance,
        lift: camera::pitch_at(distance) - eye.pitch,
        bounds,
    }
}

/// Keeps the camera before the stage. It comes a little closer as a scene begins and drifts to
/// one side and the other, so the depth of the scene is seen.
fn hold_camera(
    stage: Res<Stage>,
    time: Res<Time<Real>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cameras: Query<(&mut Orbit, &mut Transform)>,
) {
    let Some(set) = stage.set.as_ref().filter(|_| stage.open) else {
        return;
    };
    let window = windows
        .iter()
        .next()
        .map_or(Vec2::new(1280.0, 864.0), |window| window.size());
    let mut eye = set.eye;
    eye.yaw += 0.09 * (time.elapsed_secs() * 0.16).sin();
    let nearer = 1.0 + 0.07 * (-1.4 * stage.since).exp();
    eye.wide *= nearer;
    eye.tall *= nearer;
    for (mut orbit, mut transform) in &mut cameras {
        *orbit = view(&eye, window, orbit.bounds);
        *transform = orbit.transform();
    }
}

#[cfg(test)]
mod tests;
