//! The player's orders: a town's works and decrees, and the choices of the followed life. Each one
//! goes through the simulation's own checks and answers with the line the player reads.
use strata_sim::campaign::{
    contracted, Act, Activity, EventKind, Fend, Mercy, MomentKind, Post, WorkKind, WorkshopKind,
};
use strata_sim::demo_world::{Decree, World, TOWN_NAMES};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// Raise dikes in a town before a flood.
    Dikes(usize),
    Quarantine(usize),
    Evacuate(usize),
    Firebreak(usize),
    /// Open a town's pósito to the penniless for a month.
    Posito(usize),
    /// Have a town strike coin from the island's vault.
    Mint(usize),
    /// Grant a town's oldest hamlet its charter.
    Charter(usize),
    /// Order a town's hands towards these shares: fields, sea, woods, works, watch.
    Hands(usize, [u32; 5]),
    /// Have a town's extra public hands work without pay, or pay them again.
    Force(usize, bool),
    /// Put a person at the head of a post, or take it back.
    Name(usize, Post, usize),
    Dismiss(usize, Post),
    /// Have a town build a workshop, or close the one it has.
    Workshop(usize, WorkshopKind, bool),
    /// Forbid a town to brew, or allow it again.
    BanBrewing(usize, bool),
    /// Lay a decree on a town.
    Decree(usize, Decree),
    /// Set a person's trade, while they are still at the first ranks.
    Track(usize, usize),
    /// Schedule an activity for a person's next weekly turn.
    Decide(usize, Activity),
    /// Let the days run until a person's scheduled turn comes.
    Turn(usize),
    /// Follow a person's life from now on (a replayed command, as in the macroquad game).
    Follow(usize),
    /// Leave the life followed and wait to be born to this mother.
    Expect(usize),
    /// Leave the life followed and wait for the next birth of this town.
    ExpectNext(usize),
    /// Go on with the family of a followed life that died small.
    CarryOn,
    /// Send grain from one town to another: by land on the same island, by ship between islands.
    Grain(usize, usize),
    /// Open a week of emergency rations in a town.
    Rations(usize),
    /// Move a resident's whole household out of a town in drought.
    Relocate(usize, usize),
    /// Answer a person's decision card with one of its options.
    Card(usize, usize),
    /// Give a followed life's year these leanings, a bit each, and begin it.
    Year(usize, u32),
    /// Have the followed life do something with someone it knows.
    Talk(usize, usize, Act),
    /// Have it see someone often, or no longer.
    See(usize, usize, bool),
    /// How it finds food when the home has none, and what it does if left alone.
    Fend(usize, Fend),
    /// Answer what the followed life is asked, or let its character decide.
    Answer(usize, Option<usize>),
    /// Leave a kind of moment to the character from now on, or take it back.
    Delegate(usize, MomentKind, bool),
    /// Sell a thing of the followed household to somebody, or buy one for a person of it.
    Sell(usize, usize),
    Buy(usize, usize),
    /// What the followed household asks for something it lets, in permille.
    Rent(usize, u16),
    /// What it does about whoever owes it rent.
    Arrears(usize, Mercy),
    /// Found Puerto on a tile, at the very start of a game.
    Found(usize),
    /// Set Puerto's crew to build a work on a tile.
    Build(usize, WorkKind),
}

