//! «Mente»: what the followed life feels and why, what it carries, what it is like, what changed it
//! and what it remembers. A tab of the life panel, with the `psyche` rules. Every word of it is the
//! world's own (`Campaign::mind_told`), and so is how much of what happened that person knows: what
//! they do not know leads nowhere from here.
use strata_sim::campaign::{Campaign, Load, MindPart, Told};
use strata_sim::demo_world::World;

use crate::sheet::{Action, Item, Sheet, Tone, CELLS};
use crate::text::date;
use crate::Kind;

#[cfg(test)]
mod tests;

/// Its place among the tabs of the life panel.
pub const TAB: usize = 1;

/// Things of a kind that are seen at a glance, without a count.
const FEW: usize = 4;

/// The life panel with a way to this page, when the game has one.
pub fn beside(campaign: &Campaign, mut life: Sheet) -> Sheet {
    if campaign.psyche_enabled() {
        life.tabs = vec!["Vida".into(), "Mente".into()];
    }
    life
}

/// The page in place of the life `life` shows, or `open`, one of the events it leads to.
pub fn page(world: &World, person: usize, open: Option<usize>, mut life: Sheet) -> Sheet {
    let Some(items) = items(world, person) else {
        return life;
    };
    life.tab = TAB;
    life.right.clear();
    if let Some(event) = open.and_then(|event| happened(world, person, event)) {
        life.left = event;
        life.buttons = vec![("Volver a su mente".into(), Action::Back)];
        return life;
    }
    life.left = items;
    // What waits for an answer and the way to the chronicle stay at hand; the rest is of the life.
    life.buttons.retain(|(_, action)| {
        let chronicle = Action::Show(Kind::Chronicle);
        matches!(
            action,
            Action::Card | Action::Year | Action::People | Action::Fend
        ) || *action == chronicle
    });
    life
}

/// What the page says of anyone who ever lived; `None` without the rules.
pub fn items(world: &World, person: usize) -> Option<Vec<Item>> {
    let campaign = world.campaign()?;
    let page = campaign.mind_view(world, person)?;
    let mut told = campaign.mind_told(world, person, &page);
    // What they were too young to remember goes together, after what they do.
    told.sort_by_key(|said| said.part == MindPart::Early);
    let parts: Vec<MindPart> = told.iter().map(|said| said.part).collect();
    let count = |part: MindPart| parts.iter().filter(|&&of| of == part).count();
    let mut feelings = page.feelings.iter();
    let mut out = Vec::with_capacity(told.len() + 8);
    let mut last = None;
    let alive = world.alive(person);
    for said in told {
        let first = last.replace(said.part) != Some(said.part);
        // The load and the character are a line each, together and beside their names.
        let beside = matches!(said.part, MindPart::Load | MindPart::Character);
        if first && !out.is_empty() && said.part != MindPart::Character {
            out.push(Item::Gap);
        }
        if first && !beside {
            // Counted when they are many: the last ones may be further down than the sheet shows.
            let many = count(said.part);
            out.push(Item::Heading(match said.part.name(alive) {
                name if many > FEW => format!("{name} · {many}"),
                name => name.into(),
            }));
        }
        out.push(match (said.part, feelings.next()) {
            (MindPart::Now, Some(line)) => Item::Gauge {
                name: said.text,
                cells: (u32::from(line.level) * CELLS).div_ceil(255),
                tone: if line.feeling.lifts() {
                    Tone::Good
                } else {
                    Tone::Accent
                },
                note: said.note,
                action: said.event.map(Action::Open),
            },
            (part, _) if beside => Item::Named {
                name: part.name(alive).into(),
                text: said.text,
                tone: match (part, page.load) {
                    (MindPart::Load, Load::Mid) => Tone::Accent,
                    (MindPart::Load, Load::High) => Tone::Alarm,
                    _ => Tone::Plain,
                },
            },
            _ => entry(said),
        });
    }
    Some(out)
}

fn entry(said: Told) -> Item {
    Item::Told {
        text: said.text,
        note: said.note,
        action: said.event.map(Action::Open),
    }
}

/// An event as the chronicle tells it but for its noughts, with what caused it and, of a crisis, what weighed on them
/// then, as far as this person knows; `None` when it is not for them to read.
fn happened(world: &World, person: usize, event: usize) -> Option<Vec<Item>> {
    let campaign = world.campaign()?;
    let known = |event: usize| campaign.event(campaign.known(person, event)?);
    let event = known(event)?;
    let told = |text: &str, action| Item::Told {
        text: text.into(),
        note: String::new(),
        action,
    };
    let mut out = vec![
        Item::Heading(date(event.day)),
        told(&Campaign::reworded(event), None),
    ];
    if let Some(cause) = event.cause.and_then(known) {
        out.push(Item::Gap);
        out.push(Item::Heading(format!("Causa · {}", date(cause.day))));
        out.push(told(
            &Campaign::reworded(cause),
            Some(Action::Open(cause.id)),
        ));
    }
    if let Some(weighed) = campaign.weighed_lately(world, person, event.id) {
        out.push(Item::Gap);
        out.push(told(&weighed, None));
    }
    Some(out)
}
