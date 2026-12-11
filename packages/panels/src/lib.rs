//! The text of Strata's panels (vida, decretos, abasto, crónica, historias, linaje, censo, gobierno, guía),
//! read from the simulation and laid out as a [`Sheet`] that any front end can draw, plus what both
//! games share around them: the player's orders, the start menu, the first-game guide and the save
//! file. The panels only read the world; an order changes it through [`View::run`].
pub mod census;
pub mod chronicle;
pub mod command;
pub mod decrees;
pub mod government;
pub mod guide;
pub mod life;
pub mod lineage;
pub mod menu;
pub mod save;
pub mod sheet;
pub mod stories;
pub mod supply;
pub mod text;
pub mod tutorial;

pub use command::Command;
pub use sheet::{Action, Item, Sheet, Tone};
pub use text::{date, shorten, wrap};

use std::collections::BTreeSet;

use strata_sim::demo_world::{World, TOWN_COUNT};

/// No one marked: for a sheet read without the game's list.
static NOBODY: BTreeSet<usize> = BTreeSet::new();

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Life,
    Decrees,
    Supply,
    Chronicle,
    Stories,
    Lineage,
    Census,
    Government,
    Guide,
}

impl Kind {
    pub const ALL: [Kind; 9] = [
        Kind::Life,
        Kind::Decrees,
        Kind::Supply,
        Kind::Chronicle,
        Kind::Stories,
        Kind::Lineage,
        Kind::Census,
        Kind::Government,
        Kind::Guide,
    ];
}

/// Where the reader is inside the panels: which one, which tab and page, what is open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    pub kind: Kind,
    pub tab: usize,
    pub page: usize,
    /// The event or person opened from a list.
    pub open: Option<usize>,
    /// The chronicle and the lineage can show the followed life instead of the whole island.
    pub own: bool,
    /// The town the census and the government start on.
    pub town: usize,
    /// The activity picked in the life panel and the last turn's result.
    pub draft: life::Draft,
    /// The answer to the last order, and whether it failed.
    pub notice: Option<(String, bool)>,
    /// The census's state, search and family.
    pub census: census::Filter,
}

impl View {
    pub fn new(kind: Kind, town: usize) -> Self {
        Self {
            kind,
            tab: if matches!(kind, Kind::Government | Kind::Decrees | Kind::Supply) {
                town.min(TOWN_COUNT - 1)
            } else {
                0
            },
            page: 0,
            open: None,
            own: false,
            town: town.min(TOWN_COUNT - 1),
            draft: life::Draft::default(),
            notice: None,
            census: census::Filter::default(),
        }
    }

    /// Whether keys go into the census search instead of opening panels.
    pub fn typing(&self) -> bool {
        self.kind == Kind::Census && self.census.typing
    }

    /// A character typed into the census search.
    pub fn type_char(&mut self, character: char) {
        if self.typing() {
            self.census.type_char(character);
            self.page = 0;
        }
    }

    /// Backspace in the census search.
    pub fn backspace(&mut self) {
        if self.typing() && self.census.query.pop().is_some() {
            self.page = 0;
        }
    }

    /// The panel as it reads now, with nobody on the watched list.
    pub fn sheet(&self, world: &World) -> Sheet {
        self.sheet_with(world, &NOBODY)
    }

    /// The panel as it reads now. The followed life is the one the world records; `watched` is
    /// the game's list of people the player keeps an eye on.
    pub fn sheet_with(&self, world: &World, watched: &BTreeSet<usize>) -> Sheet {
        let followed = world.campaign().and_then(|campaign| campaign.followed());
        let mut sheet = self.page_of(world, followed, watched);
        if let Some((text, failed)) = &self.notice {
            let tone = if *failed { Tone::Alarm } else { Tone::Good };
            let column = if sheet.right.is_empty() {
                &mut sheet.left
            } else {
                &mut sheet.right
            };
            column.push(Item::Gap);
            for line in wrap(text, 44) {
                column.push(Item::Line(line, tone));
            }
        }
        sheet
    }

