//! Quién lleva qué: the hands of a town by area and who is at the head of each. A page of the
//! Gobierno panel, with the `hands` and `posts` rules. Hands are told in people and their price before
//! anything is ordered; of a person there is only what a ruler would hear, never a number.
use strata_sim::calendar::DAYS_PER_MONTH;
use strata_sim::campaign::{Area, Campaign, Post};
use strata_sim::demo_world::{World, TOWN_NAMES};

use crate::command::Command;
use crate::sheet::{Action, Item, Sheet, Tone};
use crate::text::wrap;

#[cfg(test)]
mod tests;

/// Each press of + or − moves this share of the town, in permille.
const STEP: u32 = 20;
/// Days before what someone makes of a post can be told from the weather.
const SEASON: u32 = 3 * DAYS_PER_MONTH;
/// Letters that fit a line of the left and the right column.
const LEFT: usize = 46;
const RIGHT: usize = 34;

/// What the reader has open or half decided on this page.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    /// The shares to order, when they are not the ones in force.
    pub shares: Option<[u32; 5]>,
    /// The post whose candidates are shown.
    pub post: Option<Post>,
}

pub fn area_name(area: Area) -> &'static str {
    title(Post::ALL[area as usize])
}

fn title(post: Post) -> &'static str {
    match post {
        Post::Fields => "Campos",
        Post::Sea => "Mar",
        Post::Woods => "Bosque",
        Post::Works => "Obras",
        Post::Watch => "Guardia",
        Post::Treasury => "Tesorería",
    }
}

/// Whether the page exists for this town: the rules are on and someone rules.
pub fn offered(world: &World, town: usize) -> bool {
    world
        .campaign()
        .is_some_and(|campaign| campaign.hands_enabled() && campaign.seat(town).is_some())
}

/// Shares as people of the town: the fields take what rounding leaves.
fn people(total: u32, shares: [u32; 5]) -> [u32; 5] {
    let mut out = shares.map(|share| total * share / 1_000);
    out[0] = total - out[1..].iter().sum::<u32>();
    out
}

/// The page, or `None` where there is none and the government shows instead.
pub fn sheet(world: &World, town: usize, draft: &Draft) -> Option<Sheet> {
    let town = town.min(world.town_count() - 1);
    if !offered(world, town) {
        return None;
    }
    let campaign = world.campaign()?;
    let orders = campaign.hand_orders(town);
    let shares = draft
        .shares
        .filter(|&shares| world.can_set_hands(town, shares).is_ok())
        .unwrap_or(orders.targets);
    let mut sheet = Sheet::new("Quién lleva qué");
    sheet.tabs = TOWN_NAMES
        .iter()
        .take(world.town_count())
        .map(|&name| name.into())
        .collect();
    sheet.tab = town;
    let ruler = campaign.seat(town)?.ruler;
    sheet.subtitle = format!(
        "Gobierna {} · tesoro: {} monedas",
        world.person(ruler).name(ruler),
        campaign.treasury(town)
    );
    match draft.post.filter(|_| campaign.posts_enabled()) {
        Some(post) => candidates(world, campaign, town, post, &mut sheet),
        None => {
            table(world, campaign, town, &mut sheet.left);
            moves(world, town, shares, &mut sheet.right);
            price(world, campaign, town, shares, &mut sheet.right);
            if shares != orders.targets {
                let order = Command::Hands(town, shares);
                sheet.buttons.push(("Ordenar".into(), Action::Run(order)));
            }
        }
    }
    let label = if orders.forced {
        "Volver a pagar"
    } else {
        "Trabajo forzado"
    };
    if world.can_force_labour(town, !orders.forced).is_ok() {
        let force = Command::Force(town, !orders.forced);
        sheet.buttons.push((label.into(), Action::Run(force)));
    }
    sheet.buttons.push(("Volver".into(), Action::Rule));
    Some(sheet)
}

/// Each area: its hands now, who is at its head, what comes of it and what is said of them.
fn table(world: &World, campaign: &Campaign, town: usize, out: &mut Vec<Item>) {
    let total = campaign.hand_count(world, town);
    let now = people(total, campaign.shares(town));
    for post in Post::ALL {
        let area = Area::ALL.get(post as usize).copied();
        if let Some(area) = area {
            out.push(Item::Meter {
                name: area_name(area).into(),
                value: now[area as usize],
                max: total,
            });
        }
        if !campaign.posts_enabled() {
            continue;
        }
        let holder = campaign.holder(town, post);
        let text = match holder {
            Some(holder) => {
                let name = world.person(holder.person).name(holder.person);
                let tie = campaign
                    .tie_to_ruler(world, town, holder.person)
                    .map_or(String::new(), |tie| format!(", {tie}"));
                let result = if campaign.day() < holder.since + SEASON {
                    "aún no se nota".into()
                } else {
                    result(campaign, town, post)
                };
                format!("{name}{tie} · {result}")
            }
            None => format!("sin nombrar · {}", result(campaign, town, post)),
        };
        out.push(Item::Row {
            lead: if area.is_some() {
                "Al frente".into()
            } else {
                title(post).into()
            },
            text,
            action: Action::Pick(Some(post)),
            selected: false,
        });
        if let Some(holder) = holder {
            // Of their honesty, on the page of the post: here there is one line for each.
            let said = campaign.said_of(holder.person, post);
            let skill = said.split(" y que ").next().unwrap_or(&said);
            out.push(Item::Line(format!("{skill}."), Tone::Muted));
        }
    }
}

