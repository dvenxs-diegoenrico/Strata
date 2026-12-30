//! Propiedad: whose a field or a house is, who works it or lives in it, what it leaves and its story;
//! and all that the followed household has. Only what is theirs, or they may buy, takes orders.
use strata_sim::campaign::{Campaign, Holding, HoldingKind, Mercy, Owner, Roof};
use strata_sim::demo_world::{World, TOWN_NAMES};

use crate::command::Command;
use crate::sheet::{Action, Item, Sheet, Tone};
use crate::text::{date, wrap};

#[cfg(test)]
mod tests;

/// Letters that fit a line of a column.
const WIDTH: usize = 44;
/// People named before the rest are counted.
const NAMED: usize = 3;
/// How much more or less is asked at a time: a field's part and a house's rent, in permille.
const STEPS: [u16; 2] = [50, 100];
const OF_THE_LAYER: &str = "En esta isla la tierra y las casas no tienen dueño.";

/// What the property panel shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Deed {
    /// All that the followed household has.
    #[default]
    Estate,
    /// The plots of a piece of ground.
    Ground(usize),
    One(usize),
    /// Who would buy one.
    Sell(usize),
}

/// The panel as it reads now.
pub fn page(world: &World, followed: Option<usize>, deed: Deed) -> Sheet {
    let found = match deed {
        Deed::Estate => followed.and_then(|id| estate(world, id)),
        Deed::Ground(tile) => tile_sheet(world, tile),
        Deed::One(holding) => sheet(world, holding),
        Deed::Sell(holding) => buyers(world, holding),
    };
    found.unwrap_or_else(|| {
        let mut sheet = Sheet::new("Propiedad");
        let on = world.campaign().is_some_and(Campaign::holdings_enabled);
        let text = if on {
            "Sigue a alguien para ver lo que tiene su casa, o pulsa un campo o una casa."
        } else {
            OF_THE_LAYER
        };
        say(&mut sheet.left, text, Tone::Muted);
        sheet
    })
}

fn say(out: &mut Vec<Item>, text: &str, tone: Tone) {
    out.extend(wrap(text, WIDTH).into_iter().map(|l| Item::Line(l, tone)));
}

fn told(out: &mut Vec<Item>, heading: &str, text: &str, tone: Tone) {
    out.push(Item::Heading(heading.into()));
    say(out, text, tone);
}

fn coins(amount: u64) -> String {
    let s = if amount == 1 { "" } else { "s" };
    format!("{amount} moneda{s}")
}

fn name(world: &World, id: usize) -> String {
    world.person(id).name(id)
}

fn names(world: &World, people: &[usize]) -> String {
    let named: Vec<String> = people
        .iter()
        .take(NAMED)
        .map(|&id| name(world, id))
        .collect();
    let rest = people.len().saturating_sub(NAMED);
    match named.split_last() {
        _ if rest > 0 => format!("{} y {rest} más", named.join(", ")),
        Some((last, [])) => last.clone(),
        Some((last, others)) => format!("{} y {last}", others.join(", ")),
        None => String::new(),
    }
}

fn what(thing: &Holding) -> &'static str {
    match thing.kind {
        HoldingKind::Field => "Campo",
        HoldingKind::House => "Casa",
        HoldingKind::Workshop(kind) => crate::goods::title(kind),
    }
}

/// Whose it is, with the part of each when they are several.
fn owners(world: &World, thing: &Holding) -> String {
    match thing.parts[0].owner {
        Owner::Common => "De todos".into(),
        Owner::Town(town) => format!("Del pueblo de {}", TOWN_NAMES[town]),
        Owner::Person(first) if thing.parts.len() == 1 => format!("De {}", name(world, first)),
        Owner::Person(_) => {
            let each = thing.parts.iter().map(|part| {
                let who = match part.owner {
                    Owner::Person(id) => name(world, id),
                    Owner::Town(town) => TOWN_NAMES[town].into(),
                    Owner::Common => "todos".into(),
                };
                format!("{who} ({} %)", (part.permille + 5) / 10)
            });
            format!("De {}", each.collect::<Vec<_>>().join(", "))
        }
    }
}

fn state(thing: &Holding) -> (&'static str, Tone) {
    let words = match thing.kind {
        HoldingKind::Field => ["Descansada", "Algo cansada", "Cansada", "Agotada"],
        HoldingKind::House => ["Bien cuidada", "Con goteras", "Pide arreglos", "Se cae"],
        HoldingKind::Workshop(_) => ["En marcha"; 4],
    };
    let step = match thing.condition {
        850.. => 0,
        700..=849 => 1,
        550..=699 => 2,
        _ => 3,
    };
    (
        words[step],
        [Tone::Good, Tone::Plain, Tone::Accent, Tone::Alarm][step],
    )
}

