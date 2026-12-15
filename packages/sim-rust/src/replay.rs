//! Versioned command log. Restore by replaying inputs against the same rules.
//!
//! Two formats load:
//! - **v1** (`STRATAR\0`): every save written before December 2026. Its version word packs the
//!   ruleset and the newer layers into all 32 bits, so it has no room left, and it keeps no record
//!   of the world it reached. It still loads exactly as before.
//! - **v2** (`STRATAV2`): what [`encode`] writes for every campaign. It keeps the layers in a word
//!   of their own (with room for 40 more), the fingerprint of every embedded rule file
//!   ([`crate::rulebook`]) and the digest of the world when it was saved
//!   ([`World::state_digest`]). Loading replays the orders and refuses a world that does not match,
//!   with a message that says whether the rules changed since.

use crate::calendar::{HOURS_PER_DAY, HOURS_PER_MONTH};
use crate::campaign::{Activity, CampaignOptions, Difficulty, Input, WorkKind, MAX_INPUTS};
use crate::demo_world::{Decree, LifeAction, World, END_MONTH, MAX_LIVING, TOWN_COUNT};
use crate::hash::Hasher;
use crate::terrain::MapRules;

const MAGIC: &[u8; 8] = b"STRATAR\0";
const MAGIC_V2: &[u8; 8] = b"STRATAV2";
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
const ARCHIPELAGO_RULESET: u32 = 31;
const VARIED_MAP_RULESET: u32 = 32;
const WATERSHEDS_RULESET: u32 = 33;
const RIVER_CLIMATE_RULESET: u32 = 34;
const SETTLEMENT_RULESET: u32 = 35;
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
/// The traits layer lives in bit 16 of the version word: the founders word below ECONOMY_FLAG is
/// the founder count itself (1.100 needs 11 bits) and the flags word of the map header would force
/// a map ruleset. Saves without it have those bits at zero.
const TRAITS_FLAG: u32 = 1 << 16;
/// The codes layer (works statute changes fire risk and rebuilding) also lives in the version word.
const CODES_FLAG: u32 = 1 << 17;
/// The era-rules layer lives in bit 18 of the version word, and bits 20..=29 hold the fingerprint
/// of the era bundle the game used: a save made with another bundle refuses to load instead of
/// replaying into another world.
const ERA_RULES_FLAG: u32 = 1 << 18;
/// The discovery layer (techniques per town, eras) lives in bit 19 of the version word.
const DISCOVERY_FLAG: u32 = 1 << 19;
const ERA_FINGERPRINT_SHIFT: u32 = 20;
const ERA_FINGERPRINT_MASK: u32 =
    ((1 << crate::campaign::ERA_FINGERPRINT_BITS) - 1) << ERA_FINGERPRINT_SHIFT;
/// Bits 30..=31 of the version word: the balance revision the game was played under
/// (`campaign::LATEST_REVISION` at most). Saves from before revisions existed read as revision 0.
const REVISION_SHIFT: u32 = 30;
const REVISION_MASK: u32 = 0b11 << REVISION_SHIFT;
const VERSION_MASK: u32 = 0xFFFF;
const FLAGS: u32 = HISTORICAL_FLAG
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
    | ECONOMY_FLAG;
const HEADER_BYTES: usize = 24;
const MAP_HEADER_BYTES: usize = HEADER_BYTES + 4;
/// v2: magic, ruleset, layers (u64), era fingerprint, difficulty and revision, seed, founders,
/// tick, rules fingerprint (u64) and state digest (u64).
const V2_HEADER_BYTES: usize = 56;
/// Bit 0 of the v2 settings word: historical difficulty. Bits 8..=15: the balance revision.
const V2_HISTORICAL: u32 = 1;
const V2_REVISION_SHIFT: u32 = 8;
const V2_SETTINGS_MASK: u32 = V2_HISTORICAL | 0xFF << V2_REVISION_SHIFT;
/// The layer bits of v2, one per field of `CampaignOptions`. Never reorder or reuse a bit: a new
/// layer takes the next free one.
const LAYER_COUNT: u32 = 24;
const KNOWN_LAYERS: u64 = (1 << LAYER_COUNT) - 1;
const RULES_CHANGED: &str =
    "Las reglas del juego cambiaron desde que se guardó esta partida y ya no se rehace igual.";
const REPLAY_DIVERGED: &str = "La partida no se rehízo igual al cargarla.";
const LEGACY_ORDER_BYTES: usize = 6;
const ORDER_BYTES: usize = 9;
const HASH_BYTES: usize = 8;
const CHOICE_TAG: u8 = 11;
const FOUNDING_TAG: u8 = 202;
const BUILD_TAG: u8 = 203;
const MAX_ORDERS: usize = TOWN_COUNT * (END_MONTH as usize / 6) + END_MONTH as usize;
pub const MAX_SAVE_BYTES: usize = V2_HEADER_BYTES + MAX_INPUTS * ORDER_BYTES + HASH_BYTES;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order {
    pub tick: u32,
    pub town: usize,
    pub decree: Decree,
}

