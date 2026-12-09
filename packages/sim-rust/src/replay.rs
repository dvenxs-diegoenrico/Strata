//! Versioned command log. Restore by replaying inputs against the same rules.

use crate::calendar::{HOURS_PER_DAY, HOURS_PER_MONTH};
use crate::campaign::{Activity, CampaignOptions, Difficulty, Input, MAX_INPUTS};
use crate::demo_world::{Decree, LifeAction, World, END_MONTH, MAX_LIVING, TOWN_COUNT};
use crate::hash::Hasher;

const MAGIC: &[u8; 8] = b"STRATAR\0";
// Bump this when simulation rules change; old commands must never silently produce another world.
const MONTHLY_RULESET: u32 = 3;
const DAILY_RULESET: u32 = 4;
const SUPPLY_RULESET: u32 = 5;
const WELL_RULESET: u32 = 6;
const RELOCATION_RULESET: u32 = 7;
const SHIPPING_RULESET: u32 = 8;
const CARD_RULESET: u32 = 9;
const CAREER_RULESET: u32 = 10;
const TRADE_RULESET: u32 = 11;
const STATE_RULESET: u32 = 12;
const JUSTICE_RULESET: u32 = 13;
const RUMOR_RULESET: u32 = 14;
const UNREST_RULESET: u32 = 15;
const POLITY_RULESET: u32 = 16;
const COUNCIL_RULESET: u32 = 17;
const REBELLION_RULESET: u32 = 18;
const DIPLOMACY_RULESET: u32 = 19;
const MIGRATION_RULESET: u32 = 20;
const FUNERAL_RULESET: u32 = 21;
const FLOOD_RULESET: u32 = 22;
const SPOILAGE_RULESET: u32 = 23;
const EPIDEMIC_RULESET: u32 = 24;
const VOLCANO_RULESET: u32 = 25;
const FIRE_RULESET: u32 = 26;
const DAMAGE_RULESET: u32 = 27;
const AFTERMATH_RULESET: u32 = 28;
const LINEAGE_RULESET: u32 = 29;
const ECONOMY_RULESET: u32 = 30;
const TRAITS_RULESET: u32 = 31;
const HISTORICAL_FLAG: u32 = 1 << 31;
const CAREER_FLAG: u32 = 1 << 30;
const TRADE_FLAG: u32 = 1 << 29;
const STATE_FLAG: u32 = 1 << 28;
const JUSTICE_FLAG: u32 = 1 << 27;
const RUMOR_FLAG: u32 = 1 << 26;
const UNREST_FLAG: u32 = 1 << 25;
const POLITY_FLAG: u32 = 1 << 24;
const COUNCIL_FLAG: u32 = 1 << 23;
const REBELLION_FLAG: u32 = 1 << 22;
const DIPLOMACY_FLAG: u32 = 1 << 21;
const MIGRATION_FLAG: u32 = 1 << 20;
const FUNERAL_FLAG: u32 = 1 << 19;
const FLOOD_FLAG: u32 = 1 << 18;
const SPOILAGE_FLAG: u32 = 1 << 17;
const EPIDEMIC_FLAG: u32 = 1 << 16;
const VOLCANO_FLAG: u32 = 1 << 15;
const FIRE_FLAG: u32 = 1 << 14;
const DAMAGE_FLAG: u32 = 1 << 13;
const AFTERMATH_FLAG: u32 = 1 << 12;
const ECONOMY_FLAG: u32 = 1 << 11;
/// Bit 16 of the version word, not of the founders word: every free bit of the founders word
/// below ECONOMY_FLAG is taken by the founder count itself (1.100 needs 11 bits).
const TRAITS_FLAG: u32 = 1 << 16;
const VERSION_MASK: u32 = 0xFFFF;
const HEADER_BYTES: usize = 24;
const LEGACY_ORDER_BYTES: usize = 6;
const ORDER_BYTES: usize = 9;
const HASH_BYTES: usize = 8;
const MAX_ORDERS: usize = TOWN_COUNT * (END_MONTH as usize / 6) + END_MONTH as usize;
pub const MAX_SAVE_BYTES: usize = HEADER_BYTES + MAX_INPUTS * ORDER_BYTES + HASH_BYTES;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order {
    pub tick: u32,
    pub town: usize,
    pub decree: Decree,
}

