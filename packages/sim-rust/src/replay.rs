//! Versioned command log. Restore by replaying inputs against the same rules.

use crate::calendar::{HOURS_PER_DAY, HOURS_PER_MONTH};
use crate::campaign::{
    Activity, CampaignOptions, Difficulty, Input, Owner, Post, WorkKind, MAX_INPUTS,
};
use crate::demo_world::{Decree, LifeAction, World, END_MONTH, MAX_LIVING, MAX_TOWNS, TOWN_COUNT};
use crate::hash::Hasher;
use crate::terrain::MapRules;

mod format2;
mod loading;
pub use format2::{Fidelity, PSYCHE_LEVEL};
pub use loading::Loading;
use loading::Orders;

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
const LEGACY_ORDER_BYTES: usize = 6;
const ORDER_BYTES: usize = 9;
const HASH_BYTES: usize = 8;
const CHOICE_TAG: u8 = 11;
const FOUNDING_TAG: u8 = 202;
const BUILD_TAG: u8 = 203;
/// A career choice in a game with the land layer: nine ladders do not fit the 3 bits of tag 12.
const LAND_CAREER_TAG: u8 = 204;
/// A career choice in a game with office ladders: nineteen ladders need 5 bits.
const OFFICE_CAREER_TAG: u8 = 205;
/// Government orders (`posito.rs`, `mint.rs`, `charters.rs`). Each needs its layer, which only
/// layout 2 can record, so no older save holds these tags.
const POSITO_ORDER_TAG: u8 = 206;
const MINT_ORDER_TAG: u8 = 207;
const CHARTER_ORDER_TAG: u8 = 208;
/// The followed life's year (option `choices`): `person << 7 | leaning << 1 | on`, and `person`.
const LEAN_TAG: u8 = 209;
/// A moment answered: `person << 3 | option`, 7 when character decides.
const ANSWER_TAG: u8 = 210;
const BY_CHARACTER: usize = 7;
const BEGIN_TAG: u8 = 211;
/// A kind of moment left to character: `person << 2 | kind << 1 | on`.
const DELEGATE_TAG: u8 = 212;
/// Shares of a town's hands (`hands.rs`), each in tens of permille: town, sea, woods, works and watch
/// from the top bits down (4 + 4 × 7 bits); the fields are what is left.
const HANDS_TAG: u8 = 213;
/// Forced labour: `town << 1 | on`.
const FORCE_TAG: u8 = 214;
/// A post given (`posts.rs`): `person << 7 | town << 3 | post`, and taken back: `town << 3 | post`.
const NAME_TAG: u8 = 215;
const DISMISS_TAG: u8 = 216;
/// A kind of moment after the first two left to character: `person << 4 | kind << 1 | on`.
const DELEGATE_WIDE_TAG: u8 = 217;
/// `peer << 4 | act`: the person is the followed one. 220 to 222 are spoken for: childhood.
const TALK_TAG: u8 = 228;
/// `peer << 1 | on`.
const SEE_TAG: u8 = 229;
/// `person << 1 | on`: visits, whose kind does not fit in the tags above.
const DELEGATE_VISIT_TAG: u8 = 230;
/// How the followed life finds food and what it does if left alone: the place in `Fend::ALL`.
const FEND_TAG: u8 = 232;
/// The same for offers, rents and customs, `person << 4 | place << 1 | on`: the place counts from `Deal`.
const DELEGATE_DEAL_TAG: u8 = 231;
/// The same for the workshop they run, `person << 4 | on`.
const DELEGATE_SHOP_TAG: u8 = 233;
const DEAL_KINDS: [crate::campaign::MomentKind; 3] = [
    crate::campaign::MomentKind::Deal,
    crate::campaign::MomentKind::Rent,
    crate::campaign::MomentKind::Custom,
];
/// Workshops (goods rules): `town << 3 | kind << 1 | open`, and brewing forbidden `town << 1 | on`.
const WORKSHOP_TAG: u8 = 218;
const BAN_TAG: u8 = 219;
/// Waiting to be born to this mother, and going on after this person died small (`childhood.rs`).
const EXPECT_TAG: u8 = 220;
const CARRY_ON_TAG: u8 = 221;
/// Leaving to character a kind that only comes to children, counted from the first of them.
const DELEGATE_YOUNG_TAG: u8 = 222;
/// Waiting for the next birth of a town, whoever the mother (`childhood.rs`).
const EXPECT_NEXT_TAG: u8 = 223;
/// Property (`holdings/trade.rs`): `holding << 16 | buyer` to sell and to buy, `holding << 16 |
/// rent` for a rent, and `holding << 2 | answer` to a tenant who owes.
const SELL_TAG: u8 = 224;
const BUY_TAG: u8 = 225;
const RENT_TAG: u8 = 226;
const ARREARS_TAG: u8 = 227;
const MAX_ORDERS: usize = TOWN_COUNT * (END_MONTH as usize / 6) + END_MONTH as usize;
pub const MAX_SAVE_BYTES: usize = format2::MAX_HEADER_BYTES + MAX_INPUTS * ORDER_BYTES + HASH_BYTES;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order {
    pub tick: u32,
    pub town: usize,
    pub decree: Decree,
}

