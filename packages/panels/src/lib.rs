//! The text of Strata's panels (vida, decretos, abasto, crónica, historias, linaje, censo, gobierno, guía),
//! read from the simulation and laid out as a [`Sheet`] that any front end can draw, plus what both
//! games share around them: the player's orders, the start menu, the first-game guide and the save
//! file. The panels only read the world; an order changes it through [`View::run`].
pub mod alerts;
pub mod card;
pub mod census;
pub mod chronicle;
pub mod command;
pub mod cradle;
pub mod day;
pub mod decrees;
pub mod ending;
mod famed;
pub mod fend;
pub mod goods;
pub mod government;
pub mod guide;
pub mod holding;
pub mod inspector;
pub mod lab;
pub mod life;
pub mod lineage;
mod memory;
pub mod menu;
pub mod mind;
pub mod moment;
pub mod people;
pub mod pictures;
pub mod preview;
pub mod rule;
pub mod save;
pub mod settlement;
pub mod sheet;
pub mod stories;
pub mod supply;
pub mod text;
pub mod tutorial;
pub mod year;

pub use command::Command;
pub use sheet::{Action, Item, Sheet, Tone};
pub use text::{date, shorten, wrap};

use std::collections::BTreeSet;

use strata_sim::demo_world::{World, MAX_TOWNS};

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
    /// Puerto: where to found it, then its works.
    Works,
    /// The developer's readings of a town or a tile.
    Inspector,
    /// Whose a field or a house is, and all that the followed household has.
    Holding,
    /// The last page of a game that reached its last year.
    Ending,
    /// One person's day, hour by hour: a click on them opens it.
    Day,
}

impl Kind {
    /// The panels a player opens. The closing page is not one: it opens by itself (`ending`). Nor
    /// is property, which a click on the island or the followed life opens.
    pub const ALL: [Kind; 11] = [
        Kind::Life,
        Kind::Decrees,
        Kind::Supply,
        Kind::Chronicle,
        Kind::Stories,
        Kind::Lineage,
        Kind::Census,
        Kind::Government,
        Kind::Guide,
        Kind::Works,
        Kind::Inspector,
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
    /// Who runs what, when the government shows that page.
    pub rule: Option<rule::Draft>,
    /// Whether the government shows the way from the field to the table.
    pub goods: bool,
    /// What the property panel shows.
    pub deed: holding::Deed,
    /// The minute of the day the «El día» page reads, and the plan the island is drawn from.
    pub minute: u16,
    pub plan: Option<day::Plan>,
    /// Whether the camera goes with them.
    pub riding: bool,
}

impl View {
    pub fn new(kind: Kind, town: usize) -> Self {
        Self {
            kind,
            tab: if matches!(
                kind,
                Kind::Government | Kind::Decrees | Kind::Supply | Kind::Inspector
            ) {
                town.min(MAX_TOWNS - 1)
            } else {
                0
            },
            page: 0,
            open: None,
            own: false,
            town: town.min(MAX_TOWNS - 1),
            draft: life::Draft::default(),
            notice: None,
            census: census::Filter::default(),
            rule: None,
            goods: false,
            deed: holding::Deed::default(),
            minute: 600,
            plan: None,
            riding: false,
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
            Kind::Life => {
                let sheet = life::sheet(world, followed, &self.draft);
                match followed.filter(|_| self.tab == mind::TAB && !sheet.tabs.is_empty()) {
                    Some(id) => mind::page(world, id, self.open, sheet),
                    None => sheet,
                }
            }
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
            Kind::Stories => stories::sheet(world, self.page, self.open),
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
            Kind::Government => self
                .rule
                .as_ref()
                .and_then(|draft| rule::sheet(world, self.tab, draft))
                .or_else(|| self.goods.then(|| goods::sheet(world, self.tab)).flatten())
                .unwrap_or_else(|| government::sheet(world, self.tab)),
            Kind::Guide => guide::sheet(),
            Kind::Works => settlement::sheet(world, self.tab, self.open),
            Kind::Inspector => inspector::sheet(world, self.tab, self.open),
            Kind::Holding => holding::page(world, followed, self.deed),
            Kind::Ending => ending::sheet(world),
            Kind::Day => {
                let mut page = day::sheet(
                    world,
                    self.open.or(followed).unwrap_or(0),
                    self.minute,
                    self.plan.as_ref().map(|plan| &*plan.0),
                );
                day::ride_row(&mut page, self.riding);
                page
            }
        }
    }