pub fn encode(world: &World) -> Vec<u8> {
    let (version, founders, records) = if let Some(campaign) = world.campaign() {
        let founders = world.founders()
            | if campaign.difficulty() == Difficulty::Historical {
                HISTORICAL_FLAG
            } else {
                0
            }
            | if campaign.careers_enabled() {
                CAREER_FLAG
            } else {
                0
            }
            | if campaign.trade_enabled() {
                TRADE_FLAG
            } else {
                0
            }
            | if campaign.state_enabled() {
                STATE_FLAG
            } else {
                0
            }
            | if campaign.justice_enabled() {
                JUSTICE_FLAG
            } else {
                0
            }
            | if campaign.rumors_enabled() {
                RUMOR_FLAG
            } else {
                0
            }
            | if campaign.unrest_enabled() {
                UNREST_FLAG
            } else {
                0
            }
            | if campaign.polity_enabled() {
                POLITY_FLAG
            } else {
                0
            }
            | if campaign.council_enabled() {
                COUNCIL_FLAG
            } else {
                0
            }
            | if campaign.rebellion_enabled() {
                REBELLION_FLAG
            } else {
                0
            }
            | if campaign.diplomacy_enabled() {
                DIPLOMACY_FLAG
            } else {
                0
            }
            | if campaign.migration_enabled() {
                MIGRATION_FLAG
            } else {
                0
            }
            | if campaign.funerals_enabled() {
                FUNERAL_FLAG
            } else {
                0
            }
            | if campaign.floods_enabled() {
                FLOOD_FLAG
            } else {
                0
            }
            | if campaign.spoilage_enabled() {
                SPOILAGE_FLAG
            } else {
                0
            }
            | if campaign.epidemics_enabled() {
                EPIDEMIC_FLAG
            } else {
                0
            }
            | if campaign.volcano_enabled() {
                VOLCANO_FLAG
            } else {
                0
            }
            | if campaign.fire_enabled() {
                FIRE_FLAG
            } else {
                0
            }
            | if campaign.damage_enabled() {
                DAMAGE_FLAG
            } else {
                0
            }
            | if campaign.aftermath_enabled() {
                AFTERMATH_FLAG
            } else {
                0
            }
            | if campaign.economy_enabled() {
                ECONOMY_FLAG
            } else {
                0
            };
        let mut version = if campaign.traits_enabled() {
            TRAITS_RULESET
        } else if campaign.economy_enabled() {
            ECONOMY_RULESET
        } else if campaign.aftermath_enabled() {
            AFTERMATH_RULESET
        } else if campaign.damage_enabled() {
            DAMAGE_RULESET
        } else if campaign.fire_enabled() {
            FIRE_RULESET
        } else if campaign.volcano_enabled() {
            VOLCANO_RULESET
        } else if campaign.epidemics_enabled() {
            EPIDEMIC_RULESET
        } else if campaign.spoilage_enabled() {
            SPOILAGE_RULESET
        } else if campaign.floods_enabled() {
            FLOOD_RULESET
        } else if campaign.funerals_enabled() {
            FUNERAL_RULESET
        } else if campaign.migration_enabled() {
            MIGRATION_RULESET
        } else if campaign.diplomacy_enabled() {
            DIPLOMACY_RULESET
        } else if campaign.rebellion_enabled() {
            REBELLION_RULESET
        } else if campaign.council_enabled() {
            COUNCIL_RULESET
        } else if campaign.polity_enabled() {
            POLITY_RULESET
        } else if campaign.unrest_enabled() {
            UNREST_RULESET
        } else if campaign.rumors_enabled() {
            RUMOR_RULESET
        } else if campaign.justice_enabled() {
            JUSTICE_RULESET
        } else if campaign.state_enabled() {
            STATE_RULESET
        } else if campaign.trade_enabled() {
            TRADE_RULESET
        } else if campaign.careers_enabled() {
            CAREER_RULESET
        } else {
            DAILY_RULESET
        };
        let records = campaign
            .inputs
            .iter()
            .map(|input| match input {
                Input::Decree(order) => decree_record(order),
                Input::Activity(order) => {
                    (order.tick, 16 + order.activity as u8, order.person as u32)
                }
                Input::Grain { tick, from, to } => {
                    version = version.max(SUPPLY_RULESET);
                    (*tick, 6, (from * TOWN_COUNT + to) as u32)
                }
                Input::Rations { tick, town } => {
                    version = version.max(SUPPLY_RULESET);
                    (*tick, 7, *town as u32)
                }
                Input::Dikes { tick, town } => {
                    version = version.max(FLOOD_RULESET);
                    (*tick, 13, *town as u32)
                }
                Input::Quarantine { tick, town } => {
                    version = version.max(EPIDEMIC_RULESET);
                    (*tick, 14, *town as u32)
                }
                Input::Evacuate { tick, town } => {
                    version = version.max(VOLCANO_RULESET);
                    (*tick, 15, *town as u32)
                }
                Input::Firebreak { tick, town } => {
                    version = version.max(FIRE_RULESET);
                    (*tick, 200, *town as u32)
                }
                Input::Irrigate { tick, town } => {
                    version = version.max(WELL_RULESET);
                    (*tick, 8, *town as u32)
                }
                Input::Career {
                    tick,
                    person,
                    track,
                } => {
                    version = version.max(CAREER_RULESET);
                    (*tick, 12, (*person as u32) << 3 | u32::from(*track))
                }
                Input::Choice {
                    tick,
                    person,
                    option,
                } => {
                    version = version.max(CARD_RULESET);
                    (*tick, 11, (*person as u32) << 3 | u32::from(*option))
                }
                Input::Relocate {
                    tick,
                    resident,
                    destination,
                } => {
                    version = version.max(RELOCATION_RULESET);
                    (*tick, 9, (resident * TOWN_COUNT + destination) as u32)
                }
                Input::Follow { tick, person } => {
                    version = version.max(LINEAGE_RULESET);
                    (*tick, 201, *person as u32)
                }
                Input::Sail { tick, from, to } => {
                    version = version.max(SHIPPING_RULESET);
                    (*tick, 10, (from * TOWN_COUNT + to) as u32)
                }
            })
            .collect();
        (version, founders, records)
    } else {
        (MONTHLY_RULESET, world.founders(), legacy_records(world))
    };
    let mut bytes = Vec::with_capacity(HEADER_BYTES + records.len() * ORDER_BYTES + HASH_BYTES);
    bytes.extend_from_slice(MAGIC);
    let flags_traits = world.campaign().is_some_and(|c| c.traits_enabled());
    let version = version | if flags_traits { TRAITS_FLAG } else { 0 };
    for word in [version, world.seed(), founders, world.tick()] {
        bytes.extend_from_slice(&word.to_le_bytes());
    }
    for (tick, tag, target) in records {
        bytes.extend_from_slice(&tick.to_le_bytes());
        bytes.push(tag);
        bytes.extend_from_slice(&target.to_le_bytes());
    }
    for word in Hasher::default().bytes(&bytes).digest_parts() {
        bytes.extend_from_slice(&word.to_le_bytes());
    }
    bytes
}

