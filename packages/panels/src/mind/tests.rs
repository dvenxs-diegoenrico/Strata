use super::*;
use crate::life::Draft;
use crate::sheet::{Action, Sheet, Tone, CELLS};
use crate::{Command, Kind, View};
use std::sync::OnceLock;
use strata_sim::campaign::{
    Campaign, CampaignOptions, Difficulty, EventKind, Feeling, Load, MindView,
};

/// The island these pages were written on, before old rent debts came to an end (`landlords`), towns
/// kept their days (`remembrance`) and families had workshops (`bosses`): with any of them nobody
/// mourns above all else on the day it is read.
const ON: CampaignOptions = CampaignOptions {
    psyche: true,
    landlords: false,
    remembrance: false,
    bosses: false,
    customs: false,
    ..CampaignOptions::GAME
};
/// Letters that fit a line of the sheet at the side (`life.rs` wraps at them), and a word in the
/// narrowest part of it, beside a bar.
const LINE: usize = 44;
const WORD: usize = 18;

/// An island forty years old: lives with a past, and people who died. Of this seed, for on others
/// (7) nobody happens to be under strain that day, and the tab has to show someone who is.
fn island() -> &'static World {
    static ISLAND: OnceLock<World> = OnceLock::new();
    ISLAND.get_or_init(|| {
        let mut world = World::new_seeded_campaign(9, 1_100, Difficulty::Gentle, ON);
        for _ in 0..40 * 336 {
            world.advance_day();
        }
        world
    })
}

fn campaign() -> &'static Campaign {
    island().campaign().unwrap()
}

/// Someone whose page is as asked, by who they are and what it shows.
fn whose(fits: impl Fn(usize, &MindView) -> bool) -> (usize, MindView) {
    let pages = island().people().filter_map(|(id, _)| {
        let page = campaign().mind_view(island(), id)?;
        fits(id, &page).then_some((id, page))
    });
    pages.into_iter().next().expect("someone fits")
}

fn alive(id: usize) -> bool {
    island().alive(id)
}

/// The sheet of a followed life with «Mente» open, as the player gets to it.
fn open(id: usize) -> (World, View, Sheet) {
    let mut world = island().clone();
    world.follow(id).unwrap();
    let mut view = View::new(Kind::Life, 0);
    let sheet = view.sheet(&world);
    let tab = sheet.tabs.iter().position(|tab| tab == "Mente").unwrap();
    view.press(Action::Tab(tab), &sheet);
    let sheet = view.sheet(&world);
    (world, view, sheet)
}

fn gauges(items: &[Item]) -> Vec<(&str, u32, &str, Option<Action>)> {
    let gauge = |item| match item {
        &Item::Gauge {
            ref name,
            cells,
            ref note,
            action,
            ..
        } => Some((&**name, cells, &**note, action)),
        _ => None,
    };
    items.iter().filter_map(gauge).collect()
}

fn told<'a>(items: &'a [Item], text: &str) -> Vec<(&'a str, Option<Action>)> {
    let told = |item: &'a Item| match item {
        Item::Told {
            text: said,
            note,
            action,
        } if said.contains(text) => Some((&**note, *action)),
        _ => None,
    };
    items.iter().filter_map(told).collect()
}

fn says(sheet: &Sheet, text: &str) -> bool {
    sheet.words().iter().any(|word| word.contains(text))
}

fn headings(items: &[Item]) -> Vec<&str> {
    let heading = |item| match item {
        &Item::Heading(ref text) | &Item::Named { name: ref text, .. } => Some(&**text),
        _ => None,
    };
    items.iter().filter_map(heading).collect()
}

