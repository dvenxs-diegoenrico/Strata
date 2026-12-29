//! The game around the island: the start menu, the saved game and the first-game guide. Their
//! state and words come from `strata-panels`; this module draws
//! them with Bevy UI and carries out what they ask (a new island, a load, a save).
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Duration;

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;
use strata_panels::menu::{self, Beginning, Choice, Order, Title};
use strata_panels::save::{self, Loading, Progress, Slot};
use strata_panels::tutorial::{Stage, Step};
use strata_panels::{Action, Kind, View};
use strata_sim::demo_world::World;

use crate::hud::UiFont;
use crate::panels::{self, Base, Panels};
use crate::sim::{Sim, SimClock};

/// Everything the game keeps besides the world: the menu, the guide, the residents the player
/// watches (kept so a save from the macroquad game round-trips), where the save lives and the last
/// short message for the status line.
#[derive(Resource)]
pub struct Game {
    pub title: Title,
    pub tour: Option<Stage>,
    pub watched: BTreeSet<usize>,
    /// The save file. `None` is the one both games share (see `strata_panels::save`).
    pub slot: Option<PathBuf>,
    /// A short message and the time it stops showing.
    pub notice: Option<(String, f64)>,
    /// The followed person whose decision card the player put off, and the day to ask again.
    pub card_later: Option<(usize, u32)>,
    /// A new game waits for the player to choose where Puerto stands: the days do not run.
    pub founding: bool,
    /// The lab is on the screen, over the menu (`lab`).
    pub lab: bool,
    /// F9 was pressed once and loads if pressed again before this time: loading drops what was
    /// not saved, so it asks first.
    load_armed_until: Option<f64>,
    /// A save being played again. The game in play stays until it is whole.
    loading: Option<Loading>,
    loading_drawn: Option<Progress>,
    title_drawn: Option<Title>,
    tour_drawn: Option<(Stage, bool)>,
}

impl Game {
    /// `title` says whether the game opens on the menu (the window does; tests and captures don't).
    pub fn new(seed: u32, title: bool) -> Self {
        let mut menu = Title::new(seed);
        menu.open = title;
        menu.started = !title;
        Self {
            title: menu,
            tour: None,
            watched: BTreeSet::new(),
            slot: None,
            notice: None,
            card_later: None,
            founding: false,
            lab: false,
            load_armed_until: None,
            loading: None,
            loading_drawn: None,
            title_drawn: None,
            tour_drawn: None,
        }
    }

    /// The menu is what the player sees and presses: no panel and no lab over it.
    pub fn on_menu(&self, panels: &Panels) -> bool {
        self.title.open && !self.lab && !panels.is_open()
    }

    /// The welcome sheet of the guide is on screen.
    pub fn welcoming(&self) -> bool {
        self.tour == Some(Stage::Welcome) && !self.title.open
    }

    /// F9: the first press asks, a second press within three seconds loads.
    pub fn ask_load(&mut self, sim: &mut Sim, panels: &mut Panels, now: f64) {
        if self.load_armed_until.is_some_and(|until| now <= until) {
            self.load_armed_until = None;
            self.carry_out(Order::Load, sim, panels, now);
        } else {
            self.load_armed_until = Some(now + 3.0);
            self.tell(
                "Pulsa F9 otra vez para cargar: se pierde lo que no guardaste.",
                now,
            );
        }
    }

    /// How far the load under way got.
    pub fn loading(&self) -> Option<Progress> {
        self.loading.as_ref().map(Loading::progress)
    }

    /// Play on the game just loaded.
    fn enter(&mut self, slot: Slot, sim: &mut Sim, panels: &mut Panels, now: f64) {
        sim.replace(slot.world);
        self.watched = slot.watched;
        // A save from before Puerto was founded (older versions allowed it) asks for the site
        // again instead of leaving the island without Puerto.
        self.founding = sim
            .world()
            .campaign()
            .is_some_and(|campaign| campaign.can_found_puerto());
        self.card_later = None;
        self.tour = None;
        self.title.open = false;
        self.title.started = true;
        panels.view = self.founding.then(|| View::new(Kind::Works, 0));
        self.tell(slot.notice.unwrap_or("Partida cargada."), now);
    }

