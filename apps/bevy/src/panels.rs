//! The game's panels (vida, decretos, abasto, crónica, historias, linaje, censo, gobierno, guía) drawn with
//! Bevy UI in the editorial look of the macroquad game: dark green paper, a thin edge, gold
//! headings, and the same font. Their words come from `strata-panels`; this module lays them out
//! and turns keys and clicks into the shared [`View`]'s actions.
//! The player's orders on a panel (a decree, a town's works, the followed life's choices) are the
//! only place outside the clock where the world changes.
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;
use strata_panels::menu::Order;
use strata_panels::tutorial::{self, Step};
use strata_panels::{Action, Command, Item, Kind, Sheet, Tone, View};
use strata_sim::campaign::Expecting;
use strata_sim::demo_world::{World, MAX_TOWNS};

use crate::camera::Orbit;
use crate::entries;
use crate::game::Game;
use crate::hud::UiFont;
use crate::people::Folk;
use crate::sim::{Call, Sim, SimClock};

pub const PANEL: Color = Color::srgb_u8(24, 36, 35);
pub(crate) const EDGE: Color = Color::srgb_u8(55, 72, 63);
pub(crate) const TEXT: Color = Color::srgb_u8(244, 235, 207);
pub(crate) const MUTED: Color = Color::srgb_u8(180, 194, 176);
pub(crate) const GOLD: Color = Color::srgb_u8(240, 190, 103);
pub(crate) const ALARM: Color = Color::srgb_u8(220, 90, 70);
const GOOD: Color = Color::srgb_u8(151, 203, 142);
const BAR_BACK: Color = Color::srgb_u8(30, 26, 22);
const HOVER: Color = Color::srgba_u8(82, 112, 87, 110);
const SHADE: Color = Color::srgba(0.0, 0.0, 0.0, 0.68);

/// What a drawn panel was drawn for: the view (or the guide's welcome), the day, the world and
/// how many people are on the watched list.
type Drawn = (Option<View>, bool, u32, u32, usize, bool);

/// Which panel, which tab of a life, and which of the events it leads to.
type Page = (Kind, usize, Option<usize>);

/// The panel being read, if any, and what it was last drawn for.
#[derive(Resource, Default)]
pub struct Panels {
    pub view: Option<View>,
    /// The stage shows what the panel is about (`seats`): the panel moves aside for it.
    pub staged: bool,
    drawn: Option<Drawn>,
    /// Which page was last laid out, to keep the place where it was being read.
    read: Option<Page>,
    /// The page an event was opened from, and the place in it, to go back to.
    left: Option<(Page, f32)>,
    /// What came of the last thing the followed life decided, for the status line.
    decided: Option<String>,
}

impl Panels {
    /// Where to begin reading `page`, when the last one was being read at `scrolled`. The same page
    /// drawn again, for a new day or a choice made on it, stays where it was; an event is read from
    /// its top, and the page that led to it, from where it was left.
    fn place(&mut self, page: Option<Page>, scrolled: f32) -> f32 {
        let last = std::mem::replace(&mut self.read, page);
        if last == page {
            return scrolled;
        }
        let event_of = |page: Page| page.2.map(|_| (page.0, page.1, None));
        match (last, page) {
            (Some(last), Some(page)) if event_of(page) == Some(last) => {
                self.left = Some((last, scrolled));
                0.0
            }
            // From one event to what caused it: the way back is still to the page.
            (Some(last), Some(page)) if page.2.is_some() && event_of(last) == event_of(page) => 0.0,
            (last, page) => {
                let left = self.left.take();
                let back = last.and_then(event_of);
                left.filter(|(from, _)| back == Some(*from) && page == back)
                    .map_or(0.0, |(_, at)| at)
            }
        }
    }

    pub fn is_open(&self) -> bool {
        self.view.is_some()
    }

    /// Whether the open panel sits at the side, leaving the island free to look at and click.
    pub fn docked(&self) -> bool {
        let beside = |view: &View| crate::plan::picks_tiles(view) || view.kind == Kind::Holding;
        self.staged || self.view.as_ref().is_some_and(beside)
    }

    /// Whether keys go into the census search.
    pub fn typing(&self) -> bool {
        self.view.as_ref().is_some_and(View::typing)
    }

    /// Open `kind`, or close it if it is the one already open.
    pub fn toggle(&mut self, kind: Kind, town: usize) {
        if self.view.as_ref().is_some_and(|view| view.kind == kind) {
            self.view = None;
        } else {
            self.view = Some(View::new(kind, town));
        }
    }

