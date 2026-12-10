#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use macroquad::prelude::*;
use strata_sim::calendar::{Calendar, HOURS_PER_DAY, HOURS_PER_MONTH};
use strata_sim::campaign::{Activity, Difficulty};
use strata_sim::demo_world::{Decree, LifeAction, World, END_MONTH, TOWN_COUNT, TOWN_NAMES};

use std::collections::BTreeSet;

mod alerts;
mod blessings;
mod campaign_ui;
mod card_ui;
mod census;
mod climate_ui;
mod daylight;
mod dev_ui;
mod government_ui;
mod guide;
mod hex_view;
mod icons;
mod illustrated_map;
mod island;
mod legacy;
mod lineage_ui;
mod map_camera;
mod menu;
mod mountain_relief;
mod palette;
mod places;
mod relief;
mod relocation_ui;
mod save_slot;
mod sea_routes;
mod seeded_map;
mod settlement_ui;
mod stories_ui;
mod supply;
mod tutorial;
mod weather_fx;
use island::{Cast, Island, Season, Walker};
use map_camera::MapCamera;

const WIDTH: f32 = 1280.0;
const HEIGHT: f32 = 864.0;
const MAP: Rect = Rect::new(26.0, 149.0, 800.0, 600.0);
const NORTH_SOUTH_TILES: i32 = 6;
const EAST_WEST_TILES: i32 = 8;
const TOWN_POINTS: [(f32, f32); TOWN_COUNT] = island::settlements::town_points();
const SPEEDS: [f32; 4] = [0.0, 1.0, 4.0, 12.0];
const CAMPAIGN_SPEEDS: [f32; 5] = [0.0, 1.0, 7.0, 28.0, 112.0];
const BACK: Color = color_u8!(16, 24, 24, 255);
const PANEL: Color = color_u8!(24, 36, 35, 255);
const EDGE: Color = color_u8!(55, 72, 63, 255);
const TEXT: Color = color_u8!(244, 235, 207, 255);
const MUTED: Color = color_u8!(180, 194, 176, 255);
const GOLD: Color = color_u8!(240, 190, 103, 255);
const GREEN: Color = color_u8!(151, 203, 142, 255);
const RED: Color = color_u8!(244, 145, 120, 255);

thread_local! {
    static UI_FONT: Font = {
        let font = load_ttf_font_from_bytes(include_bytes!("../assets/AtkinsonHyperlegible-Regular.ttf"))
            .expect("embedded interface font");
        let mut characters = Font::ascii_character_list();
        characters.extend("ÁÉÍÓÚáéíóúñç·¿–−".chars());
        for size in [15, 16, 17, 18, 19, 20, 23, 24, 25, 30, 32, 35, 69] {
            font.populate_font_cache(&characters, size);
        }
        font
    };
}

const PAUSE: Rect = Rect::new(43.0, 787.0, 129.0, 37.0);
const STEP: Rect = Rect::new(743.0, 787.0, 67.0, 37.0);
const BLESS: Rect = Rect::new(879.0, 355.0, 110.0, 34.0);
const DROUGHT: Rect = Rect::new(1105.0, 355.0, 122.0, 34.0);
const NEXT: Rect = Rect::new(879.0, 586.0, 111.0, 34.0);
const HEIR: Rect = Rect::new(997.0, 586.0, 111.0, 34.0);
const MENU: Rect = Rect::new(1137.0, 29.0, 117.0, 36.0);
const SAVE: Rect = Rect::new(938.0, 29.0, 90.0, 36.0);
const LOAD: Rect = Rect::new(1034.0, 29.0, 90.0, 36.0);
const WHY: Rect = Rect::new(1137.0, 312.0, 90.0, 28.0);
const CLOSE_WHY: Rect = Rect::new(755.0, 544.0, 123.0, 38.0);
const LIFE: Rect = Rect::new(1066.0, 409.0, 161.0, 29.0);
const REST: Rect = Rect::new(400.0, 491.0, 220.0, 40.0);
const HELP: Rect = Rect::new(634.0, 491.0, 242.0, 40.0);
const ZOOM_MINUS: Rect = Rect::new(596.0, 113.0, 38.0, 27.0);
const ZOOM_PLUS: Rect = Rect::new(644.0, 113.0, 38.0, 27.0);
const MAP_RESET: Rect = Rect::new(754.0, 113.0, 72.0, 27.0);
const ISLAND_ALERTS: Rect = Rect::new(320.0, 113.0, 178.0, 27.0);
const LOCATE: Rect = Rect::new(1132.0, 498.0, 95.0, 26.0);

/// The rule sets every new game starts with: careers, merchants at sea and town treasuries.
const GAME_RULES: strata_sim::campaign::CampaignOptions = strata_sim::campaign::CampaignOptions {
    careers: true,
    trade: true,
    state: true,
    justice: true,
    rumors: true,
    unrest: true,
    polity: true,
    council: true,
    rebellion: true,
    diplomacy: true,
    migration: true,
    funerals: true,
    floods: true,
    spoilage: true,
    epidemics: true,
    volcano: true,
    fire: true,
    damage: true,
    aftermath: true,
    economy: true,
    traits: true,
};

struct Demo {
    world: World,
    town: usize,
    followed: Option<usize>,
    speed: usize,
    resume_speed: usize,
    remainder: f32,
    notice: Option<(&'static str, f64)>,
    confirm_restart: bool,
    explain_market: bool,
    choose_life: bool,
    title: bool,
    started: bool,
    cast: Cast,
    place: Option<usize>,
    scene_time: f32,
    census: Option<census::Census>,
    watched: BTreeSet<usize>,
    view: MapCamera,
    choose_blessing: bool,
    confirm_drought: bool,
    burst: Option<blessings::Burst>,
    journal: Option<campaign_ui::Journal>,
    lineage: Option<lineage_ui::Lineage>,
    government: Option<government_ui::Government>,
    stories: Option<stories_ui::Stories>,
    card: Option<card_ui::CardPanel>,
    card_snooze: Option<(usize, u32)>,
    difficulty: Difficulty,
    seed_text: String,
    editing_seed: bool,
    replace_seed_text: bool,
    used_seeds: BTreeSet<u32>,
    next_seed_pending: bool,
    prefer_seeded: bool,
    manual_settlement: bool,
    planner: Option<settlement_ui::Planner>,
    seeded_map: Option<seeded_map::SeededMap>,
    inspector: Option<dev_ui::Inspector>,
    relief: Option<relief::Relief>,
    guide: Option<guide::Page>,
    supply: Option<supply::Supply>,
    shipment: Option<supply::Shipment>,
    alerts: alerts::Alerts,
    show_weather: bool,
    relocation: Option<relocation_ui::Relocation>,
    arrival_mark: Option<(usize, f64)>,
    show_routes: bool,
    legacy: Option<legacy::Legacy>,
    activity_result: Option<(usize, u32)>,
    life_draft: Option<Activity>,
    tutorial: Option<tutorial::Stage>,
}

impl Demo {
    fn new() -> Self {
        let world = World::new(42, 1_100);
        Self {
            followed: world.villager(0, None),
            world,
            town: 0,
            speed: 0,
            resume_speed: 1,
            remainder: 0.0,
            notice: None,
            confirm_restart: false,
            explain_market: false,
            choose_life: false,
            title: true,
            started: false,
            cast: Cast::default(),
            place: None,
            scene_time: 0.0,
            census: None,
            watched: BTreeSet::new(),
            view: MapCamera::new(MAP, island_bounds()),
            choose_blessing: false,
            confirm_drought: false,
            burst: None,
            journal: None,
            lineage: None,
            government: None,
            stories: None,
            card: None,
            card_snooze: None,
            difficulty: Difficulty::Gentle,
            seed_text: "42".into(),
            editing_seed: false,
            replace_seed_text: false,
            used_seeds: BTreeSet::new(),
            next_seed_pending: false,
            prefer_seeded: false,
            manual_settlement: false,
            planner: None,
            seeded_map: None,
            inspector: None,
            relief: None,
            guide: None,
            supply: None,
            shipment: None,
            alerts: alerts::Alerts::default(),
            show_weather: false,
            relocation: None,
            arrival_mark: None,
            show_routes: true,
            legacy: None,
            activity_result: None,
            life_draft: None,
            tutorial: None,
        }
    }

    fn set_speed(&mut self, speed: usize) {
        self.speed = if self.world.finished() {
            0
        } else {
            speed.min(self.speeds().len() - 1)
        };
        if self.speed > 0 {
            self.resume_speed = self.speed;
        }
    }

    fn speeds(&self) -> &'static [f32] {
        if self.world.campaign().is_some() {
            &CAMPAIGN_SPEEDS
        } else {
            &SPEEDS
        }
    }

    fn toggle_pause(&mut self) {
        self.set_speed(if self.speed == 0 {
            self.resume_speed
        } else {
            0
        });
    }

    fn advance(&mut self) {
        let dt = get_frame_time().min(0.25);
        if self.wants_map_input()
            && self
                .shipment
                .as_mut()
                .is_some_and(|shipment| shipment.advance(dt))
        {
            self.shipment = None;
        }
        if !self.wants_map_input() || self.speed == 0 || self.planner.is_some() {
            return;
        }
        self.scene_time += dt;
        self.remainder += self.speeds()[self.speed] * dt;
        for _ in 0..12 {
            if self.remainder < 1.0 || self.world.finished() {
                break;
            }
            self.remainder -= 1.0;
            if self.advance_world_day(self.speed <= 2) {
                break;
            }
        }
        if self.world.finished() {
            self.set_speed(0);
        }
    }

    fn advance_world_day(&mut self, allow_alert: bool) -> bool {
        self.sync_follow();
        let living = self
            .followed
            .filter(|&id| self.world.person(id).died.is_none());
        let ships = self
            .world
            .campaign()
            .map_or(0, |campaign| campaign.sea_cargo().len());
        self.world.advance_day();
        let Some(campaign) = self.world.campaign() else {
            return false;
        };
        let dead = living.filter(|&id| self.world.person(id).died.is_some());
        let crisis = self.alerts.update(
            campaign.day(),
            self.shortages(),
            allow_alert && dead.is_none() && !self.world.finished(),
        );
        if campaign.sea_cargo().len() < ships {
            self.notify("Llegó grano por mar. Consulta el envío en Crónica.");
        }
        if let Some(id) = dead {
            self.open_legacy(id);
            return self.legacy.is_some();
        }
        if let Some(town) = crisis {
            self.set_speed(0);
            self.remainder = 0.0;
            self.town = town;
            self.place = None;
            self.supply = Some(supply::Supply::new(true));
            true
        } else {
            self.offer_card()
        }
    }

    /// Pauses on a decision card when the followed person has one waiting.
    fn offer_card(&mut self) -> bool {
        let Some(id) = self.followed else {
            return false;
        };
        let day = self.world.campaign().map_or(0, |campaign| campaign.day());
        if self
            .card_snooze
            .is_some_and(|(who, until)| who == id && day < until)
        {
            return false;
        }
        let Some(card) = self.world.card(id) else {
            return false;
        };
        self.card = Some(card_ui::CardPanel::new(card));
        self.set_speed(0);
        self.remainder = 0.0;
        true
    }

    fn snooze_card(&mut self) {
        if let Some(panel) = self.card.take() {
            let day = self.world.campaign().map_or(0, |campaign| campaign.day());
            self.card_snooze = Some((panel.person(), day + 7));
        }
    }

    fn shortages(&self) -> [u32; TOWN_COUNT] {
        std::array::from_fn(|town| {
            self.world
                .campaign()
                .and_then(|campaign| campaign.food_report(town))
                .map_or(0, |report| report.shortage_percent())
        })
    }

    fn step_day(&mut self) {
        self.set_speed(0);
        if !self.world.finished() {
            self.advance_world_day(false);
            self.scene_time += 0.35;
            self.remainder = 0.0;
        }
    }

    fn step_month(&mut self) {
        self.set_speed(0);
        self.remainder = 0.0;
        if self.world.campaign().is_some() {
            let month = self.world.month();
            while self.world.month() == month && !self.world.finished() {
                if self.advance_world_day(false) {
                    break;
                }
            }
        } else {
            self.world.advance();
        }
    }

    fn open_legacy(&mut self, id: usize) {
        self.legacy = legacy::Legacy::new(&self.world, id);
        if self.legacy.is_some() {
            self.set_speed(0);
            self.remainder = 0.0;
        }
    }

    /// Records who the player follows as a replay command, once the person is alive.
    fn sync_follow(&mut self) {
        let Some(id) = self.followed else {
            return;
        };
        if self
            .world
            .campaign()
            .is_some_and(|campaign| campaign.followed() != Some(id))
            && self.world.person(id).died.is_none()
        {
            let _ = self.world.follow(id);
        }
    }

    fn follow_heir(&mut self, id: usize) {
        self.followed = Some(id);
        self.sync_follow();
        self.card = None;
        self.town = self.world.person(id).town;
        self.place = None;
        self.legacy = None;
        self.journal = None;
        self.choose_life = false;
        self.supply = None;
        self.show_weather = false;
        self.relocation = None;
        self.activity_result = None;
        self.life_draft = None;
        if self.tutorial.is_some() {
            self.close_tutorial();
        }
        if let Some(relief) = &mut self.relief {
            relief.focus_town(self.town);
        } else {
            self.view.focus(places::town_focus(self.town).center());
        }
    }

    fn select_town(&mut self, town: usize) {
        if town != self.town {
            self.town = town;
            self.followed = self.world.villager(town, None);
        }
        self.place = None;
    }

    fn take_life_turn(&mut self, id: usize) {
        if let Some((_, day)) = self
            .world
            .campaign()
            .and_then(|campaign| campaign.activity_due(id))
        {
            self.set_speed(0);
            while !self.world.finished()
                && self.world.person(id).died.is_none()
                && self
                    .world
                    .campaign()
                    .is_some_and(|campaign| campaign.day() < day)
            {
                self.step_day();
            }
            self.activity_result = Some((id, day));
            self.notice = None;
            if self.tutorial == Some(tutorial::Stage::Scheduled) {
                self.tutorial = Some(tutorial::Stage::Result);
            }
        } else {
            self.activity_result = None;
        }
        self.life_draft = None;
        self.choose_life = true;
    }

    fn open_life(&mut self) {
        self.activity_result = None;
        self.life_draft = None;
        self.choose_life = self.followed.is_some();
    }

    fn close_tutorial(&mut self) {
        self.tutorial = None;
        self.supply = None;
        self.choose_life = false;
        self.choose_blessing = false;
        self.confirm_drought = false;
        self.journal = None;
        self.lineage = None;
        self.government = None;
        self.stories = None;
        self.life_draft = None;
    }