#[test]
fn the_mind_tab_exists_only_with_the_layer() {
    let without = CampaignOptions {
        psyche: false,
        ..CampaignOptions::GAME
    };
    let sheets = [without, ON].map(|options| {
        let mut world = World::new_seeded_campaign(9, 1_100, Difficulty::Gentle, options);
        world.advance_day();
        let id = world.villager(0, None).unwrap();
        assert!(View::new(Kind::Life, 0).sheet(&world).tabs.is_empty());
        world.follow(id).unwrap();
        // With the tab asked for by hand, too: without the layer there is no such page.
        let mut view = View::new(Kind::Life, 0);
        let first = view.sheet(&world);
        view.tab = TAB;
        (first, view.sheet(&world), items(&world, id))
    });
    let [(off, off_asked, none), (on, mind, some)] = sheets;
    assert!(off.tabs.is_empty() && none.is_none());
    assert_eq!(off, off_asked);
    assert_eq!(on.tabs, ["Vida", "Mente"]);
    assert_eq!((on.tab, mind.tab), (0, TAB));
    // The life itself is as without the layer.
    let life = Sheet {
        tabs: Vec::new(),
        ..on
    };
    assert_eq!(life, off);
    assert_eq!(Some(mind.left), some);
    assert!(mind.right.is_empty());
}

#[test]
fn the_mind_tab_reads_a_mourner() {
    let (id, page) = whose(|id, page| {
        let first = page.feelings.first();
        alive(id)
            && first.is_some_and(|line| line.feeling == Feeling::Grief && line.event.is_some())
    });
    let (world, mut view, sheet) = open(id);
    let grief = &page.feelings[0];
    let event = campaign().event(grief.event.unwrap()).unwrap();
    let dead = *event.actors.iter().find(|&&actor| actor != id).unwrap();
    let shown = gauges(&sheet.left);
    assert_eq!(shown.len(), page.feelings.len());
    let (name, cells, why, action) = shown[0];
    assert_eq!(name, "duelo");
    assert!(why.contains(&world.person(dead).name(dead)), "{why}");
    let level = u32::from(grief.level);
    assert_eq!(cells, (level * CELLS).div_ceil(255));
    assert!(shown.is_sorted_by(|a, b| a.1 >= b.1), "the strongest first");
    let heads = headings(&sheet.left);
    assert!(
        heads.starts_with(&["Ahora", "Carga", "Carácter"]),
        "{heads:?}"
    );
    assert!(says(&sheet, page.load.name()));
    let (weary, page) = whose(|id, page| alive(id) && page.coping.is_some());
    assert!(says(&open(weary).2, page.coping.unwrap().name()));
    assert_eq!(sheet.title, world.person(id).name(id));
    // The line opens what happened, and there is a way back to the page.
    assert_eq!(action, Some(Action::Open(event.id)));
    assert!(view.press(action.unwrap(), &sheet));
    let detail = view.sheet(&world);
    assert!(detail.words().join(" ").contains(&event.text), "{detail:?}");
    assert!(detail.buttons.iter().any(|(_, act)| *act == Action::Back));
    view.press(Action::Back, &detail);
    assert_eq!(view.sheet(&world), sheet);
    view.press(Action::Tab(0), &sheet);
    assert!(gauges(&view.sheet(&world).left).is_empty());
}

#[test]
fn a_calm_page_is_short_and_says_so() {
    let (id, page) = whose(|id, page| {
        alive(id) && page.feelings.is_empty() && page.load == Load::Low && page.memories.len() < 3
    });
    let (_, _, sheet) = open(id);
    assert_eq!(page.coping, None);
    assert!(gauges(&sheet.left).is_empty());
    let words = sheet.words().join("\n");
    assert!(
        words.contains("en calma") && words.contains("ligera"),
        "{words}"
    );
}