    /// Puts on screen what the followed life has to decide: a moment before the page of the year.
    /// The page keeps what is marked on it when it is the one already open, unless it is a `new` one.
    fn show_waiting(&mut self, world: &World, new: bool) {
        let Some(id) = world.campaign().and_then(|campaign| campaign.followed()) else {
            return;
        };
        let moment = world.moment(id).is_some();
        let showing = self.view.as_ref().is_some_and(|view| {
            view.kind == Kind::Life && view.draft.card == moment && view.draft.year != moment
        });
        if showing && !new {
            return;
        }
        let mut view = View::new(Kind::Life, world.person(id).town);
        view.draft.card = moment;
        view.draft.year = !moment;
        self.view = Some(view);
    }

    /// Follow a button or a key. An order runs on the world; an answer to the guide moves it on.
    pub fn press(&mut self, action: Action, sim: &mut Sim, game: &mut Game) {
        if let Action::Tour(step) = action {
            game.step_tour(step, self);
            return;
        }
        if action == Action::Menu {
            self.view = None;
            game.title.open = true;
            game.title.notice = None;
            return;
        }
        let Some(view) = self.view.as_mut() else {
            // The guide's welcome is the only sheet without a view; closing it is playing free.
            if action == Action::Close && game.welcoming() {
                game.step_tour(Step::Free, self);
            }
            return;
        };
        if let Action::Run(command) = action {
            if view.run(sim.world_mut(), command) {
                game.tour = game.tour.map(|stage| stage.after(command));
                if let Command::Found(_) = command {
                    // Puerto moved: the island is built again, a life is followed, and the
                    // guide greets the game once the player closes the planner.
                    view.open = None;
                    if let Some(next) = game.begin(sim) {
                        *view = next;
                    }
                }
                if let Command::Year(..) | Command::Answer(..) | Command::Delegate(_, _, true) =
                    command
                {
                    // Decided: the next thing that waits, or back to the island.
                    self.decided = view.notice.take().map(|(text, _)| text);
                    self.view = None;
                    if sim.world().waiting() {
                        self.show_waiting(sim.world(), true);
                    }
                }
            }
            return;
        }
        if let Action::Watch(id) = action {
            if !game.watched.remove(&id) {
                game.watched.insert(id);
            }
        }
        let sheet = view.sheet_with(sim.world(), &game.watched);
        if !view.press(action, &sheet) {
            self.view = None;
        }
    }
}

/// When the followed life ends, stop the days and open its farewell, once for each death: the
/// panel then offers who carries the lineage on, as the macroquad game's "Despedida" did.
pub fn farewell(
    sim: Res<Sim>,
    mut clock: ResMut<SimClock>,
    mut panels: ResMut<Panels>,
    mut shown: Local<Option<usize>>,
) {
    let world = sim.world();
    let Some(id) = world.campaign().and_then(|campaign| campaign.followed()) else {
        return;
    };
    let person = world.person(id);
    if person.died.is_none() || *shown == Some(id) {
        return;
    }
    *shown = Some(id);
    clock.set_speed(0);
    panels.view = Some(View::new(Kind::Life, person.town));
}

/// The life panel open on the homes where a life can begin.
pub(crate) fn cradles() -> View {
    let mut view = View::new(Kind::Life, 0);
    view.draft.cradles = true;
    view
}

/// When the life waited for is born, stop the days and show it; when it no longer can be, offer the
/// homes again.
pub fn birth(
    sim: Res<Sim>,
    mut clock: ResMut<SimClock>,
    mut panels: ResMut<Panels>,
    mut waited: Local<Option<(u32, Expecting)>>,
) {
    let world = sim.world();
    let now = world.expecting().map(|life| (sim.generation(), life));
    let Some((island, life)) = std::mem::replace(&mut *waited, now) else {
        return;
    };
    if now.is_some() || island != sim.generation() {
        return;
    }
    let seated = world.campaign().and_then(|campaign| campaign.followed());
    let (mut view, text) = match seated {
        Some(id) => {
            let person = world.person(id);
            let name = person.name(id);
            let text = if person.age(world.month()) == 0 {
                format!("Ha nacido {name}. Esta vida es la tuya.")
            } else if life.after.is_some() {
                format!("La familia sigue con {name}.")
            } else {
                // The player went to follow someone else.
                return;
            };
            (View::new(Kind::Life, person.town), text)
        }
        None => (
            cradles(),
            "Ese hijo ya no nacerá. Elige otra casa.".to_string(),
        ),
    };
    view.notice = Some((text, false));
    clock.set_speed(0);
    panels.view = Some(view);
}