    fn click(&mut self, cursor: Vec2, walkers: &[Walker]) {
        if let Some(page) = self.guide {
            self.guide = page.click(cursor);
            return;
        }
        if let Some(stage) = self.tutorial.filter(|_| self.legacy.is_none()) {
            if stage.click(self, cursor) {
                return;
            }
        }
        if let Some(panel) = self.card.take() {
            match panel.click(cursor) {
                card_ui::Answer::Pick(option) => {
                    match self.world.choose_card(panel.person(), option) {
                        Ok(()) => self.notify("Decisión tomada. Mira la Crónica."),
                        Err(reason) => {
                            self.notify(reason);
                            self.card = Some(panel);
                        }
                    }
                }
                card_ui::Answer::Later => {
                    self.card = Some(panel);
                    self.snooze_card();
                }
                card_ui::Answer::None => self.card = Some(panel),
            }
            return;
        }
        if let Some(mut panel) = self.stories.take() {
            match panel.click(cursor) {
                stories_ui::Action::Close => {}
                stories_ui::Action::Stay => self.stories = Some(panel),
                stories_ui::Action::GoTo(town) => {
                    // Only the view moves: the same as clicking the town on the map.
                    self.select_town(town);
                    if let Some(relief) = &mut self.relief {
                        relief.focus_town(town);
                    } else {
                        self.view.focus(self.panorama_focus().center());
                    }
                    self.notify("Vista en el pueblo de la crisis.");
                }
                stories_ui::Action::Watch(people) => {
                    self.watched.extend(people);
                    self.stories = Some(panel);
                    self.notify("Implicados añadidos a Vigilados (Padrón · S).");
                }
            }
            return;
        }
        if let Some(mut panel) = self.government.take() {
            if panel.click(self, cursor) {
                self.government = Some(panel);
            }
            return;
        }
        if let Some(mut panel) = self.lineage.take() {
            if panel.click(self, cursor) {
                self.lineage = Some(panel);
            }
            return;
        }
        if self.journal.is_some() && campaign_ui::LINEAGE.contains(cursor) {
            self.open_lineage();
            return;
        }
        if let Some(journal) = &mut self.journal {
            if !journal.click(self.world.campaign().unwrap(), self.followed, cursor) {
                self.journal = None;
            }
            return;
        }
        if let Some(panel) = &mut self.legacy {
            match panel.click(cursor) {
                legacy::Action::Stay => {}
                legacy::Action::Close => self.legacy = None,
                legacy::Action::Follow(id) => self.follow_heir(id),
                legacy::Action::Census => {
                    self.legacy = None;
                    self.open_census(census::Scope::Town);
                }
                legacy::Action::Chronicle(event) => {
                    self.journal = Some(campaign_ui::Journal::at(event))
                }
            }
            return;
        }
        if let Some(census) = &mut self.census {
            match census.click(cursor, &self.world, &mut self.watched) {
                census::Navigation::Stay => {}
                census::Navigation::Close => {
                    self.census = None;
                }
                census::Navigation::Follow(id) => {
                    self.census = None;
                    self.town = self.world.person(id).town;
                    self.followed = Some(id);
                    self.place = None;
                }
            }
            return;
        }
        if self.confirm_restart {
            if Rect::new(658.0, 479.0, 172.0, 43.0).contains(cursor) {
                self.start_guided();
            } else if Rect::new(449.0, 479.0, 172.0, 43.0).contains(cursor) {
                self.confirm_restart = false;
            }
            return;
        }
        if self.title {
            self.editing_seed = menu::SEED.contains(cursor);
            self.replace_seed_text = self.editing_seed;
            if menu::GUIDE.contains(cursor) {
                self.open_guide();
            } else if menu::NEW.contains(cursor) {
                self.new_from_menu();
            } else if menu::RANDOM_SEED.contains(cursor) {
                self.randomize_seed();
            } else if menu::CONTINUE.contains(cursor) {
                self.load();
            } else if self.started && menu::BACK_TO_WORLD.contains(cursor) {
                self.title = false;
            } else if menu::DIFFICULTY.contains(cursor) {
                self.difficulty = match self.difficulty {
                    Difficulty::Gentle => Difficulty::Historical,
                    Difficulty::Historical => Difficulty::Gentle,
                };
            }
            return;
        }
        if let Some(planner) = self.planner.take() {
            self.planner = planner.click(self, cursor);
            return;
        }
        if settlement_ui::OPEN.contains(cursor) && self.wants_map_input() {
            if let Some(campaign) = self.world.campaign().filter(|game| game.has_puerto_works()) {
                self.planner = Some(settlement_ui::Planner::new(campaign));
                self.inspector = None;
                settlement_ui::focus_on_puerto(self);
                return;
            }
        }
        if guide::OPEN.contains(cursor) {
            self.open_guide();
            return;
        }
        if self.show_weather {
            if let Some(panel) = &mut self.relocation {
                match panel.click(&mut self.world, cursor) {
                    relocation_ui::Action::Stay => {}
                    relocation_ui::Action::Close => self.relocation = None,
                    relocation_ui::Action::Moved(town) => {
                        self.followed = Some(panel.resident);
                        self.arrival_mark = Some((panel.resident, get_time()));
                        self.town = town;
                        self.place = None;
                        self.relocation = None;
                        self.show_weather = false;
                        self.set_speed(0);
                        self.remainder = 0.0;
                        if let Some(relief) = &mut self.relief {
                            relief.focus_town(town);
                        } else {
                            self.view.focus(self.panorama_focus().center());
                        }
                        self.notify("Hogar trasladado al pueblo seleccionado.");
                    }
                }
            } else if climate_ui::CLOSE.contains(cursor) {
                self.show_weather = false;
            } else if relocation_ui::OPEN.contains(cursor)
                && self.world.towns()[self.town].drought()
                && !self.world.finished()
            {
                let resident = self
                    .followed
                    .filter(|&id| {
                        let person = self.world.person(id);
                        person.town == self.town && person.died.is_none()
                    })
                    .or_else(|| self.world.villager(self.town, None));
                self.relocation = resident.map(relocation_ui::Relocation::new);
            } else if climate_ui::STEP.contains(cursor) {
                self.step_day();
            } else if climate_ui::IRRIGATE.contains(cursor)
                && self.world.can_irrigate(self.town).is_ok()
            {
                let text = self
                    .world
                    .irrigate(self.town)
                    .err()
                    .unwrap_or("Riego autorizado durante siete días.");
                self.notify(text);
            }
            return;
        }
        if let Some(supply) = &mut self.supply {
            match supply.click(&mut self.world, self.town, cursor) {
                supply::Action::Close => self.supply = None,
                supply::Action::NextDay => {
                    self.step_day();
                    if self.tutorial == Some(tutorial::Stage::Supply) {
                        self.tutorial = Some(tutorial::Stage::Report);
                    }
                }
                supply::Action::Blessings => {
                    self.supply = None;
                    self.choose_blessing = true;
                }
                supply::Action::Shipped(shipment) => self.shipment = Some(shipment),
                supply::Action::Sailed => {
                    self.supply = None;
                    self.shipment = None;
                    self.show_routes = true;
                    self.view.reset();
                    self.relief = None;
                    self.set_speed(0);
                    self.remainder = 0.0;
                    self.notify("Barco en camino. Avanza días para recibir el grano.");
                }
                supply::Action::ToggleAlerts => self.alerts.auto_pause = !self.alerts.auto_pause,
                supply::Action::Stay => {}
            }
            return;
        }
        if self.confirm_drought {
            if blessings::DRY_CANCEL.contains(cursor) {
                self.confirm_drought = false;
            } else if blessings::DRY_CONFIRM.contains(cursor) && self.order(Decree::Drought) {
                self.confirm_drought = false;
            }
            return;
        }
        if self.choose_blessing {
            if blessings::CLOSE.contains(cursor) {
                self.choose_blessing = false;
            } else if let Some((_, &decree)) = blessings::CHOICES
                .iter()
                .enumerate()
                .find(|(index, _)| blessings::choice(*index).contains(cursor))
            {
                if self.order(decree) {
                    self.choose_blessing = false;
                }
            }
            return;
        }
        if self.choose_life {
            if self.world.campaign().is_some() {
                if let Some(notice) = campaign_ui::life_click(self, cursor) {
                    self.notify(notice);
                }
                return;
            }
            if CLOSE_WHY.contains(cursor) {
                self.choose_life = false;
            } else if let Some(id) = self.followed {
                let action = if REST.contains(cursor) {
                    Some(LifeAction::Rest)
                } else if HELP.contains(cursor) {
                    Some(LifeAction::Help)
                } else {
                    None
                };
                if let Some(action) = action {
                    let notice = match self.world.choose_life(id, action) {
                        Ok(()) => "Actividad elegida para el próximo mes.",
                        Err(error) => error,
                    };
                    self.notify(notice);
                    self.choose_life = false;
                }
            }
            return;
        }
        if self.explain_market {
            if CLOSE_WHY.contains(cursor) {
                self.explain_market = false;
            }
            return;
        }
        if dev_ui::OPEN.contains(cursor)
            && self.wants_map_input()
            && self.world.campaign().is_some()
        {
            self.toggle_inspector();
            return;
        }
        if let Some(inspector) = &mut self.inspector {
            if inspector.closed_by(cursor) {
                self.inspector = None;
                return;
            }
            if inspector.click(cursor, &self.world, self.town) {
                return;
            }
        }
        if relief::TOGGLE.contains(cursor) {
            if self.world.campaign().is_some() {
                self.toggle_relief();
                return;
            }
        }
        if sea_routes::TOGGLE.contains(cursor) && self.has_sea_routes() {
            self.show_routes = !self.show_routes;
            return;
        }
        if let (Some(inspector), Some(map)) = (&mut self.inspector, &self.seeded_map) {
            if self.relief.is_none() && MAP.contains(cursor) && inspector.wants_tile() {
                inspector.set_tile(map.grid.at(self.view.world(cursor)));
                return;
            }
        }
        if LOCATE.contains(cursor) {
            if let Some(id) = self
                .followed
                .filter(|&id| self.world.person(id).died.is_none())
            {
                self.town = self.world.person(id).town;
                self.place = None;
                if let Some(relief) = &mut self.relief {
                    relief.focus_town(self.town);
                } else if let Some(walker) =
                    self.walkers().into_iter().find(|walker| walker.id == id)
                {
                    self.view.focus(walker.pos);
                }
                self.arrival_mark = Some((id, get_time()));
                return;
            }
        }
        if let Some(relief) = &mut self.relief {
            if MAP.contains(cursor) {
                match relief.click(cursor) {
                    relief::Pick::Place(index) => self.select_place(index),
                    relief::Pick::Town(town) => {
                        self.town = town;
                        self.followed = self.world.villager(town, None);
                        self.place = None;
                    }
                    relief::Pick::Resident { id, town } => {
                        self.town = town;
                        self.followed = Some(id);
                        self.place = None;
                    }
                    relief::Pick::None => {}
                }
                return;
            }
            if ZOOM_MINUS.contains(cursor) || ZOOM_PLUS.contains(cursor) {
                relief.zoom_by(if ZOOM_PLUS.contains(cursor) {
                    1.0
                } else {
                    -1.0
                });
                return;
            }
            if MAP_RESET.contains(cursor) {
                relief.reset();
                return;
            }
            if self.place.is_none() && places::TOWN_PANORAMA.contains(cursor) {
                relief.focus_town(self.town);
                return;
            }
        }
        if ZOOM_MINUS.contains(cursor) || ZOOM_PLUS.contains(cursor) {
            self.view.zoom_at(
                if ZOOM_PLUS.contains(cursor) {
                    1.0
                } else {
                    -1.0
                },
                MAP.center(),
            );
            return;
        }
        if MAP_RESET.contains(cursor) {
            self.view.reset();
            return;
        }
        if ISLAND_ALERTS.contains(cursor) {
            if let Some(town) = self.alerts.worst() {
                self.select_town(town);
                self.supply = Some(supply::Supply::new(true));
                return;
            }
        }
        if self.place.is_none() && places::TOWN_PANORAMA.contains(cursor) {
            self.view.focus(self.panorama_focus().center());
            return;
        }
        if let Some(index) = self.hovered_place(cursor) {
            self.select_place(index);
            return;
        }
        if self.place.is_none() && places::OPEN.contains(cursor) {
            let index = places::indices(self.town).next().expect("town landmarks");
            self.select_place(index);
            self.focus_place(index);
            return;
        }
        if let Some(index) = self.place {
            if places::CLOSE.contains(cursor) {
                self.place = None;
                return;
            }
            if places::PREV.contains(cursor) || places::NEXT.contains(cursor) {
                let next = places::adjacent(index, places::NEXT.contains(cursor));
                self.select_place(next);
                self.focus_place(next);
                return;
            }
            if places::ACTION.contains(cursor) {
                match places::ALL[index].action {
                    places::Action::Market => self.explain_market = true,
                    places::Action::Bless => self.choose_blessing = true,
                    places::Action::Follow => {
                        self.followed = self.world.villager(self.town, self.followed);
                        self.place = None;
                    }
                    places::Action::Census => self.open_census(census::Scope::Town),
                    places::Action::Focus => self.focus_place(index),
                }
                return;
            }
        }
        if let Some(index) = self.map_town_at(cursor) {
            self.town = index;
            self.followed = self.world.villager(index, None);
            self.place = None;
        } else if let Some(walker) = walkers.iter().rev().find(|walker| {
            MAP.contains(cursor) && walker.hitbox().contains(self.view.world(cursor))
        }) {
            self.town = walker.town;
            self.followed = Some(walker.id);
            self.place = None;
        } else if PAUSE.contains(cursor) {
            self.toggle_pause();
        } else if STEP.contains(cursor) {
            self.step_month();
        } else if campaign_ui::DAY.contains(cursor) && self.world.campaign().is_some() {
            self.step_day();
        } else if SAVE.contains(cursor) {
            self.sync_follow();
            let text = save_slot::save(&self.world, &self.watched, self.followed)
                .err()
                .unwrap_or("Partida guardada.");
            self.notify(text);
        } else if LOAD.contains(cursor) {
            self.load();
        } else if stories_ui::OPEN.contains(cursor) && self.world.campaign().is_some() {
            self.stories = Some(stories_ui::Stories::new(self));
        } else if government_ui::OPEN.contains(cursor) && self.has_government() {
            self.government = Some(government_ui::Government::new(self));
        } else if census::OPEN.contains(cursor) {
            self.open_census(census::Scope::Town);
        } else if census::FAMILY.contains(cursor) && self.followed.is_some() {
            self.open_census(census::Scope::Family);
        } else if campaign_ui::JOURNAL.contains(cursor) && self.world.campaign().is_some() {
            self.journal = Some(campaign_ui::Journal::new(false));
        } else if campaign_ui::LEDGER.contains(cursor)
            && self.followed.is_some()
            && self.world.campaign().is_some()
        {
            self.open_life();
        } else if self.place.is_none() && WHY.contains(cursor) {
            self.explain_market = true;
        } else if self.place.is_none()
            && climate_ui::OPEN.contains(cursor)
            && self.world.campaign().is_some()
        {
            self.notice = None;
            self.show_weather = true;
        } else if self.place.is_none() && BLESS.contains(cursor) {
            self.choose_blessing = true;
        } else if self.place.is_none()
            && supply::OPEN.contains(cursor)
            && self.world.campaign().is_some()
        {
            self.supply = Some(supply::Supply::new(false));
        } else if self.place.is_none() && DROUGHT.contains(cursor) {
            if self.river_protects_town() {
                self.notify("El río protege a este pueblo de la sequía.");
            } else {
                self.confirm_drought = true;
            }
        } else if NEXT.contains(cursor) {
            self.followed = self.world.villager(self.town, self.followed);
        } else if HEIR.contains(cursor) {
            if let Some(id) = self.followed.filter(|&id| {
                self.world.campaign().is_some() && self.world.person(id).died.is_some()
            }) {
                self.open_legacy(id);
            } else if let Some(heir) = self.followed.and_then(|id| self.world.heir(id)) {
                self.followed = Some(heir);
            }
        } else if LIFE.contains(cursor) {
            if let Some(id) = self
                .followed
                .filter(|&id| self.world.person(id).died.is_none())
            {
                self.take_life_turn(id);
            }
        } else if MENU.contains(cursor) {
            if self.next_seed_pending {
                self.randomize_seed();
            }
            self.title = true;
            self.set_speed(0);
        } else {
            for speed in 1..self.speeds().len() {
                if speed_button(speed).contains(cursor) {
                    self.set_speed(speed);
                }
            }
        }
    }

    fn randomize_seed(&mut self) {
        let current = self.seed_text.parse::<u32>().ok();
        let seed = std::iter::repeat_with(rand::rand)
            .find(|&seed| Some(seed) != current && !self.used_seeds.contains(&seed))
            .expect("available world seed");
        self.seed_text = seed.to_string();
        self.editing_seed = false;
        self.next_seed_pending = false;
    }

    fn new_from_menu(&mut self) {
        if self.seed_text.parse::<u32>().is_err() {
            self.notify("Introduce una semilla entre 0 y 4294967295.");
        } else if self.started {
            self.confirm_restart = true;
        } else {
            self.start_guided();
        }
    }