    /// Go to live on an island of the lab: from here on it is a game like any other, with the
    /// rules it was given, and it saves and loads with them.
    pub fn settle(
        &mut self,
        world: World,
        island: &str,
        sim: &mut Sim,
        panels: &mut Panels,
        now: f64,
    ) {
        sim.replace(world);
        sim.founded();
        self.lab = false;
        self.watched.clear();
        self.card_later = None;
        self.founding = false;
        self.tour = None;
        self.title.open = false;
        self.title.started = true;
        panels.view = None;
        self.tell(format!("Vives en la isla «{island}»."), now);
    }

    pub(crate) fn tell(&mut self, text: impl Into<String>, now: f64) {
        let text = text.into();
        if self.title.open {
            self.title.notice = Some(text.clone());
        }
        self.notice = Some((text, now + 4.0));
    }

    /// Puerto stands: the first life begins, as old as the menu says. The guide greets it, unless it
    /// is still to be born: then the player picks where, on the page this gives back.
    pub(crate) fn begin(&mut self, sim: &mut Sim) -> Option<View> {
        let beginning = self.title.beginning();
        sim.founded_with(beginning);
        self.founding = false;
        self.tour = (beginning != Beginning::Birth).then_some(Stage::Welcome);
        (beginning == Beginning::Birth).then(panels::cradles)
    }

    /// Carry out what the menu or a key asked for.
    pub fn carry_out(&mut self, order: Order, sim: &mut Sim, panels: &mut Panels, now: f64) {
        match order {
            Order::Start { seed, difficulty } => {
                sim.start(seed, difficulty);
                self.watched.clear();
                self.card_later = None;
                self.title.open = false;
                self.title.started = true;
                // As in the macroquad game, a new game first asks where Puerto stands; the guide
                // greets it once Puerto is founded.
                self.founding = sim
                    .world()
                    .campaign()
                    .is_some_and(|campaign| campaign.can_found_puerto());
                if self.founding {
                    self.tour = None;
                    panels.view = Some(View::new(Kind::Works, 0));
                } else {
                    panels.view = self.begin(sim);
                }
            }
            Order::Load => {
                match storage::read(self.slot.as_deref()).and_then(|bytes| Loading::new(&bytes)) {
                    Ok(loading) => self.loading = Some(loading),
                    Err(reason) => self.tell(reason, now),
                }
            }
            Order::Save if self.founding => {
                self.tell("Elige dónde fundar Puerto antes de guardar.", now);
            }
            Order::Save => {
                let world = sim.world();
                let followed = world.campaign().and_then(|campaign| campaign.followed());
                let bytes = save::encode(world, &self.watched, followed);
                let written = storage::write(self.slot.as_deref(), &bytes);
                self.tell(
                    match written {
                        Ok(()) => "Partida guardada.",
                        Err(reason) => reason,
                    },
                    now,
                );
            }
            Order::Resume => self.title.open = false,
            Order::Lab => self.lab = true,
            Order::Guide => panels.view = Some(View::new(Kind::Guide, 0)),
        }
    }

    /// An answer to the guide: where it goes next, and the life panel when the step needs it.
    pub fn step_tour(&mut self, step: Step, panels: &mut Panels) {
        let Some(stage) = self.tour else {
            return;
        };
        let life_open = panels
            .view
            .as_ref()
            .is_some_and(|view| view.kind == Kind::Life);
        let (next, open_life) = stage.step(step, life_open);
        self.tour = next;
        if open_life {
            panels.view = Some(View::new(Kind::Life, 0));
        } else if next.is_none() && step == Step::Skip {
            panels.view = None;
        }
    }
}

/// Where the saved game lives: a file on a desktop, the browser's storage on the web.
#[cfg(not(target_arch = "wasm32"))]
mod storage {
    use std::path::Path;
    use strata_panels::save::file;