/// Shows what the followed life has to decide when the days stop for it, and lets them go on once
/// nothing waits. Closing the sheet decides nothing: the days stay stopped, and play brings it back.
pub fn ask(
    time: Res<Time<Real>>,
    sim: Res<Sim>,
    mut clock: ResMut<SimClock>,
    mut panels: ResMut<Panels>,
    mut game: ResMut<Game>,
) {
    if let Some(text) = panels.decided.take() {
        game.tell(text, time.elapsed_secs_f64());
        if !sim.world().waiting() {
            clock.release();
        }
    }
    if let Some(call) = clock.call.take() {
        panels.show_waiting(sim.world(), call == Call::New);
    }
}

/// When the followed person has a decision waiting, stop the days and show its card, as the
/// macroquad game did. Putting it off ("Decidir luego", or closing the panel) asks again a week
/// later.
pub fn offer_card(
    sim: Res<Sim>,
    mut clock: ResMut<SimClock>,
    mut panels: ResMut<Panels>,
    mut game: ResMut<Game>,
    mut offered: Local<Option<usize>>,
) {
    let world = sim.world();
    let Some(campaign) = world.campaign() else {
        return;
    };
    let Some(id) = campaign.followed() else {
        *offered = None;
        return;
    };
    // What stops the days goes first; the card waits its turn.
    if world.waiting() {
        return;
    }
    if world.card(id).is_none() {
        *offered = None;
        return;
    }
    let day = campaign.day();
    let showing = panels
        .view
        .as_ref()
        .is_some_and(|view| view.kind == Kind::Life && view.draft.card);
    if *offered == Some(id) {
        if !showing {
            game.card_later = Some((id, day + 7));
            *offered = None;
        }
        return;
    }
    if showing {
        // Opened by hand from the life panel: putting it off from there counts the same.
        *offered = Some(id);
        return;
    }
    if game
        .card_later
        .is_some_and(|(who, until)| who == id && day < until)
    {
        return;
    }
    *offered = Some(id);
    clock.set_speed(0);
    let mut view = View::new(Kind::Life, world.person(id).town);
    view.draft.card = true;
    panels.view = Some(view);
}

/// The root of the drawn panel.
#[derive(Component)]
pub struct PanelRoot;

/// The panel's paper, to tell a click on it from a click on the island behind a docked panel.
#[derive(Component)]
pub struct Paper;

/// A button of the panel and what it does.
#[derive(Component, Clone, Copy)]
pub struct Press(pub Action);

/// Which key opens which panel.
pub const KEYS: [(KeyCode, Kind); 11] = [
    (KeyCode::KeyV, Kind::Life),
    (KeyCode::KeyB, Kind::Decrees),
    (KeyCode::KeyR, Kind::Supply),
    (KeyCode::KeyC, Kind::Chronicle),
    (KeyCode::KeyH, Kind::Stories),
    (KeyCode::KeyF, Kind::Lineage),
    (KeyCode::KeyP, Kind::Census),
    (KeyCode::KeyO, Kind::Government),
    (KeyCode::KeyG, Kind::Guide),
    (KeyCode::KeyT, Kind::Works),
    (KeyCode::KeyI, Kind::Inspector),
];

/// The town whose hall is nearest the camera's focus, for the census and the government.
pub fn town_in_view(folk: &Folk, focus: Vec3) -> usize {
    folk.places
        .hall
        .iter()
        .enumerate()
        .filter_map(|(town, hall)| hall.map(|at| (town, at)))
        .min_by(|a, b| {
            let da = Vec2::new(a.1[0] - focus.x, a.1[2] - focus.z).length_squared();
            let db = Vec2::new(b.1[0] - focus.x, b.1[2] - focus.z).length_squared();
            da.total_cmp(&db)
        })
        .map_or(0, |(town, _)| town.min(MAX_TOWNS - 1))
}