/// What an area gives against what it always gave.
fn result(campaign: &Campaign, town: usize, post: Post) -> String {
    let permille = match Area::ALL.get(post as usize) {
        Some(&area) => campaign.area_yield(town, area),
        None => campaign.post_permille(town, post),
    };
    let percent = (permille as i64 - 1_000) / 10;
    match percent {
        0 => "como siempre".into(),
        _ => format!("{percent:+} %").replace('-', "−"),
    }
}

/// A row for each move from the fields to an area or back that could be ordered.
fn moves(world: &World, town: usize, shares: [u32; 5], out: &mut Vec<Item>) {
    out.push(Item::Heading("Mover brazos".into()));
    for area in &Area::ALL[1..] {
        for (sign, from, to) in [('+', 0, *area as usize), ('−', *area as usize, 0)] {
            let mut next = shares;
            let moved = next[from].min(STEP);
            next[from] -= moved;
            next[to] += moved;
            if moved == 0 || world.can_set_hands(town, next).is_err() {
                continue;
            }
            let text = if sign == '+' { "del campo" } else { "al campo" };
            out.push(Item::Row {
                lead: format!("{sign} {}", area_name(*area)),
                text: text.into(),
                action: Action::Hands(next),
                selected: false,
            });
        }
    }
}

/// What the shares on the table would look like, take and cost.
fn price(world: &World, campaign: &Campaign, town: usize, shares: [u32; 5], out: &mut Vec<Item>) {
    let orders = campaign.hand_orders(town);
    let mut say = |text: String, tone: Tone| {
        for line in wrap(&text, RIGHT) {
            out.push(Item::Line(line, tone));
        }
    };
    let then = people(campaign.hand_count(world, town), shares);
    let parts: Vec<String> = Area::ALL
        .iter()
        .filter(|&&area| then[area as usize] > 0)
        .map(|&area| format!("{} {}", area_name(area).to_lowercase(), then[area as usize]))
        .collect();
    say(format!("Quedaría: {}.", parts.join(", ")), Tone::Plain);
    match campaign.hand_months(town, shares) {
        0 => {}
        1 => say("Tardará un mes.".into(), Tone::Plain),
        months => say(format!("Tardará {months} meses."), Tone::Plain),
    }
    let (extra, coins) = campaign.hire(world, town, shares);
    if extra > 0 && orders.forced {
        say(
            format!("{extra} personas trabajarán sin paga, y no lo olvidarán."),
            Tone::Alarm,
        );
    } else if extra > 0 {
        let short = coins > campaign.treasury(town);
        let tone = if short { Tone::Alarm } else { Tone::Accent };
        say(
            format!("Contratar a {extra} personas: {coins} monedas al mes."),
            tone,
        );
    }
    let rest = campaign.field_rest(town);
    let soil = match rest {
        1_000 => "La tierra está descansada.".to_owned(),
        _ => format!("La tierra da el {} % de lo que daba.", rest / 10),
    };
    say(soil, if rest < 850 { Tone::Alarm } else { Tone::Muted });
}

/// Who could be at the head of a post, as a ruler hears of them, and who is now.
fn candidates(world: &World, campaign: &Campaign, town: usize, post: Post, sheet: &mut Sheet) {
    let out = &mut sheet.left;
    out.push(Item::Heading(format!("Al frente de {}", post.name())));
    let mut list = campaign.candidates(world, town, post);
    list.retain(|one| world.can_name_to_post(town, post, one.person).is_ok());
    if list.is_empty() {
        let text = if post == Post::Sea && campaign.default_shares(town)[post as usize] == 0 {
            "Este pueblo no tiene mar donde pescar."
        } else {
            "No hay a quién nombrar."
        };
        out.push(Item::Line(text.into(), Tone::Muted));
    }
    for one in list {
        let tie = one.tie.map_or(String::new(), |tie| format!(" · {tie}"));
        out.push(Item::Row {
            lead: world.person(one.person).name(one.person),
            text: format!("{}{tie}", one.trade),
            action: Action::Run(Command::Name(town, post, one.person)),
            selected: false,
        });
        for line in wrap(&one.said, LEFT) {
            out.push(Item::Line(line, Tone::Muted));
        }
    }
    let out = &mut sheet.right;
    out.push(Item::Heading("Ahora".into()));
    match campaign.holder(town, post) {
        Some(holder) => {
            // By first name: a lineage number is a number, and this page has none.
            let name = world.person(holder.person).name(holder.person);
            let first = name.split(' ').next().unwrap_or(&name).to_owned();
            let tie = campaign
                .tie_to_ruler(world, town, holder.person)
                .map_or(String::new(), |tie| format!(", {tie} de quien gobierna"));
            for line in wrap(&format!("{first}{tie}."), RIGHT) {
                out.push(Item::Line(line, Tone::Plain));
            }
            for line in wrap(&campaign.said_of(holder.person, post), RIGHT) {
                out.push(Item::Line(line, Tone::Muted));
            }
            let dismiss = Action::Run(Command::Dismiss(town, post));
            if world.can_dismiss(town, post).is_ok() {
                sheet.buttons.push(("Retirar el cargo".into(), dismiss));
            }
        }
        None => out.push(Item::Line("Nadie.".into(), Tone::Muted)),
    }
    sheet
        .buttons
        .push(("Ver los brazos".into(), Action::Pick(None)));
}