impl Command {
    /// Carry the order out. `Ok` holds what happened, `Err` why it could not be done.
    pub fn run(self, world: &mut World) -> Result<String, &'static str> {
        match self {
            Self::Dikes(town) => world
                .build_dikes(town)
                .map(|()| "Diques en obra: la crecida golpeará menos.".into()),
            Self::Quarantine(town) => world
                .quarantine(town)
                .map(|()| "Cuarentena declarada: el contagio se frena.".into()),
            Self::Evacuate(town) => world
                .evacuate(town)
                .map(|()| "Evacuación en marcha: se salvarán muchas vidas.".into()),
            Self::Firebreak(town) => world
                .cut_firebreak(town)
                .map(|()| "Cortafuegos abierto: el incendio golpeará menos.".into()),
            Self::Posito(town) => world
                .open_posito(town)
                .map(|()| "Pósito abierto un mes: come gratis quien no tiene nada.".into()),
            Self::Mint(town) => world
                .order_mint(town)
                .map(|()| "Moneda acuñada: la tesorería se llena y el pan subirá.".into()),
            Self::Charter(town) => world
                .grant_charter(town)
                .map(|()| "Carta concedida: la aldea ya es pueblo.".into()),
            Self::Hands(town, shares) => world
                .set_hands(town, shares)
                .map(|()| "Orden dada: los brazos se moverán mes a mes.".into()),
            Self::Force(town, on) => world.force_labour(town, on).map(|()| {
                if on {
                    "Desde el mes que viene nadie cobra por el trabajo del pueblo.".into()
                } else {
                    "El trabajo forzado acaba con este mes: luego volverá a pagarse.".into()
                }
            }),
            Self::Name(town, post, person) => world.name_to_post(town, post, person).map(|()| {
                contracted(&format!(
                    "{} queda al frente de {}.",
                    world.person(person).name(person),
                    post.name()
                ))
            }),
            Self::Dismiss(town, post) => world
                .dismiss(town, post)
                .map(|()| contracted(&format!("Nadie queda al frente de {}.", post.name()))),
            Self::Workshop(town, kind, open) => world.order_workshop(town, kind, open).map(|()| {
                let name = kind.name();
                if open {
                    format!("Orden dada: se empieza a levantar · {name}.")
                } else {
                    format!("Orden dada: se cierra por un año · {name}.")
                }
            }),
            Self::BanBrewing(town, on) => world.ban_brewing(town, on).map(|()| {
                if on {
                    "Prohibido hacer cerveza: el grano queda para el pan.".into()
                } else {
                    "Vuelve a poder hacerse cerveza.".into()
                }
            }),
            Self::Decree(town, decree) => world
                .decree(town, decree)
                .map(|()| format!("{} decretada.", decree.name())),
            Self::Track(person, track) => world
                .choose_track(person, track)
                .map(|()| format!("Nuevo oficio: {}.", strata_sim::campaign::track_name(track))),
            Self::Decide(person, activity) => world
                .decide(person, activity)
                .map(|()| format!("{} programada para su próxima jornada.", activity.name())),
            Self::Turn(person) => {
                let (_, day) = world
                    .campaign()
                    .and_then(|campaign| campaign.activity_due(person))
                    .ok_or("No hay ninguna actividad programada.")?;
                while !world.finished()
                    && !world.waiting()
                    && world.person(person).died.is_none()
                    && world
                        .campaign()
                        .is_some_and(|campaign| campaign.day() < day)
                {
                    world.advance_day();
                }
                if world.waiting() && world.campaign().is_some_and(|c| c.day() < day) {
                    return Err("Antes hay algo que decidir.");
                }
                Ok("La jornada llegó: lee qué cambió en su ficha.".into())
            }
            Self::Grain(from, to) if crate::supply::sea_days(world, from, to).is_some() => {
                world.send_sea_grain(from, to).map(|cargo| {
                    format!(
                        "Zarpó un barco con {} de grano: llega a {} en {} días.",
                        cargo.grain,
                        TOWN_NAMES[to],
                        cargo.arrival - cargo.departure
                    )
                })
            }
            Self::Grain(from, to) => world.send_grain(from, to).map(|amount| {
                format!(
                    "+{amount} de grano en {} · −{amount} en {}.",
                    TOWN_NAMES[to], TOWN_NAMES[from]
                )
            }),
            Self::Rations(town) => world
                .open_rations(town)
                .map(|()| "Reparto aprobado para los próximos siete días.".into()),
            Self::Relocate(person, to) => world.relocate_household(person, to).map(|plan| {
                format!(
                    "{} personas se mudaron de {} a {}.",
                    plan.members, TOWN_NAMES[plan.origin], TOWN_NAMES[plan.destination]
                )
            }),
            Self::Card(person, option) => world
                .choose_card(person, option)
                .map(|()| "Decisión tomada. Mira la crónica.".into()),
            Self::Year(person, picks) => crate::year::live(world, person, picks),
            Self::Talk(person, peer, act) => world.talk(person, peer, act).map(|()| {
                let came = world.campaign().and_then(|c| c.talk_outcome(peer));
                came.map_or_else(|| format!("Hecho · {}.", act.label()), str::to_owned)
            }),
            Self::Fend(person, choice) => world.fend(person, choice).map(|()| match choice {
                Fend::Way(way) => format!(
                    "Si falta el pan, saldrá a {}.",
                    strata_sim::campaign::way_name(usize::from(way))
                ),
                Fend::BestWay => "Si falta el pan, hará lo que mejor le salga.".into(),
                Fend::TakenIn => "Si se queda sin nadie, irá con quien le acoja.".into(),
                Fend::Alone => "Si se queda sin nadie, vivirá por su cuenta.".into(),
                Fend::AsTheyAre => "Si se queda sin nadie, decidirá su carácter.".into(),
            }),
            Self::See(person, peer, on) => world.see(person, peer, on).map(|()| {
                let name = world.person(peer).name(peer);
                if on {
                    format!("Desde ahora {name} va primero en sus visitas.")
                } else {
                    format!("{name} ya no va primero en sus visitas.")
                }
            }),
            Self::Answer(person, option) => {
                let events = |world: &World| world.campaign().map_or(0, |c| c.events().count());
                let before = events(world);
                let chosen = option.and_then(|option| {
                    let card = world.moment(person)?;
                    card.options.get(option).map(|chosen| chosen.label)
                });
                let kind = world.moment_kind(person);
                world.answer(person, option).map(|()| {
                    let campaigns = world.campaign().into_iter();
                    // With the answer the day is over and everyone feels it: that is not its end.
                    let mut told = campaigns
                        .flat_map(|c| c.events().skip(before))
                        .filter(|event| event.kind != EventKind::Feeling);
                    let ended = match kind {
                        // They moved; a post left behind is told after it.
                        Some(MomentKind::Leaving) => told.next(),
                        // The last thing told is how it ended: a fine comes after the theft, a
                        // wedding after the decision, a rise after whom it passed over.
                        _ => told.last(),
                    };
                    match (ended, chosen) {
                        (Some(event), _) => event.text.clone(),
                        // Not every choice leaves something to tell.
                        (None, Some(label)) => format!("Elegiste «{label}»."),
                        (None, None) => {
                            format!("{} decidió a su manera.", world.person(person).name(person))
                        }
                    }
                })
            }
            Self::Delegate(person, kind, on) => world.delegate(person, kind, on).map(|()| {
                let kind = crate::moment::name(kind);
                if on {
                    format!("Desde ahora decide su carácter · {kind}.")
                } else {
                    format!("Desde ahora decides tú · {kind}.")
                }
            }),
            Self::Sell(holding, buyer) => {
                let coins = world.campaign().map_or(0, |c| {
                    if holding < c.holdings().len() {
                        c.price(holding)
                    } else {
                        0
                    }
                });
                world.sell_holding(holding, buyer).map(|()| {
                    let name = world.person(buyer).name(buyer);
                    format!("Vendido a {name} por {coins} monedas.")
                })
            }
            Self::Buy(holding, buyer) => world
                .buy_holding(holding, buyer)
                .map(|()| "Comprado: ya es de tu casa.".into()),
            Self::Rent(holding, rent) => world
                .set_rent(holding, rent)
                .map(|()| "Dicho: eso pagarán desde ahora.".into()),
            Self::Arrears(holding, answer) => world.answer_arrears(holding, answer).map(|()| {
                match answer {
                    Mercy::Wait => "Esperarás a que puedan pagar.",
                    Mercy::Forgive => "Les perdonas lo que deben.",
                    Mercy::PutOut => "Los echas de la casa.",
                }
                .into()
            }),
            Self::Found(tile) => world
                .found_puerto(tile)
                .map(|()| "Puerto se fundó: su cuadrilla ya puede levantar obras.".into()),
            Self::Build(tile, kind) => world
                .build_puerto(tile, kind)
                .map(|()| format!("Puerto inició la obra · {}.", kind.name())),
            Self::Expect(mother) => world.expect(mother).map(|()| {
                let name = world.person(mother).name(mother);
                format!("Esperas nacer en casa de {name}.")
            }),
            Self::ExpectNext(town) => world
                .expect_next(town)
                .map(|()| format!("Esperas la próxima vida que nazca en {}.", TOWN_NAMES[town])),
            Self::CarryOn => world.carry_on().map(|()| {
                match world.campaign().and_then(|campaign| campaign.followed()) {
                    Some(id) => format!("Sigues la vida de {}.", world.person(id).name(id)),
                    None => "Esperas la próxima vida de la familia.".into(),
                }
            }),
            Self::Follow(person) => world
                .follow(person)
                .map(|()| format!("Sigues la vida de {}.", world.person(person).name(person))),
        }
    }
}