/// The panel keys, the save keys, and Escape: it closes the panel open, or else goes to the menu.
#[allow(clippy::too_many_arguments)]
pub fn panel_keys(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut typed: MessageReader<KeyboardInput>,
    time: Res<Time<Real>>,
    folk: Res<Folk>,
    cameras: Query<&Orbit>,
    mut sim: ResMut<Sim>,
    mut game: ResMut<Game>,
    mut clock: ResMut<SimClock>,
    mut panels: ResMut<Panels>,
) {
    if game.title.open && !panels.is_open() {
        typed.clear();
        return;
    }
    if panels.typing() {
        search_keys(&mut keys, &mut typed, &mut panels);
        return;
    }
    typed.clear();
    if !game.title.open {
        let focus = cameras
            .iter()
            .next()
            .map_or(Vec3::ZERO, |orbit| orbit.focus);
        for (key, kind) in KEYS {
            if keys.just_pressed(key) {
                panels.toggle(kind, town_in_view(&folk, focus));
            }
        }
        if keys.just_pressed(KeyCode::F5) {
            game.carry_out(Order::Save, &mut sim, &mut panels, time.elapsed_secs_f64());
            clock.remainder = 0.0;
        }
        if keys.just_pressed(KeyCode::F9) {
            game.ask_load(&mut sim, &mut panels, time.elapsed_secs_f64());
            clock.remainder = 0.0;
        }
    }
    if !panels.is_open() && !game.welcoming() {
        if keys.just_pressed(KeyCode::Escape) && !game.title.open {
            keys.clear_just_pressed(KeyCode::Escape);
            game.title.open = true;
            game.title.notice = None;
        }
        return;
    }
    let mut actions = Vec::new();
    if keys.just_pressed(KeyCode::Escape) {
        keys.clear_just_pressed(KeyCode::Escape);
        actions.push(Action::Close);
    }
    if keys.just_pressed(KeyCode::Enter) && game.welcoming() && !panels.is_open() {
        actions.push(Action::Tour(Step::Start));
    }
    if keys.just_pressed(KeyCode::ArrowLeft) {
        actions.push(Action::Previous);
    }
    if keys.just_pressed(KeyCode::ArrowRight) {
        actions.push(Action::Next);
    }
    if keys.just_pressed(KeyCode::Backspace) {
        actions.push(Action::Back);
    }
    for action in actions {
        panels.press(action, &mut sim, &mut game);
    }
    if keys.just_pressed(KeyCode::Tab) {
        if let Some(view) = panels.view.as_mut() {
            let sheet = view.sheet_with(sim.world(), &game.watched);
            view.next_tab(&sheet);
        }
    }
}

/// Keys while the census search is open: characters into it, Backspace out of it, and Enter or
/// Escape to stop typing. No panel or clock key works meanwhile.
fn search_keys(
    keys: &mut ButtonInput<KeyCode>,
    typed: &mut MessageReader<KeyboardInput>,
    panels: &mut Panels,
) {
    let Some(view) = panels.view.as_mut() else {
        return;
    };
    for input in typed.read() {
        if !input.state.is_pressed() {
            continue;
        }
        if let Key::Character(text) = &input.logical_key {
            for character in text.chars() {
                view.type_char(character);
            }
        } else if input.logical_key == Key::Space {
            view.type_char(' ');
        }
    }
    if keys.just_pressed(KeyCode::Backspace) {
        view.backspace();
    }
    if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Escape) {
        keys.clear_just_pressed(KeyCode::Enter);
        keys.clear_just_pressed(KeyCode::Escape);
        view.census.typing = false;
    }
}

/// Run condition: the clock keys work when the census search is not taking the keys.
pub fn not_typing(panels: Res<Panels>) -> bool {
    !panels.typing()
}

/// Clicks on the panel's buttons and the guide's, tested against the laid-out nodes.
pub fn panel_clicks(
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    pressable: Query<(&Press, &ComputedNode, &UiGlobalTransform)>,
    mut sim: ResMut<Sim>,
    mut game: ResMut<Game>,
    mut panels: ResMut<Panels>,
) {
    if !buttons.just_pressed(MouseButton::Left) || (game.title.open && !panels.is_open()) {
        return;
    }
    let Some(cursor) = windows
        .iter()
        .next()
        .and_then(Window::physical_cursor_position)
    else {
        return;
    };
    let hit = pressable
        .iter()
        .find(|(_, node, transform)| node.contains_point(**transform, cursor))
        .map(|(press, ..)| press.0);
    if let Some(action) = hit {
        panels.press(action, &mut sim, &mut game);
    }
}

/// What the button under the cursor would do: the stage shows an option before it is chosen.
#[derive(Resource, Default)]
pub struct Pointed(pub Option<Action>);