fn years(day: u32) -> String {
    match day / 336 {
        0 => "menos de un año".into(),
        1 => "un año".into(),
        n => format!("{n} años"),
    }
}

/// Who works a field or lives in a house.
fn who(world: &World, campaign: &Campaign, id: usize, out: &mut Vec<Item>) {
    let thing = &campaign.holdings()[id];
    if thing.kind == HoldingKind::Field {
        let hands = campaign.workers_of(id);
        if hands.is_empty() {
            return told(out, "La trabajan", "Nadie: descansa.", Tone::Muted);
        }
        told(out, "La trabajan", &names(world, &hands), Tone::Accent);
        let first = hands
            .iter()
            .filter_map(|&hand| campaign.working_since(hand));
        if let Some(since) = first.min() {
            let long = years(campaign.day().saturating_sub(since));
            say(out, &format!("Llevan aquí {long}."), Tone::Muted);
        }
        return;
    }
    if let HoldingKind::Workshop(kind) = thing.kind {
        let mut shops = campaign.workshops(thing.town).iter();
        if let Some(shop) = shops.find(|shop| shop.kind == kind) {
            let (text, tone) = match shop.workers.is_empty() {
                true => ("Nadie: está parado.".into(), Tone::Muted),
                false => (names(world, &shop.workers), Tone::Accent),
            };
            told(out, "Trabajan en él", &text, tone);
            for line in crate::goods::run_by(world, campaign, shop) {
                say(out, &line, Tone::Muted);
            }
        }
        return;
    }
    let homes = campaign.households_in(id);
    if homes.is_empty() {
        return told(out, "Viven en ella", "Nadie: está vacía.", Tone::Muted);
    }
    out.push(Item::Heading("Viven en ella".into()));
    for home in homes {
        let Some(head) = campaign.head_of(world, home) else {
            continue;
        };
        let how = match campaign.roof(home) {
            Roof::Own(_) => "es suya".into(),
            Roof::Rented(_)
                if thing.rent > 0 && !matches!(thing.parts[0].owner, Owner::Town(_)) =>
            {
                format!("de alquiler, {} al mes", coins(thing.rent))
            }
            Roof::Rented(_) => "alquilada, sin pagar nada al pueblo".into(),
            _ => "de prestado".into(),
        };
        say(
            out,
            &format!("La casa de {}: {how}.", name(world, head)),
            Tone::Accent,
        );
    }
    for owing in campaign.owing(id) {
        let Some(head) = campaign.head_of(world, owing.household) else {
            continue;
        };
        let months = match owing.months {
            1 => "un mes".into(),
            n => format!("{n} meses"),
        };
        let text = format!(
            "{} debe {}, {months}.",
            name(world, head),
            coins(owing.coins)
        );
        say(out, &text, Tone::Alarm);
    }
}

/// What it leaves its owners.
fn leaves(thing: &Holding, out: &mut Vec<Item>) {
    let title = match (thing.parts[0].owner, thing.kind) {
        (Owner::Common, _) => {
            let text = "Nada: es de todos y aquí nadie paga.";
            return told(out, "Deja a su dueño", text, Tone::Muted);
        }
        (Owner::Town(_), HoldingKind::House) => {
            let text = "Nada: el pueblo no cobra por ella.";
            return told(out, "Deja al pueblo", text, Tone::Muted);
        }
        (Owner::Town(_), HoldingKind::Field | HoldingKind::Workshop(_)) => "Deja al pueblo",
        (Owner::Person(_), _) => "Deja a su dueño",
    };
    let month = coins(thing.paid() / 12);
    told(out, title, &format!("{month} al mes"), Tone::Accent);
    if thing.kind == HoldingKind::Field {
        let part = thing.rent_permille / 10;
        let text = format!("De quien la trabaja y no es de casa, el {part} % de lo que gana. Lo que trabajan los suyos se queda en casa.");
        say(out, &text, Tone::Muted);
    }
}

fn worth(campaign: &Campaign, id: usize, out: &mut Vec<Item>) {
    let thing = &campaign.holdings()[id];
    if thing.parts[0].owner == Owner::Common {
        return;
    }
    let price = coins(campaign.price(id));
    told(out, "Vale", &format!("Unas {price}"), Tone::Accent);
    if let Some(ask) = campaign.asked(id) {
        say(out, &format!("Está en venta: piden {ask}."), Tone::Good);
    }
}

