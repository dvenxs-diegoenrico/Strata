//! The seat the player plays from, seen up close. The island is where everyone lives; the seat
//! shows what the player is playing: for a life, the scene that life is in now (`life`) or what
//! it has to decide (`choice`); for a
//! family, its generations (`line`); for a town, whoever rules it (`rule`). It also tells the
//! stories of the island (`tale`) and its last day (`farewell`). A small stage out at sea holds one scene at a time (`set`),
//! worked out from the world,
//! and the camera sits before it beside the panel. A new scene is one more function that returns
//! a `Set`: nothing here has to change for it.
//! Only the presentation is here: the stage reads the world and never writes it.
use std::sync::Arc;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;
use strata_panels::{ending, goods, lineage, stories, Action, Kind, View};
use strata_sim::demo_world::World as Isle;
use strata_sim::routine::{town_day, TownDay};
use strata_sim::stories::{sift, Story};

use crate::camera::{self, Orbit, FIELD_OF_VIEW};
use crate::cover::{self, Cover, Subject};
use crate::game::{Game, MENU_WIDTH};
use crate::hd2d::HdLook;
use crate::kit::motion;
use crate::library::{Cast, Copy, Library};
use crate::look::ToonMaterial;
use crate::panels::{Panels, Pointed};
use crate::seasons::Season;
use crate::sim::Sim;
use crate::{lab, wind, Paints};

mod act;
mod caption;
pub mod choice;
pub mod coffer;
pub mod company;
pub mod farewell;
pub mod furniture;
pub mod ground;
pub mod hour;
pub mod library;
pub mod life;
pub mod line;
pub mod pantry;
pub mod room;
pub mod rule;
pub mod set;
mod tags;
pub mod tale;
mod terrace;

pub use act::{Act, Seat};
pub use caption::{CaptionRoot, Pick};
use life::{Scene, Seen};
use line::Kin;
use rule::Reign;
use set::{Eye, Prop, Set, What};

/// Where the stage stands: open sea, with the island behind the camera.
pub const PLACE: Vec3 = Vec3::new(0.0, 0.14, -170.0);
/// How much bigger than on the island everything is: a person is half a unit tall, and the
/// camera can come as near as it needs.
pub const SCALE: f32 = 6.0;
/// Seconds a scene is seen before the next one takes its turn.
pub const TURN: f32 = 14.0;
/// Seconds on each generation while the hill of a family is gone down.
pub const STRIDE: f32 = 2.6;
/// Shapes made for the first time in one frame.
const AT_ONCE: usize = 6;
/// Shapes made before those of scenes gone by are let go.
const KEPT: usize = 400;
/// The panel and its margins, and the strip for the caption::caption, in pixels.
const PANEL: f32 = 466.0;
const CAPTION: f32 = 96.0;
const TOP: f32 = 44.0;

/// What covers the window round a scene, in pixels.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub left: f32,
    pub right: f32,
    pub below: f32,
    pub top: f32,
}

/// The panel at the right, as the game is played.
pub const BY_THE_PANEL: Frame = Frame {
    left: 0.0,
    right: PANEL,
    below: CAPTION,
    top: TOP,
};
/// The column of the start menu at the left, with the words of the picture below.
pub const BY_THE_MENU: Frame = Frame {
    left: MENU_WIDTH,
    right: 0.0,
    below: 158.0,
    top: 20.0,
};

/// What is on the stage.
#[derive(Resource, Default)]
pub struct Stage {
    open: bool,
    /// Where the camera was on the island.
    away: Option<Orbit>,
    generation: u32,
    who: Option<Seat>,
    /// The scenes of these days and which is on.
    reel: Vec<Act>,
    on: Option<Act>,
    /// The player chose it: it stays until its days are over.
    held: bool,
    /// Seconds it has been on.
    since: f32,
    /// What the scene was last worked out for.
    seen: Option<(u32, Act, Option<u8>)>,
    /// The generation looked at on the hill, once the player has chosen it, and how many there
    /// are and which is the newest with someone alive.
    row: Option<usize>,
    rows: (usize, usize),
    /// Where the eye is on its way to where the scene asks for.
    eye: Option<Eye>,
    set: Option<Set>,
    caption: String,
    season: Option<Season>,
    /// The hour of the sky, by the minute, and whether the day is being lived hour by hour.
    minute: u16,
    living: bool,
    /// The plan of a town's day, kept while it serves.
    day_plan: Option<(u32, usize, Arc<TownDay>)>,
    /// A scene to show whatever the life is doing, for captures (`--escena`).
    pub only: Option<Act>,
    /// The stories of the panel and the day they were looked for: it is a long search.
    tales: (Option<u32>, Vec<Story>),
    /// The card that is open, or has just been answered.
    question: Option<choice::Question>,
    /// What the player is about to do, or has just done, with someone the life knows.
    company: company::Company,
    /// The town's page from the field to the table is open: only its scenes take turns.
    pantry: bool,
    /// Who the start menu has put on, and in which scene (`cover`).
    billed: Option<Subject>,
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