/// A button as the cursor finds it: what it does, where it is and its shade.
type Pressable = (
    Option<&'static Press>,
    &'static ComputedNode,
    &'static UiGlobalTransform,
    &'static mut BackgroundColor,
    &'static Base,
    Option<&'static Lit>,
);

/// Shade the button under the cursor.
pub fn panel_hover(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut pointed: ResMut<Pointed>,
    mut pressable: Query<Pressable>,
) {
    let cursor = windows
        .iter()
        .next()
        .and_then(Window::physical_cursor_position);
    pointed.0 = None;
    for (press, node, transform, mut back, base, lit) in &mut pressable {
        let over = cursor.is_some_and(|at| node.contains_point(*transform, at));
        if over {
            pointed.0 = press.map(|press| press.0).or(pointed.0);
        }
        let want = if over {
            lit.map_or(HOVER, |lit| lit.0)
        } else {
            base.0
        };
        if back.0 != want {
            back.0 = want;
        }
    }
}

/// The resting background of a button, for when the cursor leaves it.
#[derive(Component, Clone, Copy)]
pub struct Base(pub Color);

/// The background of a button under the cursor, when the usual shade would hide its words.
#[derive(Component, Clone, Copy)]
pub struct Lit(pub Color);

/// Draw the open panel again when the view changes or the world moves on a day. With no panel
/// open, the guide's welcome is drawn as a sheet of its own.
#[allow(clippy::too_many_arguments)]
pub fn draw_panels(
    mut commands: Commands,
    sim: Res<Sim>,
    game: Res<Game>,
    font: Option<Res<UiFont>>,
    icons: Option<Res<crate::icons::Icons>>,
    mut panels: ResMut<Panels>,
    roots: Query<Entity, With<PanelRoot>>,
    bodies: Query<&ScrollPosition, With<Scrolls>>,
) {
    let welcome = panels.view.is_none() && game.welcoming();
    let want = (panels.view.is_some() || welcome).then(|| {
        (
            panels.view.clone(),
            welcome,
            sim.calendar().day_index,
            sim.generation(),
            game.watched.len(),
            panels.staged,
        )
    });
    if want == panels.drawn {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    panels.drawn = want.clone();
    let Some((view, ..)) = want else {
        return;
    };
    let sheet = match view {
        Some(view) => view.sheet_with(sim.world(), &game.watched),
        None => tutorial::welcome(),
    };
    let font = font.map(|f| f.0.clone()).unwrap_or_default();
    let docked = panels.docked();
    let page = panels.view.as_ref().map(|view| match view.kind {
        Kind::Life => (view.kind, view.tab, view.open),
        _ => (view.kind, 0, None),
    });
    let scrolled = bodies.iter().next().map_or(0.0, |at| at.0.y);
    let scrolled = panels.place(page, scrolled);
    spawn_sheet(
        &mut commands,
        &sheet,
        &font,
        icons.as_deref(),
        !welcome && !game.founding,
        docked,
        scrolled,
    );
}

/// Seconds a panel takes to come in, and from how many pixels away.
const COMES_IN: f32 = 0.22;
const FROM: f32 = 46.0;

/// A panel that has just been opened slides into its place: from the side when it stands beside
/// the island, from below when it covers it. One that is only drawn again, because a day went by
/// or another tab was opened, stays where it is.
pub fn slide_in(
    panels: Res<Panels>,
    time: Res<Time<Real>>,
    mut papers: Query<&mut Node, With<Paper>>,
    mut last: Local<(Option<Kind>, f32)>,
) {
    let open = panels.view.as_ref().map(|view| view.kind);
    if last.0 != open {
        *last = (open, 0.0);
    } else {
        last.1 += time.delta_secs().min(0.05);
    }
    let left = (1.0 - last.1 / COMES_IN).clamp(0.0, 1.0);
    let away = px(FROM * left * left * left);
    for mut node in &mut papers {
        let place = if panels.docked() {
            &node.left
        } else {
            &node.top
        };
        let rests = left == 0.0 && *place == Val::Auto;
        if rests || *place == away {
            continue;
        }
        if panels.docked() {
            node.left = away;
        } else {
            node.top = away;
        }
    }
}

/// The part of a panel that moves under the wheel when it does not fit.
#[derive(Component)]
pub struct Scrolls;

/// Moves the page of a panel at the side with the wheel, while the cursor is on it.
pub fn scroll_panel(
    wheel: Res<AccumulatedMouseScroll>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut bodies: Query<(&ComputedNode, &UiGlobalTransform, &mut ScrollPosition), With<Scrolls>>,
) {
    let by = match wheel.unit {
        MouseScrollUnit::Line => wheel.delta.y * 38.0,
        MouseScrollUnit::Pixel => wheel.delta.y,
    };
    let cursor = windows
        .iter()
        .next()
        .and_then(Window::physical_cursor_position);
    let Some(cursor) = cursor.filter(|_| by != 0.0) else {
        return;
    };
    for (node, transform, mut at) in &mut bodies {
        if node.contains_point(*transform, cursor) {
            let most = (node.content_size().y - node.size().y).max(0.0);
            at.0.y = (at.0.y - by).clamp(0.0, most * node.inverse_scale_factor());
        }
    }
}

fn tone(tone: Tone) -> Color {
    match tone {
        Tone::Plain => TEXT,
        Tone::Muted => MUTED,
        Tone::Accent => GOLD,
        Tone::Alarm => ALARM,
        Tone::Good => GOOD,
    }
}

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

pub fn button(
    font: &Handle<Font>,
    label: &str,
    action: Action,
    chosen: bool,
) -> impl Bundle + use<> {
    let base = if chosen { EDGE } else { Color::NONE };
    (
        Press(action),
        Base(base),
        Node {
            padding: UiRect::axes(px(14), px(7)),
            border: UiRect::all(px(1)),
            margin: UiRect::right(px(8)),
            ..default()
        },
        BorderColor::all(if chosen { GOLD } else { EDGE }),
        BackgroundColor(base),
        children![words(
            font,
            label.to_owned(),
            16.0,
            if chosen { GOLD } else { TEXT }
        )],
    )
}

/// Lay a sheet out over a shade. `close` adds the Cerrar button at the foot. A `docked` sheet sits
/// narrow at the right with no shade, so the island stays in view and takes clicks.
pub fn spawn_sheet(
    commands: &mut Commands,
    sheet: &Sheet,
    font: &Handle<Font>,
    icons: Option<&crate::icons::Icons>,
    close: bool,
    docked: bool,
    scrolled: f32,
) {
    let shade = commands
        .spawn((
            PanelRoot,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: if docked {
                    JustifyContent::FlexEnd
                } else {
                    JustifyContent::Center
                },
                align_items: AlignItems::Center,
                padding: UiRect::all(px(if docked { 18 } else { 0 })),
                ..default()
            },
            BackgroundColor(if docked { Color::NONE } else { SHADE }),
            GlobalZIndex(10),
        ))
        .id();
    let paper = commands
        .spawn((
            Paper,
            Node {
                width: px(if docked { 430 } else { 820 }),
                max_width: percent(94),
                min_height: px(if docked { 360 } else { 520 }),
                max_height: percent(92),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(26)),
                border: UiRect::all(px(2)),
                row_gap: px(10),
                ..default()
            },
            BackgroundColor(PANEL),
            BorderColor::all(EDGE),
            ChildOf(shade),
        ))
        .id();
    // Title and subtitle.
    commands.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(4),
            ..default()
        },
        ChildOf(paper),
        children![
            words(font, sheet.title.clone(), 28.0, TEXT),
            words(font, sheet.subtitle.clone(), 16.0, GOLD),
        ],
    ));
    if !sheet.tabs.is_empty() {
        let tabs = commands
            .spawn((
                Node {
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: px(6),
                    ..default()
                },
                ChildOf(paper),
            ))
            .id();
        for (i, name) in sheet.tabs.iter().enumerate() {
            commands.spawn((
                button(font, name, Action::Tab(i), i == sheet.tab),
                ChildOf(tabs),
            ));
        }
    }
    let body = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_direction: if docked {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                column_gap: px(26),
                row_gap: px(12),
                // What does not fit beside the island or the stage is reached with the wheel.
                min_height: px(0),
                overflow: if docked {
                    Overflow::scroll_y()
                } else {
                    Overflow::clip()
                },
                ..default()
            },
            Scrolls,
            ScrollPosition(Vec2::Y * scrolled),
            ChildOf(paper),
        ))
        .id();
    for (column, items) in [(0, &sheet.left), (1, &sheet.right)] {
        if items.is_empty() {
            continue;
        }
        let side = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_basis: match (docked, column == 0 && !sheet.right.is_empty()) {
                        (true, _) => Val::Auto,
                        (false, true) => percent(58),
                        (false, false) => percent(42),
                    },
                    flex_grow: if docked { 0.0 } else { 1.0 },
                    flex_shrink: if docked { 0.0 } else { 1.0 },
                    row_gap: px(5),
                    padding: if docked {
                        UiRect::top(px(if column == 1 { 10 } else { 0 }))
                    } else {
                        UiRect::left(px(if column == 1 { 22 } else { 0 }))
                    },
                    border: if docked {
                        UiRect::top(px(if column == 1 { 1 } else { 0 }))
                    } else {
                        UiRect::left(px(if column == 1 { 1 } else { 0 }))
                    },
                    ..default()
                },
                BorderColor::all(EDGE),
                ChildOf(body),
            ))
            .id();
        for item in items.iter() {
            spawn_item(commands, side, item, font, icons, docked);
        }
    }
    if docked {
        commands.spawn((entries::below(font), ChildOf(paper)));
    }
    let foot = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(6),
                padding: UiRect::top(px(12)),
                border: UiRect::top(px(1)),
                ..default()
            },
            BorderColor::all(EDGE),
            ChildOf(paper),
        ))
        .id();
    if sheet.pages > 1 {
        if sheet.page > 0 {
            commands.spawn((
                button(font, "Anterior", Action::Previous, false),
                ChildOf(foot),
            ));
        }
        commands.spawn((
            Node {
                margin: UiRect::right(px(8)),
                ..default()
            },
            ChildOf(foot),
            children![words(
                font,
                format!("Página {} de {}", sheet.page + 1, sheet.pages),
                15.0,
                MUTED
            )],
        ));
        if sheet.page + 1 < sheet.pages {
            commands.spawn((
                button(font, "Siguiente", Action::Next, false),
                ChildOf(foot),
            ));
        }
    }
    for (index, (label, action)) in sheet.buttons.iter().enumerate() {
        // An order or the guide's first answer is the main button: gold, like the macroquad game.
        let main = matches!(action, Action::Run(_)) || (!close && index == 0);
        commands.spawn((button(font, label, *action, main), ChildOf(foot)));
    }
    if close {
        commands.spawn((
            Node {
                flex_grow: 1.0,
                ..default()
            },
            ChildOf(foot),
        ));
        commands.spawn((
            button(font, "Cerrar (Esc)", Action::Close, false),
            ChildOf(foot),
        ));
    }
}