    fn start(&mut self) {
        let Ok(seed) = self.seed_text.parse::<u32>() else {
            self.confirm_restart = false;
            self.notify("Introduce una semilla entre 0 y 4294967295.");
            return;
        };
        let difficulty = self.difficulty;
        let auto_pause = self.alerts.auto_pause;
        let prefer_seeded = self.prefer_seeded;
        let manual_settlement = self.manual_settlement;
        let used_seeds = std::mem::take(&mut self.used_seeds);
        *self = Self::new();
        self.alerts.auto_pause = auto_pause;
        self.prefer_seeded = prefer_seeded;
        self.manual_settlement = manual_settlement;
        self.used_seeds = used_seeds;
        self.used_seeds.insert(seed);
        self.seed_text = seed.to_string();
        self.next_seed_pending = true;
        self.difficulty = difficulty;
        self.world = if self.prefer_seeded {
            World::new_seeded_campaign(seed, 1_100, difficulty, GAME_RULES)
        } else {
            World::new_campaign_with_options(seed, 1_100, difficulty, GAME_RULES)
        };
        self.card = None;
        self.card_snooze = None;
        self.configure_map(false);
        self.followed = self
            .world
            .residents(0)
            .find(|&id| (18..65).contains(&self.world.person(id).age(0)))
            .or_else(|| self.world.villager(0, None));
        self.title = false;
        self.started = true;
    }

    fn start_guided(&mut self) {
        self.start();
        if !self.title && self.manual_settlement && self.seeded_map.is_some() {
            self.planner = self.world.campaign().map(settlement_ui::Planner::new);
        } else if !self.title {
            self.tutorial = Some(tutorial::Stage::Welcome);
        }
    }

    fn load(&mut self) {
        match save_slot::load() {
            Ok(slot) => {
                let open_relief = self.relief.is_some();
                self.followed = slot
                    .followed
                    .or_else(|| slot.world.campaign().and_then(|c| c.followed()))
                    .or_else(|| slot.world.villager(self.town, None));
                if let Some(id) = self.followed {
                    self.town = slot.world.person(id).town;
                }
                self.world = slot.world;
                self.card = None;
                self.card_snooze = None;
                self.used_seeds.insert(self.world.seed());
                self.next_seed_pending = true;
                if let Some(campaign) = self.world.campaign() {
                    self.difficulty = campaign.difficulty();
                }
                self.watched = slot.watched;
                self.cast.invalidate();
                self.remainder = 0.0;
                self.place = None;
                self.burst = None;
                self.shipment = None;
                self.arrival_mark = None;
                self.alerts.reset(self.shortages());
                self.show_weather = false;
                self.relocation = None;
                self.legacy = None;
                self.activity_result = None;
                self.life_draft = None;
                self.tutorial = None;
                self.planner = self
                    .world
                    .campaign()
                    .filter(|game| self.manual_settlement && game.can_found_puerto())
                    .map(settlement_ui::Planner::new);
                self.configure_map(open_relief);
                self.title = false;
                self.started = true;
                self.set_speed(0);
                self.notify("Partida recuperada.");
            }
            Err(error) => self.notify(error),
        }
    }

    fn configure_map(&mut self, open_relief: bool) {
        self.inspector = None;
        let terrain = self
            .world
            .campaign()
            .filter(|campaign| self.prefer_seeded && campaign.uses_archipelago())
            .map(|campaign| campaign.terrain());
        self.seeded_map = terrain.map(seeded_map::SeededMap::new);
        self.view = MapCamera::new(
            MAP,
            if terrain.is_some() {
                MAP
            } else {
                island_bounds()
            },
        );
        self.relief = terrain.filter(|_| open_relief).map(relief::Relief::seeded);
    }

    fn toggle_inspector(&mut self) {
        self.inspector = self.inspector.is_none().then(dev_ui::Inspector::default);
    }

    fn toggle_relief(&mut self) {
        self.relief = if self.relief.is_some() {
            None
        } else {
            self.world.campaign().map(|campaign| {
                if self.seeded_map.is_some() {
                    relief::Relief::seeded(campaign.terrain())
                } else {
                    relief::Relief::new(campaign.terrain(), false)
                }
            })
        };
    }

    fn river_protects_town(&self) -> bool {
        self.world.campaign().is_some_and(|campaign| {
            campaign.drought_protection(self.town) == strata_sim::campaign::DroughtProtection::River
        })
    }

    fn map_pin(&self, town: usize) -> Rect {
        self.seeded_map.as_ref().map_or_else(
            || town_pin(town),
            |map| {
                let p = map.towns[town];
                Rect::new(p.x - 52.0, p.y - 34.0, 104.0, 25.0)
            },
        )
    }

    fn map_town_at(&self, cursor: Vec2) -> Option<usize> {
        if !MAP.contains(cursor) {
            return None;
        }
        (0..TOWN_COUNT)
            .find(|&town| {
                self.view
                    .overlay(self.map_pin(town))
                    .is_some_and(|pin| pin.contains(cursor))
            })
            .or_else(|| {
                let map = self.seeded_map.as_ref()?;
                map.towns.iter().position(|&town| {
                    self.view.screen(town).distance(cursor)
                        <= (1.5 * self.view.zoom() + 3.0).max(7.0)
                })
            })
    }

    fn town_anchor(&self, town: usize) -> Vec2 {
        self.seeded_map.as_ref().map_or_else(
            || town_pin(town).center() + vec2(0.0, 28.0),
            |map| map.towns[town],
        )
    }

    fn panorama_focus(&self) -> Rect {
        if let Some(map) = &self.seeded_map {
            let center = self
                .place
                .and_then(|place| map.landmark(place))
                .unwrap_or(map.towns[self.town]);
            Rect::new(center.x - 65.5, center.y - 23.7, 131.0, 47.4)
        } else {
            self.place.map_or_else(
                || places::town_focus(self.town),
                |id| places::ALL[id].focus(),
            )
        }
    }

    fn hovered_place(&self, cursor: Vec2) -> Option<usize> {
        places::hovered_marker(&self.view, cursor, |place| self.place_point(place))
    }

    fn place_point(&self, place: usize) -> Option<Vec2> {
        match &self.seeded_map {
            Some(map) => map.landmark(place),
            None => Some(places::ALL[place].point()),
        }
    }

    fn open_census(&mut self, scope: census::Scope) {
        self.census = Some(census::Census::new(
            &self.world,
            self.town,
            self.followed,
            &self.watched,
            scope,
        ));
    }

    fn select_place(&mut self, index: usize) {
        let town = places::ALL[index].town;
        if self.town != town {
            self.town = town;
            self.followed = self.world.villager(town, None);
        }
        self.place = Some(index);
        self.notice = None;
    }

    fn focus_place(&mut self, index: usize) {
        if let Some(relief) = &mut self.relief {
            relief.focus_place(index);
        } else if let Some(map) = &self.seeded_map {
            self.view.focus(
                map.landmark(index)
                    .unwrap_or(map.towns[places::ALL[index].town]),
            );
        } else {
            self.view.focus(places::ALL[index].focus().center());
        }
    }

    fn order(&mut self, decree: Decree) -> bool {
        match self.world.decree(self.town, decree) {
            Ok(()) => {
                self.burst = Some(blessings::Burst {
                    town: self.town,
                    decree,
                    started: get_time(),
                });
                self.notify(decree.name());
                true
            }
            Err(reason) => {
                self.notify(reason);
                false
            }
        }
    }

    fn has_sea_routes(&self) -> bool {
        self.world.campaign().is_some_and(|campaign| {
            campaign.uses_archipelago()
                || self.relief.as_ref().is_none_or(relief::Relief::illustrated)
        })
    }

    fn wants_map_input(&self) -> bool {
        !(self.title
            || self.confirm_restart
            || self.choose_life
            || self.explain_market
            || self.choose_blessing
            || self.confirm_drought
            || self.journal.is_some()
            || self.supply.is_some()
            || self.show_weather
            || self.legacy.is_some()
            || self.lineage.is_some()
            || self.government.is_some()
            || self.stories.is_some()
            || self.card.is_some()
            || self.guide.is_some()
            || self.tutorial.is_some()
            || self.census.is_some())
    }

    fn open_guide(&mut self) {
        self.editing_seed = false;
        self.view.cancel();
        self.guide = Some(
            if self.choose_life || self.lineage.is_some() || self.legacy.is_some() {
                guide::Page::People
            } else if self.explain_market || self.supply.is_some() || self.show_weather {
                guide::Page::Market
            } else if self.choose_blessing || self.confirm_drought {
                guide::Page::Blessings
            } else if self.journal.is_some() {
                guide::Page::Chronicle
            } else {
                guide::Page::Starting
            },
        );
    }

    fn has_government(&self) -> bool {
        self.world
            .campaign()
            .is_some_and(|campaign| campaign.polity_enabled())
    }

    fn open_lineage(&mut self) {
        if self.world.campaign().is_some() {
            self.lineage = Some(lineage_ui::Lineage::new(self));
        }
    }

    fn walkers(&mut self) -> Vec<Walker> {
        let zoom = self
            .relief
            .as_ref()
            .map_or(self.view.zoom(), relief::Relief::zoom);
        let pins = self
            .seeded_map
            .as_ref()
            .map_or(TOWN_POINTS, seeded_map::SeededMap::resident_pins);
        let mut walkers =
            self.cast
                .walkers_at(&self.world, MAP, pins, self.scene_time, self.followed, zoom);
        if let (Some(map), Some(campaign)) = (&self.seeded_map, self.world.campaign()) {
            map.position_walkers(&mut walkers, campaign.terrain(), self.followed);
        }
        walkers
    }

    fn notify(&mut self, message: &'static str) {
        self.notice = Some((message, get_time() + 3.5));
    }
}

fn island_bounds() -> Rect {
    let [width, depth] = island::settlements::SIZE.map(|n| n as f32);
    let horizontal = EAST_WEST_TILES as f32 * MAP.w / width;
    let vertical = NORTH_SOUTH_TILES as f32 * MAP.h / depth;
    Rect::new(
        MAP.x - horizontal,
        MAP.y - vertical,
        MAP.w + 2.0 * horizontal,
        MAP.h + 2.0 * vertical,
    )
}