/// One thing: whose it is, who uses it, what it leaves, how it is kept, its price and its story.
pub fn sheet(world: &World, id: usize) -> Option<Sheet> {
    let campaign = world.campaign().filter(|c| c.holdings_enabled())?;
    let thing = campaign.holdings().get(id)?;
    let mut sheet = Sheet::new(format!("{} · {}", what(thing), TOWN_NAMES[thing.town]));
    sheet.subtitle = owners(world, thing);
    let left = &mut sheet.left;
    if thing.gone {
        let text = match thing.kind {
            HoldingKind::Workshop(_) => "Cerró: ya no trabaja nadie aquí.",
            _ => "Se vino abajo: ya no queda nada de ella.",
        };
        say(left, text, Tone::Muted);
    } else {
        who(world, campaign, id, left);
        leaves(thing, left);
        let (words, tone) = state(thing);
        told(left, "Estado", words, tone);
        if thing.kind == HoldingKind::Field {
            let ground = campaign.ground(thing.tile);
            say(left, &format!("Es {ground}."), Tone::Muted);
        }
        worth(campaign, id, left);
    }
    sheet.right.push(Item::Heading("Su historia".into()));
    if thing.history.is_empty() {
        say(&mut sheet.right, "Todavía no ha tenido dueño.", Tone::Muted);
    }
    for event in thing.history.iter().filter_map(|&id| campaign.event(id)) {
        sheet.right.push(Item::Told {
            text: event.text.clone(),
            note: date(event.day),
            action: None,
        });
    }
    if !thing.gone {
        orders(world, campaign, id, &mut sheet);
    }
    if let Some(followed) = campaign.followed() {
        if campaign.household_part(followed, id) > 0 {
            sheet
                .buttons
                .push(("Todo lo tuyo".into(), Action::Deed(Deed::Estate)));
        }
    }
    Some(sheet)
}

/// What the followed household may do about it.
fn orders(world: &World, campaign: &Campaign, id: usize, sheet: &mut Sheet) {
    let Some(followed) = campaign
        .followed()
        .filter(|&f| world.person(f).died.is_none())
    else {
        return;
    };
    let thing = &campaign.holdings()[id];
    let run = |command| Action::Run(command);
    if campaign.household_part(followed, id) == 0 {
        if thing.parts[0].owner == Owner::Common {
            return;
        }
        let cost = campaign.cost_of(id);
        match world.can_buy(id, followed) {
            Ok(()) => sheet.buttons.push((
                format!("Comprar por {cost}"),
                run(Command::Buy(id, followed)),
            )),
            Err(why) => say(
                &mut sheet.left,
                &format!("No puedes comprarla. {why}"),
                Tone::Muted,
            ),
        }
        return;
    }
    // Who holds the largest part decides, and it may be somebody of another house.
    let decides = matches!(thing.parts[0].owner, Owner::Person(owner)
        if campaign.life(owner).map(|l| l.household) == campaign.life(followed).map(|l| l.household));
    if !decides {
        let text = "Tienes una parte, pero decide quien tiene la mayor.";
        return say(&mut sheet.left, text, Tone::Muted);
    }
    if !campaign.owing(id).is_empty() {
        for (label, mercy) in [
            ("Esperar", Mercy::Wait),
            ("Perdonar la deuda", Mercy::Forgive),
            ("Echarlos", Mercy::PutOut),
        ] {
            if world.can_answer(id, mercy).is_ok() {
                sheet
                    .buttons
                    .push((label.into(), run(Command::Arrears(id, mercy))));
            }
        }
    }
    sheet
        .buttons
        .push(("Vender".into(), Action::Deed(Deed::Sell(id))));
    if matches!(thing.kind, HoldingKind::Workshop(_)) {
        // Nobody rents a workshop: its owner runs it.
        return;
    }
    let step = STEPS[thing.kind.place()];
    let [least, most] = strata_sim::campaign::rent_limits(thing.kind);
    if thing.rent_permille > least {
        let less = thing.rent_permille.saturating_sub(step).max(least);
        sheet
            .buttons
            .push(("Pedir menos".into(), run(Command::Rent(id, less))));
    }
    if thing.rent_permille < most {
        let more = (thing.rent_permille + step).min(most);
        sheet
            .buttons
            .push(("Pedir más".into(), run(Command::Rent(id, more))));
    }
}