fn spawn_item(
    commands: &mut Commands,
    parent: Entity,
    item: &Item,
    font: &Handle<Font>,
    icons: Option<&crate::icons::Icons>,
    docked: bool,
) {
    match item {
        Item::Badge { icon, text } => {
            let row = commands
                .spawn((
                    Node {
                        align_items: AlignItems::Center,
                        column_gap: px(12),
                        margin: UiRect::top(px(2)),
                        ..default()
                    },
                    ChildOf(parent),
                ))
                .id();
            if let Some(badge) = icons.and_then(|icons| icons.badge(icon)) {
                commands.spawn((badge, ChildOf(row)));
            }
            commands.spawn((words(font, text.clone(), 18.0, TEXT), ChildOf(row)));
        }
        Item::Heading(text) => {
            commands.spawn((
                words(font, text.to_uppercase(), 13.0, GOLD),
                Node {
                    margin: UiRect::top(px(4)),
                    ..default()
                },
                ChildOf(parent),
            ));
        }
        Item::Line(text, how) => {
            commands.spawn((words(font, text.clone(), 17.0, tone(*how)), ChildOf(parent)));
        }
        Item::Meter { name, value, max } => {
            let filled = 100.0 * (*value).min(*max) as f32 / (*max).max(1) as f32;
            commands.spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(10),
                    ..default()
                },
                ChildOf(parent),
                children![
                    (
                        Node {
                            width: px(130),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        children![words(font, name.clone(), 15.0, TEXT)],
                    ),
                    (
                        Node {
                            // The number after it is always whole: the bar gives way.
                            width: px(190),
                            min_width: px(40),
                            height: px(14),
                            border: UiRect::all(px(1)),
                            ..default()
                        },
                        BackgroundColor(BAR_BACK),
                        BorderColor::all(EDGE),
                        children![(
                            Node {
                                width: percent(filled),
                                height: percent(100),
                                ..default()
                            },
                            BackgroundColor(GOLD),
                        )],
                    ),
                    (
                        Node {
                            flex_shrink: 0.0,
                            ..default()
                        },
                        children![words(font, value.to_string(), 14.0, MUTED)],
                    ),
                ],
            ));
        }
        Item::Row {
            lead,
            text,
            action,
            selected,
        } => {
            let base = if *selected { EDGE } else { Color::NONE };
            commands.spawn((
                Press(*action),
                Base(base),
                Node {
                    column_gap: px(14),
                    padding: UiRect::axes(px(10), px(if docked { 3 } else { 6 })),
                    border: UiRect::bottom(px(1)),
                    ..default()
                },
                BackgroundColor(base),
                BorderColor::all(EDGE),
                ChildOf(parent),
                children![
                    (
                        Node {
                            min_width: px(150),
                            ..default()
                        },
                        children![words(font, lead.clone(), 15.0, GOLD)],
                    ),
                    words(font, text.clone(), 16.0, TEXT),
                ],
            ));
        }
        Item::Gauge {
            name,
            cells,
            tone: how,
            note,
            action,
        } => {
            let bar = (&**name, *cells, tone(*how));
            entries::gauge(commands, parent, font, bar, note, *action);
        }
        Item::Named {
            name,
            text,
            tone: how,
        } => entries::named(commands, parent, font, name, text, tone(*how)),
        Item::Told { text, note, action } => {
            entries::told(commands, parent, font, text, note, *action);
        }
        Item::Bars(bars) => {
            let peak = bars.iter().map(|(_, n)| *n).max().unwrap_or(1).max(1);
            let chart = commands
                .spawn((
                    Node {
                        height: px(170),
                        align_items: AlignItems::FlexEnd,
                        column_gap: px(6),
                        ..default()
                    },
                    ChildOf(parent),
                ))
                .id();
            for (label, value) in bars {
                let tall = 100.0 * *value as f32 / peak as f32;
                commands.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::FlexEnd,
                        height: percent(100),
                        flex_grow: 1.0,
                        ..default()
                    },
                    ChildOf(chart),
                    children![
                        words(font, value.to_string(), 12.0, TEXT),
                        (
                            Node {
                                width: percent(70),
                                height: percent(tall * 0.75),
                                ..default()
                            },
                            BackgroundColor(GOLD),
                        ),
                        words(font, label.clone(), 12.0, MUTED),
                    ],
                ));
            }
        }
        Item::Gap => {
            commands.spawn((
                Node {
                    height: px(8),
                    ..default()
                },
                ChildOf(parent),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::people::Drawings;

    #[test]
    fn the_same_key_opens_and_closes_its_panel_and_another_key_swaps_it() {
        let mut panels = Panels::default();
        panels.toggle(Kind::Census, 3);
        assert_eq!(
            panels.view.as_ref().map(|v| (v.kind, v.town)),
            Some((Kind::Census, 3))
        );
        panels.toggle(Kind::Stories, 3);
        assert_eq!(panels.view.as_ref().map(|v| v.kind), Some(Kind::Stories));
        panels.toggle(Kind::Stories, 3);
        assert!(!panels.is_open());
    }

    #[test]
    fn the_panels_read_the_town_nearest_the_camera() {
        let mut folk = Folk::new(Drawings::empty());
        assert_eq!(
            town_in_view(&folk, Vec3::ZERO),
            0,
            "no towns yet: the first"
        );
        folk.places.hall[1] = Some([5.0, 0.0, 5.0]);
        folk.places.hall[3] = Some([-4.0, 0.0, 1.0]);
        assert_eq!(town_in_view(&folk, Vec3::new(4.0, 2.0, 4.5)), 1);
        assert_eq!(town_in_view(&folk, Vec3::new(-3.0, 0.0, 0.0)), 3);
    }

    #[test]
    fn every_key_opens_a_different_panel() {
        let kinds: std::collections::HashSet<_> = KEYS.iter().map(|(_, kind)| *kind).collect();
        assert_eq!(kinds.len(), Kind::ALL.len());
        let keys: std::collections::HashSet<_> = KEYS.iter().map(|(key, _)| *key).collect();
        for taken in [
            KeyCode::KeyW,
            KeyCode::KeyA,
            KeyCode::KeyS,
            KeyCode::KeyD,
            KeyCode::KeyQ,
            KeyCode::KeyE,
            KeyCode::Space,
            KeyCode::F5,
            KeyCode::F9,
        ] {
            assert!(
                !keys.contains(&taken),
                "{taken:?} already moves the camera or the clock"
            );
        }
    }
}
