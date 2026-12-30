//! Linaje: the descent tree of the followed life (or the largest founder line) and the island's
//! numbers. Everything comes from `strata_sim::reports`.
use strata_sim::demo_world::{World, TOWN_NAMES};
use strata_sim::reports;

use crate::sheet::{Action, Item, Sheet, Tone};

pub const ROWS: usize = 11;
pub const DEPTH: u32 = 12;
pub const TABS: [&str; 2] = ["Descendencia", "Estadísticas"];

/// The root of the tree: the followed life when `own`, else the largest founder line.
pub fn root(world: &World, followed: Option<usize>, own: bool) -> Option<usize> {
    followed
        .filter(|_| own)
        .or_else(|| reports::largest_lineage(world))
}

/// A tree line with its box-drawing characters swapped for ones every font has.
pub fn plain(line: &str) -> String {
    line.replace(['└', '├'], "+")
        .replace('─', "-")
        .replace('│', "|")
        .replace('†', "(f.) ")
}

pub fn sheet(world: &World, followed: Option<usize>, tab: usize, own: bool, page: usize) -> Sheet {
    let mut sheet = Sheet::new("Linaje y estadísticas");
    sheet.tabs = TABS.iter().map(|&t| t.into()).collect();
    sheet.tab = tab.min(1);
    if sheet.tab == 0 {
        let own = own && followed.is_some();
        let lines = root(world, followed, own)
            .map_or_else(Vec::new, |id| reports::descent_tree(world, id, DEPTH));
        sheet.subtitle = format!(
            "{} · {} personas",
            if own {
                "Descendencia de la vida seguida"
            } else {
                "Linaje fundador más numeroso"
            },
            lines.len()
        );
        if followed.is_some() {
            let label = if own {
                "Ver el linaje mayor"
            } else {
                "Ver vida seguida"
            };
            sheet.buttons.push((label.into(), Action::Scope));
        }
        if lines.is_empty() {
            sheet.line("Aún no hay descendencia registrada.", Tone::Muted);
        }
        let pages = lines.len().div_ceil(ROWS).max(1);
        let page = page.min(pages - 1);
        for line in lines.iter().skip(page * ROWS).take(ROWS) {
            sheet.line(plain(line), Tone::Plain);
        }
        sheet.page = page;
        sheet.pages = pages;
        return sheet;
    }
    let stats = reports::stats(world, 10);
    sheet.subtitle = "La isla en cifras".into();
    sheet
        .left
        .push(Item::Heading("Población por década".into()));
    sheet.left.push(Item::Bars(
        stats
            .history
            .iter()
            .map(|(year, n)| (year.to_string(), *n))
            .collect(),
    ));
    sheet.left.push(Item::Gap);
    sheet.left.push(Item::Line(
        format!("Persona viva de más edad: {} años", stats.oldest_living),
        Tone::Muted,
    ));
    sheet.right.push(Item::Heading("Habitantes vivos".into()));
    for (i, count) in stats.towns.iter().enumerate() {
        sheet.right.push(Item::Line(
            format!("{}: {count}", TOWN_NAMES[i]),
            Tone::Plain,
        ));
    }
    sheet.right.push(Item::Gap);
    sheet.right.push(Item::Heading("Causas de muerte".into()));
    for (i, cause) in reports::CAUSES.iter().enumerate() {
        // The rarest is said only when it has happened.
        if *cause == strata_sim::campaign::DeathCause::Suicide && stats.deaths_by_cause[i] == 0 {
            continue;
        }
        sheet.right.push(Item::Line(
            format!("{}: {}", cause.name(), stats.deaths_by_cause[i]),
            Tone::Plain,
        ));
    }
    sheet
}