    fn page_of(&self, world: &World, followed: Option<usize>, watched: &BTreeSet<usize>) -> Sheet {
        let personal = followed.filter(|_| self.own);
        match self.kind {
            Kind::Life => life::sheet(world, followed, &self.draft),
            Kind::Decrees => decrees::sheet(world, self.tab, self.open == Some(decrees::DROUGHT)),
            Kind::Supply => supply::sheet(world, self.tab),
            Kind::Chronicle => {
                let mut sheet = chronicle::sheet(world, personal, self.page, self.open);
                if self.open.is_none() && followed.is_some() {
                    let label = if self.own {
                        "Ver toda la isla"
                    } else {
                        "Ver vida seguida"
                    };
                    sheet.buttons.push((label.into(), Action::Scope));
                }
                sheet
            }
            Kind::Stories => stories::sheet(world, self.page),
            Kind::Lineage => lineage::sheet(world, followed, self.tab, self.own, self.page),
            Kind::Census => census::sheet(
                world,
                self.town,
                self.tab,
                self.page,
                self.open,
                &self.census,
                watched,
            ),
            Kind::Government => government::sheet(world, self.tab),
            Kind::Guide => guide::sheet(),
        }
    }

    /// Follow a button. Returns false when the panel should close. Orders and the guide's answers
    /// are left to the game, which has the world: see [`View::run`].
    pub fn press(&mut self, action: Action, sheet: &Sheet) -> bool {
        if !matches!(action, Action::Run(_) | Action::Tour(_)) {
            self.notice = None;
        }
        if !matches!(action, Action::Search) {
            self.census.typing = false;
        }
        match action {
            Action::Close => return false,
            Action::Tab(tab) if tab < sheet.tabs.len() => {
                self.tab = tab;
                self.page = 0;
                if self.kind == Kind::Census {
                    if tab == census::FAMILY {
                        self.census.family = self.open.or(self.census.family);
                    }
                    self.census.state = census::State::of_tab(tab);
                    self.census.query.clear();
                } else {
                    self.open = None;
                }
            }
            Action::Tab(_) => {}
            Action::Previous => self.page = self.page.saturating_sub(1),
            Action::Next => {
                if self.page + 1 < sheet.pages {
                    self.page += 1;
                }
            }
            Action::Open(id) => self.open = Some(id),
            Action::Back => self.open = None,
            Action::Scope => {
                self.own = !self.own;
                self.page = 0;
                self.open = None;
            }
            Action::Show(kind) => {
                *self = View::new(kind, self.town);
                self.own = matches!(kind, Kind::Chronicle | Kind::Lineage);
            }
            Action::Draft(activity) => {
                self.draft.activity = Some(activity);
                self.draft.result = None;
            }
            Action::Search => {
                self.census.typing = !self.census.typing;
                self.page = 0;
            }
            Action::State => {
                self.census.state = self.census.state.next();
                self.page = 0;
            }
            Action::Kin(id) => {
                self.census.family = Some(id);
                self.tab = census::FAMILY;
                self.census.state = census::State::All;
                self.census.query.clear();
                self.page = 0;
            }
            Action::Run(_) | Action::Tour(_) | Action::Watch(_) => {}
        }
        true
    }

    /// Carry out an order on the world and keep its answer to show on the panel. Returns whether
    /// it went through.
    pub fn run(&mut self, world: &mut World, command: Command) -> bool {
        let turn_day = match command {
            Command::Turn(person) => world
                .campaign()
                .and_then(|campaign| campaign.activity_due(person))
                .map(|(_, day)| (person, day)),
            _ => None,
        };
        let outcome = command.run(world);
        let done = outcome.is_ok();
        self.notice = Some(match outcome {
            Ok(text) => (text, false),
            Err(reason) => (reason.into(), true),
        });
        if done {
            match command {
                Command::Decide(..) => self.draft = life::Draft::default(),
                Command::Turn(_) => {
                    self.draft.activity = None;
                    self.draft.result = turn_day;
                }
                Command::Decree(..) => self.open = None,
                _ => {}
            }
        }
        done
    }

