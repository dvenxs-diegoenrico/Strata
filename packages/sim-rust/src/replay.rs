//! Versioned command log. Restore by replaying inputs against the same rules.

use crate::calendar::{HOURS_PER_DAY, HOURS_PER_MONTH};
use crate::campaign::{Activity, Difficulty, Input, WorkKind, MAX_INPUTS};
use crate::demo_world::{Decree, LifeAction, World, END_MONTH, MAX_LIVING, TOWN_COUNT};
use crate::hash::Hasher;
use crate::terrain::MapRules;

const MAGIC: &[u8; 8] = b"STRATAR\0";
// Bump this when simulation rules change; old commands must never silently produce another world.
const MONTHLY_RULESET: u32 = 3;
const DAILY_RULESET: u32 = 4;
const SUPPLY_RULESET: u32 = 5;
const WELL_RULESET: u32 = 6;
const RELOCATION_RULESET: u32 = 7;
const SHIPPING_RULESET: u32 = 8;
const ARCHIPELAGO_RULESET: u32 = 9;
const VARIED_MAP_RULESET: u32 = 10;
const WATERSHEDS_RULESET: u32 = 11;
const RIVER_CLIMATE_RULESET: u32 = 12;
const SETTLEMENT_RULESET: u32 = 13;
const HISTORICAL_FLAG: u32 = 1 << 31;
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
            };
        let mut version = match campaign.map_rules() {
            MapRules::Original => DAILY_RULESET,
            MapRules::Archipelago => ARCHIPELAGO_RULESET,
            MapRules::Varied => VARIED_MAP_RULESET,
            MapRules::Watersheds => WATERSHEDS_RULESET,
            MapRules::RiverClimate => RIVER_CLIMATE_RULESET,
            MapRules::Settlement => SETTLEMENT_RULESET,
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
                Input::Irrigate { tick, town } => {
                    version = version.max(WELL_RULESET);
                    (*tick, 8, *town as u32)
                }
                Input::Relocate {
                    tick,
                    resident,
                    destination,
                } => {
                    version = version.max(RELOCATION_RULESET);
                    (*tick, 9, (resident * TOWN_COUNT + destination) as u32)
                }
                Input::Sail { tick, from, to } => {
                    version = version.max(SHIPPING_RULESET);
                    (*tick, 10, (from * TOWN_COUNT + to) as u32)
                }
                Input::Found { tile } => (0, 11, *tile as u32),
                Input::Build { tick, tile, kind } => {
                    (*tick, 12, (tile * 2 + *kind as usize) as u32)
                }
            })
            .collect();
        (version, founders, records)
    } else {
        (MONTHLY_RULESET, world.founders(), legacy_records(world))
    };
    let mut bytes = Vec::with_capacity(HEADER_BYTES + records.len() * ORDER_BYTES + HASH_BYTES);
    bytes.extend_from_slice(MAGIC);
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
    let version = word(&data[8..]);
    let record_bytes = match version {
        1 => LEGACY_ORDER_BYTES, // Rules still match for games with only harvest decrees.
        2
        | MONTHLY_RULESET
        | DAILY_RULESET
        | SUPPLY_RULESET
        | WELL_RULESET
        | RELOCATION_RULESET
        | SHIPPING_RULESET
        | ARCHIPELAGO_RULESET
        | VARIED_MAP_RULESET
        | WATERSHEDS_RULESET
        | RIVER_CLIMATE_RULESET
        | SETTLEMENT_RULESET => ORDER_BYTES,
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
    let founders = if daily {
        raw_founders & !HISTORICAL_FLAG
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
        let map_rules = match version {
            SETTLEMENT_RULESET => MapRules::Settlement,
            RIVER_CLIMATE_RULESET => MapRules::RiverClimate,
            WATERSHEDS_RULESET => MapRules::Watersheds,
            VARIED_MAP_RULESET => MapRules::Varied,
            ARCHIPELAGO_RULESET => MapRules::Archipelago,
            _ => MapRules::Original,
        };
        World::campaign_with_map(seed, founders, difficulty, map_rules)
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
            9 if version >= RELOCATION_RULESET => {
                world.relocate_household(target / TOWN_COUNT, target % TOWN_COUNT)?;
            }
            10 if version >= SHIPPING_RULESET => {
                world.send_sea_grain(target / TOWN_COUNT, target % TOWN_COUNT)?;
            }
            11 if version >= SETTLEMENT_RULESET => world.found_puerto(target)?,
            12 if version >= SETTLEMENT_RULESET => {
                world.build_puerto(target / 2, WorkKind::ALL[target % 2])?;
            }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::Terrain;

    #[test]
    fn an_old_campaign_keeps_its_terrain_and_save_ruleset() {
        for (map_rules, version, terrain) in [
            (MapRules::Original, SHIPPING_RULESET, Terrain::generate(42)),
            (
                MapRules::Archipelago,
                ARCHIPELAGO_RULESET,
                Terrain::archipelago(42),
            ),
            (MapRules::Varied, VARIED_MAP_RULESET, Terrain::world(42)),
            (
                MapRules::Watersheds,
                WATERSHEDS_RULESET,
                Terrain::watersheds(42),
            ),
        ] {
            let mut old = World::campaign_with_map(42, 1_100, Difficulty::Gentle, map_rules);
            old.send_sea_grain(0, 3).unwrap();
            for _ in 0..30 {
                old.advance_day();
            }
            let bytes = encode(&old);
            assert_eq!(word(&bytes[8..]), version);
            let restored = restore(&bytes).unwrap();
            assert_eq!(restored.campaign().unwrap().terrain(), &terrain);
            assert_eq!(restored.towns(), old.towns());
            assert_eq!(encode(&restored), bytes);
        }
    }

    #[test]
    fn old_river_towns_still_replay_their_drought_orders() {
        let mut old = World::campaign_with_map(42, 100, Difficulty::Gentle, MapRules::Watersheds);
        let mut current = World::new_campaign(42, 100, Difficulty::Gentle);
        assert_eq!(
            old.campaign().unwrap().terrain(),
            current.campaign().unwrap().terrain()
        );
        assert!(current.decree(0, Decree::Drought).is_err());
        old.decree(0, Decree::Drought).unwrap();
        old.advance_day();
        let bytes = encode(&old);
        assert_eq!(word(&bytes[8..]), WATERSHEDS_RULESET);
        let restored = restore(&bytes).unwrap();
        assert!(restored.towns()[0].drought());
        assert_eq!(restored.towns(), old.towns());
    }
}