    pub fn scene(&self) -> Option<Act> {
        self.on
    }

    /// What is to be seen, in words.
    pub fn caption(&self) -> &str {
        &self.caption
    }

    /// The one scene to show, when it is not the player's to choose.
    fn asked(&self) -> Option<Act> {
        self.billed.map(|billed| billed.act).or(self.only)
    }

    /// What covers the window round the scene.
    fn frame(&self) -> &'static Frame {
        if self.billed.is_some() {
            &BY_THE_MENU
        } else {
            &BY_THE_PANEL
        }
    }

    pub fn reel(&self) -> &[Act] {
        &self.reel
    }

    /// Shows a scene and stays on it.
    pub fn choose(&mut self, scene: impl Into<Act>) {
        let scene = scene.into();
        self.held = true;
        if self.on != Some(scene) {
            self.on = Some(scene);
            self.since = 0.0;
        }
    }

    /// Takes the scenes of today and moves on to the next when its time is up. What has just
    /// begun to happen is shown first.
    fn direct(&mut self, reel: Vec<Act>, passed: f32) {
        self.since += passed;
        let fresh = reel
            .iter()
            .copied()
            .find(|scene| scene.presses() && !self.reel.contains(scene));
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
        } else if self.since >= self.turn() && reel.len() > 1 {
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

    /// How long the scene that is on lasts: the hill, until it has been gone down.
    fn turn(&self) -> f32 {
        if self.on == Some(line::Scene::Slope.into()) {
            TURN / 2.0 + STRIDE * self.rows.1 as f32
        } else {
            TURN
        }
    }

    /// The generation the eye is on: the chosen one, or down the hill from the first to the
    /// newest.
    pub fn row(&self) -> usize {
        let newest = self.rows.1;
        let down = if self.only.is_some() && self.billed.is_none() {
            newest
        } else {
            (self.since / STRIDE) as usize
        };
        self.row.unwrap_or(down.min(newest))
    }

    /// Up or down the hill, and stays there. False at its ends.
    pub fn walk(&mut self, steps: i32) -> bool {
        let to = self.row() as i32 + steps;
        let there = (0..self.rows.0 as i32).contains(&to);
        if there {
            self.row = Some(to as usize);
            self.held = true;
        }
        there
    }
}

/// Something on the stage.
#[derive(Component, Clone)]
pub struct Staged;

/// When the stage has opened or closed, and the camera is where it was left if it closed.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Opened;

pub struct SeatsPlugin;

impl Plugin for SeatsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Stage>()
            .init_resource::<Cover>()
            .add_systems(
                Update,
                (
                    open_and_close.in_set(Opened),
                    clicks,
                    direct,
                    draw,
                    caption::caption,
                    tags::write,
                    hold_camera,
                )
                    .chain()
                    .after(crate::keep_focus_on_ground)
                    .after(cover::Directed)
                    .before(crate::panels::draw_panels),
            );
        app.add_systems(PostUpdate, tags::place);
    }
}

/// The last family looked for: the biggest of an island takes a while to find.
type Found = ((u32, u32, Option<usize>, bool), Option<usize>);

