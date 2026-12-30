//! Del campo a la mesa: how a town turns its grain into bread and beer, who does it and what it lacks
//! to do it better. A page of the Gobierno panel, with the `goods` rules, once there is something to
//! show: while every family makes its own there is nobody to name.
use strata_sim::campaign::{
    Campaign, GoodsStep, Missing, Order, Owner, Style, Workshop, WorkshopKind,
};
use strata_sim::demo_world::{World, TOWN_NAMES};

use crate::command::Command;
use crate::holding::Deed;
use crate::sheet::{Action, Item, Sheet, Tone};
use crate::text::wrap;

#[cfg(test)]
mod tests;

/// Letters that fit a line of the left and the right column.
const LEFT: usize = 46;
const RIGHT: usize = 34;
/// Neighbours named before the rest are counted.
const NAMED: usize = 3;

/// Whether the page exists for this town.
pub fn offered(world: &World, town: usize) -> bool {
    world.campaign().is_some_and(|campaign| {
        campaign.goods_enabled() && campaign.goods_step(town) > GoodsStep::Home
    })
}

/// The page, or `None` while every family of the town makes what it eats.
pub fn sheet(world: &World, town: usize) -> Option<Sheet> {
    let town = town.min(world.town_count() - 1);
    if !offered(world, town) {
        return None;
    }
    let campaign = world.campaign()?;
    let mut sheet = Sheet::new("Del campo a la mesa");
    sheet.tabs = TOWN_NAMES
        .iter()
        .take(world.town_count())
        .map(|&name| name.into())
        .collect();
    sheet.tab = town;
    sheet.subtitle = format!(
        "Grano para {} días · tesoro: {}",
        campaign.grain_days(world, town),
        coins(campaign.treasury(town))
    );
    for kind in WorkshopKind::ALL {
        link(world, campaign, town, kind, &mut sheet.left);
    }
    street(world, campaign, town, &mut sheet.left);
    table(campaign, town, &mut sheet.right);
    next(world, campaign, town, &mut sheet.right);
    orders(world, campaign, town, &mut sheet.right);
    firsts(campaign, town, &mut sheet.right);
    sheet.buttons.push(("Volver".into(), Action::Goods));
    Some(sheet)
}

fn say(out: &mut Vec<Item>, text: &str, width: usize, tone: Tone) {
    for line in wrap(text, width) {
        out.push(Item::Line(line, tone));
    }
}

fn coins(amount: u64) -> String {
    let s = if amount == 1 { "" } else { "s" };
    format!("{amount} moneda{s}")
}

pub(crate) fn title(kind: WorkshopKind) -> &'static str {
    match kind {
        WorkshopKind::Mill => "Molino",
        WorkshopKind::Bakery => "Horno",
        WorkshopKind::Brewery => "Cervecería",
    }
}

fn names(world: &World, people: &[usize]) -> String {
    let named: Vec<String> = people
        .iter()
        .take(NAMED)
        .map(|&id| world.person(id).name(id))
        .collect();
    let rest = people.len().saturating_sub(NAMED);
    if rest > 0 {
        return format!("{} y {rest} más", named.join(", "));
    }
    match named.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, others)) => format!("{} y {last}", others.join(", ")),
        None => String::new(),
    }
}

