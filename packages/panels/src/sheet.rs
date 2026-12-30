//! What a panel shows, without saying how: titles, tabs, two columns of items and the buttons.
//! The Bevy game draws a sheet with Bevy UI; tests read it as plain words.

/// How a line reads: plain text, secondary, the gold accent of headings and dates, an alarm, or
/// good news.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tone {
    Plain,
    Muted,
    Accent,
    Alarm,
    Good,
}

/// What a button or a row does when pressed. Most only move the reader around the panels; `Run`
/// is the one that changes the world, and the front end carries it out with [`crate::View::run`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Close,
    Tab(usize),
    Previous,
    Next,
    /// Open a row: an event of the chronicle or a person of the census.
    Open(usize),
    /// Back from a detail to its list.
    Back,
    /// Switch between the whole island and the followed life.
    Scope,
    /// Have the camera go with the person of «El día», or stop.
    Ride,
    /// Go to another panel, on the followed life when it has one.
    Show(crate::Kind),
    /// Pick an activity for the followed life, to read its effect before confirming it.
    Draft(strata_sim::campaign::Activity),
    /// A player order: the only action that changes the world.
    Run(crate::Command),
    /// An answer to the first-game guide.
    Tour(crate::tutorial::Step),
    /// Type into the census search, or stop typing.
    Search,
    /// Show the census's next state: living, newborn, any, dead.
    State,
    /// Add a person to the watched list, or take them off. The list belongs to the game, which
    /// keeps it in the save.
    Watch(usize),
    /// Show a person's close family in the census.
    Kin(usize),
    /// Leave the panels for the start menu, to begin another island or load one.
    Menu,
    /// Switch the life panel between the followed life and its pending decision card.
    Card,
    /// Switch the life panel between the followed life and the page of its year.
    Year,
    /// Open or leave the page of the people of the followed life.
    People,
    /// The page of how the followed life fends for itself, or back from it.
    Fend,
    /// Look at one of them.
    Person(usize),
    /// Show the homes that expect a child, to be born in one, or go back.
    Cradles,
    /// Mark or unmark a leaning on the page of the year; nothing is ordered until the year is lived.
    Lean(usize),
    /// Switch the government between its laws and who runs what.
    Rule,
    /// Open or leave the way from the field to the table, in the government.
    Goods,
    /// Show a field, a house, the plots of a tile or all that is theirs.
    Deed(crate::holding::Deed),
    /// Put these shares of a town's hands on the table; nothing is ordered yet.
    Hands([u32; 5]),
    /// See who could be at the head of a post, or go back to the hands.
    Pick(Option<strata_sim::campaign::Post>),
}

/// The cells of a whole [`Item::Gauge`].
pub const CELLS: u32 = 10;

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    /// A small heading over a group of lines.
    Heading(String),
    Line(String, Tone),
    /// A named value on a bar.
    Meter {
        name: String,
        value: u32,
        max: u32,
    },
    /// A row that opens something, with its date or label first.
    Row {
        lead: String,
        text: String,
        action: Action,
        selected: bool,
    },
    /// How strong something is on a bar of [`CELLS`], with the reason beside it, and what it opens.
    Gauge {
        name: String,
        cells: u32,
        tone: Tone,
        note: String,
        action: Option<Action>,
    },
    /// What a short heading says, beside it.
    Named {
        name: String,
        text: String,
        tone: Tone,
    },
    /// Something told, with a quieter word after it, and what it opens. As long as it needs.
    Told {
        text: String,
        note: String,
        action: Option<Action>,
    },
    /// Columns of a chart: a label under each bar.
    Bars(Vec<(String, u32)>),
    /// A line led by one of the packed badge icons (`assets/packed/icons.png`), by short name.
    Badge {
        icon: &'static str,
        text: String,
    },
    Gap,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sheet {
    pub title: String,
    pub subtitle: String,
    pub tabs: Vec<String>,
    pub tab: usize,
    pub left: Vec<Item>,
    pub right: Vec<Item>,
    /// Buttons at the foot, besides the pages and Cerrar.
    pub buttons: Vec<(String, Action)>,
    pub page: usize,
    pub pages: usize,
}

impl Sheet {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            pages: 1,
            ..Self::default()
        }
    }

    pub fn line(&mut self, text: impl Into<String>, tone: Tone) {
        self.left.push(Item::Line(text.into(), tone));
    }

    /// Every piece of text on the sheet, for tests and for searching.
    pub fn words(&self) -> Vec<String> {
        let mut out = vec![self.title.clone(), self.subtitle.clone()];
        out.extend(self.tabs.iter().cloned());
        for item in self.left.iter().chain(&self.right) {
            match item {
                Item::Heading(text) | Item::Line(text, _) | Item::Badge { text, .. } => {
                    out.push(text.clone())
                }
                Item::Meter { name, value, .. } => out.push(format!("{name} {value}")),
                Item::Gauge { name, note, .. } => out.push(format!("{name} {note}")),
                Item::Named { name, text, .. } => out.push(format!("{name} {text}")),
                Item::Told { text, note, .. } => out.push(format!("{text} {note}")),
                Item::Row { lead, text, .. } => out.push(format!("{lead} {text}")),
                Item::Bars(bars) => out.extend(bars.iter().map(|(l, v)| format!("{l} {v}"))),
                Item::Gap => {}
            }
        }
        out.extend(self.buttons.iter().map(|(text, _)| text.clone()));
        out
    }
}