/// Whose life, family or town the open panel is about, when there is one to show.
fn seat(game: &Game, view: Option<&View>, sim: &Sim, found: &mut Option<Found>) -> Option<Seat> {
    let quiet = !game.title.open && !game.lab && !game.founding && game.loading().is_none();
    let view = view.filter(|_| quiet)?;
    let campaign = sim.world().campaign()?;
    let followed = campaign.followed();
    match view.kind {
        Kind::Life => followed
            .filter(|&id| campaign.life(id).is_some())
            .map(Seat::Life),
        // The other tab is the island in numbers.
        Kind::Lineage if view.tab == 0 => {
            let key = (sim.generation(), sim.world().month(), followed, view.own);
            let root = match *found {
                Some((before, root)) if before == key => root,
                _ => lineage::root(sim.world(), followed, view.own),
            };
            *found = Some((key, root));
            root.map(Seat::Line)
        }
        Kind::Government => campaign.seat(view.tab).map(|_| Seat::Town(view.tab)),
        Kind::Stories => Some(Seat::Tales(view.page)),
        Kind::Ending => sim.world().finished().then_some(Seat::End),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
fn open_and_close(
    mut commands: Commands,
    mut stage: ResMut<Stage>,
    game: Res<Game>,
    cover: Res<Cover>,
    sim: Res<Sim>,
    mut panels: ResMut<Panels>,
    look: Option<ResMut<HdLook>>,
    mut library: ResMut<Library>,
    mut cameras: Query<(&mut Orbit, &mut Transform)>,
    mut found: Local<Option<Found>>,
) {
    let billed = cover.subject();
    let who = match billed {
        Some(billed) => Some(billed.seat),
        None => seat(&game, panels.view.as_ref(), &sim, &mut found),
    };
    if stage.open && stage.generation != sim.generation() {
        // Another island came while the stage was up: the camera goes back to its middle.
        stage.away = cameras.iter().next().map(|(orbit, _)| *orbit);
    }
    if stage.who != who || stage.billed != billed || stage.generation != sim.generation() {
        let only = stage.only;
        stage.who = who;
        stage.billed = billed;
        stage.generation = sim.generation();
        stage.reel.clear();
        stage.tales = default();
        stage.question = None;
        stage.company = default();
        stage.on = None;
        stage.held = false;
        stage.seen = None;
        stage.since = 0.0;
        stage.row = None;
        stage.rows = (0, 0);
        stage.eye = None;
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
    stage.eye = None;
    stage.last.clear();
    stage.made = 0;
    library.tidy();
}

/// A click on the button of a scene, or on one that goes up or down the hill.
fn clicks(
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    picks: Query<(&Pick, &ComputedNode, &UiGlobalTransform)>,
    walks: Query<(&caption::Walk, &ComputedNode, &UiGlobalTransform)>,
    mut stage: ResMut<Stage>,
    mut panels: ResMut<Panels>,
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
        // The panel marks the story that is on.
        if let (Act::Tale(_, number), Some(view)) = (pick.0, panels.view.as_mut()) {
            if view.kind == Kind::Stories {
                view.open = Some(number);
            }
        }
    }
    let hit = walks
        .iter()
        .find(|(_, node, transform)| node.contains_point(**transform, cursor));
    if let Some((walk, ..)) = hit {
        stage.walk(walk.0);
    }
}

/// Works out which scene is on and what is in it. A scene is read again each day.
#[allow(clippy::too_many_arguments)]
fn direct(
    mut stage: ResMut<Stage>,
    sim: Res<Sim>,
    cover: Res<Cover>,
    panels: Res<Panels>,
    pointed: Res<Pointed>,
    time: Res<Time<Real>>,
    sky: Option<Res<crate::sky::SkyClock>>,
    clock: Option<Res<crate::sim::SimClock>>,
    folk: Option<Res<crate::people::Folk>>,
    mut library: ResMut<Library>,
) {
    // The minute by the sky, in steps of a few, as the hour of the island goes.
    stage.minute = sky.map_or(600, |sky| (sky.hour.clamp(0.0, 23.99) * 12.0) as u16 * 5);
    stage.living = clock.is_some_and(|clock| clock.living());
    let isle = match stage.billed {
        Some(_) => cover.world(&sim),
        None => sim.world(),
    };
    match stage.who.filter(|_| stage.open) {
        Some(Seat::Life(who)) => {
            plan_the_day(&mut stage, isle, folk.as_deref(), who);
            direct_life(
                &mut stage,
                isle,
                (panels.view.as_ref(), pointed.0),
                who,
                time.delta_secs(),
                &mut library,
            );
        }
        Some(Seat::Line(root)) => {
            direct_line(&mut stage, isle, root, time.delta_secs(), &mut library);
        }
        Some(Seat::Town(town)) => {
            let page =
                panels.view.as_ref().is_some_and(|view| view.goods) && goods::offered(isle, town);
            if page != stage.pantry {
                (stage.pantry, stage.held) = (page, false);
                stage.seen = None;
            }
            direct_rule(&mut stage, isle, town, time.delta_secs(), &mut library);
        }
        Some(Seat::Tales(page)) => {
            let open = panels.view.as_ref().and_then(|view| view.open);
            direct_tales(
                &mut stage,
                isle,
                (page, open),
                time.delta_secs(),
                &mut library,
            );
        }
        Some(Seat::End) => {
            direct_end(&mut stage, isle, time.delta_secs(), &mut library);
        }
        None => {}
    }
}

fn act_of(story: &Story) -> Option<Act> {
    Some(Act::Tale(
        tale::Scene::of(story.pattern)?,
        stories::number(story),
    ))
}

/// Looks for the stories again every week, or on the day if the one that was opened is not among
/// those it had: an old island has a thousand to go through. Says whether it did.
fn read_stories(
    stage: &mut Stage,
    isle: &Isle,
    day: u32,
    most: usize,
    open: Option<usize>,
) -> bool {
    const WEEK: u32 = 7;
    let (read, tales) = &stage.tales;
    let had = open.is_none_or(|open| tales.iter().any(|story| stories::number(story) == open));
    let fresh = read.is_some_and(|read| day == read || (had && (read..read + WEEK).contains(&day)));
    if !fresh {
        stage.tales = (Some(day), sift(isle, most));
    }
    !fresh
}

/// The story that a scene tells: with no number, the best of its kind.
fn put_tale(stage: &mut Stage, isle: &Isle, on: Act, library: &mut Library) {
    let (Act::Tale(scene, number), Some(read)) = (on, stage.tales.0) else {
        return;
    };
    let key = Some((read, on, None));
    if stage.seen == key {
        return;
    }
    let mut tales = stage.tales.1.iter();
    let story = tales.find(|story| {
        story.pattern == scene.title() && (number == 0 || stories::number(story) == number)
    });
    let Some((set, caption, season)) = story.and_then(|story| {
        let told = tale::Told::of(isle, story)?;
        let season = told.host.season;
        Some((tale::set(&told, scene), tale::caption(story), season))
    }) else {
        return;
    };
    put_on(stage, key, set, caption, season, library);
}

/// The stories of the page the panel is on, and the one opened in it if there is one.
fn direct_tales(
    stage: &mut Stage,
    isle: &Isle,
    (page, open): (usize, Option<usize>),
    passed: f32,
    library: &mut Library,
) {
    let Some(day) = isle.campaign().map(|campaign| campaign.day()) else {
        return;
    };
    let mut reel = stage.reel.clone();
    // A capture can ask for one that others keep out of the panel.
    let most = stage.asked().map_or(stories::LIMIT, |_| usize::MAX);
    if read_stories(stage, isle, day, most, open) {
        let told = stories::on_page(&stage.tales.1, page);
        reel = told.iter().filter_map(act_of).collect();
    }
    if let Some(only) = stage.asked() {
        reel = vec![only];
    }
    let opened = reel
        .iter()
        .copied()
        .find(|act| matches!(act, Act::Tale(_, number) if Some(*number) == open));
    if let Some(opened) = opened {
        stage.choose(opened);
    }
    stage.direct(reel, passed);
    if stage.on.is_none() {
        // Nothing worth telling yet: the island stays in sight behind the page.
        stage.set = None;
    }
    if let Some(on) = stage.on {
        put_tale(stage, isle, on, library);
    }
}

/// The last day of the island, and the stories its closing page tells.
fn direct_end(stage: &mut Stage, isle: &Isle, passed: f32, library: &mut Library) {
    let Some(day) = isle.campaign().map(|campaign| campaign.day()) else {
        return;
    };
    let mut last = None;
    let mut reel = stage.reel.clone();
    if read_stories(stage, isle, day, ending::STORIES, None) {
        last = farewell::Last::of(isle);
        let scenes = last.as_ref().map(farewell::reel).unwrap_or_default();
        reel = scenes.into_iter().map(Act::End).collect();
        reel.extend(stage.tales.1.iter().filter_map(act_of));
    }
    if let Some(only) = stage.asked() {
        reel = vec![only];
    }
    stage.direct(reel, passed);
    let Some(on) = stage.on else {
        return;
    };
    let Act::End(scene) = on else {
        return put_tale(stage, isle, on, library);
    };
    let key = Some((day, on, None));
    if stage.seen == key {
        return;
    }
    let Some(last) = last.or_else(|| farewell::Last::of(isle)) else {
        return;
    };
    if let Some(set) = farewell::set(&last, scene) {
        let caption = farewell::caption(&last, scene);
        let season = Season::at(isle.month());
        put_on(stage, key, set, caption, season, library);
    }
}

/// The scenes of whoever rules a town, read again every day.
fn direct_rule(stage: &mut Stage, isle: &Isle, town: usize, passed: f32, library: &mut Library) {
    let Some(day) = isle.campaign().map(|campaign| campaign.day()) else {
        return;
    };
    let stale = stage.seen.is_none_or(|(before, ..)| before != day);
    let reign = stale.then(|| Reign::of(isle, town)).flatten();
    let mut reel = stage.reel.clone();
    if let Some(reign) = &reign {
        let mut scenes = rule::reel(reign);
        if stage.pantry {
            scenes.retain(|scene| scene.of_the_table());
        }
        reel = scenes.into_iter().map(Act::Rule).collect();
    }
    if let Some(only) = stage.asked() {
        reel = vec![only];
    }
    stage.direct(reel, passed);
    let Some(on) = stage.on else {
        return;
    };
    let Act::Rule(scene) = on else {
        return;
    };
    // The library is another place each hour.
    let hourly = (scene == rule::Scene::Library).then_some((stage.minute / 60) as u8);
    let key = Some((day, on, hourly));
    if stage.seen == key {
        return;
    }
    let Some(mut reign) = reign.or_else(|| Reign::of(isle, town)) else {
        return;
    };
    reign.minute = stage.minute;
    let set = rule::set(&reign, scene);
    let caption = rule::caption(&reign, scene);
    put_on(stage, key, set, caption, reign.host.season, library);
}

/// The plan of the followed person's day: the island's own when their town lives it by the hour,
/// so that the stage and the map agree, or else one made here.
fn plan_the_day(stage: &mut Stage, isle: &Isle, folk: Option<&crate::people::Folk>, who: usize) {
    let (Some(campaign), Some(person)) = (isle.campaign(), isle.try_person(who)) else {
        return;
    };
    let (day, town) = (campaign.day(), person.town);
    if stage
        .day_plan
        .as_ref()
        .is_some_and(|(on, at, _)| (*on, *at) == (day, town))
    {
        return;
    }
    let lived = folk
        .and_then(|folk| folk.lived.get(&town))
        .filter(|lived| lived.plan.day == day);
    let plan = lived.map_or_else(|| town_day(isle, town), |lived| lived.plan.clone());
    stage.day_plan = Some((day, town, Arc::new(plan)));
}

fn direct_life(
    stage: &mut Stage,
    isle: &Isle,
    (view, pointed): (Option<&View>, Option<Action>),
    who: usize,
    passed: f32,
    library: &mut Library,
) {
    if choice::direct(stage, isle, view, pointed, who, passed, library) {
        return;
    }
    let Some(seen) = Seen::of(isle, who) else {
        return;
    };
    if company::direct(stage, &seen, view, pointed, passed, library) {
        return;
    }
    if choice::direct_year(stage, &seen, view, pointed, passed, library) {
        return;
    }
    let mut reel: Vec<Act> = life::reel(&seen).into_iter().map(Act::Life).collect();
    // Where they are at this very minute; while the day is lived, that is what is watched.
    let now_of = stage
        .day_plan
        .clone()
        .filter(|(_, _, plan)| plan.of(who).is_some() && seen.life.death.is_none());
    if now_of.is_some() {
        reel.insert(0, Act::Hour);
        if stage.living && !stage.held && stage.on != Some(Act::Hour) {
            stage.on = Some(Act::Hour);
            stage.since = 0.0;
        }
    }
    // What the player is about to choose is shown before they do.
    let draft = view.and_then(|view| view.draft.activity);
    let tried = draft
        .filter(|_| seen.life.death.is_none())
        .map(|activity| Act::Life(Scene::of_activity(activity, seen.trade(who))));
    if let Some(only) = stage.asked() {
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
    stage.direct(reel, passed);
    let Some(on) = stage.on else {
        return;
    };
    if let (Act::Hour, Some((_, _, plan))) = (on, &now_of) {
        // Read again when the minute does.
        let key = Some((
            seen.campaign.day(),
            on,
            Some((stage.minute / 5 % 256) as u8),
        ));
        if stage.seen != key {
            let set = hour::set(&seen, plan, stage.minute);
            let caption = hour::caption(isle, who, plan, stage.minute);
            put_on(stage, key, set, caption, seen.season, library);
        }
        return;
    }
    let Act::Life(scene) = on else {
        return;
    };
    let key = Some((seen.campaign.day(), on, draft_key(draft)));
    if stage.seen == key {
        return;
    }
    let set = life::set(&seen, scene);
    let caption = life::caption(&seen, scene);
    put_on(stage, key, set, caption, seen.season, library);
}

/// The scenes of a family. It is a long list to go through, so it is read again every week.
fn direct_line(stage: &mut Stage, isle: &Isle, root: usize, passed: f32, library: &mut Library) {
    let Some(week) = isle.campaign().map(|campaign| campaign.day() / 7) else {
        return;
    };
    let stale = stage.seen.is_none_or(|(before, ..)| before != week);
    let kin = stale.then(|| Kin::of(isle, root)).flatten();
    let mut reel = stage.reel.clone();
    if let Some(kin) = &kin {
        stage.rows = (kin.rows.len(), kin.newest());
        reel = line::reel(kin).into_iter().map(Act::Line).collect();
    }
    if let Some(only) = stage.asked() {
        reel = vec![only];
    }
    let before = stage.on;
    stage.direct(reel, passed);
    if stage.on != before {
        stage.row = None;
    }
    let Some(on) = stage.on else {
        return;
    };
    let Act::Line(scene) = on else {
        return;
    };
    let row = stage.row();
    let key = Some((week, on, Some(row as u8)));
    if stage.seen == key {
        return;
    }
    let Some(kin) = kin.or_else(|| Kin::of(isle, root)) else {
        return;
    };
    let set = line::set(&kin, scene, row);
    let caption = line::caption(&kin, scene, row);
    put_on(stage, key, set, caption, kin.host.season, library);
}

/// Puts a scene on the stage, with the drawings that serve from the one before.
fn put_on(
    stage: &mut Stage,
    key: Option<(u32, Act, Option<u8>)>,
    set: Set,
    caption: String,
    season: Season,
    library: &mut Library,
) {
    let on = |key: Option<(u32, Act, Option<u8>)>| key.map(|(_, act, _)| act);
    let turned = on(stage.seen) != on(key);
    stage.seen = key;
    stage.caption = caption;
    stage.season = Some(season);
    if turned {
        stage.eye = None;
    }
    let changed = |old: &Set| !same_parts(old, &set);
    if turned || stage.set.as_ref().is_none_or(changed) {
        let old = stage.set.as_ref().filter(|_| !turned);
        stage.last = old.map_or(Vec::new(), |old| set::carried(old, &stage.last, &set));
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

/// Whether no snow lies on a prop: under the roof of a scene indoors, water, or an animal.
fn sheltered(set: &Set, prop: &Prop) -> bool {
    if matches!(prop.what, What::Thing(furniture::Thing::Tide, _)) {
        return true;
    }
    if matches!(prop.what, What::Kit(id) if crate::dressing::troupe::alive(id)) {
        return true;
    }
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
        // A scene has the wind of the island, whichever way its things are set.
        let yaw = match prop.what {
            What::Smoke | What::Kit("disaster_smoke" | "disaster_smoulder") => -wind::plume(n),
            What::Kit("prop_flag") => -wind::yaw(),
            What::Kit("era6_power") => -wind::facing(),
            _ => prop.yaw,
        };
        let mut place = on_stage(prop.at, yaw, prop.scale);
        if set::stands(&prop.what) {
            place.scale.y *= opening(stage.since, n);
        }
        if matches!(prop.what, What::Room(_)) {
            walls.push(Copy { shape, place });
        } else if sheltered(set, prop) {
            inside.push(Copy { shape, place });
        } else {
            outside.push(Copy { shape, place });
        }
    }
    for (n, (actor, slot)) in set.actors.iter().zip(actors).enumerate() {
        // Whoever goes somewhere sets out when the scene begins.
        let clock = match actor.goes {
            Some(_) => stage.since,
            None => tick as f32 / motion::PER_SECOND,
        };
        let mut now = *actor;
        now.gesture = actor.doing(clock);
        let step = now.step(seconds);
        let Some(shape) = shape(set::figure_name(&now, step), slot, &|| {
            set::figure(&now, step, palette)
        }) else {
            continue;
        };
        let (at, yaw) = actor.place(clock);
        let mut place = on_stage(at, yaw, 1.0);
        place.scale *= opening(stage.since, 2 + n);
        // No snow settles on whoever moves.
        inside.push(Copy { shape, place });
    }
    stage.casts[0].show(&mut commands, &Staged, &open, outside);
    stage.casts[1].show(&mut commands, &Staged, &dry, inside);
    // The walls let the sun through, or the people between them would live in the dark.
    stage.casts[2].show(&mut commands, &NotShadowCaster, &dry, walls);
}

/// How far up the `n`th thing of a scene is, `since` seconds after it began: a scene opens like the
/// page of a pop-up book, each thing a moment after the one before, a little over its height and
/// back. Held on twos like every drawing, and all of it is up in a second.
fn opening(since: f32, n: usize) -> f32 {
    let after = since - 0.035 * n.min(12) as f32;
    let t = (after / 0.42).clamp(0.0, 1.0);
    if t >= 1.0 {
        return 1.0;
    }
    let back = t - 1.0;
    (1.0 + 2.7 * back * back * back + 1.7 * back * back).max(0.02)
}

/// A place of a scene in the world.
pub fn on_stage(at: crate::scenery::Point, yaw: f32, scale: f32) -> Transform {
    Transform::from_translation(PLACE + Vec3::from_array(at) * SCALE)
        .with_rotation(Quat::from_rotation_y(yaw))
        .with_scale(Vec3::splat(scale * SCALE))
}

/// Where the camera stands to have what the eye asks for in the part of the window that the
/// frame leaves free.
pub fn view(eye: &Eye, window: Vec2, bounds: Vec2, frame: &Frame) -> Orbit {
    let lens = (FIELD_OF_VIEW / 2.0).tan();
    let most = window.x * 0.6;
    let (left, right) = (frame.left.min(most), frame.right.min(most));
    let free = Vec2::new(window.x - left - right, window.y - frame.below - frame.top)
        .max(Vec2::splat(120.0));
    let [wide, tall] = [eye.wide * SCALE, eye.tall * SCALE];
    let distance = (wide * window.y / free.x).max(tall * window.y / free.y) / (2.0 * lens);
    let distance = distance.clamp(camera::MIN_DISTANCE, 40.0);
    let unit = 2.0 * distance * lens / window.y;
    // The middle of the free part is beside the window's, and a little over it.
    let aside = (right - left) / 2.0 * unit;
    let down = (frame.below - frame.top) / 2.0 * unit / eye.pitch.cos();
    let across = Vec3::new(eye.yaw.cos(), 0.0, -eye.yaw.sin());
    Orbit {
        focus: PLACE + Vec3::from_array(eye.at) * SCALE + across * aside - Vec3::Y * down,
        yaw: eye.yaw,
        distance,
        lift: camera::pitch_at(distance) - eye.pitch,
        bounds,
    }
}

/// Keeps the camera before the stage. It comes a little closer as a scene begins and drifts to
/// one side and the other, so the depth of the scene is seen.
fn hold_camera(
    mut stage: ResMut<Stage>,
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
    let want = set.eye;
    let mut eye = stage.eye.unwrap_or(want);
    // From one step of the hill to the next it glides.
    let part = 1.0 - (-2.6 * time.delta_secs()).exp();
    for k in 0..3 {
        eye.at[k] += (want.at[k] - eye.at[k]) * part;
    }
    eye.wide += (want.wide - eye.wide) * part;
    eye.tall += (want.tall - eye.tall) * part;
    eye.pitch += (want.pitch - eye.pitch) * part;
    stage.eye = Some(eye);
    eye.yaw += 0.09 * (time.elapsed_secs() * 0.16).sin();
    let nearer = 1.0 + 0.07 * (-1.4 * stage.since).exp();
    eye.wide *= nearer;
    eye.tall *= nearer;
    for (mut orbit, mut transform) in &mut cameras {
        *orbit = view(&eye, window, orbit.bounds, stage.frame());
        *transform = orbit.transform();
    }
}

#[cfg(test)]
mod tests;