    /// Another page of stories has others to tell.
    fn leave_the_story(&mut self) {
        if self.kind == Kind::Stories {
            self.open = None;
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
                    self.rule = self.rule.take().map(|_| rule::Draft::default());
                }
            }
            Action::Tab(_) => {}
            Action::Previous => {
                self.page = self.page.saturating_sub(1);
                self.leave_the_story();
            }
            Action::Next => {
                if self.page + 1 < sheet.pages {
                    self.page += 1;
                }
                self.leave_the_story();
            }
            Action::Open(id) => self.open = Some(id),
            Action::Back => self.open = None,
            Action::Ride => self.riding = !self.riding,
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
            Action::Card => self.draft.card = !self.draft.card,
            Action::Fend => {
                self.draft.fend = !self.draft.fend;
                (self.draft.people, self.draft.year) = (false, false);
            }
            Action::People => {
                self.draft.fend = false;
                self.draft.people = !self.draft.people;
                self.draft.year = false;
            }
            Action::Person(id) => self.draft.person = Some(id),
            Action::Year => {
                (self.draft.people, self.draft.fend) = (false, false);
                self.draft.year = !self.draft.year;
                self.draft.leanings = None;
            }
            Action::Cradles => self.draft.cradles = !self.draft.cradles,
            Action::Lean(leaning) => {
                self.draft.leanings = Some(year::flipped(sheet, leaning));
            }
            Action::Rule => {
                self.rule = match self.rule {
                    Some(_) => None,
                    None => Some(rule::Draft::default()),
                };
            }
            Action::Goods => self.goods = !self.goods,
            Action::Deed(deed) => self.deed = deed,
            Action::Hands(shares) => {
                self.rule.get_or_insert_default().shares = Some(shares);
            }
            Action::Pick(post) => self.rule.get_or_insert_default().post = post,
            Action::Run(_) | Action::Tour(_) | Action::Watch(_) | Action::Menu => {}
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
                Command::Card(..) | Command::Answer(..) | Command::Delegate(..) => {
                    self.draft.card = false;
                    if let Command::Card(_, option) | Command::Answer(_, Some(option)) = command {
                        let before = self.draft.answered.map_or(0, |(count, _)| count);
                        self.draft.answered = Some((before + 1, option));
                    }
                }
                Command::Year(..) => {
                    self.draft.year = false;
                    self.draft.leanings = None;
                }
                Command::Expect(_) | Command::ExpectNext(_) => self.draft.cradles = false,
                Command::Turn(_) => {
                    self.draft.activity = None;
                    self.draft.result = turn_day;
                }
                Command::Decree(..) => self.open = None,
                Command::Sell(holding, _) => self.deed = holding::Deed::One(holding),
                Command::Hands(..) | Command::Name(..) => {
                    self.rule = Some(rule::Draft::default());
                }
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
    use strata_sim::demo_world::TOWN_COUNT;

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
        // The page of the year goes first: the days do not run past it.
        assert!(!life.run(&mut world, Command::Turn(id)));
        assert!(life.run(&mut world, Command::Year(id, 0)));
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
            let Some(from) = supply::donors(&world, town).find(|&from| {
                world.grain_offer(from, town) > 0 && supply::sea_days(&world, from, town).is_none()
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
    fn a_town_in_drought_offers_to_move_a_household_where_there_is_room() {
        let mut world = world();
        let mut offered = false;
        for town in 0..TOWN_COUNT {
            if !world.towns()[town].drought()
                && world
                    .decree(town, strata_sim::demo_world::Decree::Drought)
                    .is_err()
            {
                continue;
            }
            let sheet = View::new(Kind::Supply, town).sheet(&world);
            assert!(sheet.words().join(" ").contains("Trasladar un hogar"));
            offered = true;
            let moves: Vec<_> = sheet
                .right
                .iter()
                .filter_map(|item| match item {
                    Item::Row {
                        action: Action::Run(Command::Relocate(who, to)),
                        ..
                    } => Some((*who, *to)),
                    _ => None,
                })
                .collect();
            for &(who, to) in &moves {
                assert_eq!(world.person(who).town, town);
                assert!(world.relocation_plan(who, to).is_ok());
            }
            if let Some(&(who, to)) = moves.first() {
                let before = world.towns()[to].population;
                assert!(View::new(Kind::Supply, town).run(&mut world, Command::Relocate(who, to)));
                assert_eq!(world.person(who).town, to);
                assert!(world.towns()[to].population > before);
                assert!(
                    world.relocation_plan(who, town).is_err(),
                    "the household cannot go back into the drought"
                );
            }
        }
        assert!(offered, "some town can be sent into drought");
        for town in (0..TOWN_COUNT).filter(|&t| !world.towns()[t].drought()) {
            let words = View::new(Kind::Supply, town)
                .sheet(&world)
                .words()
                .join(" ");
            assert!(!words.contains("Trasladar un hogar"), "{town}");
        }
    }

    #[test]
    fn a_followed_life_that_ends_says_goodbye_and_offers_who_carries_on() {
        let mut world = world();
        let campaign = world.campaign().unwrap();
        let (dead, life) = (0..world.people().count())
            .find_map(|id| {
                let life = campaign.life(id)?;
                (life.death.is_some() && !world.lineage_candidates(id).is_empty())
                    .then_some((id, life))
            })
            .expect("two years bring deaths");
        assert!(life.died_day.is_some());
        let sheet = life::sheet(&world, Some(dead), &life::Draft::default());
        assert_eq!(sheet.title, world.person(dead).name(dead));
        assert!(sheet.subtitle.starts_with("Despedida"));
        let words = sheet.words().join(" ");
        assert!(words.contains("Falleció por"), "{words}");
        assert!(words.contains("Continuar el linaje"));
        assert!(sheet
            .buttons
            .iter()
            .any(|(_, action)| *action == Action::Show(Kind::Census)));
        let heirs: Vec<usize> = sheet
            .left
            .iter()
            .filter_map(|item| match item {
                Item::Row {
                    action: Action::Run(Command::Follow(id)),
                    ..
                } => Some(*id),
                _ => None,
            })
            .collect();
        assert!(!heirs.is_empty() && heirs.len() <= 3);
        assert!(heirs.iter().all(|&id| world.person(id).died.is_none()));
        assert!(View::new(Kind::Life, 0).run(&mut world, Command::Follow(heirs[0])));
        assert_eq!(world.campaign().unwrap().followed(), Some(heirs[0]));
        let next = View::new(Kind::Life, 0).sheet(&world);
        assert!(!next.subtitle.starts_with("Despedida"));
    }

    #[test]
    fn the_life_panel_says_what_a_person_eats() {
        let mut world =
            World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        for _ in 0..30 {
            world.advance_day();
        }
        let (id, _) = world
            .people()
            .find(|(_, person)| person.died.is_none())
            .unwrap();
        let sheet = life::sheet(&world, Some(id), &life::Draft::default());
        assert!(format!("{sheet:?}").contains("Dieta · "));
    }

    #[test]
    fn a_decision_card_waits_on_the_life_panel_and_its_answer_runs_on_the_world() {
        let mut world = world();
        let mut found = None;
        'search: for id in 0..world.people().count() {
            if world.person(id).died.is_some() || world.follow(id).is_err() {
                continue;
            }
            for _ in 0..120 {
                if world.card(id).is_some() {
                    found = Some(id);
                    break 'search;
                }
                if world.person(id).died.is_some() {
                    break;
                }
                world.advance_day();
            }
        }
        let id = found.expect("a followed life meets a decision within months");
        let mut view = View::new(Kind::Life, world.person(id).town);
        let sheet = view.sheet(&world);
        assert!(sheet
            .buttons
            .iter()
            .any(|(label, action)| label == "Decisión pendiente" && *action == Action::Card));
        assert!(view.press(Action::Card, &sheet));
        let card = view.sheet(&world);
        assert!(card.title.starts_with("Decisión"), "{}", card.title);
        assert!(card
            .buttons
            .iter()
            .any(|(_, action)| *action == Action::Card));
        let pick = card
            .left
            .iter()
            .find_map(|item| match item {
                Item::Row {
                    action: Action::Run(command @ Command::Card(who, _)),
                    ..
                } if *who == id => Some(*command),
                _ => None,
            })
            .expect("a card has an option open");
        let before = world.card(id);
        assert!(view.run(&mut world, pick), "{:?}", view.notice);
        assert!(!view.draft.card);
        let Command::Card(_, option) = pick else {
            unreachable!()
        };
        assert_eq!(view.draft.answered, Some((1, option)), "the stage shows it");
        assert_ne!(world.card(id), before, "the answered card is gone");
    }

    #[test]
    fn a_new_game_founds_puerto_on_a_site_and_then_its_crew_builds() {
        use strata_sim::campaign::WorkKind;
        let mut world =
            World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        let mut view = View::new(Kind::Works, 0);
        assert_eq!(view.sheet(&world).title, "Fundar Puerto");
        let campaign = world.campaign().unwrap();
        let sites = settlement::sites(campaign, WorkKind::Farm);
        assert!(!sites.is_empty(), "the island has room for Puerto");
        let not_a_site = (0..campaign.terrain().tiles.len())
            .find(|tile| !sites.contains(tile))
            .unwrap();
        view.open = Some(not_a_site);
        assert!(
            view.sheet(&world).buttons.is_empty(),
            "no founding off a site"
        );
        view.open = Some(sites[0]);
        let sheet = view.sheet(&world);
        assert!(sheet
            .buttons
            .iter()
            .any(|(_, action)| *action == Action::Run(Command::Found(sites[0]))));
        assert!(view.run(&mut world, Command::Found(sites[0])));
        let campaign = world.campaign().unwrap();
        assert!(!campaign.can_found_puerto());
        let mut view = View::new(Kind::Works, 0);
        let sheet = view.sheet(&world);
        assert_eq!(sheet.title, "Obras de Puerto");
        assert_eq!(sheet.tabs.len(), WorkKind::ALL.len());
        let farms = settlement::sites(campaign, WorkKind::Farm);
        let fisheries = settlement::sites(campaign, WorkKind::Fishery);
        let (tab, tile) = farms
            .first()
            .map(|&tile| (0, tile))
            .or_else(|| fisheries.first().map(|&tile| (1, tile)))
            .expect("Puerto has land for a work");
        view.tab = tab;
        view.open = Some(tile);
        let kind = settlement::kind_of(tab);
        assert!(view
            .sheet(&world)
            .buttons
            .iter()
            .any(|(_, action)| *action == Action::Run(Command::Build(tile, kind))));
        assert!(view.run(&mut world, Command::Build(tile, kind)));
        let campaign = world.campaign().unwrap();
        assert_eq!(campaign.works().len(), 1);
        for kind in WorkKind::ALL {
            assert!(
                settlement::sites(campaign, kind).is_empty(),
                "the crew is busy"
            );
        }
        assert!(view
            .sheet(&world)
            .words()
            .join(" ")
            .contains("días restantes"));
    }

    #[test]
    fn the_inspector_reads_a_town_and_a_tile() {
        let world = world();
        let mut view = View::new(Kind::Inspector, 2);
        let sheet = view.sheet(&world);
        assert_eq!(sheet.tab, 2);
        assert_eq!(sheet.tabs.len(), TOWN_COUNT + 1);
        let words = sheet.words().join(" ");
        assert!(words.contains("Agua en el pozo"), "{words}");
        view.tab = inspector::tile_tab(&world);
        assert!(view
            .sheet(&world)
            .words()
            .join(" ")
            .contains("Pulsa una casilla"));
        let terrain = world.campaign().unwrap().terrain();
        let land = (0..terrain.tiles.len())
            .find(|&i| !terrain.tiles[i].is_sea())
            .unwrap();
        view.open = Some(land);
        let words = view.sheet(&world).words().join(" ");
        assert!(words.contains("Potencial de grano"), "{words}");
        assert!(words.contains(&format!(
            "Casilla {}, {}",
            land % terrain.width,
            land / terrain.width
        )));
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
                        Command::Posito(t) => world.can_open_posito(t),
                        Command::Mint(t) => world.can_order_mint(t),
                        Command::Charter(t) => world.can_grant_charter(t),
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

    /// With town charters a sixth town appears: every panel that has a tab per town gets one
    /// for it, and its sheets read its own people, grain and government.
    #[test]
    fn the_panels_follow_a_promoted_town() {
        use strata_sim::campaign::{CampaignOptions, Difficulty};
        use strata_sim::demo_world::TOWN_NAMES;
        let options = CampaignOptions {
            charters: true,
            mint: false,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, options);
        while world.town_count() == TOWN_COUNT {
            assert!(!world.finished(), "seed 42 charters a town before the end");
            world.advance_day();
        }
        for _ in 0..60 {
            world.advance_day();
        }
        let town = TOWN_COUNT;
        let towns = world.town_count();
        for kind in [Kind::Government, Kind::Decrees, Kind::Supply] {
            let sheet = View::new(kind, town).sheet(&world);
            assert_eq!(sheet.tabs.len(), towns, "{kind:?}");
            assert_eq!(sheet.tab, town, "{kind:?}");
            assert_eq!(sheet.tabs[town], TOWN_NAMES[town]);
        }
        let inspector = View::new(Kind::Inspector, town).sheet(&world);
        assert_eq!(inspector.tabs.len(), towns + 1);
        assert_eq!(inspector.tab, town);
        assert_eq!(inspector::tile_tab(&world), towns);
        // The founding towns can send it grain or a ship like any other.
        assert!(supply::donors(&world, town).count() == towns - 1);
        let parent = world.campaign().unwrap().parent_town(town).unwrap();
        assert!(
            supply::sea_days(&world, parent, town).is_none(),
            "same island as its parent"
        );
    }
}
