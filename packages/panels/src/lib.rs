//! The text of Strata's panels (crónica, historias, linaje, censo, gobierno, guía), read from the
//! simulation and laid out as a [`Sheet`] that any front end can draw. Nothing here changes the
//! world: the panels only read it.
pub mod census;
pub mod chronicle;
pub mod government;
pub mod guide;
pub mod lineage;
pub mod sheet;
pub mod stories;
pub mod text;

pub use sheet::{Action, Item, Sheet, Tone};
pub use text::{date, shorten, wrap};

use strata_sim::demo_world::{World, TOWN_COUNT};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Chronicle,
    Stories,
    Lineage,
    Census,
    Government,
    Guide,
}

impl Kind {
    pub const ALL: [Kind; 6] = [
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
}

impl View {
    pub fn new(kind: Kind, town: usize) -> Self {
        Self {
            kind,
            tab: if kind == Kind::Government { town } else { 0 },
            page: 0,
            open: None,
            own: false,
            town: town.min(TOWN_COUNT - 1),
        }
    }

    pub fn sheet(&self, world: &World, followed: Option<usize>) -> Sheet {
        let personal = followed.filter(|_| self.own);
        match self.kind {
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
            Kind::Census => census::sheet(world, self.town, self.tab, self.page, self.open),
            Kind::Government => government::sheet(world, self.tab),
            Kind::Guide => guide::sheet(),
        }
    }

    /// Follow a button. Returns false when the panel should close.
    pub fn press(&mut self, action: Action, sheet: &Sheet) -> bool {
        match action {
            Action::Close => return false,
            Action::Tab(tab) if tab < sheet.tabs.len() => {
                self.tab = tab;
                self.page = 0;
                self.open = None;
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
        }
        true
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
            let sheet = View::new(kind, 0).sheet(&world, None);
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
        let sheet = view.sheet(&world, None);
        let Some(Item::Row { action, .. }) = sheet.left.first() else {
            panic!("two years of history have events");
        };
        assert!(view.press(*action, &sheet));
        let detail = view.sheet(&world, None);
        assert_eq!(detail.title, "Detalle de la crónica");
        assert!(detail.buttons.iter().any(|(_, a)| *a == Action::Back));
        view.press(Action::Back, &detail);
        assert_eq!(view.sheet(&world, None).title, "Crónica de la isla");
        assert!(!view.press(Action::Close, &detail));
    }

    #[test]
    fn the_chronicle_counts_its_pages_from_every_record() {
        let world = world();
        let campaign = world.campaign().unwrap();
        let sheet = View::new(Kind::Chronicle, 0).sheet(&world, None);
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
        let sheet = view.sheet(&world, None);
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
        let sheet = view.sheet(&world, None);
        let id = census::rows(&world, Some(0))[0];
        view.press(Action::Open(id), &sheet);
        let card = view.sheet(&world, None);
        let words = card.words().join("\n");
        assert!(words.contains(&world.person(id).name(id)));
        assert!(words.contains(census::status(&world, id)));
    }

    #[test]
    fn tabs_wrap_around_and_reset_the_page() {
        let world = world();
        let mut view = View::new(Kind::Government, 2);
        let sheet = view.sheet(&world, None);
        assert_eq!(sheet.tab, 2);
        view.page = 3;
        for _ in 0..sheet.tabs.len() {
            view.next_tab(&sheet);
        }
        assert_eq!((view.tab, view.page), (2, 0));
    }
}