    pub(super) fn write(slot: Option<&Path>, bytes: &[u8]) -> Result<(), &'static str> {
        match slot {
            Some(path) => file::write(path, bytes),
            None => file::write(&file::default_path()?, bytes),
        }
    }

    pub(super) fn read(slot: Option<&Path>) -> Result<Vec<u8>, &'static str> {
        match slot {
            Some(path) => file::read(path),
            None => file::read(&file::default_path()?),
        }
    }
}

/// On the web the save goes to the page's local storage, in base64 under the key the macroquad web
/// game uses. `slot` is a desktop path and has no meaning here.
#[cfg(target_arch = "wasm32")]
mod storage {
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    use std::path::Path;
    use strata_panels::save::MAX_FILE;

    const KEY: &str = "strata.partida.v1";

    fn local() -> Result<web_sys::Storage, &'static str> {
        web_sys::window()
            .and_then(|window| window.local_storage().ok().flatten())
            .ok_or("Este navegador no deja guardar partidas.")
    }

    pub(super) fn write(_slot: Option<&Path>, bytes: &[u8]) -> Result<(), &'static str> {
        local()?
            .set_item(KEY, &STANDARD.encode(bytes))
            .map_err(|_| "El navegador no pudo guardar la partida.")
    }

    pub(super) fn read(_slot: Option<&Path>) -> Result<Vec<u8>, &'static str> {
        let encoded = local()?
            .get_item(KEY)
            .ok()
            .flatten()
            .ok_or("Todavía no hay una partida guardada.")?;
        if encoded.len() > MAX_FILE.div_ceil(3) * 4 {
            return Err("Tamaño de partida inválido.");
        }
        STANDARD
            .decode(encoded)
            .map_err(|_| "No se pudo leer la partida del navegador.")
    }
}

/// Run condition: no save is being loaded, so keys, clicks and the clock work.
pub fn not_loading(game: Res<Game>) -> bool {
    game.loading.is_none()
}

/// How long a frame spends on a load: long enough that drawing costs little of it, short enough
/// that the window answers.
const LOAD_SLICE: Duration = Duration::from_millis(80);

/// Goes on with the load under way, one slice a frame. Escape drops it and the game in play goes on.
pub fn step_load(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    mut game: ResMut<Game>,
    mut sim: ResMut<Sim>,
    mut panels: ResMut<Panels>,
    mut clock: ResMut<SimClock>,
) {
    if game.loading.is_none() {
        return;
    }
    let now = time.elapsed_secs_f64();
    clock.remainder = 0.0;
    if keys.just_pressed(KeyCode::Escape) {
        keys.clear_just_pressed(KeyCode::Escape);
        game.loading = None;
        game.tell("Carga cancelada.", now);
        return;
    }
    let Some(mut loading) = game.loading.take() else {
        return;
    };
    let start = Instant::now();
    let done = loop {
        match loading.step() {
            Ok(false) if start.elapsed() < LOAD_SLICE => {}
            other => break other,
        }
    };
    match done {
        Ok(false) => game.loading = Some(loading),
        Ok(true) => match loading.finish() {
            Ok(slot) => game.enter(slot, &mut sim, &mut panels, now),
            Err(reason) => game.tell(reason, now),
        },
        Err(reason) => game.tell(reason, now),
    }
}

/// Run condition: the island lives while neither the menu nor the guide's welcome is on screen.
pub fn running(game: Res<Game>) -> bool {
    !game.title.open && !game.welcoming() && !game.founding
}

/// Run condition: the camera moves only when nothing covers the island.
pub fn free_view(game: Res<Game>, panels: Res<Panels>) -> bool {
    game.loading.is_none()
        && !game.title.open
        && !game.welcoming()
        && !panels.staged
        && (!panels.is_open() || panels.docked())
}

/// Run condition: the time keys work outside the menu.
pub fn title_closed(game: Res<Game>) -> bool {
    !game.title.open
}