fn window_conf() -> Conf {
    Conf {
        window_title: "STRATA · Demo nativa".to_owned(),
        window_width: WIDTH as i32,
        window_height: HEIGHT as i32,
        high_dpi: false,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let census_shots = std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--smoke-census");
    let town_shots = std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--smoke-towns");
    let zoom_shots = std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--smoke-zoom");
    let campaign_shots = std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--smoke-campaign");
    let relief_shots = std::env::args_os()
        .nth(1)
        .filter(|arg| arg == "--smoke-relief")
        .and_then(|_| std::env::args_os().nth(2))
        .map(std::path::PathBuf::from);
    let supply_shots = std::env::args_os()
        .nth(1)
        .filter(|arg| arg == "--smoke-supply")
        .and_then(|_| std::env::args_os().nth(2))
        .map(std::path::PathBuf::from);
    let drought_shots = std::env::args_os()
        .nth(1)
        .filter(|arg| arg == "--smoke-drought")
        .and_then(|_| std::env::args_os().nth(2))
        .map(std::path::PathBuf::from);
    let card_shots = std::env::args_os()
        .nth(1)
        .filter(|arg| arg == "--smoke-card")
        .and_then(|_| std::env::args_os().nth(2))
        .map(std::path::PathBuf::from);
    let legacy_shots = std::env::args_os()
        .nth(1)
        .filter(|arg| arg == "--smoke-weather-legacy")
        .and_then(|_| std::env::args_os().nth(2))
        .map(std::path::PathBuf::from);
    let relocation_shots = std::env::args_os()
        .nth(1)
        .filter(|arg| arg == "--smoke-relocation")
        .and_then(|_| std::env::args_os().nth(2))
        .map(std::path::PathBuf::from);
    let archipelago_shots = std::env::args_os()
        .nth(1)
        .filter(|arg| arg == "--smoke-archipelago")
        .and_then(|_| std::env::args_os().nth(2))
        .map(std::path::PathBuf::from);
    let crisis_shots = std::env::args_os()
        .nth(1)
        .filter(|arg| arg == "--smoke-crisis")
        .and_then(|_| std::env::args_os().nth(2))
        .map(std::path::PathBuf::from);
    let guide_shots = std::env::args_os()
        .nth(1)
        .filter(|arg| arg == "--smoke-guide")
        .and_then(|_| std::env::args_os().nth(2))
        .map(std::path::PathBuf::from);
    let tutorial_shots = std::env::args_os()
        .nth(1)
        .filter(|arg| arg == "--smoke-tutorial")
        .and_then(|_| std::env::args_os().nth(2))
        .map(std::path::PathBuf::from);
    let zoom_paths: Vec<_> = std::env::args_os().skip(2).take(4).collect();
    let smoke_path = std::env::args_os()
        .nth(1)
        .filter(|arg| arg == "--smoke-test")
        .and_then(|_| std::env::args_os().nth(2));
    let title_path = std::env::args_os().nth(3);
    let place_shots: Vec<_> = std::env::args_os().skip(4).take(2).collect();
    let census_paths: Vec<_> = std::env::args_os().skip(2).take(3).collect();
    let mut smoke_stage = 0;
    gl_set_drawcall_buffer_capacity(12_000, 18_000);
    let island = Island::new(MAP);
    let cover = embedded_texture(include_bytes!(
        "../../../assets/packed/scenes/scene_volcanic_village_village-view_dawn.png"
    ));
    let portraits = embedded_texture(include_bytes!("../../../assets/packed/portraits.png"));
    let canvas = render_target(WIDTH as u32, HEIGHT as u32);
    canvas.texture.set_filter(FilterMode::Linear);
    let place_preview = render_target(348, 126);
    place_preview.texture.set_filter(FilterMode::Nearest);
    let map_canvas = render_target(MAP.w as u32, MAP.h as u32);
    map_canvas.texture.set_filter(FilterMode::Nearest);
    let relief_canvas = render_target_ex(
        MAP.w as u32 / 2,
        MAP.h as u32 / 2,
        RenderTargetParams {
            depth: true,
            ..Default::default()
        },
    );
    relief_canvas.texture.set_filter(FilterMode::Nearest);
    let palette = palette::PaletteLock::new();
    let camera = Camera2D {
        render_target: Some(canvas.clone()),
        ..Camera2D::from_display_rect(Rect::new(0.0, 0.0, WIDTH, HEIGHT))
    };
    let mut demo = Demo::new();
    let launch = std::env::args_os().nth(1);
    let seeded_map_shots = launch
        .as_deref()
        .filter(|arg| *arg == "--smoke-seeded-map")
        .and_then(|_| std::env::args_os().nth(2))
        .map(std::path::PathBuf::from);
    let inspector_shots = launch
        .as_deref()
        .filter(|arg| *arg == "--smoke-inspector")
        .and_then(|_| std::env::args_os().nth(2))
        .map(std::path::PathBuf::from);
    let founding_shots = launch
        .as_deref()
        .filter(|arg| *arg == "--smoke-fundacion")
        .and_then(|_| std::env::args_os().nth(2))
        .map(std::path::PathBuf::from);
    let mut world_preview = None::<menu::WorldPreview>;
    if seeded_map_shots.is_some() {
        demo.prefer_seeded = true;
    }
    if founding_shots.is_some() {
        demo.prefer_seeded = true;
        demo.manual_settlement = true;
        let mountain_seed = (0..64).find(|&seed| {
            let terrain = strata_sim::terrain::Terrain::watersheds(seed);
            terrain.tiles.iter().filter(|tile| tile.biome == 1).count() > 120
                && terrain
                    .tiles
                    .iter()
                    .any(|tile| tile.freshwater == strata_sim::terrain::Freshwater::River)
        });
        demo.seed_text = mountain_seed.expect("mountain seed").to_string();
    }
    if launch.is_none() {
        rand::srand(macroquad::miniquad::date::now().to_bits());
        demo.prefer_seeded = true;
        demo.manual_settlement = true;
        demo.randomize_seed();
    }
    if inspector_shots.is_some() {
        demo.prefer_seeded = true;
        demo.start();
        assert!(demo.river_protects_town());
        demo.click(dev_ui::OPEN.center(), &[]);
    }
    if launch
        .as_deref()
        .is_some_and(|arg| arg == "--vida" || arg == "--relieve")
    {
        demo.prefer_seeded = true;
        demo.start();
        if launch.as_deref().is_some_and(|arg| arg == "--vida") {
            demo.choose_life = demo.followed.is_some();
        } else {
            demo.click(relief::TOGGLE.center(), &[]);
        }
    }
    let mut pinch_distance: Option<f32> = None;
    let mut suppress_touch_click = false;
    if crisis_shots.is_some() {
        demo.start();
        // Twelve years: enough for epidemics and unrest to leave threads behind.
        for _ in 0..12 * 336 {
            demo.step_day();
            demo.card = None;
        }
        // The followed person may have died on the way; the farewell is not what this shows.
        demo.legacy = None;
        demo.stories = Some(stories_ui::Stories::new(&demo));
        demo.click(stories_ui::CRISIS_TAB.center(), &[]);
        assert!(demo.stories.is_some());
    } else if guide_shots.is_some() {
        guide::exercise(&mut demo);
    } else if tutorial_shots.is_some() {
        demo.click(menu::NEW.center(), &[]);
        assert!(demo.tutorial == Some(tutorial::Stage::Welcome));
    } else if supply_shots.is_some() {
        demo.start();
        assert_eq!(demo.speed, 0);
        assert_eq!(demo.speeds()[demo.resume_speed], 1.0);
        demo.click(supply::OPEN.center(), &[]);
        assert!(demo.supply.is_some());
    } else if drought_shots.is_some() {
        select_dry_smoke_seed(&mut demo, &[0]);
        demo.start();
    } else if card_shots.is_some() {
        demo.start();
        let town = demo.world.person(demo.followed.unwrap()).town;
        demo.world
            .decree(town, strata_sim::demo_world::Decree::Drought)
            .unwrap();
        let followed = demo.followed.unwrap();
        for _ in 0..600 {
            if let Some(card) = demo.world.card(followed) {
                if card.situation.contains("hambre") && demo.card.is_some() {
                    break;
                }
                // Answer any illness card on the way so the hunger card gets its turn.
                if let Some(pick) = card.options.iter().position(|o| o.blocked.is_none()) {
                    demo.world.choose_card(followed, pick).unwrap();
                    demo.card = None;
                }
            }
            demo.step_day();
        }
        assert!(
            demo.card.is_some(),
            "the drought should raise a hunger card"
        );
        assert_eq!(demo.speed, 0);
    } else if archipelago_shots.is_some() {
        demo.start();
        assert!(demo.show_routes);
        assert_eq!(demo.town, 0);
    } else if relocation_shots.is_some() {
        select_dry_smoke_seed(&mut demo, &[0, 2]);
        demo.start();
        assert_eq!(demo.town, 0);
        assert!(demo.order(Decree::Drought));
        demo.world.decree(2, Decree::Drought).unwrap();
        demo.click(climate_ui::OPEN.center(), &[]);
        demo.click(relocation_ui::OPEN.center(), &[]);
        let resident = demo.relocation.as_ref().unwrap().resident;
        assert_eq!(demo.world.person(resident).town, 0);
        demo.click(relocation_ui::destination_row(1).center(), &[]);
        demo.click(relocation_ui::CONFIRM.center(), &[]);
        assert_eq!(demo.world.person(resident).town, 0);
        demo.click(relocation_ui::destination_row(0).center(), &[]);
        assert_eq!(demo.world.person(resident).town, 0);
    } else if legacy_shots.is_some() {
        demo.start();
        demo.followed = None;
        let town = (0..336 * 12)
            .find_map(|_| {
                let campaign = demo.world.campaign().unwrap();
                let watch = (0..TOWN_COUNT).find(|&town| campaign.drought_watch(town).is_some());
                if watch.is_none() {
                    demo.advance_world_day(false);
                }
                watch
            })
            .expect("a natural drought is forecast");
        demo.town = town;
        demo.click(climate_ui::OPEN.center(), &[]);
        assert!(demo.show_weather);
    } else if relief_shots.is_some() {
        demo.start();
        demo.set_speed(0);
        demo.click(relief::TOGGLE.center(), &[]);
    } else if campaign_shots {
        assert_eq!(census_paths.len(), 3);
        demo.start();
        demo.set_speed(0);
        demo.click(LIFE.center(), &[]);
        assert!(demo.choose_life);
    } else if census_shots {
        assert_eq!(census_paths.len(), 3);
        exercise_demo(&mut demo);
        demo.open_census(census::Scope::Island);
    } else if zoom_shots {
        assert_eq!(zoom_paths.len(), 4);
        demo.click(menu::NEW.center(), &[]);
        demo.click(tutorial::FREE.center(), &[]);
        demo.set_speed(0);
        let wide = demo.walkers().len();
        demo.click(places::TOWN_PANORAMA.center(), &[]);
        assert!(demo.view.zoom() >= 3.0);
        assert!(demo.walkers().len() > wide);
        let at = MAP.center();
        let before = demo.view.visible();
        demo.view.begin(at);
        assert!(!demo.view.end(at + vec2(80.0, 18.0)));
        assert!(demo.view.visible().x < before.x);
        demo.click(MAP_RESET.center(), &[]);
        assert!(demo.view.visible().w > MAP.w && demo.view.visible().h > MAP.h);
        demo.view.focus(town_pin(0).center() + vec2(14.0, 42.0));
        demo.town = 2;
        let click_town = demo.view.overlay(town_pin(0)).unwrap().center();
        demo.click(click_town, &[]);
        assert_eq!(demo.town, 0);
    } else if town_shots {
        assert!(census_paths.len() >= 2);
        demo.click(menu::NEW.center(), &[]);
        demo.click(tutorial::FREE.center(), &[]);
        demo.set_speed(0);
        for _ in 0..6 {
            demo.click(STEP.center(), &[]);
        }
        demo.click(town_pin(4).center(), &[]);
        assert_eq!((demo.town, demo.place), (4, None));
    }
    if smoke_path.is_some() && title_path.is_none() {
        exercise_demo(&mut demo);
    }
    loop {
        let scale = (screen_width() / WIDTH)
            .min(screen_height() / HEIGHT)
            .max(f32::EPSILON);
        let origin = vec2(
            (screen_width() - WIDTH * scale) / 2.0,
            (screen_height() - HEIGHT * scale) / 2.0,
        );
        let cursor = (Vec2::from(mouse_position()) - origin) / scale;
        let time = get_time() as f32;
        let map_input = demo.wants_map_input();
        let fingers: Vec<_> = touches()
            .into_iter()
            .filter(|finger| !matches!(finger.phase, TouchPhase::Ended | TouchPhase::Cancelled))
            .map(|finger| (finger.position - origin) / scale)
            .collect();
        if let [a, b, ..] = fingers.as_slice() {
            let point = (*a + *b) / 2.0;
            let distance = a.distance(*b).max(1.0);
            if map_input && MAP.contains(point) {
                if let Some(previous) = pinch_distance {
                    let ratio = distance / previous;
                    if let Some(relief) = &mut demo.relief {
                        relief.pinch(ratio);
                    } else {
                        demo.view.zoom_at(ratio.ln() / 1.24_f32.ln(), point);
                    }
                }
                pinch_distance = Some(distance);
                demo.view.cancel();
                suppress_touch_click = true;
            }
        } else {
            pinch_distance = None;
        }
        if let Some(relief) = demo.relief.as_mut().filter(|_| map_input) {
            relief.input(cursor, scale);
        }
        let flat_input = map_input && demo.relief.is_none();
        if flat_input && MAP.contains(cursor) {
            let wheel = mouse_wheel().1;
            if wheel != 0.0 {
                demo.view.zoom_at(wheel.signum(), cursor);
            }
        }
        if !suppress_touch_click && is_mouse_button_pressed(MouseButton::Left) {
            let began_drag = if map_input && MAP.contains(cursor) {
                if let Some(relief) = &mut demo.relief {
                    relief.begin_drag(cursor)
                } else {
                    demo.view.begin(cursor);
                    true
                }
            } else {
                false
            };
            if !began_drag {
                demo.click(cursor, &[]);
            }
        }
        if let Some(relief) = &mut demo.relief {
            if !map_input || suppress_touch_click {
                relief.cancel_drag();
            } else if is_mouse_button_down(MouseButton::Left) {
                relief.drag_to(cursor);
            } else if is_mouse_button_released(MouseButton::Left) && relief.finish_drag(cursor) {
                demo.click(cursor, &[]);
            }
        }
        if flat_input && !suppress_touch_click {
            if is_mouse_button_down(MouseButton::Left) {
                demo.view.update(cursor);
            }
            if is_mouse_button_released(MouseButton::Left) && demo.view.end(cursor) {
                let walkers = demo.walkers();
                demo.click(cursor, &walkers);
            }
        } else {
            demo.view.cancel();
        }
        if fingers.is_empty() {
            suppress_touch_click = false;
        }
        if let Some(page) = demo.guide {
            if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::G) {
                demo.guide = None;
            } else if is_key_pressed(KeyCode::Left) {
                demo.guide = page.adjacent(-1).or(Some(page));
            } else if is_key_pressed(KeyCode::Right) {
                demo.guide = page.adjacent(1).or(Some(page));
            }
        } else if !demo.title && demo.planner.is_some() {
            if is_key_pressed(KeyCode::Enter) {
                demo.click(settlement_ui::CONFIRM.center(), &[]);
            } else if is_key_pressed(KeyCode::Escape) {
                demo.click(MENU.center(), &[]);
            }
        } else if demo.world.campaign().is_some()
            && demo.wants_map_input()
            && is_key_pressed(KeyCode::F8)
        {
            demo.toggle_inspector();
        } else if demo.inspector.is_some()
            && demo.wants_map_input()
            && is_key_pressed(KeyCode::Escape)
        {
            demo.inspector = None;
        } else if is_key_pressed(KeyCode::G)
            && demo.census.is_none()
            && !demo.editing_seed
            && !demo.confirm_restart
        {
            demo.open_guide();
        } else if let Some(census) = &mut demo.census {
            if is_key_pressed(KeyCode::Escape) {
                demo.census = None;
            } else {
                census.input(&demo.world, &demo.watched);
            }
        } else if demo.confirm_restart {
            if is_key_pressed(KeyCode::Escape) {
                demo.confirm_restart = false;
            }
        } else if demo.title {
            if demo.editing_seed {
                while let Some(character) = get_char_pressed() {
                    if character.is_ascii_digit() && demo.replace_seed_text {
                        demo.seed_text.clear();
                        demo.replace_seed_text = false;
                    }
                    if character.is_ascii_digit() && demo.seed_text.len() < 10 {
                        demo.seed_text.push(character);
                    }
                }
                if is_key_pressed(KeyCode::Backspace) {
                    if demo.replace_seed_text {
                        demo.seed_text.clear();
                        demo.replace_seed_text = false;
                    } else {
                        demo.seed_text.pop();
                    }
                }
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Escape) {
                    demo.editing_seed = false;
                }
            } else if is_key_pressed(KeyCode::Enter) {
                if demo.started {
                    demo.title = false;
                } else {
                    demo.start_guided();
                }
            }
        } else if demo.tutorial.is_some()
            && demo.legacy.is_none()
            && is_key_pressed(KeyCode::Escape)
        {
            demo.close_tutorial();
        } else if demo.tutorial == Some(tutorial::Stage::Welcome) {
            if is_key_pressed(KeyCode::Enter) {
                demo.click(tutorial::START.center(), &[]);
            }
        } else if demo.card.is_some() {
            if is_key_pressed(KeyCode::Escape) {
                demo.snooze_card();
            }
        } else if demo.stories.is_some() {
            if is_key_pressed(KeyCode::Escape) {
                demo.stories = None;
            }
        } else if demo.government.is_some() {
            if is_key_pressed(KeyCode::Escape) {
                demo.government = None;
            }
        } else if demo.lineage.is_some() {
            if is_key_pressed(KeyCode::Escape) {
                demo.lineage = None;
            }
        } else if demo.journal.is_some() {
            if is_key_pressed(KeyCode::Escape) {
                demo.journal = None;
            } else if is_key_pressed(KeyCode::F) {
                demo.open_lineage();
            }
        } else if demo.legacy.is_some() {
            if is_key_pressed(KeyCode::Escape) {
                demo.legacy = None;
            }
        } else if demo.show_weather {
            if is_key_pressed(KeyCode::Escape) {
                if demo.relocation.take().is_none() {
                    demo.show_weather = false;
                }
            }
        } else if demo.supply.is_some() {
            if is_key_pressed(KeyCode::Escape) {
                demo.supply = None;
            }
        } else if demo.choose_life {
            if is_key_pressed(KeyCode::Escape) {
                demo.choose_life = false;
            } else if is_key_pressed(KeyCode::Enter) && demo.world.campaign().is_some() {
                demo.click(campaign_ui::LIFE_CONFIRM.center(), &[]);
            }
        } else if demo.choose_blessing {
            if is_key_pressed(KeyCode::Escape) {
                demo.choose_blessing = false;
            }
        } else if demo.confirm_drought {
            if is_key_pressed(KeyCode::Escape) {
                demo.confirm_drought = false;
            }
        } else if demo.explain_market {
            if is_key_pressed(KeyCode::Escape) {
                demo.explain_market = false;
            }
        } else {
            if is_key_pressed(KeyCode::Escape) {
                if demo.place.take().is_none() {
                    demo.title = true;
                    demo.set_speed(0);
                }
            }
            if is_key_pressed(KeyCode::Space) {
                demo.toggle_pause();
            }
            if is_key_pressed(KeyCode::P) && !demo.title {
                demo.open_census(census::Scope::Town);
            }
            if is_key_pressed(KeyCode::S) && !demo.title {
                demo.open_census(census::Scope::Watched);
            }
            if is_key_pressed(KeyCode::F) && demo.wants_map_input() {
                demo.open_lineage();
            }
            if is_key_pressed(KeyCode::H) && demo.world.campaign().is_some() && !demo.title {
                demo.stories = Some(stories_ui::Stories::new(&demo));
            }
            if is_key_pressed(KeyCode::O) && demo.has_government() && !demo.title {
                demo.government = Some(government_ui::Government::new(&demo));
            }
            if is_key_pressed(KeyCode::C) && demo.world.campaign().is_some() && !demo.title {
                demo.journal = Some(campaign_ui::Journal::new(false));
            }
            for (speed, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4]
                .into_iter()
                .take(demo.speeds().len() - 1)
                .enumerate()
            {
                if is_key_pressed(key) {
                    demo.set_speed(speed + 1);
                }
            }
        }
        demo.advance();
        if demo.title {
            let preview_seed = demo.seed_text.parse::<u32>().ok();
            if world_preview.as_ref().map(|preview| preview.seed) != preview_seed {
                world_preview =
                    preview_seed.map(|seed| menu::WorldPreview::new(seed, island.scree()));
            }
            set_camera(&camera);
            menu::draw(&demo, &cover, world_preview.as_ref(), time, cursor);
            if demo.confirm_restart {
                restart_dialog(&demo.seed_text, cursor);
            }
        } else {
            let mut walkers = demo.walkers();
            let founding = demo
                .planner
                .as_ref()
                .is_some_and(settlement_ui::Planner::is_founding);
            if founding {
                walkers.retain(|walker| walker.town != 0);
            }
            if let (Some(map), Some(campaign)) = (&mut demo.seeded_map, demo.world.campaign()) {
                map.prepare(&island, campaign.terrain(), demo.world.seed(), !founding);
            }
            let map_texture = if let Some(relief) = &mut demo.relief {
                relief.draw(
                    &relief_canvas,
                    &island,
                    &walkers,
                    relief::ReliefView {
                        world: &demo.world,
                        town: demo.town,
                        followed: demo.followed,
                        time: demo.scene_time,
                        partial_day: demo.remainder,
                        show_routes: demo.show_routes && !founding,
                        seeded_map: demo.seeded_map.as_ref(),
                        planner: demo.planner.as_ref(),
                    },
                );
                &relief_canvas.texture
            } else {
                set_camera(&Camera2D {
                    render_target: Some(map_canvas.clone()),
                    ..Camera2D::from_display_rect(demo.view.visible())
                });
                clear_background(BACK);
                paint_island(
                    &demo,
                    &island,
                    &walkers,
                    demo.view.world(cursor),
                    demo.followed,
                );
                if !founding {
                    if let Some(map) = &demo.seeded_map {
                        map.draw_routes(&demo, &island);
                    } else {
                        sea_routes::draw(&demo, &island);
                    }
                }
                if let Some(planner) = &demo.planner {
                    planner.paint(&demo);
                }
                &map_canvas.texture
            };
            let focus = demo.panorama_focus();
            set_camera(&Camera2D {
                render_target: Some(place_preview.clone()),
                ..Camera2D::from_display_rect(focus)
            });
            clear_background(BACK);
            paint_island(&demo, &island, &walkers, vec2(-100.0, -100.0), None);
            set_camera(&camera);
            render(
                &demo,
                map_texture,
                &palette,
                &portraits,
                &place_preview.texture,
                &walkers,
                cursor,
            );
        }
        if let Some(page) = demo.guide {
            let daily = !demo.started || demo.world.campaign().is_some();
            page.draw(cursor, daily, demo.title);
        }
        set_default_camera();
        clear_background(BACK);
        draw_texture_ex(
            &canvas.texture,
            origin.x,
            origin.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(WIDTH * scale, HEIGHT * scale)),
                flip_y: true,
                ..Default::default()
            },
        );
        if let Some(directory) = &inspector_shots {
            let filename = if smoke_stage == 0 {
                "pueblo-debug.png"
            } else {
                "casilla-debug.png"
            };
            get_screen_data().export_png(directory.join(filename).to_str().unwrap());
            if smoke_stage == 1 {
                return;
            }
            demo.click(dev_ui::TILE.center(), &[]);
            let terrain = demo.world.campaign().unwrap().terrain();
            let grid = demo.seeded_map.as_ref().unwrap().grid;
            let river = terrain
                .tiles
                .iter()
                .enumerate()
                .find(|(index, tile)| {
                    tile.freshwater == strata_sim::terrain::Freshwater::River
                        && !sea_routes::TOGGLE.contains(grid.center(*index))
                })
                .unwrap()
                .0;
            demo.click(grid.center(river), &[]);
            assert_eq!(
                demo.inspector.as_ref().unwrap().selected_tile(),
                Some(river)
            );
            assert_eq!(demo.world.tick(), 0);
            smoke_stage += 1;
            next_frame().await;
            continue;
        }
        if let Some(directory) = &founding_shots {
            let names = [
                "vista-previa.png",
                "fundacion.png",
                "sierra-2d.png",
                "fundacion-3d.png",
                "casilla-3d.png",
                "puerto-3d.png",
                "obra-2d.png",
                "obra-3d.png",
                "sierra-3d.png",
            ];
            get_screen_data().export_png(directory.join(names[smoke_stage]).to_str().unwrap());
            match smoke_stage {
                0 => {
                    demo.click(menu::NEW.center(), &[]);
                    let game = demo.world.campaign().unwrap();
                    let tile = game
                        .founding_sites()
                        .iter()
                        .enumerate()
                        .find(|&(tile, &allowed)| {
                            allowed
                                && tile != game.terrain().towns[0].tile
                                && game.terrain().water_access(tile).unwrap().river == Some(1)
                        })
                        .unwrap()
                        .0;
                    let point = demo.seeded_map.as_ref().unwrap().grid.center(tile);
                    demo.click(demo.view.screen(point), &[]);
                    demo.click(STEP.center(), &[]);
                    assert_eq!(demo.world.tick(), 0);
                }
                1 => {
                    let terrain = demo.world.campaign().unwrap().terrain();
                    let (labels, _) = terrain.land_components();
                    let main = labels[terrain.towns[0].tile];
                    let mountain = terrain
                        .tiles
                        .iter()
                        .enumerate()
                        .filter(|&(index, tile)| tile.biome == 1 && labels[index] == main)
                        .max_by_key(|(_, tile)| tile.elevation)
                        .unwrap()
                        .0;
                    let point = demo.seeded_map.as_ref().unwrap().grid.center(mountain);
                    demo.view.focus(point);
                }
                2 => {
                    demo.click(relief::TOGGLE.center(), &[]);
                    assert!(demo.relief.is_some());
                }
                3 => {
                    let game = demo.world.campaign().unwrap();
                    let relief = demo.relief.as_ref().unwrap();
                    let (tile, cursor) = game
                        .founding_sites()
                        .into_iter()
                        .enumerate()
                        .filter(|&(tile, allowed)| {
                            allowed
                                && tile != game.terrain().towns[0].tile
                                && game.terrain().water_access(tile).unwrap().river == Some(1)
                        })
                        .find_map(|(tile, _)| {
                            let cursor = relief.cell_cursor(tile)?;
                            (relief.pick_cell(cursor) == Some(tile)).then_some((tile, cursor))
                        })
                        .unwrap();
                    demo.click(cursor, &[]);
                    demo.click(relief::ROTATE.center(), &[]);
                    let game = demo.world.campaign().unwrap();
                    assert_eq!(
                        demo.planner.as_ref().unwrap().selection(game).unwrap().0,
                        tile
                    );
                    assert_eq!(demo.world.tick(), 0);
                }
                4 => {
                    demo.click(settlement_ui::CONFIRM.center(), &[]);
                    assert!(demo.river_protects_town());
                    assert!(demo.relief.is_some(), "founding preserves the 3D view");
                }
                5 => {
                    let game = demo.world.campaign().unwrap();
                    let relief = demo.relief.as_ref().unwrap();
                    let kind = strata_sim::campaign::WorkKind::Farm;
                    let (tile, cursor) = (0..game.terrain().tiles.len())
                        .filter(|&tile| game.work_bonus(tile, kind).is_ok())
                        .find_map(|tile| {
                            let cursor = relief.cell_cursor(tile)?;
                            (relief.pick_cell(cursor) == Some(tile)).then_some((tile, cursor))
                        })
                        .unwrap();
                    demo.click(cursor, &[]);
                    demo.click(relief::TOGGLE.center(), &[]);
                    let game = demo.world.campaign().unwrap();
                    assert_eq!(
                        demo.planner.as_ref().unwrap().selection(game).unwrap().0,
                        tile
                    );
                }
                6 => {
                    demo.click(relief::TOGGLE.center(), &[]);
                    demo.click(settlement_ui::CONFIRM.center(), &[]);
                    let days = demo.world.campaign().unwrap().works()[0].ready_day;
                    demo.click(settlement_ui::LEAVE.center(), &[]);
                    assert!(demo.planner.is_none());
                    demo.set_speed(0);
                    for _ in 0..days {
                        demo.advance_world_day(false);
                    }
                    demo.click(settlement_ui::OPEN.center(), &[]);
                    assert!(demo.planner.is_some() && demo.relief.is_some());
                }
                7 => {
                    let relief = demo.relief.as_mut().unwrap();
                    relief.focus_town(1);
                    relief.zoom_by(-5.0);
                }
                _ => return,
            }
            smoke_stage += 1;
            next_frame().await;
            continue;
        }
        if let Some(directory) = &seeded_map_shots {
            let names = [
                "vista-previa-42.png",
                "mapa-2d-42.png",
                "relieve-42.png",
                "vista-previa-1.png",
                "mapa-2d-1.png",
                "pueblo-1.png",
            ];
            get_screen_data().export_png(directory.join(names[smoke_stage]).to_str().unwrap());
            match smoke_stage {
                0 => {
                    demo.click(menu::NEW.center(), &[]);
                    demo.click(tutorial::FREE.center(), &[]);
                    assert!(demo.seeded_map.is_some() && demo.relief.is_none());
                }
                1 => {
                    demo.click(relief::TOGGLE.center(), &[]);
                    assert!(!demo.relief.as_ref().unwrap().illustrated());
                }
                2 => {
                    demo.click(relief::TOGGLE.center(), &[]);
                    demo.click(MENU.center(), &[]);
                    demo.seed_text = "1".into();
                }
                3 => {
                    demo.click(menu::NEW.center(), &[]);
                    demo.click(vec2(744.0, 500.0), &[]);
                    demo.click(tutorial::FREE.center(), &[]);
                    assert_eq!(demo.world.seed(), 1);
                }
                4 => {
                    let marker = demo.seeded_map.as_ref().unwrap().towns[3];
                    demo.click(demo.view.screen(marker), &[]);
                    assert_eq!(demo.town, 3);
                    demo.click(places::TOWN_PANORAMA.center(), &[]);
                    assert!(demo.view.zoom() >= 4.1);
                }
                _ => return,
            }
            smoke_stage += 1;
            next_frame().await;
            continue;
        }
        if let Some(directory) = &crisis_shots {
            let views = ["crisis.png", "crisis-ir.png"];
            let output = directory.join(views[smoke_stage]);
            get_screen_data().export_png(output.to_str().unwrap());
            if smoke_stage == 0 {
                demo.click(stories_ui::row_buttons(0).0.center(), &[]);
                assert!(demo.stories.is_none(), "going to a town closes the panel");
            } else {
                return;
            }
            smoke_stage += 1;
            next_frame().await;
            continue;
        }
        if let Some(directory) = &guide_shots {
            let output = directory.join(format!("guia-{}.png", smoke_stage + 1));
            get_screen_data().export_png(output.to_str().unwrap());
            smoke_stage += 1;
            demo.guide = guide::Page::ALL.get(smoke_stage).copied();
            if demo.guide.is_none() {
                return;
            }
            next_frame().await;
            continue;
        }
        if let Some(directory) = &tutorial_shots {
            let screenshots = [
                "bienvenida.png",
                "abasto.png",
                "actividad.png",
                "orden.png",
                "resultado.png",
                "isla.png",
                "puerto.png",
                "terrazas.png",
                "ribera.png",
                "cumbre.png",
                "cenizal.png",
            ];
            let output = directory.join(screenshots[smoke_stage]);
            get_screen_data().export_png(output.to_str().unwrap());
            match smoke_stage {
                0 => demo.click(tutorial::START.center(), &[]),
                1 => {
                    demo.click(supply::DAY.center(), &[]);
                    assert_eq!(demo.world.tick(), HOURS_PER_DAY);
                    demo.click(tutorial::NEXT.center(), &[]);
                    assert!(demo.choose_life);
                    demo.click(campaign_ui::activity_rect(Activity::Rest).center(), &[]);
                    assert!(demo
                        .world
                        .campaign()
                        .unwrap()
                        .activity_due(demo.followed.unwrap())
                        .is_none());
                }
                2 => {
                    demo.click(campaign_ui::LIFE_CONFIRM.center(), &[]);
                    assert!(demo.tutorial == Some(tutorial::Stage::Scheduled));
                }
                3 => {
                    demo.click(campaign_ui::LIFE_CONFIRM.center(), &[]);
                    assert!(demo.tutorial == Some(tutorial::Stage::Result));
                    assert!(demo.activity_result.is_some());
                }
                4 => {
                    demo.click(tutorial::NEXT.center(), &[]);
                    assert!(demo.tutorial.is_none());
                    assert_eq!(demo.speed, 0);
                }
                5..=9 => {
                    let town = smoke_stage - 5;
                    if demo.place.is_some() {
                        demo.click(places::CLOSE.center(), &[]);
                    }
                    demo.view.reset();
                    let pin = demo.view.overlay(town_pin(town)).unwrap();
                    demo.click(pin.center(), &[]);
                    assert_eq!(demo.town, town);
                    demo.click(places::OPEN.center(), &[]);
                    assert_eq!(places::ALL[demo.place.unwrap()].town, town);
                    assert_eq!(places::indices(town).count(), 3);
                    assert!(demo.view.zoom() >= 4.0);
                    let first = demo.place;
                    demo.click(places::NEXT.center(), &[]);
                    assert_ne!(demo.place, first);
                    assert_eq!(places::ALL[demo.place.unwrap()].town, town);
                }
                _ => return,
            }
            smoke_stage += 1;
            next_frame().await;
            continue;
        }
        if let Some(directory) = &relief_shots {
            let views = ["isla.png", "puerto.png", "ocaso.png", "semilla.png"];
            let output = directory.join(views[smoke_stage]);
            get_screen_data().export_png(output.to_str().unwrap());
            let state = demo.relief.as_mut().expect("relief is active");
            match smoke_stage {
                0 => {
                    let center = MAP.center();
                    assert!(state.begin_drag(center));
                    assert!(!state.finish_drag(center + vec2(64.0, 16.0)));
                    demo.click(places::TOWN_PANORAMA.center(), &[]);
                    assert!(demo.relief.as_ref().unwrap().zoom() > 2.0);
                }
                1 => {
                    let (point, person) = state.resident_target().expect("visible resident");
                    assert!(state.begin_drag(point));
                    assert!(state.finish_drag(point));
                    demo.click(point, &[]);
                    assert_eq!(demo.followed, Some(person));
                    demo.click(relief::ROTATE.center(), &[]);
                    demo.click(relief::LIGHT.center(), &[]);
                }
                2 => demo.click(relief::TERRAIN.center(), &[]),
                _ => return,
            }
            smoke_stage += 1;
            next_frame().await;
            continue;
        }
        if let Some(directory) = &archipelago_shots {
            let filename = [
                "islas.png",
                "abasto-mar.png",
                "zarpada.png",
                "en-ruta.png",
                "en-ruta-relieve.png",
                "llegada.png",
            ][smoke_stage];
            get_screen_data().export_png(directory.join(filename).to_str().unwrap());
            match smoke_stage {
                0 => {
                    demo.click(sea_routes::TOGGLE.center(), &[]);
                    assert!(!demo.show_routes);
                    demo.click(supply::OPEN.center(), &[]);
                    assert!(demo.supply.is_some());
                }
                1 => {
                    demo.click(supply::donor_rect(2).center(), &[]);
                    let ships = demo.world.campaign().unwrap().sea_cargo();
                    assert!(demo.supply.is_none() && demo.show_routes);
                    assert_eq!((ships[0].from, ships[0].to), (3, 0));
                }
                2 => {
                    demo.click(campaign_ui::DAY.center(), &[]);
                    let campaign = demo.world.campaign().unwrap();
                    assert_eq!(campaign.day(), 1);
                    let cargo = &campaign.sea_cargo()[0];
                    assert_ne!(
                        sea_routes::boat_position(cargo, 1, 0.0).0,
                        sea_routes::boat_position(cargo, 0, 0.0).0
                    );
                }
                3 => {
                    demo.click(relief::TOGGLE.center(), &[]);
                    demo.click(campaign_ui::DAY.center(), &[]);
                    assert!(demo.relief.is_some());
                    assert_eq!(demo.world.campaign().unwrap().day(), 2);
                }
                4 => {
                    demo.click(relief::TOGGLE.center(), &[]);
                    demo.click(campaign_ui::DAY.center(), &[]);
                    assert!(demo.world.campaign().unwrap().sea_cargo().is_empty());
                    demo.click(LOCATE.center(), &[]);
                    assert!(demo.view.zoom() >= 4.1 && demo.arrival_mark.is_some());
                }
                _ => return,
            }
            smoke_stage += 1;
            next_frame().await;
            continue;
        }
        if let Some(directory) = &relocation_shots {
            let filename = if smoke_stage == 0 {
                "destinos.png"
            } else {
                "llegada.png"
            };
            get_screen_data().export_png(directory.join(filename).to_str().unwrap());
            if smoke_stage != 0 {
                return;
            }
            let resident = demo.relocation.as_ref().unwrap().resident;
            let population = demo.world.towns()[1].population;
            demo.click(relocation_ui::CONFIRM.center(), &[]);
            assert_eq!(demo.town, 1);
            assert_eq!(demo.followed, Some(resident));
            assert!(demo.world.towns()[1].population > population);
            assert!(demo.relocation.is_none() && !demo.show_weather);
            assert!(demo
                .walkers()
                .iter()
                .any(|walker| walker.id == resident && walker.town == 1));
            smoke_stage += 1;
            next_frame().await;
            continue;
        }
        if let Some(directory) = &legacy_shots {
            let views = [
                "aviso.png",
                "riego.png",
                "legado.png",
                "causa.png",
                "heredero.png",
            ];
            let output = directory.join(views[smoke_stage]);
            get_screen_data().export_png(output.to_str().unwrap());
            match smoke_stage {
                0 => {
                    select_dry_smoke_seed(&mut demo, &[0]);
                    demo.start();
                    assert!(demo.order(Decree::Drought));
                    demo.click(climate_ui::OPEN.center(), &[]);
                    demo.click(climate_ui::IRRIGATE.center(), &[]);
                    demo.click(climate_ui::STEP.center(), &[]);
                    let campaign = demo.world.campaign().unwrap();
                    assert!(campaign.food_report(0).unwrap().irrigation_gain > 0);
                    assert_eq!(campaign.well(0).unwrap().water, 80);
                }
                1 => exercise_legacy(&mut demo),
                2 => {
                    demo.click(legacy::CHRONICLE.center(), &[]);
                    assert!(demo.journal.is_some());
                }
                3 => {
                    demo.click(vec2(920.0, 675.0), &[]);
                    assert!(demo.journal.is_none());
                    let deceased = demo.legacy.as_ref().unwrap().deceased;
                    demo.click(legacy::heir_row(0).center(), &[]);
                    let heir = demo.followed.unwrap();
                    assert!(
                        demo.legacy.is_none()
                            && heir != deceased
                            && demo.world.person(heir).died.is_none()
                    );
                    assert!(demo
                        .world
                        .lineage_candidates(deceased)
                        .iter()
                        .any(|candidate| candidate.id == heir));
                    assert_eq!(demo.world.campaign().unwrap().followed(), Some(heir));
                }
                _ => return,
            }
            smoke_stage += 1;
            next_frame().await;
            continue;
        }
        if let Some(directory) = &card_shots {
            let views = ["decision.png", "ficha.png", "decidido.png"];
            let output = directory.join(views[smoke_stage]);
            get_screen_data().export_png(output.to_str().unwrap());
            match smoke_stage {
                0 => {
                    let person = demo.followed.unwrap();
                    let card = demo.world.card(person).unwrap();
                    let pick = card
                        .options
                        .iter()
                        .position(|option| {
                            option.blocked.is_none() && option.label.starts_with("Pedir")
                        })
                        .or_else(|| card.options.iter().position(|o| o.blocked.is_none()))
                        .unwrap();
                    demo.click(card_ui::option_rect(pick).center(), &[]);
                    assert!(demo.card.is_none());
                    assert!(demo.world.card(person).is_none());
                    let campaign = demo.world.campaign().unwrap();
                    assert!(campaign
                        .events()
                        .any(|event| event.kind == strata_sim::campaign::EventKind::Choice));
                    demo.click(campaign_ui::LEDGER.center(), &[]);
                    assert!(demo.choose_life);
                }
                1 => {
                    demo.click(campaign_ui::LIFE_CLOSE.center(), &[]);
                    demo.click(campaign_ui::JOURNAL.center(), &[]);
                }
                _ => return,
            }
            smoke_stage += 1;
            next_frame().await;
            continue;
        }
        if let Some(directory) = &drought_shots {
            let views = [
                "antes.png",
                "sequia-mapa.png",
                "sequia-relieve.png",
                "fallecimientos.png",
            ];
            let output = directory.join(views[smoke_stage]);
            get_screen_data().export_png(output.to_str().unwrap());
            match smoke_stage {
                0 => {
                    demo.click(DROUGHT.center(), &[]);
                    demo.click(blessings::DRY_CONFIRM.center(), &[]);
                    assert!(demo.world.towns()[0].drought());
                    assert_eq!(demo.world.tick(), 0);
                }
                1 => {
                    demo.step_day();
                    assert!(
                        demo.world
                            .campaign()
                            .unwrap()
                            .food_report(0)
                            .unwrap()
                            .drought_loss
                            > 0
                    );
                    demo.click(relief::TOGGLE.center(), &[]);
                }
                2 => {
                    demo.followed = None;
                    for _ in 0..11 {
                        demo.step_month();
                    }
                    let campaign = demo.world.campaign().unwrap();
                    assert!(campaign.town_deaths(0).hunger > 0);
                    assert!(demo.supply.is_none());
                    demo.click(supply::OPEN.center(), &[]);
                }
                _ => return,
            }
            smoke_stage += 1;
            next_frame().await;
            continue;
        }
        if let Some(directory) = &supply_shots {
            let views = [
                "abasto.png",
                "envio.png",
                "reparto.png",
                "ruta.png",
                "decision.png",
                "escasez.png",
                "recuperacion.png",
            ];
            let output = directory.join(views[smoke_stage]);
            get_screen_data().export_png(output.to_str().unwrap());
            match smoke_stage {
                0 => {
                    let before = demo.world.towns()[0].grain;
                    let amount = demo.world.grain_offer(1, 0);
                    assert!(amount > 0);
                    demo.click(supply::donor_rect(0).center(), &[]);
                    assert_eq!(demo.world.towns()[0].grain, before + amount);
                    assert_eq!(demo.shipment.as_ref().unwrap().amount, amount);
                    assert_eq!(demo.world.tick(), 0);
                }
                1 => {
                    demo.click(supply::RATIONS.center(), &[]);
                    assert_eq!(demo.world.providence(), 2);
                    demo.click(supply::DAY.center(), &[]);
                    assert_eq!(demo.world.tick(), HOURS_PER_DAY);
                    assert!(
                        demo.world
                            .campaign()
                            .unwrap()
                            .food_report(0)
                            .unwrap()
                            .demand
                            > 0
                    );
                }
                2 => {
                    demo.click(supply::CLOSE.center(), &[]);
                    assert!(demo.supply.is_none());
                    demo.shipment.as_mut().unwrap().advance(1.5);
                }
                3 => {
                    let id = demo.followed.unwrap();
                    demo.click(LIFE.center(), &[]);
                    demo.click(
                        campaign_ui::activity_rect(strata_sim::campaign::Activity::Rest).center(),
                        &[],
                    );
                    demo.click(campaign_ui::LIFE_CONFIRM.center(), &[]);
                    let (_, due) = demo.world.campaign().unwrap().activity_due(id).unwrap();
                    demo.click(campaign_ui::LIFE_CONFIRM.center(), &[]);
                    assert_eq!(demo.world.campaign().unwrap().day(), due);
                    assert_eq!(demo.activity_result, Some((id, due)));
                    assert_eq!(
                        demo.world.campaign().unwrap().life(id).unwrap().activity,
                        strata_sim::campaign::Activity::Rest
                    );
                }
                4 => {
                    demo.difficulty = Difficulty::Historical;
                    demo.start();
                    demo.followed = None;
                    demo.set_speed(1);
                    assert!((0..336).any(|_| demo.advance_world_day(true)));
                    assert_eq!(demo.speed, 0);
                    assert!(demo.supply.is_some());
                    assert!(
                        demo.world
                            .campaign()
                            .unwrap()
                            .food_report(demo.town)
                            .unwrap()
                            .shortage_percent()
                            >= alerts::SHORTAGE
                    );
                }
                5 => {
                    let town = demo.town;
                    let before = demo.world.campaign().unwrap().food_report(town).unwrap();
                    let (index, from) = supply::donors(town)
                        .enumerate()
                        .max_by_key(|&(_, from)| demo.world.grain_offer(from, town))
                        .unwrap();
                    demo.click(supply::donor_rect(index).center(), &[]);
                    if let Some(days) = strata_sim::campaign::sea_travel_days(from, town) {
                        assert!(demo.supply.is_none());
                        assert_eq!(demo.world.campaign().unwrap().sea_cargo().len(), 1);
                        for _ in 0..days {
                            demo.step_day();
                        }
                        assert!(demo.world.campaign().unwrap().sea_cargo().is_empty());
                    } else {
                        assert!(demo.shipment.is_some());
                        demo.click(supply::DAY.center(), &[]);
                        let after = demo.world.campaign().unwrap().food_report(town).unwrap();
                        assert!(after.shortage_percent() < before.shortage_percent());
                    }
                }
                _ => return,
            }
            smoke_stage += 1;
            next_frame().await;
            continue;
        }
        if campaign_shots {
            get_screen_data().export_png(census_paths[smoke_stage].to_str().unwrap());
            match smoke_stage {
                0 => {
                    demo.click(
                        campaign_ui::activity_rect(strata_sim::campaign::Activity::Rest).center(),
                        &[],
                    );
                    demo.click(campaign_ui::LIFE_CONFIRM.center(), &[]);
                    demo.click(campaign_ui::LIFE_CLOSE.center(), &[]);
                    for _ in 0..7 {
                        demo.click(campaign_ui::DAY.center(), &[]);
                    }
                    assert_eq!(demo.world.calendar().day_of_month, 7);
                    demo.click(campaign_ui::JOURNAL.center(), &[]);
                    assert!(demo.journal.is_some());
                    demo.click(vec2(520.0, 330.0), &[]);
                    demo.click(campaign_ui::LINEAGE.center(), &[]);
                    assert!(demo.lineage.is_some());
                    assert!(!demo.wants_map_input());
                    demo.click(lineage_ui::CLOSE.center(), &[]);
                    assert!(demo.lineage.is_none() && demo.journal.is_some());
                }
                1 => {
                    demo.journal = None;
                    demo.click(relief::TOGGLE.center(), &[]);
                    assert!(demo.relief.is_some());
                }
                _ => return,
            }
            smoke_stage += 1;
            next_frame().await;
            continue;
        }
        if census_shots {
            get_screen_data().export_png(
                census_paths[smoke_stage]
                    .to_str()
                    .expect("UTF-8 screenshot path"),
            );
            match smoke_stage {
                0 => demo.open_census(census::Scope::Watched),
                1 => {
                    let child = demo
                        .world
                        .people()
                        .find_map(|(id, person)| person.parents.map(|_| (id, person.town)))
                        .unwrap();
                    demo.followed = Some(child.0);
                    demo.town = child.1;
                    demo.open_census(census::Scope::Family);
                }
                _ => return,
            }
            smoke_stage += 1;
            next_frame().await;
            continue;
        }
        if town_shots {
            get_screen_data().export_png(
                census_paths[smoke_stage]
                    .to_str()
                    .expect("UTF-8 screenshot path"),
            );
            if smoke_stage == 1 {
                return;
            }
            demo.click(town_pin(0).center(), &[]);
            assert_eq!((demo.town, demo.place), (0, None));
            smoke_stage += 1;
            next_frame().await;
            continue;
        }
        if zoom_shots {
            get_screen_data().export_png(
                zoom_paths[smoke_stage]
                    .to_str()
                    .expect("UTF-8 screenshot path"),
            );
            if smoke_stage == 3 {
                return;
            }
            demo.start();
            demo.set_speed(0);
            demo.view.focus(town_pin(0).center() + vec2(14.0, 42.0));
            demo.click(BLESS.center(), &[]);
            assert!(demo.choose_blessing);
            demo.click(blessings::choice(smoke_stage).center(), &[]);
            let decree = blessings::CHOICES[smoke_stage];
            assert_eq!(
                demo.world.towns()[0].order,
                Some((decree, decree.duration()))
            );
            demo.burst.as_mut().unwrap().started -= 0.5;
            smoke_stage += 1;
            next_frame().await;
            continue;
        }
        if let Some(path) = &smoke_path {
            if let Some(title) = title_path.as_ref().filter(|_| demo.title) {
                get_screen_data().export_png(title.to_str().expect("UTF-8 screenshot path"));
                exercise_demo(&mut demo);
                next_frame().await;
                continue;
            }
            let output = if smoke_stage == 0 {
                path
            } else {
                &place_shots[smoke_stage - 1]
            };
            get_screen_data().export_png(output.to_str().expect("UTF-8 screenshot path"));
            if smoke_stage < place_shots.len() {
                demo.view.focus(places::ALL[smoke_stage].focus().center());
                let pin = demo
                    .view
                    .overlay(places::ALL[smoke_stage].marker())
                    .unwrap()
                    .center();
                if smoke_stage == 1 {
                    for _ in 0..4 {
                        demo.click(STEP.center(), &[]);
                    }
                    assert_eq!(Season::at(demo.world.calendar().month), Season::Harvest);
                }
                demo.click(pin, &[]);
                assert_eq!(demo.place, Some(smoke_stage));
                smoke_stage += 1;
                next_frame().await;
                continue;
            }
            return;
        }
        next_frame().await;
    }
}