    /// The next tab, wrapping around, for the Tab key.
    pub fn next_tab(&mut self, sheet: &Sheet) {
        if !sheet.tabs.is_empty() {
            let tab = (self.tab + 1) % sheet.tabs.len();
            self.press(Action::Tab(tab), sheet);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_sim::campaign::{CampaignOptions, Difficulty};
    use strata_sim::demo_world::World;

    fn world() -> World {
        let mut world =
            World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        for _ in 0..24 {
            world.advance();
        }
        world
    }

    #[test]
    fn every_panel_has_a_title_and_something_to_read() {
        let world = world();
        for kind in Kind::ALL {
            let sheet = View::new(kind, 0).sheet(&world);
            assert!(!sheet.title.is_empty(), "{kind:?}");
            assert!(
                !sheet.left.is_empty() || !sheet.right.is_empty(),
                "{kind:?} is empty"
            );
            assert!(sheet.pages >= 1 && sheet.page < sheet.pages, "{kind:?}");
        }
    }

    #[test]
    fn the_chronicle_opens_an_event_and_comes_back() {
        let world = world();
        let mut view = View::new(Kind::Chronicle, 0);
        let sheet = view.sheet(&world);
        let Some(Item::Row { action, .. }) = sheet.left.first() else {
            panic!("two years of history have events");
        };
        assert!(view.press(*action, &sheet));
        let detail = view.sheet(&world);
        assert_eq!(detail.title, "Detalle de la crónica");
        assert!(detail.buttons.iter().any(|(_, a)| *a == Action::Back));
        view.press(Action::Back, &detail);
        assert_eq!(view.sheet(&world).title, "Crónica de la isla");
        assert!(!view.press(Action::Close, &detail));
    }

    fn people_rows(sheet: &Sheet) -> Vec<usize> {
        sheet
            .left
            .iter()
            .filter_map(|item| match item {
                Item::Row {
                    action: Action::Open(id),
                    ..
                } => Some(*id),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_census_searches_filters_watches_and_shows_a_family() {
        let world = world();
        let mut view = View::new(Kind::Census, 0);
        view.tab = census::ISLAND;
        let sheet = view.sheet(&world);
        assert!(view.press(Action::Search, &sheet));
        assert!(view.typing());
        let id = census::rows(&world, None)[5];
        for character in format!("#{}", id + 1).chars() {
            view.type_char(character);
        }
        assert_eq!(
            people_rows(&view.sheet(&world)),
            vec![id],
            "a number finds one person"
        );
        view.backspace();
        let sheet = view.sheet(&world);
        assert!(view.press(Action::State, &sheet), "any key ends the typing");
        assert!(!view.typing());
        view.census.query.clear();
        view.census.state = census::State::Dead;
        let dead = people_rows(&view.sheet(&world));
        assert!(!dead.is_empty(), "two years bring deaths");
        assert!(dead.iter().all(|&d| world.person(d).died.is_some()));

        let mut watched = BTreeSet::new();
        view.press(Action::Tab(census::WATCHED), &sheet);
        assert_eq!(view.census.state, census::State::All);
        assert!(people_rows(&view.sheet_with(&world, &watched)).is_empty());
        watched.extend([id, dead[0]]);
        let marked = view.sheet_with(&world, &watched);
        assert_eq!(marked.tabs[census::WATCHED], "Seguidos (2)");
        assert_eq!(people_rows(&marked).len(), 2, "the dead stay on the list");

        let parent = census::rows(&world, None)
            .into_iter()
            .find(|&p| world.children_of(p).next().is_some())
            .expect("someone with children");
        view.open = Some(parent);
        let card = view.sheet_with(&world, &watched);
        assert!(card.right.iter().any(
            |item| matches!(item, Item::Row { action, .. } if *action == Action::Watch(parent))
        ));
        view.press(Action::Kin(parent), &card);
        assert_eq!(view.tab, census::FAMILY);
        let family = people_rows(&view.sheet(&world));
        assert_eq!(family[0], parent);
        assert!(world
            .children_of(parent)
            .all(|child| family.contains(&child)));
    }

    #[test]
    fn the_chronicle_counts_its_pages_from_every_record() {
        let world = world();
        let campaign = world.campaign().unwrap();
        let sheet = View::new(Kind::Chronicle, 0).sheet(&world);
        let total = chronicle::total(campaign, None);
        assert!(total > chronicle::ROWS);
        assert_eq!(sheet.pages, total.div_ceil(chronicle::ROWS));
        let last = chronicle::records(campaign, None, sheet.pages - 1, chronicle::ROWS);
        assert!(!last.is_empty() && last.len() <= chronicle::ROWS);
    }

    #[test]
    fn pages_stop_at_both_ends() {
        let world = world();
        let mut view = View::new(Kind::Census, 0);
        view.tab = 1;
        let sheet = view.sheet(&world);
        assert!(
            sheet.pages > 1,
            "the island has more than one page of people"
        );
        view.press(Action::Previous, &sheet);
        assert_eq!(view.page, 0);
        for _ in 0..sheet.pages + 3 {
            view.press(Action::Next, &sheet);
        }
        assert_eq!(view.page, sheet.pages - 1);
    }

    #[test]
    fn the_census_card_shows_the_person_opened() {
        let world = world();
        let mut view = View::new(Kind::Census, 0);
        let sheet = view.sheet(&world);
        let id = census::rows(&world, Some(0))[0];
        view.press(Action::Open(id), &sheet);
        let card = view.sheet(&world);
        let words = card.words().join("\n");
        assert!(words.contains(&world.person(id).name(id)));
        assert!(words.contains(census::status(&world, id)));
    }

    #[test]
    fn tabs_wrap_around_and_reset_the_page() {
        let world = world();
        let mut view = View::new(Kind::Government, 2);
        let sheet = view.sheet(&world);
        assert_eq!(sheet.tab, 2);
        view.page = 3;
        for _ in 0..sheet.tabs.len() {
            view.next_tab(&sheet);
        }
        assert_eq!((view.tab, view.page), (2, 0));
    }

    fn first_adult(world: &World) -> usize {
        world
            .residents(0)
            .find(|&id| {
                (18..60).contains(&world.person(id).age(world.month()))
                    && world.campaign().unwrap().life(id).is_some()
            })
            .expect("a town of adults")
    }

    #[test]
    fn the_census_follows_a_life_and_the_life_panel_takes_a_turn() {
        let mut world = world();
        let id = first_adult(&world);
        let mut view = View::new(Kind::Life, 0);
        assert!(view
            .sheet(&world)
            .words()
            .join(" ")
            .contains("Todavía no sigues"));
        view = View::new(Kind::Census, 0);
        view.press(Action::Open(id), &view.sheet(&world));
        let card = view.sheet(&world);
        let follow = card
            .buttons
            .iter()
            .find(|(label, _)| label == "Seguir esta vida")
            .map(|(_, action)| *action)
            .expect("a living person can be followed");
        assert_eq!(follow, Action::Run(Command::Follow(id)));
        assert!(view.run(&mut world, Command::Follow(id)));
        assert_eq!(world.campaign().unwrap().followed(), Some(id));
        assert!(view
            .sheet(&world)
            .words()
            .join(" ")
            .contains("Sigues esta vida"));

        let mut life = View::new(Kind::Life, 0);
        let sheet = life.sheet(&world);
        assert_eq!(sheet.title, world.person(id).name(id));
        let pick = sheet
            .left
            .iter()
            .find_map(|item| match item {
                Item::Row {
                    action: Action::Draft(activity),
                    ..
                } => Some(*activity),
                _ => None,
            })
            .expect("a free adult has activities to choose");
        life.press(Action::Draft(pick), &sheet);
        let sheet = life.sheet(&world);
        assert!(sheet.buttons.contains(&(
            "Confirmar actividad".into(),
            Action::Run(Command::Decide(id, pick))
        )));
        assert!(life.run(&mut world, Command::Decide(id, pick)));
        let (_, day) = world.campaign().unwrap().activity_due(id).unwrap();
        let sheet = life.sheet(&world);
        assert!(sheet
            .buttons
            .contains(&("Ir a la decisión".into(), Action::Run(Command::Turn(id)))));
        assert!(life.run(&mut world, Command::Turn(id)));
        assert!(world.campaign().unwrap().day() >= day);
        assert_eq!(life.draft.result, Some((id, day)));
        assert!(life
            .sheet(&world)
            .words()
            .join(" ")
            .contains("Resultado de la jornada"));
    }

    #[test]
    fn a_blessing_spends_providence_and_a_drought_asks_first() {
        let mut world = world();
        let town = (0..TOWN_COUNT)
            .find(|&t| {
                world.towns()[t].order.is_none()
                    && world.campaign().unwrap().drought_protection(t)
                        != strata_sim::campaign::DroughtProtection::River
            })
            .expect("a town without decree nor river");
        let mut view = View::new(Kind::Decrees, town);
        let before = world.providence();
        let sheet = view.sheet(&world);
        let drought = Action::Open(decrees::DROUGHT);
        assert!(sheet.right.iter().any(|item| matches!(item,
            Item::Row { action, .. } if *action == drought)));
        view.press(drought, &sheet);
        let confirm = Action::Run(Command::Decree(
            town,
            strata_sim::demo_world::Decree::Drought,
        ));
        assert!(view
            .sheet(&world)
            .buttons
            .iter()
            .any(|(_, a)| *a == confirm));
        assert!(view.run(
            &mut world,
            Command::Decree(town, strata_sim::demo_world::Decree::Drought)
        ));
        assert!(world.providence() >= before);
        assert!(world.towns()[town].order.is_some());
        assert_eq!(view.open, None);
        // A second decree on the same town is refused, and the panel says why.
        assert!(!view.run(&mut world, Command::Decree(town, decrees::BLESSINGS[0])));
        assert!(view
            .sheet(&world)
            .words()
            .join(" ")
            .contains("decreto vigente"));
    }

    #[test]
    fn the_supply_offers_only_the_grain_there_is_and_rations_cost_providence() {
        let mut world = world();
        let mut sent = false;
        for town in 0..TOWN_COUNT {
            let sheet = View::new(Kind::Supply, town).sheet(&world);
            for item in &sheet.right {
                if let Item::Row {
                    action: Action::Run(Command::Grain(from, to)),
                    ..
                } = item
                {
                    assert_eq!(*to, town);
                    assert!(world.grain_offer(*from, town) > 0);
                }
            }
            if sent {
                continue;
            }
            let Some(from) = supply::donors(town).find(|&from| {
                world.grain_offer(from, town) > 0
                    && strata_sim::campaign::sea_travel_days(from, town).is_none()
            }) else {
                continue;
            };
            let (origin, target) = (world.towns()[from].grain, world.towns()[town].grain);
            let mut view = View::new(Kind::Supply, town);
            assert!(view.run(&mut world, Command::Grain(from, town)));
            assert!(world.towns()[from].grain < origin);
            assert!(world.towns()[town].grain > target);
            assert_eq!(world.grain_offer(from, town), 0, "one shipment a day");
            sent = true;
        }
        assert!(sent, "two years in, some town has grain to spare");
        let town = (0..TOWN_COUNT)
            .find(|&t| world.towns()[t].population > 0)
            .expect("an inhabited town");
        let before = world.providence();
        let mut view = View::new(Kind::Supply, town);
        let opened = view.run(&mut world, Command::Rations(town));
        assert_eq!(opened, before >= strata_sim::campaign::RATIONS_COST);
        if opened {
            assert_eq!(
                world.providence(),
                before - strata_sim::campaign::RATIONS_COST
            );
            assert!(view
                .sheet(&world)
                .words()
                .join(" ")
                .contains("Reparto activo"));
            assert!(!view.run(&mut world, Command::Rations(town)));
        }
    }

    #[test]
    fn the_government_offers_only_the_orders_the_world_allows() {
        let world = world();
        for town in 0..TOWN_COUNT {
            let sheet = View::new(Kind::Government, town).sheet(&world);
            for (_, action) in &sheet.buttons {
                if let Action::Run(command) = action {
                    let allowed = match *command {
                        Command::Dikes(t) => world.can_build_dikes(t),
                        Command::Quarantine(t) => world.can_quarantine(t),
                        Command::Evacuate(t) => world.can_evacuate(t),
                        Command::Firebreak(t) => world.can_cut_firebreak(t),
                        other => panic!("{other:?} is not a government order"),
                    };
                    assert!(allowed.is_ok());
                }
            }
        }
    }

    #[test]
    fn the_guide_walks_from_welcome_to_the_result() {
        use tutorial::{Stage, Step};
        assert_eq!(
            Stage::Welcome.step(Step::Start, false),
            (Some(Stage::Activity), true)
        );
        assert_eq!(Stage::Welcome.step(Step::Free, false), (None, false));
        assert_eq!(
            Stage::Activity.step(Step::Next, false),
            (Some(Stage::Activity), true)
        );
        assert_eq!(
            Stage::Activity.step(Step::Next, true),
            (Some(Stage::Activity), false)
        );
        let decided =
            Stage::Activity.after(Command::Decide(0, strata_sim::campaign::Activity::Rest));
        assert_eq!(decided, Stage::Scheduled);
        assert_eq!(decided.after(Command::Turn(0)), Stage::Result);
        assert_eq!(Stage::Result.step(Step::Next, true), (None, false));
        assert!(Stage::Welcome.strip(false).is_none());
        assert!(Stage::Scheduled.strip(true).unwrap().next.is_none());
        assert_eq!(
            Stage::Scheduled.strip(false).unwrap().next,
            Some("Volver a la ficha")
        );
        assert!(tutorial::welcome().buttons.len() == 2);
    }
}