fn decree_record(order: &Order) -> (u32, u8, u32) {
    let tag = match order.decree {
        Decree::Bless => 0,
        Decree::Drought => 1,
        Decree::Shelter => 4,
        Decree::Families => 5,
    };
    (order.tick, tag, order.town as u32)
}

fn legacy_records(world: &World) -> Vec<(u32, u8, u32)> {
    let mut records: Vec<_> = world.orders().iter().map(decree_record).collect();
    records.extend(world.life_orders().iter().map(|order| {
        let tag = match order.action {
            LifeAction::Help => 2,
            LifeAction::Rest => 3,
        };
        (order.tick, tag, order.person as u32)
    }));
    records.sort_by_key(|record| record.0);
    records
}

pub fn restore(bytes: &[u8]) -> Result<World, &'static str> {
    if !(HEADER_BYTES + HASH_BYTES..=MAX_SAVE_BYTES).contains(&bytes.len()) {
        return Err("Tamaño de partida inválido.");
    }
    let (data, checksum) = bytes.split_at(bytes.len() - HASH_BYTES);
    if !data.starts_with(MAGIC) {
        return Err("Archivo de partida inválido.");
    }
    let raw_version = word(&data[8..]);
    if raw_version & !(VERSION_MASK | TRAITS_FLAG) != 0 {
        return Err("La partida pertenece a otra versión de la simulación.");
    }
    let version = raw_version & VERSION_MASK;
    let record_bytes = match version {
        1 => LEGACY_ORDER_BYTES, // Rules still match for games with only harvest decrees.
        2 | MONTHLY_RULESET | DAILY_RULESET | SUPPLY_RULESET | WELL_RULESET
        | RELOCATION_RULESET | SHIPPING_RULESET | CARD_RULESET | CAREER_RULESET | TRADE_RULESET
        | STATE_RULESET | JUSTICE_RULESET | RUMOR_RULESET | UNREST_RULESET | POLITY_RULESET
        | COUNCIL_RULESET | REBELLION_RULESET | DIPLOMACY_RULESET | MIGRATION_RULESET
        | FUNERAL_RULESET | FLOOD_RULESET | SPOILAGE_RULESET | EPIDEMIC_RULESET
        | VOLCANO_RULESET | FIRE_RULESET | DAMAGE_RULESET | AFTERMATH_RULESET | LINEAGE_RULESET
        | ECONOMY_RULESET | TRAITS_RULESET => ORDER_BYTES,
        _ => return Err("La partida pertenece a otra versión de la simulación."),
    };
    if !(data.len() - HEADER_BYTES).is_multiple_of(record_bytes) {
        return Err("Archivo de partida inválido.");
    }
    if Hasher::default().bytes(data).digest_parts() != [word(checksum), word(&checksum[4..])] {
        return Err("Partida dañada.");
    }
    let seed = word(&data[12..]);
    let raw_founders = word(&data[16..]);
    let daily = version >= DAILY_RULESET;
    let careers = daily && raw_founders & CAREER_FLAG != 0;
    let trade = daily && raw_founders & TRADE_FLAG != 0;
    let state = daily && raw_founders & STATE_FLAG != 0;
    let justice = daily && raw_founders & JUSTICE_FLAG != 0;
    let rumors = daily && raw_founders & RUMOR_FLAG != 0;
    let unrest = daily && raw_founders & UNREST_FLAG != 0;
    let polity = daily && raw_founders & POLITY_FLAG != 0;
    let council = daily && raw_founders & COUNCIL_FLAG != 0;
    let rebellion = daily && raw_founders & REBELLION_FLAG != 0;
    let diplomacy = daily && raw_founders & DIPLOMACY_FLAG != 0;
    let migration = daily && raw_founders & MIGRATION_FLAG != 0;
    let funerals = daily && raw_founders & FUNERAL_FLAG != 0;
    let floods = daily && raw_founders & FLOOD_FLAG != 0;
    let spoilage = daily && raw_founders & SPOILAGE_FLAG != 0;
    let epidemics = daily && raw_founders & EPIDEMIC_FLAG != 0;
    let volcano = daily && raw_founders & VOLCANO_FLAG != 0;
    let fire = daily && raw_founders & FIRE_FLAG != 0;
    let damage = daily && raw_founders & DAMAGE_FLAG != 0;
    let aftermath = daily && raw_founders & AFTERMATH_FLAG != 0;
    let economy = daily && raw_founders & ECONOMY_FLAG != 0;
    let traits = daily && raw_version & TRAITS_FLAG != 0;
    if careers && version < CAREER_RULESET
        || trade && (!careers || version < TRADE_RULESET)
        || state && version < STATE_RULESET
        || justice && (!state || version < JUSTICE_RULESET)
        || rumors && (!justice || version < RUMOR_RULESET)
        || unrest && (!state || version < UNREST_RULESET)
        || polity && (!unrest || version < POLITY_RULESET)
        || council && (!polity || version < COUNCIL_RULESET)
        || rebellion && (!council || version < REBELLION_RULESET)
        || diplomacy && (!polity || version < DIPLOMACY_RULESET)
        || migration && version < MIGRATION_RULESET
        || funerals && version < FUNERAL_RULESET
        || floods && version < FLOOD_RULESET
        || spoilage && version < SPOILAGE_RULESET
        || epidemics && version < EPIDEMIC_RULESET
        || volcano && version < VOLCANO_RULESET
        || fire && version < FIRE_RULESET
        || damage && version < DAMAGE_RULESET
        || aftermath && version < AFTERMATH_RULESET
        || economy && version < ECONOMY_RULESET
        || traits && version < TRAITS_RULESET
    {
        return Err("Archivo de partida inválido.");
    }
    let founders = if daily {
        raw_founders
            & !(HISTORICAL_FLAG
                | CAREER_FLAG
                | TRADE_FLAG
                | STATE_FLAG
                | JUSTICE_FLAG
                | RUMOR_FLAG
                | UNREST_FLAG
                | POLITY_FLAG
                | COUNCIL_FLAG
                | REBELLION_FLAG
                | DIPLOMACY_FLAG
                | MIGRATION_FLAG
                | FUNERAL_FLAG
                | FLOOD_FLAG
                | SPOILAGE_FLAG
                | EPIDEMIC_FLAG
                | VOLCANO_FLAG
                | FIRE_FLAG
                | DAMAGE_FLAG
                | AFTERMATH_FLAG
                | ECONOMY_FLAG)
    } else {
        raw_founders
    };
    let difficulty = if raw_founders & HISTORICAL_FLAG == 0 {
        Difficulty::Gentle
    } else {
        Difficulty::Historical
    };
    let target_tick = word(&data[20..]);
    let cadence = if daily {
        HOURS_PER_DAY
    } else {
        HOURS_PER_MONTH
    };
    let max_orders = if daily { MAX_INPUTS } else { MAX_ORDERS };
    if !(TOWN_COUNT as u32..=MAX_LIVING).contains(&founders)
        || !valid_tick(target_tick, END_MONTH * HOURS_PER_MONTH, cadence)
        || (data.len() - HEADER_BYTES) / record_bytes > max_orders
    {
        return Err("Población o fecha de partida inválida.");
    }

    let mut world = if daily {
        let options = CampaignOptions {
            careers,
            trade,
            state,
            justice,
            rumors,
            unrest,
            polity,
            council,
            rebellion,
            diplomacy,
            migration,
            funerals,
            floods,
            spoilage,
            epidemics,
            volcano,
            fire,
            damage,
            aftermath,
            economy,
            traits,
        };
        World::new_campaign_with_options(seed, founders, difficulty, options)
    } else {
        World::new(seed, founders)
    };
    for encoded in data[HEADER_BYTES..].chunks_exact(record_bytes) {
        let tick = word(encoded);
        if !valid_tick(tick, target_tick, cadence) || tick < world.tick() {
            return Err("Fecha de orden inválida.");
        }
        let (tag, target) = if record_bytes == LEGACY_ORDER_BYTES {
            (encoded[5], usize::from(encoded[4]))
        } else {
            (encoded[4], word(&encoded[5..]) as usize)
        };
        advance_to(&mut world, tick)?;
        match tag {
            0 => world.decree(target, Decree::Bless)?,
            1 => world.decree(target, Decree::Drought)?,
            2 if !daily && record_bytes == ORDER_BYTES => {
                world.choose_life(target, LifeAction::Help)?
            }
            3 if !daily && record_bytes == ORDER_BYTES => {
                world.choose_life(target, LifeAction::Rest)?
            }
            4 if version >= MONTHLY_RULESET => world.decree(target, Decree::Shelter)?,
            5 if version >= MONTHLY_RULESET => world.decree(target, Decree::Families)?,
            6 if version >= SUPPLY_RULESET => {
                world.send_grain(target / TOWN_COUNT, target % TOWN_COUNT)?;
            }
            7 if version >= SUPPLY_RULESET => world.open_rations(target)?,
            8 if version >= WELL_RULESET => world.irrigate(target)?,
            13 if version >= FLOOD_RULESET => world.build_dikes(target)?,
            14 if version >= EPIDEMIC_RULESET => world.quarantine(target)?,
            15 if version >= VOLCANO_RULESET => world.evacuate(target)?,
            200 if version >= FIRE_RULESET => world.cut_firebreak(target)?,
            12 if version >= CAREER_RULESET => world.choose_track(target >> 3, target & 7)?,
            11 if version >= CARD_RULESET => world.choose_card(target >> 3, target & 7)?,
            9 if version >= RELOCATION_RULESET => {
                world.relocate_household(target / TOWN_COUNT, target % TOWN_COUNT)?;
            }
            10 if version >= SHIPPING_RULESET => {
                world.send_sea_grain(target / TOWN_COUNT, target % TOWN_COUNT)?;
            }
            201 if daily && version >= LINEAGE_RULESET => world.follow(target)?,
            16.. if daily => world.decide(
                target,
                *Activity::ALL
                    .get((tag - 16) as usize)
                    .ok_or("Actividad desconocida.")?,
            )?,
            _ => return Err("Orden desconocida."),
        }
    }
    advance_to(&mut world, target_tick)?;
    Ok(world)
}

fn advance_to(world: &mut World, tick: u32) -> Result<(), &'static str> {
    while world.tick() < tick && !world.finished() {
        world.advance_day();
    }
    if world.tick() == tick {
        Ok(())
    } else {
        Err("La partida terminó antes de la fecha guardada.")
    }
}

fn valid_tick(tick: u32, max: u32, cadence: u32) -> bool {
    tick <= max && tick.is_multiple_of(cadence)
}

fn word(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes[..4].try_into().expect("validated format"))
}