/// What both save layouts record about a game: ruleset, layer flags and the ordered commands.
struct Parts {
    version: u32,
    flags: u32,
    records: Vec<(u32, u8, u32)>,
}

fn parts(world: &World) -> Parts {
    let (version, flags, records) = if let Some(campaign) = world.campaign() {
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
        let land = campaign.land_enabled();
        let offices = campaign.offices_enabled();
        let pair_base = pair_base(campaign.charters_enabled());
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
                    (*tick, 6, (from * pair_base + to) as u32)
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
                Input::Posito { tick, town } => (*tick, POSITO_ORDER_TAG, *town as u32),
                Input::Mint { tick, town } => (*tick, MINT_ORDER_TAG, *town as u32),
                Input::Charter { tick, town } => (*tick, CHARTER_ORDER_TAG, *town as u32),
                Input::Hands {
                    tick,
                    town,
                    targets,
                } => (
                    *tick,
                    HANDS_TAG,
                    targets[1..]
                        .iter()
                        .fold(*town as u32, |word, share| (word << 7) | (share / 10)),
                ),
                Input::ForceLabour { tick, town, on } => {
                    (*tick, FORCE_TAG, (*town as u32) << 1 | u32::from(*on))
                }
                Input::Workshop {
                    tick,
                    town,
                    kind,
                    open,
                } => (
                    *tick,
                    WORKSHOP_TAG,
                    (*town as u32) << 3 | (*kind as u32) << 1 | u32::from(*open),
                ),
                Input::BanBrewing { tick, town, on } => {
                    (*tick, BAN_TAG, (*town as u32) << 1 | u32::from(*on))
                }
                Input::Name {
                    tick,
                    town,
                    post,
                    person,
                } => (
                    *tick,
                    NAME_TAG,
                    (*person as u32) << 7 | (*town as u32) << 3 | *post as u32,
                ),
                Input::Dismiss { tick, town, post } => {
                    (*tick, DISMISS_TAG, (*town as u32) << 3 | *post as u32)
                }
                Input::Lean {
                    tick,
                    person,
                    leaning,
                    on,
                } => (
                    *tick,
                    LEAN_TAG,
                    (*person as u32) << 7 | u32::from(*leaning) << 1 | u32::from(*on),
                ),
                Input::Begin { tick, person } => (*tick, BEGIN_TAG, *person as u32),
                Input::Answer {
                    tick,
                    person,
                    option,
                } => (
                    *tick,
                    ANSWER_TAG,
                    (*person as u32) << 3 | option.map_or(BY_CHARACTER as u32, u32::from),
                ),
                Input::Delegate {
                    tick,
                    person,
                    kind,
                    on,
                } => {
                    if *kind == crate::campaign::MomentKind::Visit {
                        let order = (*person as u32) << 1 | u32::from(*on);
                        return (*tick, DELEGATE_VISIT_TAG, order);
                    }
                    if *kind == crate::campaign::MomentKind::Shop {
                        let order = (*person as u32) << 4 | u32::from(*on);
                        return (*tick, DELEGATE_SHOP_TAG, order);
                    }
                    if let Some(place) = DEAL_KINDS.iter().position(|known| known == kind) {
                        let order = (place as u32) << 1 | u32::from(*on);
                        return (*tick, DELEGATE_DEAL_TAG, (*person as u32) << 4 | order);
                    }
                    let young = crate::campaign::MomentKind::YOUNG;
                    if let Some(place) = young.iter().position(|known| known == kind) {
                        let order = (place as u32) << 1 | u32::from(*on);
                        return (*tick, DELEGATE_YOUNG_TAG, (*person as u32) << 4 | order);
                    }
                    let (tag, shift) = if (*kind as u32) < 2 {
                        (DELEGATE_TAG, 2)
                    } else {
                        (DELEGATE_WIDE_TAG, 4)
                    };
                    let order = (*kind as u32) << 1 | u32::from(*on);
                    (*tick, tag, (*person as u32) << shift | order)
                }
                Input::Fend { tick, choice, .. } => (*tick, FEND_TAG, choice.place()),
                Input::Talk {
                    tick, peer, act, ..
                } => (*tick, TALK_TAG, (*peer as u32) << 4 | *act as u32),
                Input::See { tick, peer, on, .. } => {
                    (*tick, SEE_TAG, (*peer as u32) << 1 | u32::from(*on))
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
                    if offices {
                        (
                            *tick,
                            OFFICE_CAREER_TAG,
                            (*person as u32) << 5 | u32::from(*track),
                        )
                    } else if land {
                        (
                            *tick,
                            LAND_CAREER_TAG,
                            (*person as u32) << 4 | u32::from(*track),
                        )
                    } else {
                        (*tick, 12, (*person as u32) << 3 | u32::from(*track))
                    }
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
                    (*tick, 9, (resident * pair_base + destination) as u32)
                }
                Input::Sell {
                    tick,
                    holding,
                    buyer,
                } => (*tick, SELL_TAG, (holding << 16 | buyer) as u32),
                Input::Buy {
                    tick,
                    holding,
                    buyer,
                } => (*tick, BUY_TAG, (holding << 16 | buyer) as u32),
                Input::Rent {
                    tick,
                    holding,
                    rent,
                } => (*tick, RENT_TAG, (*holding as u32) << 16 | u32::from(*rent)),
                Input::Arrears {
                    tick,
                    holding,
                    answer,
                } => (*tick, ARREARS_TAG, (*holding as u32) << 2 | *answer as u32),
                Input::Expect { tick, mother } => (*tick, EXPECT_TAG, *mother as u32),
                Input::ExpectNext { tick, town } => (*tick, EXPECT_NEXT_TAG, *town as u32),
                Input::CarryOn { tick, person } => (*tick, CARRY_ON_TAG, *person as u32),
                Input::Follow { tick, person } => {
                    version = version.max(LINEAGE_RULESET);
                    (*tick, 201, *person as u32)
                }
                Input::Sail { tick, from, to } => {
                    version = version.max(SHIPPING_RULESET);
                    (*tick, 10, (from * pair_base + to) as u32)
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
    };
    Parts {
        version,
        flags,
        records,
    }
}

/// Writes a save. Campaigns use layout 2 (`replay/format2.rs`): its own flag word, the
/// fingerprint of the rules and a digest of the world reached. Monthly worlds keep the old layout.
pub fn encode(world: &World) -> Vec<u8> {
    if world.campaign().is_some() {
        format2::write(world, &parts(world))
    } else {
        encode_legacy(world)
    }
}

/// Writes a save in the layout used before format 2 (every bit of its version word is taken).
/// Kept so tests can forge old saves and check how the reader treats them.
pub fn encode_legacy(world: &World) -> Vec<u8> {
    let Parts {
        version,
        flags,
        records,
    } = parts(world);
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

/// Orders between two towns are saved as one number, `from * base + to`. Games without town
/// charters have five towns and keep base five, so their saves read as they always did.
fn pair_base(charters: bool) -> usize {
    if charters {
        MAX_TOWNS
    } else {
        TOWN_COUNT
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

/// Loads a save of either layout and replays it.
pub fn restore(bytes: &[u8]) -> Result<World, &'static str> {
    restore_checked(bytes).map(|(world, _)| world)
}

/// Loads a save and says whether it reached the same world it was saved in (format 2 records a
/// digest of it; older saves cannot tell).
pub fn restore_checked(bytes: &[u8]) -> Result<(World, Fidelity), &'static str> {
    let mut loading = Loading::new(bytes)?;
    while !loading.step()? {}
    loading.finish()
}

/// A save's header, read from either layout, and its command records.
struct Save<'a> {
    version: u32,
    /// The layout tags founding and building as 202 and 203 (every map-header save and format 2).
    map_tags: bool,
    record_bytes: usize,
    records: &'a [u8],
    flags: u32,
    traits: bool,
    codes: bool,
    era_rules: bool,
    /// The era fingerprint the save recorded (0 without the era-rules layer).
    era_fingerprint: u32,
    discoveries: bool,
    /// Land careers; only layout 2 can record it.
    land: bool,
    /// Office careers (needs land); only layout 2 can record it.
    offices: bool,
    /// Late techniques and eras 4 to 7 (needs discoveries); only layout 2 can record it.
    later_eras: bool,
    /// The letters ladder (needs discoveries); only layout 2 can record it.
    letters: bool,
    /// Politics: ruler agendas and merchants who count tariffs (needs the council); only layout 2
    /// can record it.
    politics: bool,
    /// Learned health (needs the letters ladder); only layout 2 can record it.
    learned_health: bool,
    /// Treasury rules (needs the state); only layout 2 can record it.
    treasury: bool,
    /// Municipal granaries; only layout 2 can record it.
    posito: bool,
    hamlets: bool,
    building: bool,
    husbandry: bool,
    wounds: bool,
    /// Accession largesse (needs the polity); only layout 2 can record it.
    largesse: bool,
    charters: bool,
    districts: bool,
    empty_hamlets: bool,
    indexation: bool,
    /// Living ecology; only layout 2 can record it.
    ecology: bool,
    mint: bool,
    price_signal: bool,
    /// Disease ecology (needs epidemics); only layout 2 can record it.
    diseases: bool,
    /// Climate cycles; only layout 2 can record it.
    climate: bool,
    /// Diet; only layout 2 can record it.
    diet: bool,
    /// Credit and debt; only layout 2 can record it.
    credit: bool,
    /// Decisions; only layout 2 can record it.
    choices: bool,
    /// Necessity; only layout 2 can record it.
    necessity: bool,
    /// Hands and posts; only layout 2's second flag word can record them.
    hands: bool,
    posts: bool,
    goods: bool,
    /// Promotions; only layout 2 can record it.
    promotions: bool,
    /// Surprises (needs choices); only layout 2 can record it.
    surprises: bool,
    /// Greed and prudence (needs credit); only layout 2 can record it.
    temper: bool,
    /// Provision (needs the state and the polity); only layout 2 can record it.
    provision: bool,
    /// The inner life of every resident; only layout 2 can record it.
    psyche: bool,
    /// Childhood; only layout 2 can record it.
    childhood: bool,
    childhood_surprises: bool,
    /// Drive; only layout 2 can record it.
    drive: bool,
    /// Era steps; only layout 2 can record it.
    era_steps: bool,
    holdings: bool,
    deals: bool,
    landlords: bool,
    /// Whoever lodges is counted where their hosts move to; only layout 2 can record it.
    lodgers: bool,
    /// Days of remembrance; only layout 2 can record it.
    remembrance: bool,
    bosses: bool,
    /// Daily bread; only layout 2 can record it.
    daily_bread: bool,
    /// Customs; only layout 2 can record it.
    customs: bool,
    /// Local fame; only layout 2 can record it.
    fame: bool,
    /// Ties; only layout 2 can record it.
    ties: bool,
    /// Fending for oneself and shelter; only layout 2 can record them.
    survival: bool,
    refuge: bool,
    /// Lore; only layout 2 can record it.
    lore: bool,
    /// Fish with an owner; only layout 2 can record it.
    fish_trade: bool,
    /// Children and the law; only layout 2 can record it.
    minors: bool,
    revision: u8,
    /// Which rules of surprises; only layout 2 can record it.
    surprise_level: u8,
    /// The last month of the game (`campaign/length.rs`); only layout 2 can record another.
    end_month: u32,
    seed: u32,
    founders: u32,
    target_tick: u32,
}

fn read_legacy(bytes: &[u8]) -> Result<Save<'_>, &'static str> {
    if !(HEADER_BYTES + HASH_BYTES..=MAX_SAVE_BYTES).contains(&bytes.len()) {
        return Err("Tamaño de partida inválido.");
    }
    let (data, checksum) = bytes.split_at(bytes.len() - HASH_BYTES);
    if !data.starts_with(MAGIC) {
        return Err("Archivo de partida inválido.");
    }
    // Every bit of this word is assigned (ruleset, four layer bits, era fingerprint, balance
    // revision), so it has no room for unknown bits: new layers go in format 2's flag word.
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
    let traits = raw_version & TRAITS_FLAG != 0;
    let era_rules = raw_version & ERA_RULES_FLAG != 0;
    let fingerprint = (raw_version & ERA_FINGERPRINT_MASK) >> ERA_FINGERPRINT_SHIFT;
    if era_rules && !crate::campaign::era_fingerprint_known(fingerprint)
        || !era_rules && fingerprint != 0
    {
        return Err("La partida usa otras reglas de era.");
    }
    let codes = raw_version & CODES_FLAG != 0;
    let discoveries = raw_version & DISCOVERY_FLAG != 0;
    Ok(Save {
        version,
        map_tags: map_header,
        record_bytes,
        records,
        flags,
        traits,
        codes,
        era_rules,
        era_fingerprint: fingerprint,
        discoveries,
        land: false,
        offices: false,
        later_eras: false,
        letters: false,
        politics: false,
        learned_health: false,
        treasury: false,
        posito: false,
        hamlets: false,
        building: false,
        husbandry: false,
        wounds: false,
        largesse: false,
        charters: false,
        districts: false,
        empty_hamlets: false,
        indexation: false,
        ecology: false,
        mint: false,
        price_signal: false,
        diseases: false,
        climate: false,
        diet: false,
        credit: false,
        choices: false,
        necessity: false,
        hands: false,
        posts: false,
        goods: false,
        promotions: false,
        surprises: false,
        temper: false,
        provision: false,
        psyche: false,
        childhood: false,
        childhood_surprises: false,
        drive: false,
        era_steps: false,
        holdings: false,
        deals: false,
        landlords: false,
        lodgers: false,
        remembrance: false,
        bosses: false,
        daily_bread: false,
        customs: false,
        fame: false,
        ties: false,
        survival: false,
        refuge: false,
        lore: false,
        fish_trade: false,
        minors: false,
        revision: ((raw_version & REVISION_MASK) >> REVISION_SHIFT) as u8,
        surprise_level: 0,
        end_month: END_MONTH,
        seed,
        founders,
        target_tick: word(&data[20..]),
    })
}

/// The world a save describes on its first day, with its layers and dates checked, ready to replay
/// its commands.
fn begin(save: Save<'_>, expected: Option<format2::Expected>) -> Result<Loading, &'static str> {
    let Save {
        version,
        map_tags,
        record_bytes,
        records,
        flags,
        traits,
        codes,
        era_rules,
        era_fingerprint,
        discoveries,
        land,
        offices,
        later_eras,
        letters,
        politics,
        learned_health,
        treasury,
        posito,
        hamlets,
        building,
        husbandry,
        wounds,
        largesse,
        charters,
        districts,
        empty_hamlets,
        indexation,
        ecology,
        mint,
        price_signal,
        diseases,
        climate,
        diet,
        credit,
        choices,
        necessity,
        hands,
        posts,
        goods,
        promotions,
        surprises,
        temper,
        provision,
        psyche,
        childhood,
        childhood_surprises,
        drive,
        era_steps,
        holdings,
        deals,
        landlords,
        lodgers,
        remembrance,
        bosses,
        daily_bread,
        customs,
        fame,
        ties,
        survival,
        refuge,
        lore,
        fish_trade,
        minors,
        revision,
        surprise_level,
        end_month,
        seed,
        founders,
        target_tick,
    } = save;
    let daily = version >= DAILY_RULESET;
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
        || traits && version < ECONOMY_RULESET
        || era_rules && !council
        || codes && !council
        || discoveries && !careers
        || land && !careers
        || offices && !land
        || later_eras && !discoveries
        || letters && !discoveries
        || politics && !council
        || learned_health && !letters
        || treasury && !state
        || diseases && !epidemics
        || largesse && !polity
        || price_signal && !economy
        || empty_hamlets && !hamlets
        || hands && !(justice && polity && ecology)
        || posts && !hands
        || holdings && !(hands && building)
        || deals && !(holdings && choices)
        || (landlords || lodgers) && !holdings
        || bosses && !(goods && holdings)
        || fish_trade && !land
        || minors && !rumors
        || goods && !(hands && discoveries && letters && economy)
    {
        return Err("Archivo de partida inválido.");
    }
    let difficulty = if flags & HISTORICAL_FLAG == 0 {
        Difficulty::Gentle
    } else {
        Difficulty::Historical
    };
    let cadence = if daily {
        HOURS_PER_DAY
    } else {
        HOURS_PER_MONTH
    };
    let max_orders = if daily { MAX_INPUTS } else { MAX_ORDERS };
    if !(TOWN_COUNT as u32..=MAX_LIVING).contains(&founders)
        || !valid_tick(target_tick, end_month * HOURS_PER_MONTH, cadence)
        || records.len() / record_bytes > max_orders
    {
        return Err("Población o fecha de partida inválida.");
    }

    let world = if daily {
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
            land,
            offices,
            later_eras,
            letters,
            politics,
            learned_health,
            treasury,
            posito,
            hamlets,
            building,
            husbandry,
            wounds,
            largesse,
            charters,
            districts,
            empty_hamlets,
            indexation,
            ecology,
            mint,
            price_signal,
            diseases,
            climate,
            diet,
            credit,
            choices,
            necessity,
            hands,
            posts,
            goods,
            promotions,
            surprises,
            temper,
            provision,
            psyche,
            childhood,
            childhood_surprises,
            drive,
            era_steps,
            holdings,
            deals,
            landlords,
            lodgers,
            remembrance,
            bosses,
            daily_bread,
            customs,
            fame,
            ties,
            survival,
            refuge,
            lore,
            fish_trade,
            minors,
        };
        let map_rules = match version {
            SETTLEMENT_RULESET => MapRules::Settlement,
            RIVER_CLIMATE_RULESET => MapRules::RiverClimate,
            WATERSHEDS_RULESET => MapRules::Watersheds,
            VARIED_MAP_RULESET => MapRules::Varied,
            ARCHIPELAGO_RULESET => MapRules::Archipelago,
            _ => MapRules::Original,
        };
        let mut world =
            World::campaign_with_map_and_options(seed, founders, difficulty, map_rules, options);
        let campaign = world
            .campaign_mut_for_replay()
            .ok_or("Archivo de partida inválido.")?;
        campaign.set_balance_revision(revision)?;
        campaign.set_surprise_level(surprise_level)?;
        world.use_end_month(end_month)?;
        if era_rules {
            world
                .campaign_mut_for_replay()
                .ok_or("Archivo de partida inválido.")?
                .use_era_fingerprint(era_fingerprint)?;
        }
        world
    } else {
        World::new(seed, founders)
    };
    let orders = Orders {
        version,
        daily,
        map_tags,
        land,
        offices,
        pair_base: pair_base(charters),
        cadence,
        record_bytes,
        records: records.to_vec(),
    };
    Ok(Loading::at_start(world, orders, target_tick, expected))
}

/// Summary of the world a save reaches: date, people, money and the shape of the chronicle (day,
/// kind, town, actors and cause of every event; not its wording, so rewording a text does not count
/// as another history). With the inner life on, every mind and what people think of each other
/// too (`campaign/psyche/digest.rs`), and with the law on children what it holds of each. A load that replays into another digest produced another history.
pub fn state_digest(world: &World) -> [u32; 2] {
    let mut hasher = Hasher::default();
    hasher
        .u32(world.tick())
        .u32(world.population() as u32)
        .u32(world.births())
        .u32(world.deaths())
        .u32(u32::from(world.providence()))
        .u32(u32::from(world.generation()));
    for (id, _) in world.people() {
        hasher.u32(id as u32);
    }
    if let Some(campaign) = world.campaign() {
        let coins = campaign.total_coins();
        hasher.u32(coins as u32).u32((coins >> 32) as u32);
        let mut count = 0u32;
        for event in campaign.events() {
            count += 1;
            hasher
                .u32(event.day)
                .u32(event.kind as u32)
                .u32(event.town.map_or(u32::MAX, |town| town as u32))
                .u32(event.cause.map_or(u32::MAX, |cause| cause as u32))
                .u32(event.actors.len() as u32);
            for &actor in &event.actors {
                hasher.u32(actor as u32);
            }
        }
        hasher.u32(count);
        for holding in campaign.holdings() {
            hasher
                .u32(u32::from(holding.condition))
                .u32(holding.rent as u32)
                .u32(u32::from(holding.rent_permille))
                .u32(u32::from(holding.gone));
            for part in &holding.parts {
                let owner = match part.owner {
                    Owner::Person(id) => id as u32,
                    Owner::Town(town) => u32::MAX - 1 - town as u32,
                    Owner::Common => u32::MAX,
                };
                hasher.u32(owner).u32(u32::from(part.permille));
            }
        }
        for told in campaign.roofs_and_debts() {
            hasher.u32(told);
        }
        campaign.write_minds(&mut hasher);
        for told in campaign.what_is_remembered() {
            hasher.u32(told);
        }
        for told in campaign.fish_told() {
            hasher.u32(told);
        }
        for told in campaign.what_is_customary() {
            hasher.u32(told);
        }
        for told in campaign.what_is_told() {
            hasher.u32(told);
        }
        for told in campaign.what_is_on_record() {
            hasher.u32(told);
        }
    } else {
        for entry in world.entries() {
            hasher.u32(entry.month);
        }
    }
    hasher.digest_parts()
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
        let mut current =
            World::new_seeded_campaign(42, 100, Difficulty::Gentle, CampaignOptions::default());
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
            let mut branch_save = encode_legacy(&original);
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
            assert_eq!(encode(&restored), encode(&original));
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
}