/// A button of the menu.
#[derive(Component, Clone, Copy)]
pub struct Pick(pub Choice);

/// Width of the menu's column at the left of the window.
pub const MENU_WIDTH: f32 = 440.0;

#[derive(Component)]
pub struct TitleRoot;

#[derive(Component)]
pub struct TourRoot;

#[derive(Component)]
pub struct LoadingRoot;

/// A seed for "Semilla al azar". The clock is only a source of variety here; the world it starts
/// is still fully decided by the seed.
pub(crate) fn entropy(time: &Time<Real>) -> u32 {
    let nanos = time.elapsed().as_nanos() as u64 ^ 0x9E37_79B9_7F4A_7C15;
    let mixed = nanos.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    (mixed >> 32) as u32
}

/// Keys of the menu: digits into the seed, Enter, Escape and Backspace.
#[allow(clippy::too_many_arguments)]
pub fn title_keys(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut typed: MessageReader<KeyboardInput>,
    time: Res<Time<Real>>,
    mut game: ResMut<Game>,
    mut sim: ResMut<Sim>,
    mut panels: ResMut<Panels>,
    mut clock: ResMut<SimClock>,
) {
    if !game.on_menu(&panels) {
        typed.clear();
        return;
    }
    for input in typed.read() {
        if !input.state.is_pressed() {
            continue;
        }
        if let Key::Character(text) = &input.logical_key {
            for character in text.chars() {
                game.title.type_char(character);
            }
        }
    }
    if keys.just_pressed(KeyCode::Backspace) {
        game.title.backspace();
    }
    let order = if keys.just_pressed(KeyCode::Enter) {
        keys.clear_just_pressed(KeyCode::Enter);
        game.title.enter()
    } else if keys.just_pressed(KeyCode::Escape) {
        keys.clear_just_pressed(KeyCode::Escape);
        game.title.escape()
    } else {
        None
    };
    if let Some(order) = order {
        let now = time.elapsed_secs_f64();
        game.carry_out(order, &mut sim, &mut panels, now);
        clock.remainder = 0.0;
    }
}

/// Clicks on the menu's buttons.
#[allow(clippy::too_many_arguments)]
pub fn title_clicks(
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    picks: Query<(&Pick, &ComputedNode, &UiGlobalTransform)>,
    time: Res<Time<Real>>,
    mut game: ResMut<Game>,
    mut sim: ResMut<Sim>,
    mut panels: ResMut<Panels>,
    mut clock: ResMut<SimClock>,
) {
    if !buttons.just_pressed(MouseButton::Left) || !game.on_menu(&panels) {
        return;
    }
    let Some(cursor) = windows
        .iter()
        .next()
        .and_then(Window::physical_cursor_position)
    else {
        return;
    };
    let Some(choice) = picks
        .iter()
        .find(|(_, node, transform)| node.contains_point(**transform, cursor))
        .map(|(pick, ..)| pick.0)
    else {
        game.title.editing = false;
        return;
    };
    if let Some(order) = game.title.press(choice, entropy(&time)) {
        game.carry_out(order, &mut sim, &mut panels, time.elapsed_secs_f64());
        clock.remainder = 0.0;
    }
}

pub(crate) const BACK: Color = Color::srgba_u8(16, 24, 24, 242);
pub(crate) const EDGE: Color = Color::srgb_u8(55, 72, 63);
pub(crate) const PANEL: Color = Color::srgb_u8(24, 36, 35);
pub(crate) const TEXT: Color = Color::srgb_u8(244, 235, 207);
pub(crate) const MUTED: Color = Color::srgb_u8(180, 194, 176);
pub(crate) const GOLD: Color = Color::srgb_u8(240, 190, 103);

pub(crate) fn words(
    font: &Handle<Font>,
    text: impl Into<String>,
    size: f32,
    color: Color,
) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