/// One workshop of the chain: who works there, whom it serves, what it leaves and what stops it.
fn link(world: &World, campaign: &Campaign, town: usize, kind: WorkshopKind, out: &mut Vec<Item>) {
    let shops = campaign.workshops(town);
    let Some(shop) = shops.iter().find(|shop| shop.kind == kind) else {
        if campaign.building_shop(town, kind) {
            out.push(Item::Heading(title(kind).into()));
            say(out, "Se está levantando.", LEFT, Tone::Muted);
        }
        return;
    };
    out.push(Item::Heading(title(kind).into()));
    if !shop.workers.is_empty() {
        let days = match shop.days {
            1 => "un día por semana".to_owned(),
            7 => "todos los días".to_owned(),
            days => format!("{days} días por semana"),
        };
        let text = format!("{} · {days}", names(world, &shop.workers));
        say(out, &text, LEFT, Tone::Accent);
    }
    let served = match kind {
        WorkshopKind::Brewery => format!(
            "Quedan {} jarras · {} la semana",
            campaign.beer(town),
            coins(campaign.beer_price(town))
        ),
        _ => format!("Sirve a {} · {} al mes", shop.served, coins(shop.price)),
    };
    let left = match shop.balance {
        0 => String::new(),
        left if left > 0 => format!(" · sobran {left}"),
        short => format!(" · faltan {}", -short),
    };
    say(out, &format!("{served}{left}."), LEFT, Tone::Muted);
    if let Some(id) = shop.holding {
        let whose = match campaign.holdings()[id].parts[0].owner {
            Owner::Person(owner) => world.person(owner).name(owner),
            _ => "El pueblo, que lo vende".into(),
        };
        out.push(Item::Row {
            lead: "Dueño".into(),
            text: whose,
            action: Action::Deed(Deed::One(id)),
            selected: false,
        });
    }
    for line in run_by(world, campaign, shop) {
        say(out, &line, LEFT, Tone::Muted);
    }
    if let Some(why) = stopped(campaign, town, shop) {
        say(out, why, LEFT, Tone::Alarm);
    }
}

/// Who runs a workshop, how it shows and who learns there (option `bosses`).
pub(crate) fn run_by(world: &World, campaign: &Campaign, shop: &Workshop) -> Vec<String> {
    let mut lines = Vec::new();
    if !campaign.bosses_enabled() {
        return lines;
    }
    let name = |id: usize| world.person(id).name(id);
    if let Some(boss) = shop.boss {
        let how = match campaign.work_manner(boss) {
            Style::Hard => "paga poco y pide mucho",
            Style::Even => "paga y cobra lo de costumbre",
            Style::Kind => "paga bien y pide poco",
        };
        lines.push(format!("Lo lleva {}: {how}.", name(boss)));
    }
    if let Some(id) = shop.apprentice {
        lines.push(format!("Aprende el oficio {}.", name(id)));
    }
    lines
}

/// What holds a workshop back today.
fn stopped(campaign: &Campaign, town: usize, shop: &Workshop) -> Option<&'static str> {
    if shop.closed_until > campaign.day() {
        return Some("Cerrado hasta reparar lo que quemó el fuego.");
    }
    if shop.kind == WorkshopKind::Brewery && campaign.brewing_banned(town) {
        return Some("Está prohibido hacer cerveza.");
    }
    if shop.workers.is_empty() {
        return Some(match shop.kind {
            WorkshopKind::Mill => "Parado: sin molinero.",
            WorkshopKind::Bakery => "Parado: sin panadero.",
            WorkshopKind::Brewery => "Parada: sin quien haga la cerveza.",
        });
    }
    (shop.bad_months > 0).then_some("No gana para sus jornales: puede cerrar.")
}

/// The neighbours who bake for the street.
fn street(world: &World, campaign: &Campaign, town: usize, out: &mut Vec<Item>) {
    let hands = campaign.good_hands(town);
    if !hands.is_empty() {
        out.push(Item::Heading("Hornean para los vecinos".into()));
        say(out, &names(world, hands), LEFT, Tone::Accent);
        let price = campaign.hand_price(town);
        let text = format!("Piden {} al mes por persona.", coins(price));
        say(out, &text, LEFT, Tone::Muted);
    }
}

/// Who had the town's first oven, and who first baked for others.
fn firsts(campaign: &Campaign, town: usize, out: &mut Vec<Item>) {
    let firsts = campaign.goods_firsts(town).into_iter().flatten();
    let firsts: Vec<_> = firsts
        .filter_map(|id| campaign.events().nth(id))
        .map(|event| &event.text)
        .collect();
    if !firsts.is_empty() {
        out.push(Item::Heading("Los primeros".into()));
        for text in firsts {
            say(out, text, RIGHT, Tone::Muted);
        }
    }
}