/// Who would buy a thing of the followed household.
fn buyers(world: &World, id: usize) -> Option<Sheet> {
    let campaign = world.campaign().filter(|c| c.holdings_enabled())?;
    let thing = campaign.holdings().get(id)?;
    let mut sheet = Sheet::new("¿A quién se la vendes?");
    sheet.subtitle = format!("{} · {}", what(thing), TOWN_NAMES[thing.town]);
    let all = campaign.buyers(world, id).into_iter();
    for (buyer, price) in all.filter(|&(buyer, _)| world.can_sell(id, buyer).is_ok()) {
        sheet.left.push(Item::Row {
            lead: name(world, buyer),
            text: format!("paga {}", coins(price)),
            action: Action::Run(Command::Sell(id, buyer)),
            selected: false,
        });
    }
    if sheet.left.is_empty() {
        let text =
            "Nadie del pueblo puede pagarla ahora y seguir comiendo, o no quiere tratos contigo.";
        say(&mut sheet.left, text, Tone::Muted);
    }
    let text = "El dinero se reparte entre sus dueños, a cada uno por su parte.";
    say(&mut sheet.right, text, Tone::Muted);
    sheet
        .buttons
        .push(("Volver".into(), Action::Deed(Deed::One(id))));
    Some(sheet)
}

/// A row that opens a thing.
fn row(campaign: &Campaign, id: usize, text: String) -> Item {
    let thing = &campaign.holdings()[id];
    Item::Row {
        lead: what(thing).into(),
        text,
        action: Action::Deed(Deed::One(id)),
        selected: false,
    }
}

/// The plots of a piece of ground; `None` where nobody could plough.
pub fn tile_sheet(world: &World, tile: usize) -> Option<Sheet> {
    let campaign = world.campaign().filter(|c| c.holdings_enabled())?;
    let plots = campaign.plots_at(tile);
    let town = campaign.holdings()[*plots.first()?].town;
    let mut sheet = Sheet::new(format!("Tierra de {}", TOWN_NAMES[town]));
    sheet.subtitle = format!("Es {}", campaign.ground(tile));
    for id in plots {
        let whose = owners(world, &campaign.holdings()[id]);
        sheet.left.push(row(campaign, id, whose));
    }
    Some(sheet)
}

/// All that somebody's household has.
pub fn estate(world: &World, person: usize) -> Option<Sheet> {
    let campaign = world.campaign().filter(|c| c.holdings_enabled())?;
    let home = campaign.life(person)?.household;
    let mut sheet = Sheet::new("Lo que es tuyo");
    let theirs = campaign.household_holdings(person);
    let year = campaign.property_year(home);
    sheet.subtitle = format!(
        "La casa de {} · este año {:+} moneda{} · vale {}",
        name(world, person),
        year,
        if year.abs() == 1 { "" } else { "s" },
        coins(campaign.holdings_worth(home))
    );
    if theirs.is_empty() {
        say(
            &mut sheet.left,
            "Todavía nada: ni campo ni casa.",
            Tone::Muted,
        );
    }
    for &id in &theirs {
        let thing = &campaign.holdings()[id];
        let owing: u64 = campaign.owing(id).iter().map(|owing| owing.coins).sum();
        let note = if owing > 0 {
            format!("te deben {owing}")
        } else {
            state(thing).0.to_lowercase()
        };
        let part = campaign.household_part(person, id);
        let part = if part < 1_000 {
            format!(" · tu parte, {} %", (part + 5) / 10)
        } else {
            String::new()
        };
        let text = format!("{} al mes · {note}{part}", thing.paid() / 12);
        sheet.left.push(row(campaign, id, text));
    }
    let right = &mut sheet.right;
    let roof = match campaign.roof(home) {
        Roof::Own(_) => "Vivís en casa propia.".to_string(),
        Roof::Rented(house)
            if matches!(campaign.holdings()[house].parts[0].owner, Owner::Town(_)) =>
        {
            "Vivís en una casa del pueblo, sin pagar.".into()
        }
        Roof::Rented(house) => format!(
            "Vivís de alquiler: {} al mes.",
            coins(campaign.holdings()[house].rent)
        ),
        Roof::Lodging(_) => "Os ha acogido un pariente.".into(),
        Roof::Rough => "No tenéis techo.".into(),
    };
    told(right, "Tu techo", &roof, Tone::Accent);
    let (owed, due) = (campaign.owed(home), campaign.inheritance_due(home));
    if owed > 0 {
        say(
            right,
            &format!("Debéis {} de alquiler.", coins(owed)),
            Tone::Alarm,
        );
    }
    if due > 0 {
        let text = format!("Debéis al pueblo {} por lo heredado.", coins(due));
        say(right, &text, Tone::Alarm);
    }
    let who = if campaign.minds_property(person) {
        "Lleváis vosotros las cuentas: nada se compra ni se vende sin que lo digas."
    } else {
        "Tu casa compra y vende según su carácter. Si das una orden, las cuentas son tuyas un año."
    };
    told(right, "Las cuentas", who, Tone::Muted);
    sheet
        .buttons
        .push(("Volver a la vida".into(), Action::Show(crate::Kind::Life)));
    Some(sheet)
}