/// Whoever does not know who robbed them is not led to where it is written: not from the page, nor
/// from what else it opens.
#[test]
fn a_theft_they_did_not_see_opens_nothing() {
    let (id, page) =
        whose(|id, page| alive(id) && page.memories.iter().any(|memory| memory.event.is_none()));
    let (world, mut view, sheet) = open(id);
    let text = &page
        .memories
        .iter()
        .find(|m| m.event.is_none())
        .unwrap()
        .text;
    let lines = told(&sheet.left, text);
    assert!(!lines.is_empty());
    assert!(lines.iter().all(|(_, action)| action.is_none()));

    // A crisis can come of a theft: the page of the crisis does not name the thief either.
    let secret = |id: usize, event: usize| campaign().known(id, event).is_none();
    let broken = campaign().events().find_map(|event| {
        let hurt = *event.actors.first()?;
        let cause = event.cause.filter(|&cause| secret(hurt, cause))?;
        (event.kind == EventKind::Feeling).then_some((hurt, event.id, cause))
    });
    let (hurt, crisis, cause) = broken.expect("a theft breaks someone in forty years");
    let page = sheet_of(island(), hurt, Some(crisis));
    let theft = &campaign().event(cause).unwrap().text;
    let words = page.words().join(" ");
    assert!(words.contains(&campaign().event(crisis).unwrap().text));
    assert!(
        !words.contains(theft) && !words.contains("Causa"),
        "{words}"
    );
    // Nor by asking for it.
    view.open = Some(cause);
    if secret(id, cause) {
        assert_eq!(view.sheet(&world), sheet);
    }
    assert_eq!(
        sheet_of(island(), hurt, Some(cause)).left,
        items(island(), hurt).unwrap()
    );
}

/// The page of anyone, dead or alive, with an event open or not.
fn sheet_of(world: &World, id: usize, event: Option<usize>) -> Sheet {
    let life = crate::life::sheet(world, Some(id), &Draft::default());
    page(world, id, event, life)
}

/// Beside what caused a crisis, what weighed on them that year; and only for whoever broke.
#[test]
fn a_crisis_says_what_weighed_lately() {
    let mut said = 0;
    for (id, _) in island().people() {
        let Some((_, event)) = campaign().mind(id).unwrap().crisis else {
            continue;
        };
        let open = sheet_of(island(), id, Some(event));
        let weighed = campaign().weighed_lately(island(), id, event);
        assert_eq!(says(&open, " le pesaba: "), weighed.is_some());
        if let Some(line) = weighed {
            assert_eq!(told(&open.left, &line), [("", None)]);
            said += 1;
        }
        // What the crisis came from is something else, and opens without the line.
        let cause = campaign().event(event).unwrap().cause.unwrap();
        assert!(!says(&sheet_of(island(), id, Some(cause)), " le pesaba: "));
    }
    assert!(said > 0);
}

/// What the chronicle tells with a nought is said otherwise here, wherever it comes: what is open
/// and what caused it.
#[test]
fn no_nought_reaches_the_page_through_what_it_opens() {
    let raw = |event: usize| {
        let event = campaign().event(event).unwrap();
        (Campaign::reworded(event) != event.text).then_some(&*event.text)
    };
    let (mut opened, mut caused) = (0, 0);
    for event in campaign().events() {
        let (own, cause) = (raw(event.id), event.cause.and_then(raw));
        if own.or(cause).is_none() {
            continue;
        }
        let person = event.actors.first().copied().unwrap_or(0);
        let page = sheet_of(island(), person, Some(event.id));
        for text in own.into_iter().chain(cause) {
            assert!(!says(&page, text), "{:?}", page.words());
        }
        let told =
            |event: usize| says(&page, &Campaign::reworded(campaign().event(event).unwrap()));
        opened += u32::from(own.is_some() && told(event.id));
        caused += u32::from(cause.is_some() && event.cause.is_some_and(told));
    }
    assert!(opened > 0 && caused > 0, "{opened} {caused}");
}

#[test]
fn a_child_has_a_page_without_a_character_yet() {
    let age = |id: usize| island().person(id).age(island().month());
    let (id, _) = whose(|id, page| alive(id) && age(id) == 2 && !page.memories.is_empty());
    let (_, _, sheet) = open(id);
    assert!(says(&sheet, "Carácter aún por formarse"));
    let heads = headings(&sheet.left);
    let has = |name: &str| heads.iter().any(|head| head.starts_with(name));
    assert!(has("Le marcó sin que lo recuerde"), "{heads:?}");
    assert!(!has("Ha cambiado") && !has("Se debate entre"), "{heads:?}");
}