/// Writes the save: v2 for a campaign, v1 for the monthly world that predates campaigns.
pub fn encode(world: &World) -> Vec<u8> {
    match world.campaign() {
        Some(_) => encode_v2(world),
        None => encode_v1(world),
    }
}

/// Writes the old v1 format. Kept so tests and reference saves can still make v1 files; the game
/// writes v2 through [`encode`].
#[doc(hidden)]
pub fn encode_v1(world: &World) -> Vec<u8> {
    let (version, flags, records) = campaign_records(world);
    let map_header = version >= ARCHIPELAGO_RULESET;
    let header_bytes = if map_header {
        MAP_HEADER_BYTES
    } else {
        HEADER_BYTES
    };
    let founders = if map_header {
        world.founders()
    } else {
        world.founders() | flags
    };
    let mut bytes = Vec::with_capacity(header_bytes + records.len() * ORDER_BYTES + HASH_BYTES);
    bytes.extend_from_slice(MAGIC);
    let traits_flag = if world.campaign().is_some_and(|c| c.traits_enabled()) {
        TRAITS_FLAG
    } else {
        0
    };
    let codes_flag = if world.campaign().is_some_and(|c| c.codes_enabled()) {
        CODES_FLAG
    } else {
        0
    };
    let era_word = world
        .campaign()
        .and_then(|c| c.era_bundle())
        .map_or(0, |(_, fingerprint)| {
            ERA_RULES_FLAG | fingerprint << ERA_FINGERPRINT_SHIFT
        });
    let discovery_flag = if world.campaign().is_some_and(|c| c.discoveries_enabled()) {
        DISCOVERY_FLAG
    } else {
        0
    };
    let revision_word = world
        .campaign()
        .map_or(0, |c| u32::from(c.balance_revision()) << REVISION_SHIFT);
    for word in [
        version | traits_flag | codes_flag | era_word | discovery_flag | revision_word,
        world.seed(),
        founders,
        world.tick(),
    ] {
        bytes.extend_from_slice(&word.to_le_bytes());
    }
    if map_header {
        bytes.extend_from_slice(&flags.to_le_bytes());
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

type Record = (u32, u8, u32);

/// The ruleset, the v1 flags word and the order records of a world.
fn campaign_records(world: &World) -> (u32, u32, Vec<Record>) {
    if let Some(campaign) = world.campaign() {
        let flags = if campaign.difficulty() == Difficulty::Historical {
            HISTORICAL_FLAG
        } else {
            0
        } | if campaign.careers_enabled() {
            CAREER_FLAG
        } else {
            0
        } | if campaign.trade_enabled() {
            TRADE_FLAG
        } else {
            0
        } | if campaign.state_enabled() {
            STATE_FLAG
        } else {
            0
        } | if campaign.justice_enabled() {
            JUSTICE_FLAG
        } else {
            0
        } | if campaign.rumors_enabled() {
            RUMOR_FLAG
        } else {
            0
        } | if campaign.unrest_enabled() {
            UNREST_FLAG
        } else {
            0
        } | if campaign.polity_enabled() {
            POLITY_FLAG
        } else {
            0
        } | if campaign.council_enabled() {
            COUNCIL_FLAG
        } else {
            0
        } | if campaign.rebellion_enabled() {
            REBELLION_FLAG
        } else {
            0
        } | if campaign.diplomacy_enabled() {
            DIPLOMACY_FLAG
        } else {
            0
        } | if campaign.migration_enabled() {
            MIGRATION_FLAG
        } else {
            0
        } | if campaign.funerals_enabled() {
            FUNERAL_FLAG
        } else {
            0
        } | if campaign.floods_enabled() {
            FLOOD_FLAG
        } else {
            0
        } | if campaign.spoilage_enabled() {
            SPOILAGE_FLAG
        } else {
            0
        } | if campaign.epidemics_enabled() {
            EPIDEMIC_FLAG
        } else {
            0
        } | if campaign.volcano_enabled() {
            VOLCANO_FLAG
        } else {
            0
        } | if campaign.fire_enabled() {
            FIRE_FLAG
        } else {
            0
        } | if campaign.damage_enabled() {
            DAMAGE_FLAG
        } else {
            0
        } | if campaign.aftermath_enabled() {
            AFTERMATH_FLAG
        } else {
            0
        } | if campaign.economy_enabled() {
            ECONOMY_FLAG
        } else {
            0
        };
        let mut version = if campaign.economy_enabled() {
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
        version = version.max(match campaign.map_rules() {
            MapRules::Original => DAILY_RULESET,
            MapRules::Archipelago => ARCHIPELAGO_RULESET,
            MapRules::Varied => VARIED_MAP_RULESET,
            MapRules::Watersheds => WATERSHEDS_RULESET,
            MapRules::RiverClimate => RIVER_CLIMATE_RULESET,
            MapRules::Settlement => SETTLEMENT_RULESET,
        });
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
                    (
                        *tick,
                        CHOICE_TAG,
                        (*person as u32) << 3 | u32::from(*option),
                    )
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
                Input::Found { tile } => (0, FOUNDING_TAG, *tile as u32),
                Input::Build { tick, tile, kind } => {
                    (*tick, BUILD_TAG, (tile * 2 + *kind as usize) as u32)
                }
            })
            .collect();
        (version, flags, records)
    } else {
        (MONTHLY_RULESET, 0, legacy_records(world))
    }
}

fn encode_v2(world: &World) -> Vec<u8> {
    let campaign = world.campaign().expect("v2 saves are campaigns");
    let (version, _, records) = campaign_records(world);
    let options = options_of(world);
    let era = campaign
        .era_bundle()
        .map_or(0, |(_, fingerprint)| fingerprint);
    let settings = u32::from(campaign.difficulty() == Difficulty::Historical)
        | u32::from(campaign.balance_revision()) << V2_REVISION_SHIFT;
    let layers = layer_bits(&options);
    let mut bytes = Vec::with_capacity(V2_HEADER_BYTES + records.len() * ORDER_BYTES + HASH_BYTES);
    bytes.extend_from_slice(MAGIC_V2);
    for word in [
        version,
        layers as u32,
        (layers >> 32) as u32,
        era,
        settings,
        world.seed(),
        world.founders(),
        world.tick(),
    ] {
        bytes.extend_from_slice(&word.to_le_bytes());
    }
    for word in crate::rulebook::fingerprint()
        .into_iter()
        .chain(world.state_digest())
    {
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

/// The layers a campaign was started with.
fn options_of(world: &World) -> CampaignOptions {
    let Some(c) = world.campaign() else {
        return CampaignOptions::default();
    };
    CampaignOptions {
        careers: c.careers_enabled(),
        trade: c.trade_enabled(),
        state: c.state_enabled(),
        justice: c.justice_enabled(),
        rumors: c.rumors_enabled(),
        unrest: c.unrest_enabled(),
        polity: c.polity_enabled(),
        council: c.council_enabled(),
        rebellion: c.rebellion_enabled(),
        diplomacy: c.diplomacy_enabled(),
        migration: c.migration_enabled(),
        funerals: c.funerals_enabled(),
        floods: c.floods_enabled(),
        spoilage: c.spoilage_enabled(),
        epidemics: c.epidemics_enabled(),
        volcano: c.volcano_enabled(),
        fire: c.fire_enabled(),
        damage: c.damage_enabled(),
        aftermath: c.aftermath_enabled(),
        economy: c.economy_enabled(),
        traits: c.traits_enabled(),
        era_rules: c.era_rules_enabled(),
        codes: c.codes_enabled(),
        discoveries: c.discoveries_enabled(),
    }
}

/// The layers in v2 bit order (bit 0 first).
fn layer_list(o: &CampaignOptions) -> [bool; LAYER_COUNT as usize] {
    [
        o.careers,
        o.trade,
        o.state,
        o.justice,
        o.rumors,
        o.unrest,
        o.polity,
        o.council,
        o.rebellion,
        o.diplomacy,
        o.migration,
        o.funerals,
        o.floods,
        o.spoilage,
        o.epidemics,
        o.volcano,
        o.fire,
        o.damage,
        o.aftermath,
        o.economy,
        o.traits,
        o.era_rules,
        o.codes,
        o.discoveries,
    ]
}

fn layer_bits(options: &CampaignOptions) -> u64 {
    layer_list(options)
        .iter()
        .enumerate()
        .fold(0, |bits, (bit, &on)| bits | u64::from(on) << bit)
}

fn options_from_bits(bits: u64) -> CampaignOptions {
    let on = |bit: u32| bits >> bit & 1 == 1;
    let options = CampaignOptions {
        careers: on(0),
        trade: on(1),
        state: on(2),
        justice: on(3),
        rumors: on(4),
        unrest: on(5),
        polity: on(6),
        council: on(7),
        rebellion: on(8),
        diplomacy: on(9),
        migration: on(10),
        funerals: on(11),
        floods: on(12),
        spoilage: on(13),
        epidemics: on(14),
        volcano: on(15),
        fire: on(16),
        damage: on(17),
        aftermath: on(18),
        economy: on(19),
        traits: on(20),
        era_rules: on(21),
        codes: on(22),
        discoveries: on(23),
    };
    debug_assert_eq!(layer_bits(&options), bits & KNOWN_LAYERS);
    options
}

/// Whether a set of layers can come from a game of this ruleset: each layer needs the ruleset that
/// introduced it and the layers it is built on.
fn layers_fit(version: u32, o: &CampaignOptions) -> bool {
    !(o.careers && version < CAREER_RULESET
        || o.trade && (!o.careers || version < TRADE_RULESET)
        || o.state && version < STATE_RULESET
        || o.justice && (!o.state || version < JUSTICE_RULESET)
        || o.rumors && (!o.justice || version < RUMOR_RULESET)
        || o.unrest && (!o.state || version < UNREST_RULESET)
        || o.polity && (!o.unrest || version < POLITY_RULESET)
        || o.council && (!o.polity || version < COUNCIL_RULESET)
        || o.rebellion && (!o.council || version < REBELLION_RULESET)
        || o.diplomacy && (!o.polity || version < DIPLOMACY_RULESET)
        || o.migration && version < MIGRATION_RULESET
        || o.funerals && version < FUNERAL_RULESET
        || o.floods && version < FLOOD_RULESET
        || o.spoilage && version < SPOILAGE_RULESET
        || o.epidemics && version < EPIDEMIC_RULESET
        || o.volcano && version < VOLCANO_RULESET
        || o.fire && version < FIRE_RULESET
        || o.damage && version < DAMAGE_RULESET
        || o.aftermath && version < AFTERMATH_RULESET
        || o.economy && version < ECONOMY_RULESET
        || o.traits && version < ECONOMY_RULESET
        || o.era_rules && !o.council
        || o.codes && !o.council
        || o.discoveries && !o.careers)
}

fn map_rules_of(version: u32) -> MapRules {
    match version {
        SETTLEMENT_RULESET => MapRules::Settlement,
        RIVER_CLIMATE_RULESET => MapRules::RiverClimate,
        WATERSHEDS_RULESET => MapRules::Watersheds,
        VARIED_MAP_RULESET => MapRules::Varied,
        ARCHIPELAGO_RULESET => MapRules::Archipelago,
        _ => MapRules::Original,
    }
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

/// Loads a save of either format; see the module notes.
pub fn restore(bytes: &[u8]) -> Result<World, &'static str> {
    if bytes.len() > MAX_SAVE_BYTES {
        return Err("Tamaño de partida inválido.");
    }
    if bytes.starts_with(MAGIC_V2) {
        restore_v2(bytes)
    } else {
        restore_v1(bytes)
    }
}

fn restore_v2(bytes: &[u8]) -> Result<World, &'static str> {
    if bytes.len() < V2_HEADER_BYTES + HASH_BYTES {
        return Err("Tamaño de partida inválido.");
    }
    let (data, checksum) = bytes.split_at(bytes.len() - HASH_BYTES);
    if Hasher::default().bytes(data).digest_parts() != [word(checksum), word(&checksum[4..])] {
        return Err("Partida dañada.");
    }
    let version = word(&data[8..]);
    let layers = u64::from(word(&data[12..])) | u64::from(word(&data[16..])) << 32;
    let era = word(&data[20..]);
    let settings = word(&data[24..]);
    let seed = word(&data[28..]);
    let founders = word(&data[32..]);
    let target_tick = word(&data[36..]);
    let rules = [word(&data[40..]), word(&data[44..])];
    let digest = [word(&data[48..]), word(&data[52..])];
    let records = &data[V2_HEADER_BYTES..];
    if !(DAILY_RULESET..=SETTLEMENT_RULESET).contains(&version) {
        return Err("La partida pertenece a otra versión de la simulación.");
    }
    if layers & !KNOWN_LAYERS != 0 {
        return Err("La partida usa capas que esta versión del juego no conoce.");
    }
    if settings & !V2_SETTINGS_MASK != 0 {
        return Err("Archivo de partida inválido.");
    }
    let options = options_from_bits(layers);
    if !layers_fit(version, &options) {
        return Err("Archivo de partida inválido.");
    }
    if options.era_rules && era != crate::campaign::era_fingerprint()
        || !options.era_rules && era != 0
    {
        return Err("La partida usa otras reglas de era.");
    }
    if !(TOWN_COUNT as u32..=MAX_LIVING).contains(&founders)
        || !valid_tick(target_tick, END_MONTH * HOURS_PER_MONTH, HOURS_PER_DAY)
        || !records.len().is_multiple_of(ORDER_BYTES)
        || records.len() / ORDER_BYTES > MAX_INPUTS
    {
        return Err("Población o fecha de partida inválida.");
    }
    let difficulty = if settings & V2_HISTORICAL == 0 {
        Difficulty::Gentle
    } else {
        Difficulty::Historical
    };
    let rules_changed = rules != crate::rulebook::fingerprint();
    let replayed = (|| {
        let mut world = World::campaign_with_map_and_options(
            seed,
            founders,
            difficulty,
            map_rules_of(version),
            options,
        );
        world
            .campaign_mut_for_replay()
            .ok_or("Archivo de partida inválido.")?
            .set_balance_revision((settings >> V2_REVISION_SHIFT) as u8)?;
        for encoded in records.chunks_exact(ORDER_BYTES) {
            let tick = word(encoded);
            if !valid_tick(tick, target_tick, HOURS_PER_DAY) || tick < world.tick() {
                return Err("Fecha de orden inválida.");
            }
            advance_to(&mut world, tick)?;
            apply(
                &mut world,
                version,
                true,
                false,
                tick,
                encoded[4],
                word(&encoded[5..]) as usize,
            )?;
        }
        advance_to(&mut world, target_tick)?;
        Ok(world)
    })();
    match replayed {
        Ok(world) if world.state_digest() == digest => Ok(world),
        _ if rules_changed => Err(RULES_CHANGED),
        Ok(_) => Err(REPLAY_DIVERGED),
        Err(error) => Err(error),
    }
}

fn restore_v1(bytes: &[u8]) -> Result<World, &'static str> {
    if bytes.len() < HEADER_BYTES + HASH_BYTES {
        return Err("Tamaño de partida inválido.");
    }
    let (data, checksum) = bytes.split_at(bytes.len() - HASH_BYTES);
    if !data.starts_with(MAGIC) {
        return Err("Archivo de partida inválido.");
    }
    // Every bit of the v1 version word has a meaning (ruleset, traits, codes, era rules,
    // discoveries, era fingerprint and balance revision), so no bit can be unknown here; anything
    // newer is written as v2.
    let raw_version = word(&data[8..]);
    let version = raw_version & VERSION_MASK;
    let record_bytes = match version {
        1 => LEGACY_ORDER_BYTES, // Rules still match for games with only harvest decrees.
        2
        | MONTHLY_RULESET
        | DAILY_RULESET
        | SUPPLY_RULESET
        | WELL_RULESET
        | RELOCATION_RULESET
        | SHIPPING_RULESET
        | CARD_RULESET
        | CAREER_RULESET
        | TRADE_RULESET
        | STATE_RULESET
        | JUSTICE_RULESET
        | RUMOR_RULESET
        | UNREST_RULESET
        | POLITY_RULESET
        | COUNCIL_RULESET
        | REBELLION_RULESET
        | DIPLOMACY_RULESET
        | MIGRATION_RULESET
        | FUNERAL_RULESET
        | FLOOD_RULESET
        | SPOILAGE_RULESET
        | EPIDEMIC_RULESET
        | VOLCANO_RULESET
        | FIRE_RULESET
        | DAMAGE_RULESET
        | AFTERMATH_RULESET
        | LINEAGE_RULESET
        | ECONOMY_RULESET
        | ARCHIPELAGO_RULESET
        | VARIED_MAP_RULESET
        | WATERSHEDS_RULESET
        | RIVER_CLIMATE_RULESET
        | SETTLEMENT_RULESET => ORDER_BYTES,
        _ => return Err("La partida pertenece a otra versión de la simulación."),
    };
    let map_header = version >= ARCHIPELAGO_RULESET;
    let header_bytes = if map_header {
        MAP_HEADER_BYTES
    } else {
        HEADER_BYTES
    };
    let records = data
        .get(header_bytes..)
        .ok_or("Archivo de partida inválido.")?;
    if !records.len().is_multiple_of(record_bytes) {
        return Err("Archivo de partida inválido.");
    }
    if Hasher::default().bytes(data).digest_parts() != [word(checksum), word(&checksum[4..])] {
        return Err("Partida dañada.");
    }
    let seed = word(&data[12..]);
    let raw_founders = word(&data[16..]);
    let daily = version >= DAILY_RULESET;
    // The development branch also used versions 9–13 without optional layers.
    // Main used v13 for justice, which requires the state and justice flags.
    let version = if (TOWN_COUNT as u32..=MAX_LIVING).contains(&(raw_founders & !HISTORICAL_FLAG)) {
        match version {
            CARD_RULESET
                if !records
                    .chunks_exact(ORDER_BYTES)
                    .any(|r| r[4] == CHOICE_TAG) =>
            {
                ARCHIPELAGO_RULESET
            }
            CAREER_RULESET => VARIED_MAP_RULESET,
            TRADE_RULESET => WATERSHEDS_RULESET,
            STATE_RULESET => RIVER_CLIMATE_RULESET,
            JUSTICE_RULESET => SETTLEMENT_RULESET,
            _ => version,
        }
    } else {
        version
    };
    let (founders, flags) = if map_header {
        (raw_founders, word(&data[HEADER_BYTES..]))
    } else if version >= ARCHIPELAGO_RULESET {
        (
            raw_founders & !HISTORICAL_FLAG,
            raw_founders & HISTORICAL_FLAG,
        )
    } else if daily {
        (raw_founders & !FLAGS, raw_founders & FLAGS)
    } else {
        (raw_founders, 0)
    };
    if flags & !FLAGS != 0 {
        return Err("Archivo de partida inválido.");
    }
    let careers = flags & CAREER_FLAG != 0;
    let trade = flags & TRADE_FLAG != 0;
    let state = flags & STATE_FLAG != 0;
    let justice = flags & JUSTICE_FLAG != 0;
    let rumors = flags & RUMOR_FLAG != 0;
    let unrest = flags & UNREST_FLAG != 0;
    let polity = flags & POLITY_FLAG != 0;
    let council = flags & COUNCIL_FLAG != 0;
    let rebellion = flags & REBELLION_FLAG != 0;
    let diplomacy = flags & DIPLOMACY_FLAG != 0;
    let migration = flags & MIGRATION_FLAG != 0;
    let funerals = flags & FUNERAL_FLAG != 0;
    let floods = flags & FLOOD_FLAG != 0;
    let spoilage = flags & SPOILAGE_FLAG != 0;
    let epidemics = flags & EPIDEMIC_FLAG != 0;
    let volcano = flags & VOLCANO_FLAG != 0;
    let fire = flags & FIRE_FLAG != 0;
    let damage = flags & DAMAGE_FLAG != 0;
    let aftermath = flags & AFTERMATH_FLAG != 0;
    let economy = flags & ECONOMY_FLAG != 0;
    let traits = raw_version & TRAITS_FLAG != 0;
    let era_rules = raw_version & ERA_RULES_FLAG != 0;
    let fingerprint = (raw_version & ERA_FINGERPRINT_MASK) >> ERA_FINGERPRINT_SHIFT;
    if era_rules && fingerprint != crate::campaign::era_fingerprint()
        || !era_rules && fingerprint != 0
    {
        return Err("La partida usa otras reglas de era.");
    }
    let codes = raw_version & CODES_FLAG != 0;
    let discoveries = raw_version & DISCOVERY_FLAG != 0;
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
        era_rules,
        codes,
        discoveries,
    };
    if !layers_fit(version, &options) {
        return Err("Archivo de partida inválido.");
    }
    let difficulty = if flags & HISTORICAL_FLAG == 0 {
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
        || records.len() / record_bytes > max_orders
    {
        return Err("Población o fecha de partida inválida.");
    }

    let mut world = if daily {
        let mut world = World::campaign_with_map_and_options(
            seed,
            founders,
            difficulty,
            map_rules_of(version),
            options,
        );
        let revision = ((raw_version & REVISION_MASK) >> REVISION_SHIFT) as u8;
        world
            .campaign_mut_for_replay()
            .ok_or("Archivo de partida inválido.")?
            .set_balance_revision(revision)?;
        world
    } else {
        World::new(seed, founders)
    };
    for encoded in records.chunks_exact(record_bytes) {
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
        let tag = if !map_header && version == SETTLEMENT_RULESET {
            match tag {
                11 => FOUNDING_TAG,
                12 => BUILD_TAG,
                _ => tag,
            }
        } else {
            tag
        };
        apply(
            &mut world,
            version,
            daily,
            record_bytes == LEGACY_ORDER_BYTES,
            tick,
            tag,
            target,
        )?;
    }
    advance_to(&mut world, target_tick)?;
    Ok(world)
}

/// Carries out one saved order. `modern` is false only for the six-byte orders of version 1
/// saves, which predate the life choices of tags 2 and 3.
fn apply(
    world: &mut World,
    version: u32,
    daily: bool,
    legacy_bytes: bool,
    tick: u32,
    tag: u8,
    target: usize,
) -> Result<(), &'static str> {
    let record_bytes = if legacy_bytes {
        LEGACY_ORDER_BYTES
    } else {
        ORDER_BYTES
    };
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
        CHOICE_TAG if version >= CARD_RULESET => world.choose_card(target >> 3, target & 7)?,
        9 if version >= RELOCATION_RULESET => {
            world.relocate_household(target / TOWN_COUNT, target % TOWN_COUNT)?;
        }
        10 if version >= SHIPPING_RULESET => {
            world.send_sea_grain(target / TOWN_COUNT, target % TOWN_COUNT)?;
        }
        201 if daily && version >= LINEAGE_RULESET => world.follow(target)?,
        FOUNDING_TAG if version >= SETTLEMENT_RULESET && tick == 0 => world.found_puerto(target)?,
        BUILD_TAG if version >= SETTLEMENT_RULESET => {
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
    Ok(())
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
            let bytes = encode_v1(&old);
            assert_eq!(word(&bytes[8..]), version);
            let restored = restore(&bytes).unwrap();
            assert_eq!(restored.campaign().unwrap().terrain(), &terrain);
            assert_eq!(restored.towns(), old.towns());
            assert_eq!(encode_v1(&restored), bytes);
        }
    }

    #[test]
    fn old_river_towns_still_replay_their_drought_orders() {
        let mut old = World::campaign_with_map(42, 100, Difficulty::Gentle, MapRules::Watersheds);
        let mut current =
            World::new_seeded_campaign(42, 100, Difficulty::Gentle, CampaignOptions::default());
        assert_eq!(
            old.campaign().unwrap().terrain(),
            current.campaign().unwrap().terrain()
        );
        assert!(current.decree(0, Decree::Drought).is_err());
        old.decree(0, Decree::Drought).unwrap();
        old.advance_day();
        let bytes = encode_v1(&old);
        assert_eq!(word(&bytes[8..]), WATERSHEDS_RULESET);
        let restored = restore(&bytes).unwrap();
        assert!(restored.towns()[0].drought());
        assert_eq!(restored.towns(), old.towns());
    }

    #[test]
    fn restores_seeded_development_saves_with_their_original_map_rules() {
        for (map_rules, branch_version) in [
            (MapRules::Archipelago, 9_u32),
            (MapRules::Varied, 10),
            (MapRules::Watersheds, 11),
            (MapRules::RiverClimate, 12),
            (MapRules::Settlement, 13),
        ] {
            let mut original =
                World::campaign_with_map(42, 1_100, Difficulty::Historical, map_rules);
            if map_rules == MapRules::Settlement {
                let campaign = original.campaign().unwrap();
                let center = campaign
                    .founding_sites()
                    .iter()
                    .enumerate()
                    .find(|&(tile, &valid)| {
                        valid && campaign.terrain().water_access(tile).unwrap().river == Some(1)
                    })
                    .unwrap()
                    .0;
                original.found_puerto(center).unwrap();
                let campaign = original.campaign().unwrap();
                let cell = (0..campaign.terrain().tiles.len())
                    .find(|&tile| campaign.work_bonus(tile, WorkKind::Farm).is_ok())
                    .unwrap();
                original.build_puerto(cell, WorkKind::Farm).unwrap();
            }
            original.send_sea_grain(0, 3).unwrap();
            original.advance_day();
            let mut branch_save = encode_v1(&original);
            branch_save.truncate(branch_save.len() - HASH_BYTES);
            branch_save.drain(HEADER_BYTES..MAP_HEADER_BYTES);
            branch_save[8..12].copy_from_slice(&branch_version.to_le_bytes());
            branch_save[16..20].copy_from_slice(&(1_100 | HISTORICAL_FLAG).to_le_bytes());
            for record in branch_save[HEADER_BYTES..].chunks_exact_mut(ORDER_BYTES) {
                record[4] = match record[4] {
                    FOUNDING_TAG => 11,
                    BUILD_TAG => 12,
                    tag => tag,
                };
            }
            let checksum = Hasher::default().bytes(&branch_save).digest_parts();
            for part in checksum {
                branch_save.extend_from_slice(&part.to_le_bytes());
            }
            let restored = restore(&branch_save).unwrap();
            assert_eq!(restored.campaign().unwrap().map_rules(), map_rules);
            assert_eq!(restored.towns(), original.towns());
            assert_eq!(
                restored.campaign().unwrap().works(),
                original.campaign().unwrap().works()
            );
            assert_eq!(encode_v1(&restored), encode_v1(&original));
        }
    }

    #[test]
    fn seeded_saves_round_trip_with_large_populations_and_main_layers() {
        let options = CampaignOptions {
            careers: true,
            trade: true,
            state: true,
            economy: true,
            ..CampaignOptions::default()
        };
        let mut world = World::new_seeded_campaign(42, 2_300, Difficulty::Historical, options);
        world.send_sea_grain(0, 3).unwrap();
        for _ in 0..30 {
            world.advance_day();
        }
        let save = encode(&world);
        let restored = restore(&save).unwrap();
        let campaign = restored.campaign().unwrap();
        assert_eq!(restored.founders(), 2_300);
        assert_eq!(campaign.map_rules(), MapRules::Settlement);
        assert!(campaign.trade_enabled() && campaign.state_enabled() && campaign.economy_enabled());
        assert_eq!(restored.towns(), world.towns());
        assert!(campaign.events().eq(world.campaign().unwrap().events()));
        assert_eq!(encode(&restored), save);
    }

    fn v2_game(days: u32) -> World {
        let options = CampaignOptions {
            era_rules: true,
            discoveries: true,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(7, 1_100, Difficulty::Historical, options);
        world
            .use_balance_revision(crate::campaign::LATEST_REVISION)
            .unwrap();
        world.send_sea_grain(0, 3).unwrap();
        for _ in 0..days {
            world.advance_day();
        }
        world
    }

    /// The v2 save with one header word replaced, sealed again so only that word can refuse it.
    fn v2_with(bytes: &[u8], offset: usize, value: u32) -> Vec<u8> {
        let mut data = bytes[..bytes.len() - HASH_BYTES].to_vec();
        data[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        for part in Hasher::default().bytes(&data).digest_parts() {
            data.extend_from_slice(&part.to_le_bytes());
        }
        data
    }

    #[test]
    fn campaigns_save_as_v2_and_replay_to_the_same_world() {
        let world = v2_game(90);
        let bytes = encode(&world);
        assert!(bytes.starts_with(MAGIC_V2));
        assert_eq!(word(&bytes[48..]), world.state_digest()[0]);
        let restored = restore(&bytes).unwrap();
        let campaign = restored.campaign().unwrap();
        assert!(campaign.era_rules_enabled() && campaign.discoveries_enabled());
        assert_eq!(
            campaign.balance_revision(),
            crate::campaign::LATEST_REVISION
        );
        assert_eq!(campaign.difficulty(), Difficulty::Historical);
        assert_eq!(restored.state_digest(), world.state_digest());
        assert_eq!(encode(&restored), bytes);
    }

    #[test]
    fn a_v1_save_loads_and_saves_again_as_v2() {
        let world = v2_game(30);
        let old = encode_v1(&world);
        assert!(old.starts_with(MAGIC));
        let loaded = restore(&old).unwrap();
        assert_eq!(loaded.state_digest(), world.state_digest());
        let new = encode(&loaded);
        assert!(new.starts_with(MAGIC_V2));
        assert_eq!(restore(&new).unwrap().state_digest(), world.state_digest());
    }

    #[test]
    fn the_v2_layer_word_has_room_and_refuses_unknown_layers() {
        assert_eq!(KNOWN_LAYERS.count_ones(), LAYER_COUNT);
        assert!(
            LAYER_COUNT <= 64 - 40,
            "at least 40 free bits for future layers"
        );
        let bytes = encode(&v2_game(1));
        let high = word(&bytes[16..]);
        assert_eq!(high, 0);
        assert_eq!(
            restore(&v2_with(&bytes, 16, 1)).err(),
            Some("La partida usa capas que esta versión del juego no conoce.")
        );
        // Discoveries without careers cannot come from any game.
        let low = word(&bytes[12..]) & !1;
        assert_eq!(
            restore(&v2_with(&bytes, 12, low)).err(),
            Some("Archivo de partida inválido.")
        );
    }

    #[test]
    fn a_v2_save_that_replays_into_another_world_is_refused() {
        let bytes = encode(&v2_game(30));
        let digest = word(&bytes[48..]);
        assert_eq!(
            restore(&v2_with(&bytes, 48, digest ^ 1)).err(),
            Some(REPLAY_DIVERGED)
        );
    }

    #[test]
    fn changed_rules_only_refuse_a_save_whose_world_changed() {
        let bytes = encode(&v2_game(30));
        let rules = word(&bytes[40..]);
        // Other rules, same world: the save still loads.
        let other_rules = v2_with(&bytes, 40, rules ^ 1);
        assert!(restore(&other_rules).is_ok());
        // Other rules and another world: the message says the rules changed.
        let digest = word(&bytes[48..]);
        assert_eq!(
            restore(&v2_with(&other_rules, 48, digest ^ 1)).err(),
            Some(RULES_CHANGED)
        );
    }

    #[test]
    fn a_v2_save_from_other_era_rules_or_a_damaged_file_is_refused() {
        let bytes = encode(&v2_game(1));
        let era = word(&bytes[20..]);
        assert_eq!(
            restore(&v2_with(&bytes, 20, era ^ 1)).err(),
            Some("La partida usa otras reglas de era.")
        );
        let mut damaged = bytes.clone();
        damaged[V2_HEADER_BYTES] ^= 1;
        assert_eq!(restore(&damaged).err(), Some("Partida dañada."));
        assert_eq!(
            restore(&bytes[..V2_HEADER_BYTES]).err(),
            Some("Tamaño de partida inválido.")
        );
    }
}