fn pick(font: &Handle<Font>, label: String, choice: Choice, main: bool, width: f32) -> impl Bundle {
    let base = if main { EDGE } else { Color::NONE };
    (
        Pick(choice),
        Base(base),
        Node {
            width: px(width),
            padding: UiRect::axes(px(16), px(11)),
            border: UiRect::all(px(1)),
            ..default()
        },
        BackgroundColor(base),
        BorderColor::all(if main { GOLD } else { EDGE }),
        children![words(font, label, 19.0, if main { GOLD } else { TEXT })],
    )
}

/// Draw the menu again whenever it changes, and take it away when it closes or a panel covers it.
pub fn draw_title(
    mut commands: Commands,
    font: Option<Res<UiFont>>,
    panels: Res<Panels>,
    mut game: ResMut<Game>,
    roots: Query<Entity, With<TitleRoot>>,
) {
    let want = game.on_menu(&panels).then(|| game.title.clone());
    if want == game.title_drawn {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    game.title_drawn = want.clone();
    let Some(title) = want else {
        return;
    };
    let font = font.map(|f| f.0.clone()).unwrap_or_default();
    // One more choice has to fit in the same window: everything sits closer.
    let (edge, gap, apart) = if title.births {
        (28, 8, 10)
    } else {
        (80, 12, 22)
    };
    let column = commands
        .spawn((
            TitleRoot,
            Node {
                position_type: PositionType::Absolute,
                width: px(MENU_WIDTH),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(px(64), px(edge)),
                row_gap: px(gap),
                border: UiRect::right(px(1)),
                ..default()
            },
            BackgroundColor(BACK),
            BorderColor::all(GOLD),
            GlobalZIndex(20),
        ))
        .id();
    commands.spawn((words(&font, menu::HEADING, 16.0, GOLD), ChildOf(column)));
    commands.spawn((words(&font, "STRATA", 66.0, TEXT), ChildOf(column)));
    commands.spawn((
        Node {
            width: px(312),
            height: px(1),
            margin: UiRect::bottom(px(10)),
            ..default()
        },
        BackgroundColor(GOLD),
        ChildOf(column),
    ));
    commands.spawn((words(&font, menu::LINES[0], 21.0, TEXT), ChildOf(column)));
    commands.spawn((
        words(&font, menu::LINES[1], 18.0, MUTED),
        Node {
            margin: UiRect::bottom(px(apart)),
            ..default()
        },
        ChildOf(column),
    ));
    for (label, choice, main) in title.buttons() {
        commands.spawn((
            pick(&font, label.into(), choice, main, 312.0),
            ChildOf(column),
        ));
    }
    if let Some(notice) = &title.notice {
        commands.spawn((words(&font, notice.clone(), 17.0, GOLD), ChildOf(column)));
    }
    commands.spawn((
        words(&font, "SEMILLA DEL MUNDO", 14.0, GOLD),
        Node {
            margin: UiRect::top(px(apart + 2)),
            ..default()
        },
        ChildOf(column),
    ));
    let seed_text = if title.editing {
        format!("{}|", title.seed_text)
    } else {
        title.seed_text.clone()
    };
    commands.spawn((
        Node {
            column_gap: px(10),
            ..default()
        },
        ChildOf(column),
        children![
            pick(&font, seed_text, Choice::Seed, title.editing, 140.0),
            pick(
                &font,
                "Semilla al azar".into(),
                Choice::RandomSeed,
                false,
                162.0
            ),
        ],
    ));
    commands.spawn((words(&font, "DIFICULTAD", 14.0, GOLD), ChildOf(column)));
    commands.spawn((
        Node {
            column_gap: px(10),
            ..default()
        },
        ChildOf(column),
        children![
            pick(
                &font,
                title.difficulty.name().into(),
                Choice::Difficulty,
                false,
                140.0
            ),
            pick(&font, "Guía de juego".into(), Choice::Guide, false, 162.0),
        ],
    ));
    if title.births {
        commands.spawn((words(&font, "TU VIDA EMPIEZA", 14.0, GOLD), ChildOf(column)));
        commands.spawn((
            pick(
                &font,
                title.beginning().name().into(),
                Choice::Beginning,
                false,
                312.0,
            ),
            ChildOf(column),
        ));
    }
    let hint = if title.started {
        "Intro o Esc: volver a la isla"
    } else {
        "Intro: empezar una partida nueva"
    };
    commands.spawn((
        words(&font, hint, 15.0, MUTED),
        Node {
            margin: UiRect::top(px(18)),
            ..default()
        },
        ChildOf(column),
    ));
}

/// The sheet of a load under way: which year it plays again, over everything else.
pub fn draw_loading(
    mut commands: Commands,
    font: Option<Res<UiFont>>,
    mut game: ResMut<Game>,
    roots: Query<Entity, With<LoadingRoot>>,
) {
    let want = game.loading();
    if want == game.loading_drawn {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    game.loading_drawn = want;
    let Some(progress) = want else {
        return;
    };
    let font = font.map(|f| f.0.clone()).unwrap_or_default();
    let root = commands
        .spawn((
            LoadingRoot,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(BACK.with_alpha(0.6)),
            GlobalZIndex(40),
        ))
        .id();
    commands.spawn((
        Node {
            width: px(520),
            max_width: percent(94),
            flex_direction: FlexDirection::Column,
            padding: UiRect::axes(px(28), px(24)),
            row_gap: px(14),
            border: UiRect::all(px(2)),
            ..default()
        },
        BackgroundColor(PANEL),
        BorderColor::all(GOLD),
        ChildOf(root),
        children![
            words(&font, Progress::HEADING, 14.0, GOLD),
            words(&font, progress.line(), 21.0, TEXT),
            (
                Node {
                    width: percent(100),
                    height: px(12),
                    ..default()
                },
                BackgroundColor(EDGE),
                children![(
                    Node {
                        width: percent(progress.percent as f32),
                        height: percent(100),
                        ..default()
                    },
                    BackgroundColor(GOLD),
                )],
            ),
            words(&font, Progress::HINT, 15.0, MUTED),
        ],
    ));
}

/// The guide's strip at the foot of the screen, during its steps.
pub fn draw_tour(
    mut commands: Commands,
    font: Option<Res<UiFont>>,
    panels: Res<Panels>,
    mut game: ResMut<Game>,
    roots: Query<Entity, With<TourRoot>>,
) {
    let life_open = panels
        .view
        .as_ref()
        .is_some_and(|view| view.kind == Kind::Life);
    let want = game
        .tour
        .filter(|_| !game.title.open)
        .map(|stage| (stage, life_open));
    if want == game.tour_drawn {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    game.tour_drawn = want;
    let Some(strip) = want.and_then(|(stage, open)| stage.strip(open)) else {
        return;
    };
    let font = font.map(|f| f.0.clone()).unwrap_or_default();
    let root = commands
        .spawn((
            TourRoot,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                bottom: px(18),
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(15),
        ))
        .id();
    let plate = commands
        .spawn((
            Node {
                width: px(1100),
                max_width: percent(94),
                padding: UiRect::axes(px(20), px(14)),
                border: UiRect::all(px(2)),
                align_items: AlignItems::Center,
                column_gap: px(14),
                ..default()
            },
            BackgroundColor(PANEL),
            BorderColor::all(EDGE),
            ChildOf(root),
        ))
        .id();
    commands.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            flex_grow: 1.0,
            row_gap: px(4),
            ..default()
        },
        ChildOf(plate),
        children![
            words(&font, strip.heading, 14.0, GOLD),
            words(&font, strip.first, 18.0, TEXT),
            words(&font, strip.second, 16.0, MUTED),
        ],
    ));
    if let Some(next) = strip.next {
        commands.spawn((
            panels::button(&font, next, Action::Tour(Step::Next), true),
            ChildOf(plate),
        ));
    }
    if strip.skip {
        commands.spawn((
            panels::button(&font, "Saltar guía", Action::Tour(Step::Skip), false),
            ChildOf(plate),
        ));
    }
}