/// How each home gets what it eats.
fn table(campaign: &Campaign, town: usize, out: &mut Vec<Item>) {
    let ways = campaign.bread_ways(town);
    let all = [
        ("Grano hervido", ways.boiled),
        ("Horno propio", ways.own_oven),
        ("Horno prestado", ways.lent_oven),
        ("Pan de un vecino", ways.neighbour),
        ("Horno del pueblo", ways.town_oven),
    ];
    let max = all.iter().map(|one| one.1).sum();
    out.push(Item::Heading("En la mesa de cada casa".into()));
    for (name, value) in all {
        out.push(Item::Meter {
            name: name.into(),
            value,
            max,
        });
    }
    let flour = campaign.making_price(town, Order::Flour);
    if flour > 0 {
        let text = format!("Moler: {} al mes por persona.", coins(flour));
        say(out, &text, RIGHT, Tone::Muted);
    }
}

/// What a town still lacks to have a workshop.
fn lack(what: Missing) -> &'static str {
    match what {
        Missing::Knowledge => "saber hacerlo",
        Missing::Banned => "que se permita",
        Missing::Room => "terminar el que se levanta",
        Missing::Time => "un año desde que cerró",
        Missing::Oven => "un horno del pueblo",
        Missing::Hands => "brazos libres",
        Missing::Customers => "gente que pueda pagarlo",
        Missing::Grain => "más grano guardado",
        Missing::Builder => "quien sepa levantarlo",
        Missing::Baker => "quien sepa hornear",
        Missing::Coin => "monedas",
    }
}

/// The next step and what is missing for it.
fn next(world: &World, campaign: &Campaign, town: usize, out: &mut Vec<Item>) {
    let mut lines = Vec::new();
    let needs = campaign.goods_needs(town);
    if !needs.is_empty() {
        let needs: Vec<String> = needs.iter().map(|need| need.to_lowercase()).collect();
        lines.push(format!(
            "Para tener talleres falta saber: {}.",
            needs.join(", ")
        ));
    } else if campaign.goods_step(town) < GoodsStep::Workshops {
        lines.push("El pueblo se prepara para tener talleres.".into());
    } else {
        for kind in WorkshopKind::ALL {
            if let Some(what) = campaign.shop_missing(world, town, kind) {
                if what != Missing::Room {
                    lines.push(format!("{}: falta {}.", title(kind), lack(what)));
                }
            }
        }
    }
    if lines.is_empty() {
        return;
    }
    out.push(Item::Heading("Lo que viene".into()));
    for line in lines {
        say(out, &line, RIGHT, Tone::Plain);
    }
}

/// What whoever rules can order now, with its price.
fn orders(world: &World, campaign: &Campaign, town: usize, out: &mut Vec<Item>) {
    let mut rows = Vec::new();
    for kind in WorkshopKind::ALL {
        let name = kind.name();
        if world.can_order_workshop(town, kind, true).is_ok() {
            if let Ok(cost) = campaign.can_open(world, town, kind) {
                let text = format!("{name} · {}", coins(cost));
                rows.push(("Levantar", text, Command::Workshop(town, kind, true)));
            }
        }
        if world.can_order_workshop(town, kind, false).is_ok() {
            let close = Command::Workshop(town, kind, false);
            rows.push(("Cerrar", name.to_owned(), close));
        }
    }
    let banned = campaign.brewing_banned(town);
    if world.can_ban_brewing(town, !banned).is_ok() {
        let lead = if banned { "Permitir" } else { "Prohibir" };
        let ban = Command::BanBrewing(town, !banned);
        rows.push((lead, "hacer cerveza".into(), ban));
    }
    if rows.is_empty() {
        return;
    }
    out.push(Item::Heading("Ordenar".into()));
    for (lead, text, command) in rows {
        out.push(Item::Row {
            lead: lead.into(),
            text,
            action: Action::Run(command),
            selected: false,
        });
    }
}