fn exercise_legacy(demo: &mut Demo) {
    demo.start();
    let mut reference =
        World::new_campaign_with_options(demo.world.seed(), 1_100, demo.difficulty, GAME_RULES);
    let (person, last_day) = (0..336 * 8)
        .find_map(|_| {
            reference.advance_day();
            let campaign = reference.campaign().unwrap();
            campaign
                .events()
                .rev()
                .take_while(|event| event.day == campaign.day())
                .filter(|event| event.kind == strata_sim::campaign::EventKind::Death)
                .filter_map(|event| event.actors.first().copied())
                .find(|&id| reference.heir(id).is_some())
                .map(|id| (id, campaign.day()))
        })
        .expect("fixture has a death with a living child");
    demo.followed = None;
    while demo.world.campaign().unwrap().day() + 1 < last_day {
        demo.advance_world_day(false);
    }
    demo.followed = Some(person);
    demo.town = demo.world.person(person).town;
    demo.set_speed(4);
    assert!(demo.advance_world_day(false));
    assert!(!demo.wants_map_input());
    assert_eq!(demo.speed, 0);
    assert_eq!(demo.legacy.as_ref().unwrap().deceased, person);
}

fn exercise_demo(demo: &mut Demo) {
    let click = |r: Rect| vec2(r.x + r.w / 2.0, r.y + r.h / 2.0);
    assert!(demo.title);
    select_dry_smoke_seed(demo, &[2]);
    demo.click(click(menu::NEW), &[]);
    demo.click(tutorial::FREE.center(), &[]);
    assert!(!demo.title && demo.started);
    demo.set_speed(0);
    assert_eq!(demo.world.population(), 1_100);
    let before = demo
        .cast
        .walkers(&demo.world, MAP, TOWN_POINTS, 0.0, demo.followed);
    let walkers = demo
        .cast
        .walkers(&demo.world, MAP, TOWN_POINTS, 1.0, demo.followed);
    assert!(walkers.iter().any(|after| before
        .iter()
        .any(|start| start.id == after.id && start.pos != after.pos)));
    let scene_time = demo.scene_time;
    demo.advance();
    assert_eq!(scene_time, demo.scene_time);
    let resident = walkers
        .iter()
        .rev()
        .find(|walker| walker.town == 2)
        .unwrap();
    demo.click(click(resident.hitbox()), &walkers);
    assert_eq!(demo.town, 2);
    assert_eq!(demo.followed, Some(resident.id));
    demo.click(click(LIFE), &[]);
    assert!(demo.choose_life);
    demo.click(campaign_ui::activity_rect(Activity::Rest).center(), &[]);
    demo.click(campaign_ui::LIFE_CONFIRM.center(), &[]);
    demo.click(campaign_ui::LIFE_CLOSE.center(), &[]);
    let (_, due) = demo
        .world
        .campaign()
        .unwrap()
        .activity_due(demo.followed.unwrap())
        .unwrap();
    for _ in 0..due {
        demo.click(campaign_ui::DAY.center(), &[]);
    }
    assert!(demo
        .world
        .entries()
        .any(|event| event.text.contains("Descansar")));
    let rest = demo
        .cast
        .walkers(&demo.world, MAP, TOWN_POINTS, 0.0, demo.followed);
    let later = demo
        .cast
        .walkers(&demo.world, MAP, TOWN_POINTS, 3.0, demo.followed);
    let id = demo.followed.unwrap();
    let resting = rest.iter().find(|walker| walker.id == id).unwrap();
    assert_eq!(resting.activity, island::Activity::Rest);
    assert_eq!(
        resting.pos,
        later.iter().find(|walker| walker.id == id).unwrap().pos
    );
    demo.click(click(STEP), &[]);
    let original = demo.followed;
    demo.click(click(NEXT), &[]);
    assert_ne!(demo.followed, original);
    demo.click(click(DROUGHT), &[]);
    demo.click(blessings::DRY_CONFIRM.center(), &[]);
    assert_eq!(demo.world.towns()[2].order, Some((Decree::Drought, 13)));
    for _ in 0..12 {
        demo.click(click(STEP), &[]);
    }
    assert_eq!(demo.world.month(), 13);
    assert_eq!(demo.world.towns()[2].order, None);
    assert!(demo.world.births() > 0 && demo.world.deaths() > 0);
    demo.click(click(BLESS), &[]);
    assert!(demo.choose_blessing);
    demo.click(blessings::choice(0).center(), &[]);
    assert_eq!(demo.world.towns()[2].order, Some((Decree::Bless, 25)));
    demo.click(click(SAVE), &[]);
    assert_eq!(demo.notice.unwrap().0, "Partida guardada.");
    demo.click(click(STEP), &[]);
    demo.click(click(SAVE), &[]);
    assert_eq!(demo.notice.unwrap().0, "Partida guardada.");
    let expected = demo.world.towns().clone();
    demo.click(click(STEP), &[]);
    demo.click(click(LOAD), &[]);
    assert_eq!(demo.notice.unwrap().0, "Partida recuperada.");
    assert_eq!(demo.world.month(), 14);
    assert_eq!(demo.world.towns(), &expected);
    demo.click(click(PAUSE), &[]);
    assert_eq!(demo.speed, 1);
    demo.click(click(PAUSE), &[]);
    assert_eq!(demo.speed, 0);
    demo.click(click(MENU), &[]);
    assert!(demo.title);
    demo.click(click(menu::NEW), &[]);
    assert!(demo.confirm_restart);
    demo.click(vec2(540.0, 500.0), &[]);
    assert!(!demo.confirm_restart);
    demo.click(click(menu::BACK_TO_WORLD), &[]);
    assert!(!demo.title);
    // Re-select an animated resident so the captured view shows a followed life.
    let walkers = demo
        .cast
        .walkers(&demo.world, MAP, TOWN_POINTS, 1.0, demo.followed);
    if let Some(resident) = walkers.iter().rev().find(|walker| walker.town == 2) {
        demo.click(click(resident.hitbox()), &walkers);
    }
    demo.view.focus(places::ALL[0].focus().center());
    demo.click(
        demo.view.overlay(places::ALL[0].marker()).unwrap().center(),
        &[],
    );
    assert_eq!(demo.place, Some(0));
    demo.click(places::ACTION.center(), &[]);
    assert!(demo.explain_market);
    demo.click(CLOSE_WHY.center(), &[]);
    demo.click(places::NEXT.center(), &[]);
    assert_eq!(demo.place, Some(4));
    demo.click(places::CLOSE.center(), &[]);
    assert_eq!(demo.place, None);
    census::exercise(&demo.world);
    demo.click(census::OPEN.center(), &[]);
    assert!(demo.census.is_some());
    demo.click(census::CLOSE.center(), &[]);
    let selected = census::exercise_watches(&demo.world, &mut demo.watched);
    demo.followed = Some(selected);
    demo.town = demo.world.person(selected).town;
    demo.click(SAVE.center(), &[]);
    assert_eq!(demo.notice.unwrap().0, "Partida guardada.");
    demo.watched.clear();
    demo.followed = None;
    demo.click(LOAD.center(), &[]);
    assert_eq!(demo.notice.unwrap().0, "Partida recuperada.");
    assert_eq!(demo.watched.len(), 10);
    assert_eq!(demo.followed, Some(selected));
    assert_eq!(demo.town, demo.world.person(selected).town);
}