#[test]
fn the_dead_keep_their_page_beside_the_farewell() {
    let (id, page) = whose(|id, page| !alive(id) && page.memories.len() > 3);
    let farewell = crate::life::sheet(island(), Some(id), &Draft::default());
    assert!(farewell.subtitle.starts_with("Despedida"));
    assert_eq!(farewell.tabs, ["Vida", "Mente"]);
    let sheet = sheet_of(island(), id, None);
    assert_eq!(
        (&sheet.title, &sheet.subtitle),
        (&farewell.title, &farewell.subtitle)
    );
    assert_eq!(gauges(&sheet.left).len(), page.feelings.len());
    let heirs = |sheet: &Sheet| {
        let row = |item: &&Item| {
            matches!(
                item,
                Item::Row {
                    action: Action::Run(Command::Follow(_)),
                    ..
                }
            )
        };
        sheet.left.iter().filter(row).count()
    };
    assert_eq!(heirs(&sheet), 0);
}

#[test]
fn twelve_long_memories_are_all_there() {
    let full = |id: usize| campaign().mind(id).unwrap().memories.len() == 12;
    let (id, page) = whose(|id, page| {
        full(id) && alive(id) && page.memories.iter().any(|memory| memory.formative)
    });
    let (_, _, sheet) = open(id);
    for memory in &page.memories {
        let lines = told(&sheet.left, &memory.text);
        let year = format!("año {}", memory.year);
        assert!(
            lines.iter().any(|(note, _)| note.starts_with(&year)),
            "{memory:?}"
        );
    }
    let early = page.memories.iter().filter(|memory| memory.early).count();
    let count = format!("Recuerda · {}", page.memories.len() - early);
    assert!(headings(&sheet.left).contains(&&*count), "{count}");
    let stay = page
        .memories
        .iter()
        .filter(|memory| memory.formative && !memory.early);
    let shown = told(&sheet.left, "")
        .iter()
        .filter(|(note, _)| note.contains("no se borra"))
        .count();
    assert_eq!(shown, stay.count());
}

/// Long texts wrap where they are drawn; what cannot be broken fits, and so does what is not.
#[test]
fn every_line_fits_the_sheet() {
    let long = |text: &str, most: usize| {
        text.split_whitespace()
            .any(|word| word.chars().count() > most)
    };
    for (id, _) in island().people() {
        for item in items(island(), id).unwrap() {
            match item {
                Item::Heading(text) | Item::Line(text, _) => {
                    assert!(text.chars().count() <= LINE, "{text}");
                }
                Item::Gauge {
                    name, cells, note, ..
                } => {
                    assert!(name.chars().count() <= 10 && (1..=CELLS).contains(&cells));
                    assert!(!long(&note, WORD), "{note}");
                }
                Item::Named { name, text, .. } => {
                    assert!(name.chars().count() <= 8 && !long(&text, WORD), "{text}");
                }
                Item::Told { text, note, .. } => {
                    assert!(!text.is_empty() && !long(&text, LINE - 4) && !long(&note, LINE - 4));
                }
                Item::Gap => {}
                item => panic!("{item:?}"),
            }
        }
    }
}

#[test]
fn good_and_bad_have_the_colours_of_every_panel() {
    let (id, page) = whose(|id, page| {
        let mut lifts = page.feelings.iter().map(|line| line.feeling.lifts());
        alive(id)
            && lifts.any(|good| good)
            && page.feelings.iter().any(|line| !line.feeling.lifts())
    });
    let tones = items(island(), id)
        .unwrap()
        .into_iter()
        .filter_map(|item| match item {
            Item::Gauge { tone, .. } => Some(tone),
            _ => None,
        });
    let wanted = page.feelings.iter().map(|line| match line.feeling.lifts() {
        true => Tone::Good,
        false => Tone::Accent,
    });
    assert!(tones.eq(wanted));
}