fn select_dry_smoke_seed(demo: &mut Demo, towns: &[usize]) {
    use strata_sim::campaign::DroughtProtection;
    let current = demo.seed_text.parse::<u32>().unwrap_or(42);
    let seed = std::iter::once(current)
        .chain(0..128)
        .find(|&seed| {
            let world = World::new_campaign(seed, TOWN_COUNT as u32, demo.difficulty);
            let campaign = world.campaign().unwrap();
            towns
                .iter()
                .all(|&town| campaign.drought_protection(town) == DroughtProtection::None)
        })
        .expect("unprotected towns for drought smoke test");
    demo.seed_text = seed.to_string();
}

fn embedded_texture(bytes: &[u8]) -> Texture2D {
    let texture = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
    texture.set_filter(FilterMode::Nearest);
    texture
}

fn paint_island(
    demo: &Demo,
    island: &Island,
    walkers: &[Walker],
    pointer: Vec2,
    followed: Option<usize>,
) {
    if let Some(map) = &demo.seeded_map {
        map.paint(&demo.world, demo.scene_time);
        settlement_ui::paint_works(demo, island);
    } else {
        island.draw(demo.scene_time);
        island.draw_season(&demo.world, demo.scene_time);
    }
    island.draw_walkers(walkers, demo.scene_time, pointer, followed);
    blessings::draw_effects(&demo.world, demo.scene_time, demo.burst.as_ref(), |town| {
        demo.town_anchor(town)
    });
}

fn render(
    demo: &Demo,
    map_canvas: &Texture2D,
    palette: &palette::PaletteLock,
    portraits: &Texture2D,
    place_preview: &Texture2D,
    walkers: &[Walker],
    cursor: Vec2,
) {
    clear_background(BACK);
    let world = &demo.world;
    let calendar = Calendar::at(
        world
            .tick()
            .min(END_MONTH * HOURS_PER_MONTH - HOURS_PER_DAY),
    );
    let date = if world.campaign().is_some() {
        format!(
            "Año {:02} · Mes {:02} · Día {:02}",
            calendar.year + 1,
            calendar.month + 1,
            calendar.day_of_month + 1
        )
    } else {
        format!(
            "Año {:02} · Mes {:02}",
            calendar.year + 1,
            calendar.month + 1
        )
    };
    label("S T R A T A", 26.0, 54.0, 35.0, TEXT);
    label("CRÓNICA DEL ARCHIPIÉLAGO", 28.0, 79.0, 15.0, GOLD);
    if demo.planner.is_none() {
        button("Guía", guide::OPEN, cursor, false);
    }
    metric("CALENDARIO", &date, 329.0);
    metric("HABITANTES", &world.population().to_string(), 644.0);
    label(
        &format!("{} fallecidos", world.deaths()),
        644.0,
        92.0,
        15.0,
        MUTED,
    );
    metric("PROVIDENCIA", &world.providence().to_string(), 804.0);
    button("Menú", MENU, cursor, false);
    if demo.planner.is_none() {
        button("Guardar", SAVE, cursor, false);
        button("Cargar", LOAD, cursor, false);
        if let Some(game) = world.campaign() {
            button("Debug · F8", dev_ui::OPEN, cursor, demo.inspector.is_some());
            if game.has_puerto_works() {
                button("Obras", settlement_ui::OPEN, cursor, false);
            }
        }
    }
    draw_line(26.0, 101.0, 1254.0, 101.0, 1.0, EDGE);

    label("Archipiélago", 26.0, 132.0, 23.0, TEXT);
    if world.campaign().is_some() {
        button(
            if demo.relief.is_some() {
                if demo.seeded_map.is_some() {
                    "Mapa 2D"
                } else {
                    "Mapa ilustrado"
                }
            } else {
                "Relieve 3D"
            },
            relief::TOGGLE,
            cursor,
            false,
        );
    }
    let incidents = demo.alerts.count();
    if incidents == 0 {
        let hint = if demo.seeded_map.is_some() && demo.relief.is_none() && demo.view.zoom() <= 1.0
        {
            "Rueda para acercarte"
        } else {
            "Arrastra para mover"
        };
        label(hint, 320.0, 132.0, 16.0, MUTED);
    } else {
        button(
            &format!(
                "Escasez · {incidents} {}",
                if incidents == 1 { "pueblo" } else { "pueblos" }
            ),
            ISLAND_ALERTS,
            cursor,
            true,
        );
    }
    let zoom = demo
        .relief
        .as_ref()
        .map_or(demo.view.zoom(), relief::Relief::zoom);
    button("-", ZOOM_MINUS, cursor, false);
    button("+", ZOOM_PLUS, cursor, false);
    label(&format!("{:.0}%", zoom * 100.0), 692.0, 132.0, 16.0, TEXT);
    button("Islas", MAP_RESET, cursor, false);
    label(
        Season::at(world.calendar().month).label(),
        511.0,
        132.0,
        17.0,
        GOLD,
    );
    if let Some(relief) = &demo.relief {
        palette.draw(map_canvas, relief.lut_row(), MAP);
    } else {
        draw_texture_ex(
            map_canvas,
            MAP.x,
            MAP.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(MAP.size()),
                flip_y: true,
                ..Default::default()
            },
        );
    }
    draw_rectangle_lines(MAP.x, MAP.y, MAP.w, MAP.h, 2.0, EDGE);
    if let Some(planner) = &demo.planner {
        if let Some(relief) = &demo.relief {
            relief.overlay(demo, cursor);
        } else {
            for (index, name) in TOWN_NAMES.iter().enumerate() {
                if index == 0 && planner.is_founding() {
                    continue;
                }
                if let Some(pin) = demo.view.overlay(demo.map_pin(index)) {
                    button(name, pin, cursor, index == 0);
                }
            }
        }
        settlement_ui::markers(demo);
        planner.draw(demo, cursor);
        draw_rectangle(26.0, 766.0, 800.0, 73.0, PANEL);
        label("Tiempo en pausa mientras eliges", 46.0, 810.0, 20.0, MUTED);
        return;
    }
    if let Some(relief) = &demo.relief {
        relief.overlay(demo, cursor);
    } else {
        for (index, name) in TOWN_NAMES.iter().enumerate() {
            if let Some(pin) = demo.view.overlay(demo.map_pin(index)) {
                button(name, pin, cursor, index == demo.town);
                weather_fx::town_badge(demo, index, pin, cursor);
            }
        }
        places::markers(&demo.view, demo.place, cursor, |place| {
            demo.place_point(place)
        });
        if let Some(walker) = walkers
            .iter()
            .find(|actor| zoom >= 1.5 && Some(actor.id) == demo.followed)
        {
            let p = demo.view.screen(walker.pos) - Vec2::Y * (walker.size * zoom * 0.53 + 6.0);
            draw_followed_marker(demo, walker.id, p);
        }
        if let Some(walker) = walkers.iter().rev().find(|actor| {
            MAP.contains(cursor)
                && actor.hitbox().contains(demo.view.world(cursor))
                && demo.hovered_place(cursor).is_none()
        }) {
            let name = world.person(walker.id).name(walker.id);
            let point = demo.view.screen(walker.pos);
            let x = (point.x - 70.0).clamp(MAP.x, MAP.x + MAP.w - 155.0);
            let y = (point.y + 19.0).clamp(MAP.y, MAP.y + MAP.h - 45.0);
            draw_rectangle(x, y, 155.0, 45.0, BACK);
            label(&name, x + 9.0, y + 19.0, 16.0, TEXT);
            label(walker.activity.label(), x + 9.0, y + 37.0, 15.0, MUTED);
        }
        label(
            &format!("Semilla {}", world.seed()),
            MAP.x + 14.0,
            MAP.y + MAP.h - 17.0,
            16.0,
            TEXT,
        );
        if let (Some(map), Some(campaign)) = (&demo.seeded_map, world.campaign()) {
            if let Some(index) = MAP
                .contains(cursor)
                .then(|| map.grid.at(demo.view.world(cursor)))
                .flatten()
            {
                let tile = &campaign.terrain().tiles[index];
                let name = hex_view::tile_name(tile);
                let caption = if tile.biome > 0 {
                    format!(
                        "{name} · Alt. {}",
                        tile.elevation.saturating_sub(campaign.terrain().sea_level)
                    )
                } else {
                    name.to_string()
                };
                label(&caption, MAP.x + 153.0, MAP.y + MAP.h - 17.0, 16.0, TEXT);
            }
        }
        let visible = demo.view.visible();
        let people_in_view = walkers
            .iter()
            .filter(|actor| visible.contains(actor.pos))
            .count();
        draw_rectangle(
            MAP.x + MAP.w - 173.0,
            MAP.y + MAP.h - 32.0,
            166.0,
            26.0,
            BACK,
        );
        label(
            &format!("{people_in_view} personas a la vista"),
            MAP.x + MAP.w - 165.0,
            MAP.y + MAP.h - 14.0,
            15.0,
            TEXT,
        );
    }
    settlement_ui::markers(demo);
    if demo.relief.is_none() {
        if let Some(inspector) = &demo.inspector {
            inspector.highlight(demo);
        }
    }
    if demo.has_sea_routes() {
        sea_routes::overlay(demo, cursor);
    }
    if demo.supply.is_none() {
        if let Some(shipment) = &demo.shipment {
            let anchor = |town| {
                if let Some(relief) = &demo.relief {
                    relief.anchor(town)
                } else {
                    Some(demo.view.screen(demo.town_anchor(town)))
                }
            };
            if let (Some(from), Some(to)) = (anchor(shipment.from), anchor(shipment.to)) {
                shipment.draw(from, to);
            }
        }
    }

    draw_rectangle(26.0, 766.0, 800.0, 73.0, PANEL);
    draw_rectangle_lines(26.0, 766.0, 800.0, 73.0, 1.0, EDGE);
    button(
        if demo.speed == 0 {
            "Continuar"
        } else {
            "Pausar"
        },
        PAUSE,
        cursor,
        demo.speed != 0,
    );
    let speed_labels: &[&str] = if world.campaign().is_some() {
        &["1 día/s", "1 sem/s", "1 mes/s", "4 meses/s"]
    } else {
        &["1 mes/s", "4 meses/s", "12 meses/s"]
    };
    for (speed, caption) in speed_labels.iter().enumerate() {
        button(
            caption,
            speed_button(speed + 1),
            cursor,
            demo.speed == speed + 1,
        );
    }
    button("+1 mes", STEP, cursor, false);
    if world.campaign().is_some() {
        button("+1 día", campaign_ui::DAY, cursor, false);
    }
    button("Padrón", census::OPEN, cursor, false);
    if demo.has_government() {
        button("Gobierno", government_ui::OPEN, cursor, false);
    }
    if world.campaign().is_some() {
        button("Historias", stories_ui::OPEN, cursor, false);
    }
    if let Some(inspector) = &demo.inspector {
        inspector.draw(demo, cursor);
    } else {
        right_panel(demo, portraits, place_preview, walkers, cursor);
    }
    if demo.confirm_restart {
        restart_dialog(&demo.seed_text, cursor);
    } else if let Some(panel) = &demo.card {
        panel.draw(cursor);
    } else if let Some(panel) = &demo.stories {
        panel.draw(cursor);
    } else if let Some(panel) = &demo.government {
        panel.draw(demo, cursor);
    } else if let Some(panel) = &demo.lineage {
        panel.draw(demo, cursor);
    } else if let Some(journal) = &demo.journal {
        journal.draw(demo, cursor);
    } else if let Some(panel) = &demo.legacy {
        panel.draw(world, cursor);
    } else if let Some(panel) = &demo.relocation {
        panel.draw(world, cursor);
    } else if demo.show_weather {
        let notice = demo
            .notice
            .filter(|(_, until)| get_time() < *until)
            .map(|(message, _)| message);
        climate_ui::draw(world, demo.town, notice, cursor);
    } else if let Some(supply) = &demo.supply {
        supply.draw(world, demo.town, demo.alerts.auto_pause, cursor);
    } else if demo.explain_market {
        market_dialog(demo, cursor);
    } else if demo.choose_life {
        if let (Some(campaign), Some(id)) = (world.campaign(), demo.followed) {
            campaign_ui::life_draw(demo, campaign, id, cursor);
        } else {
            life_dialog(demo, cursor);
        }
    } else if demo.choose_blessing {
        blessings::dialog(world, demo.town, cursor);
    } else if demo.confirm_drought {
        blessings::drought_dialog(world, demo.town, cursor);
    } else if let Some(census) = &demo.census {
        census.draw(world, &demo.watched, portraits, cursor);
    }
    if let Some(stage) = demo.tutorial.filter(|_| demo.legacy.is_none()) {
        stage.draw(demo, cursor);
    }
}

fn right_panel(
    demo: &Demo,
    portraits: &Texture2D,
    place_preview: &Texture2D,
    walkers: &[Walker],
    cursor: Vec2,
) {
    let world = &demo.world;
    let town = &world.towns()[demo.town];
    draw_rectangle(852.0, 111.0, 402.0, 728.0, PANEL);
    draw_rectangle_lines(852.0, 111.0, 402.0, 728.0, 1.0, EDGE);
    if let Some(index) = demo.place {
        let notice = demo
            .notice
            .filter(|(_, until)| get_time() < *until)
            .map(|(message, _)| message);
        places::card(
            index,
            world,
            place_preview,
            notice,
            cursor,
            demo.seeded_map.is_some(),
        );
    } else {
        button("Lugares", places::OPEN, cursor, false);
        if let Some(campaign) = world.campaign() {
            let watch = campaign.drought_watch(demo.town).is_some();
            button(
                if watch { "Aviso de clima" } else { "Clima" },
                climate_ui::OPEN,
                cursor,
                watch || town.drought(),
            );
        }
        let kind = world
            .campaign()
            .and_then(|campaign| campaign.town_trait(demo.town))
            .map_or_else(
                || "PUEBLO".to_string(),
                |t| format!("PUEBLO · {}", t.name.to_uppercase()),
            );
        label(&kind, 879.0, 138.0, 15.0, places::town_accent(demo.town));
        label(TOWN_NAMES[demo.town], 879.0, 173.0, 32.0, TEXT);
        label(
            strata_sim::campaign::ISLAND_NAMES[strata_sim::campaign::island_of(demo.town)],
            1063.0,
            177.0,
            15.0,
            MUTED,
        );
        places::town_panorama(demo.town, place_preview);
        label(
            &format!("{} habitantes", town.population),
            879.0,
            306.0,
            18.0,
            TEXT,
        );
        label(
            &format!("Grano: {}", town.grain),
            1010.0,
            306.0,
            17.0,
            MUTED,
        );
        label(
            &format!("Precio: {}", town.market.price()),
            1142.0,
            306.0,
            17.0,
            MUTED,
        );
        button("¿Por qué?", WHY, cursor, false);
        let daily = world
            .campaign()
            .and_then(|campaign| campaign.food_report(demo.town));
        let shortage = daily.map_or(town.shortage, |report| report.shortage_percent());
        let food = if world.campaign().is_some() && daily.is_none() {
            "Abasto pendiente".into()
        } else if shortage == 0 {
            "Abasto cubierto".into()
        } else {
            match daily.and_then(supply::hunger_cause) {
                Some(cause) => format!("Falta de alimento: {shortage} % · {cause}"),
                None => format!("Falta de alimento: {shortage} %"),
            }
        };
        label(
            &food,
            879.0,
            328.0,
            17.0,
            if daily.is_none() && world.campaign().is_some() {
                MUTED
            } else if shortage == 0 {
                GREEN
            } else {
                RED
            },
        );
        let decree = match town.order {
            Some((order, until)) => {
                format!("{} · {} meses", order.name(), until - world.month())
            }
            None if town.drought() => "Sequía por falta de lluvia".into(),
            None => "Sin decreto activo".into(),
        };
        if let Some((notice, _)) = demo.notice.filter(|(_, until)| get_time() < *until) {
            label(notice, 879.0, 349.0, 16.0, GOLD);
        } else {
            label(
                &decree,
                879.0,
                349.0,
                16.0,
                if town.drought() { GOLD } else { MUTED },
            );
        }
        button("Bendiciones", BLESS, cursor, false);
        if let Some(campaign) = world.campaign() {
            button(
                if campaign.ration_days(demo.town) > 0 {
                    "Reparto"
                } else {
                    "Abasto"
                },
                supply::OPEN,
                cursor,
                daily.is_none() || shortage >= alerts::SHORTAGE,
            );
        }
        button(
            if demo.river_protects_town() {
                "Río protege"
            } else {
                "Sequía (+2)"
            },
            DROUGHT,
            cursor,
            false,
        );
    }

    draw_line(879.0, 400.0, 1227.0, 400.0, 1.0, EDGE);
    label("SEGUIR UNA VIDA", 879.0, 425.0, 15.0, GOLD);
    if let Some(id) = demo.followed {
        let person = world.person(id);
        let life = world.campaign().and_then(|campaign| campaign.life(id));
        let pending = world
            .campaign()
            .and_then(|campaign| campaign.activity_due(id));
        if person.died.is_none() && !world.finished() {
            button(
                if pending.is_some() {
                    "Ir a la decisión"
                } else {
                    "Elegir actividad"
                },
                LIFE,
                cursor,
                pending.is_some(),
            );
        }
        let face = if person.female { 0.0 } else { 48.0 };
        let mood = if person.died.is_some() {
            336.0
        } else if life.map_or(town.shortage > 0, |life| life.hunger >= 40) {
            192.0
        } else {
            0.0
        };
        draw_texture_ex(
            portraits,
            879.0,
            440.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(64.0, 64.0)),
                source: Some(Rect::new(mood, face, 48.0, 48.0)),
                ..Default::default()
            },
        );
        label(&person.name(id), 960.0, 464.0, 24.0, TEXT);
        label(
            &format!(
                "{} años · Generación {}",
                person.age(world.month()),
                person.generation
            ),
            960.0,
            490.0,
            18.0,
            MUTED,
        );
        let relationship = if let Some(peer) = person.partner {
            format!(
                "Pareja: {} · {} hijos",
                world.person(peer).name(peer),
                person.children
            )
        } else {
            format!("{} hijos", person.children)
        };
        label(&relationship, 879.0, 536.0, 18.0, TEXT);
        if person.died.is_none() {
            button("Ubicar", LOCATE, cursor, false);
        }
        let mut status = match person.died {
            Some(_) if person.starved => "Falleció por falta de alimento",
            Some(_) => "Falleció por causas naturales",
            None if person.parents.is_some() => "Nació en la isla",
            None => "Habitante de la primera generación",
        };
        if let Some(order) = world.pending_life().filter(|order| order.person == id) {
            status = match order.action {
                LifeAction::Help => "Próximo mes: ayudar en la cosecha",
                LifeAction::Rest => "Próximo mes: descansar",
            };
        } else if let Some(walker) = walkers.iter().find(|walker| walker.id == id) {
            status = walker.activity.label();
        }
        if let Some(life) = life {
            let status = life
                .death
                .map(|cause| format!("Falleció por {}", cause.name()))
                .or_else(|| life.condition.map(|condition| condition.name().to_owned()))
                .unwrap_or_else(|| {
                    if life.hunger >= 70 {
                        format!("Hambre grave · {} %", life.hunger)
                    } else if let Some(debt) = world
                        .campaign()
                        .and_then(|campaign| campaign.obligation(id))
                    {
                        format!(
                            "Debe {} monedas · {}",
                            debt.amount,
                            campaign_ui::date(debt.due)
                        )
                    } else if let Some((_, day)) = pending {
                        format!("Decisión · {}", campaign_ui::date(day))
                    } else if life.received_ration {
                        format!("Recibió grano · {} % hambre", life.hunger)
                    } else {
                        format!(
                            "{} · {} % ánimo",
                            life.activity.name(),
                            u32::from(life.mood) * 100 / 255
                        )
                    }
                });
            label(
                &status,
                879.0,
                568.0,
                16.0,
                if life.death.is_some() || life.hunger >= 70 {
                    RED
                } else {
                    MUTED
                },
            );
            button("Ver ficha", campaign_ui::LEDGER, cursor, false);
        } else {
            label(status, 879.0, 562.0, 17.0, MUTED);
        }
    } else {
        let hint = if world.towns()[demo.town].population == 0 {
            "Este pueblo está deshabitado."
        } else {
            "Selecciona a un habitante."
        };
        label(hint, 879.0, 476.0, 18.0, MUTED);
    }
    button("Otra persona", NEXT, cursor, false);
    if demo.followed.is_some() {
        button("Familia", census::FAMILY, cursor, false);
    }
    if world.campaign().is_some()
        && demo
            .followed
            .is_some_and(|id| world.person(id).died.is_some())
    {
        button("Ver legado", HEIR, cursor, false);
    } else if demo.followed.and_then(|id| world.heir(id)).is_some() {
        button("Seguir hijo", HEIR, cursor, false);
    }
    if let Some((id, risk)) = demo
        .followed
        .and_then(|id| world.lineage_risk(id).map(|risk| (id, risk)))
    {
        let heirs = if risk.had_children {
            "ya no tiene descendientes vivos"
        } else {
            "no tiene hijos"
        };
        label(
            &format!(
                "{} tiene {} años y {heirs}.",
                world.person(id).name(id),
                risk.age
            ),
            879.0,
            633.0,
            14.0,
            GOLD,
        );
    }
    draw_line(879.0, 638.0, 1227.0, 638.0, 1.0, EDGE);
    label(
        if world.finished() {
            "FIN DE LA PARTIDA"
        } else {
            "META · SOBREVIVIR 100 AÑOS"
        },
        879.0,
        664.0,
        15.0,
        GOLD,
    );
    label(
        &format!(
            "{} / 500 vivos   ·   {} / 7 generaciones",
            world.population(),
            world.generation()
        ),
        879.0,
        691.0,
        18.0,
        TEXT,
    );
    if world.finished() && world.campaign().is_some() {
        label(
            &format!("{} / 4 metas", world.score()),
            1120.0,
            664.0,
            17.0,
            GOLD,
        );
    }
    label(
        &format!("Récord sin hambruna: {} / 25 años", world.famine_best()),
        879.0,
        716.0,
        17.0,
        MUTED,
    );
    if let Some(campaign) = world.campaign() {
        label(
            &format!(
                "Medicina T{} / T3 · {} puntos",
                campaign.medicine_tier(),
                campaign.knowledge()
            ),
            879.0,
            744.0,
            17.0,
            GOLD,
        );
        button("Crónica", campaign_ui::JOURNAL, cursor, false);
    } else {
        label("CRÓNICA", 879.0, 748.0, 15.0, GOLD);
    }
    for (index, entry) in world.entries().take(3).enumerate() {
        label(
            &campaign_ui::shorten(&entry.text, 47),
            879.0,
            772.0 + index as f32 * 22.0,
            16.0,
            MUTED,
        );
    }
}

fn life_dialog(demo: &Demo, cursor: Vec2) {
    let Some(id) = demo.followed else { return };
    let person = demo.world.person(id);
    draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, color_u8!(0, 0, 0, 175));
    draw_rectangle(376.0, 277.0, 528.0, 328.0, PANEL);
    draw_rectangle_lines(376.0, 277.0, 528.0, 328.0, 2.0, EDGE);
    label(
        &format!("El próximo mes de {}", person.name(id)),
        400.0,
        320.0,
        30.0,
        TEXT,
    );
    label(
        "Descansar reduce su riesgo de morir por causas naturales.",
        400.0,
        363.0,
        17.0,
        MUTED,
    );
    label(
        "Si sigue en edad de trabajar, aportará menos a la cosecha.",
        400.0,
        389.0,
        17.0,
        MUTED,
    );
    label(
        "Ayudar en la cosecha aumenta la producción del pueblo.",
        400.0,
        425.0,
        17.0,
        MUTED,
    );
    label(
        "Disponible para personas de 16 a 69 años.",
        400.0,
        451.0,
        17.0,
        MUTED,
    );
    button("Descansar", REST, cursor, false);
    button("Ayudar en la cosecha", HELP, cursor, false);
    button("Cerrar", CLOSE_WHY, cursor, false);
}

fn market_dialog(demo: &Demo, cursor: Vec2) {
    let town = &demo.world.towns()[demo.town];
    draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, color_u8!(0, 0, 0, 175));
    draw_rectangle(376.0, 277.0, 528.0, 328.0, PANEL);
    draw_rectangle_lines(376.0, 277.0, 528.0, 328.0, 2.0, EDGE);
    label(
        &format!("Mercado de {}", TOWN_NAMES[demo.town]),
        400.0,
        320.0,
        30.0,
        TEXT,
    );
    if let Some(report) = town.last_market {
        let trade = report.trade;
        let order = match report.order {
            Some(Decree::Bless) => "bendición +45 %".into(),
            Some(Decree::Drought) => {
                let yield_percent = demo
                    .world
                    .campaign()
                    .map_or(50, |campaign| campaign.drought_decree_yield(demo.town));
                format!("sequía −{} %", 100 - yield_percent)
            }
            Some(Decree::Shelter) => "resguardo".into(),
            Some(Decree::Families) => "bendición de familias".into(),
            None => "sin decreto".into(),
        };
        let portions = if demo.world.campaign().is_some() {
            format!(
                "Grano cubierto: {} / {} unidades.",
                trade.sold + trade.distributed,
                trade.demand
            )
        } else {
            format!(
                "Se compraron {} / {} raciones a {}.",
                trade.sold, trade.demand, trade.price
            )
        };
        let market_lines = [
            format!("Clima al {} % · {order}", report.weather),
            format!(
                "{} en reserva + {} de cosecha",
                trade.opening_stock, trade.produced
            ),
            portions,
            format!(
                "Cotización siguiente: {} · Reserva mínima: {} días",
                trade.next_price, trade.scarcity_floor_days
            ),
            format!("Salarios: {} · Pago por grano: {}", trade.wages, trade.paid),
            if trade.price_held_by_recovery {
                "La reserva se recupera y el precio se mantiene.".into()
            } else {
                format!("Monedas de los hogares: {}", town.market.household_coins())
            },
        ];
        for (i, line) in market_lines.iter().enumerate() {
            label(line, 400.0, 356.0 + 29.0 * i as f32, 18.0, MUTED);
        }
        if trade.received > 0 || trade.sent > 0 || trade.distributed > 0 {
            label(
                &format!(
                    "Recibido {} · Enviado {} · Repartido {}",
                    trade.received, trade.sent, trade.distributed
                ),
                400.0,
                530.0,
                17.0,
                GOLD,
            );
        }
    } else {
        label(
            "Avanza un mes para ver las primeras compras.",
            400.0,
            356.0,
            18.0,
            MUTED,
        );
    }
    button("Cerrar", CLOSE_WHY, cursor, false);
}

fn restart_dialog(seed: &str, cursor: Vec2) {
    draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, color_u8!(0, 0, 0, 175));
    draw_rectangle(420.0, 359.0, 440.0, 190.0, PANEL);
    draw_rectangle_lines(420.0, 359.0, 440.0, 190.0, 2.0, EDGE);
    label("Empezar otra partida", 449.0, 406.0, 30.0, TEXT);
    label(
        &format!("Semilla {seed} · El mundo abierto se cerrará."),
        449.0,
        442.0,
        17.0,
        MUTED,
    );
    button(
        "Cancelar",
        Rect::new(449.0, 479.0, 172.0, 43.0),
        cursor,
        false,
    );
    button(
        "Empezar",
        Rect::new(658.0, 479.0, 172.0, 43.0),
        cursor,
        true,
    );
}

fn town_pin(index: usize) -> Rect {
    let (x, y) = TOWN_POINTS[index];
    Rect::new(
        MAP.x + MAP.w * x - 60.0,
        MAP.y + MAP.h * y - 15.0,
        120.0,
        30.0,
    )
}

fn draw_followed_marker(demo: &Demo, id: usize, p: Vec2) {
    if !MAP.contains(p - vec2(10.0, 20.0)) || !MAP.contains(p + vec2(10.0, 12.0)) {
        return;
    }
    let pulse = demo.arrival_mark.and_then(|(resident, start)| {
        let elapsed = (get_time() - start) as f32;
        (resident == id && elapsed < 1.6).then_some(elapsed)
    });
    let p = p - Vec2::Y * pulse.map_or(0.0, |time| (time * 9.0).sin().abs() * 3.5);
    draw_triangle(
        p - vec2(8.0, 6.0),
        p + vec2(8.0, -6.0),
        p + vec2(0.0, 5.0),
        BACK,
    );
    draw_triangle(
        p - vec2(5.0, 4.0),
        p + vec2(5.0, -4.0),
        p + vec2(0.0, 3.0),
        GOLD,
    );
}

fn speed_button(speed: usize) -> Rect {
    Rect::new(188.0 + (speed - 1) as f32 * 94.0, 787.0, 87.0, 37.0)
}

fn metric(title: &str, value: &str, x: f32) {
    label(title, x, 38.0, 15.0, MUTED);
    label(value, x, 71.0, 25.0, TEXT);
}

fn label(text: &str, x: f32, y: f32, size: f32, color: Color) {
    UI_FONT.with(|font| {
        draw_text_ex(
            text,
            x,
            y,
            TextParams {
                font: Some(font),
                font_size: size as u16,
                color,
                ..Default::default()
            },
        );
    });
}

fn button(text: &str, rect: Rect, cursor: Vec2, selected: bool) {
    let hovered = rect.contains(cursor);
    let bg = if selected {
        GOLD
    } else if hovered {
        EDGE
    } else {
        BACK
    };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, bg);
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        1.5,
        if hovered || selected { GOLD } else { EDGE },
    );
    let dim = UI_FONT.with(|font| measure_text(text, Some(font), 17, 1.0));
    label(
        text,
        rect.x + (rect.w - dim.width) / 2.0,
        rect.y + rect.h / 2.0 + 5.0,
        17.0,
        if selected { BACK } else { TEXT },
    );
}
