//! Save layout 2 (audit A1 and A3). The old layout packed the ruleset, four layer bits, the era
//! fingerprint and the balance revision into one word with no bit left over, and recorded nothing
//! about the rules or the world it reached, so a change to a data file replayed an old save into
//! another history without warning. Layout 2 gives each value its own word and adds:
//!
//! - a flag word for the layers that did not fit, and since that one filled up, a second;
//! - the fingerprint of every embedded rule file (`rule_files::fingerprint`);
//! - the digest of the world at the moment of saving (`replay::state_digest`).
//!
//! A load replays the commands as before and then compares digests, so the game can tell the
//! player when the history it rebuilt is not the one they saved, and whether the rules changed.
//!
//! Words, little-endian, after the 8-byte magic: ruleset, seed, founders, tick, layer flags,
//! extra flags, era fingerprint, balance revision (its low byte; the next one is the level of the
//! rules of surprises, 0 in games without them or from before it was written), rules fingerprint (2), state digest (2) and,
//! only when a flag says so and always in this order, three optional words: the last month of games
//! longer than 100 years (`LENGTH`), a second flag word (`MORE`, in the first one), and the level of
//! the inner life (`PSYCHE`, in the second one). Then
//! 9-byte command records and the 8-byte checksum, as in the old layout.

use super::{
    state_digest, word, Parts, Save, DAILY_RULESET, FLAGS, HASH_BYTES, MAX_SAVE_BYTES, ORDER_BYTES,
    SETTLEMENT_RULESET,
};
use crate::demo_world::{World, END_MONTH, LONG_END_MONTH};
use crate::hash::Hasher;
use crate::rule_files;

pub(super) const MAGIC: &[u8; 8] = b"STRATAV2";
pub(super) const HEADER_BYTES: usize = 8 + 12 * 4;
/// A header with its three optional words.
pub(super) const MAX_HEADER_BYTES: usize = HEADER_BYTES + 3 * 4;

const TRAITS: u32 = 1;
const CODES: u32 = 1 << 1;
const ERA_RULES: u32 = 1 << 2;
const DISCOVERIES: u32 = 1 << 3;
const LAND: u32 = 1 << 4;
const OFFICES: u32 = 1 << 5;
/// Late techniques and the requirements of eras 4 to 7 (`CampaignOptions::later_eras`).
const LATER_ERAS: u32 = 1 << 6;
/// The letters ladder and literacy (`CampaignOptions::letters`).
const LETTERS: u32 = 1 << 7;
/// Ruler agendas and merchants who count tariffs (`CampaignOptions::politics`).
const POLITICS: u32 = 1 << 8;
/// Reading helps health (`CampaignOptions::learned_health`).
const LEARNED_HEALTH: u32 = 1 << 9;
/// Treasury rules (`CampaignOptions::treasury`).
const TREASURY: u32 = 1 << 10;
/// Municipal granaries (`CampaignOptions::posito`).
const POSITO: u32 = 1 << 11;
/// Hamlets (`CampaignOptions::hamlets`).
const HAMLETS: u32 = 1 << 12;
/// Houses cost coin (`CampaignOptions::building`).
const BUILDING: u32 = 1 << 13;
/// Herds feed their town (`CampaignOptions::husbandry`).
const HUSBANDRY: u32 = 1 << 14;
/// Disaster survivors can be wounded (`CampaignOptions::wounds`).
const WOUNDS: u32 = 1 << 15;
/// Accession largesse (`CampaignOptions::largesse`).
const LARGESSE: u32 = 1 << 16;
/// Hamlets promoted to towns (`CampaignOptions::charters`).
const CHARTERS: u32 = 1 << 17;
/// `CampaignOptions::price_signal`.
const PRICE_SIGNAL: u32 = 1 << 18;
/// A longer game: one more header word holds its last month (`campaign/length.rs`). Bit 19 is left
/// to `arable`, whose branch already writes it.
const LENGTH: u32 = 1 << 20;
/// Minting and inflation (`CampaignOptions::mint`).
const MINT: u32 = 1 << 21;
/// Living ecology (`CampaignOptions::ecology`).
const ECOLOGY: u32 = 1 << 22;
/// Hamlet houses left empty (`CampaignOptions::empty_hamlets`).
const EMPTY_HAMLETS: u32 = 1 << 26;
/// Districts (`CampaignOptions::districts`).
const DISTRICTS: u32 = 1 << 23;
/// Disease ecology (`CampaignOptions::diseases`).
const DISEASES: u32 = 1 << 24;
/// Climate cycles (`CampaignOptions::climate`).
const CLIMATE: u32 = 1 << 27;
/// Diet (`CampaignOptions::diet`).
const DIET: u32 = 1 << 28;
/// Credit and debt (`CampaignOptions::credit`).
const CREDIT: u32 = 1 << 29;
/// Decisions (`CampaignOptions::choices`).
const CHOICES: u32 = 1 << 30;
/// Another flag word follows the header (after the last month of a long game, if any): the
/// first word is full.
const MORE: u32 = 1 << 31;
/// Second flag word. Necessity (`CampaignOptions::necessity`).
const NECESSITY: u32 = 1;
/// Hands and posts (`CampaignOptions::hands`, `CampaignOptions::posts`).
const HANDS: u32 = 1 << 1;
const POSTS: u32 = 1 << 2;
/// Property (`CampaignOptions::holdings`).
const HOLDINGS: u32 = 1 << 3;
/// Goods (`CampaignOptions::goods`).
const GOODS: u32 = 1 << 4;
/// The inner life of every resident (`CampaignOptions::psyche`). One more header word, the last
/// one, holds its level.
const PSYCHE: u32 = 1 << 5;
/// Promotions (`CampaignOptions::promotions`).
const PROMOTIONS: u32 = 1 << 6;
/// Surprises (`CampaignOptions::surprises`).
const SURPRISES: u32 = 1 << 7;
/// Childhood (`CampaignOptions::childhood`).
const CHILDHOOD: u32 = 1 << 8;
/// Drive (`CampaignOptions::drive`).
const DRIVE: u32 = 1 << 9;
/// Era steps (`CampaignOptions::era_steps`).
const ERA_STEPS: u32 = 1 << 10;
/// Greed and prudence (`CampaignOptions::temper`).
const TEMPER: u32 = 1 << 13;
/// Provision (`CampaignOptions::provision`).
const PROVISION: u32 = 1 << 11;
/// Surprises of childhood (`CampaignOptions::childhood_surprises`).
const CHILDHOOD_SURPRISES: u32 = 1 << 12;
/// Ties (`CampaignOptions::ties`).
const TIES: u32 = 1 << 14;
/// Shelter (`CampaignOptions::refuge`) and fending for oneself (`CampaignOptions::survival`).
const REFUGE: u32 = 1 << 19;
const SURVIVAL: u32 = 1 << 18;
/// What every trade teaches (`CampaignOptions::lore`).
const LORE: u32 = 1 << 15;
/// Offers and late rent (`CampaignOptions::deals`).
const DEALS: u32 = 1 << 16;
/// How very old rent debts end (`CampaignOptions::landlords`).
const LANDLORDS: u32 = 1 << 17;
/// Days of remembrance (`CampaignOptions::remembrance`).
const REMEMBRANCE: u32 = 1 << 20;
/// Customs (`CampaignOptions::customs`).
const CUSTOMS: u32 = 1 << 21;
/// Bosses of workshops (`CampaignOptions::bosses`).
const BOSSES: u32 = 1 << 22;
/// Fish with an owner (`CampaignOptions::fish_trade`).
const FISH_TRADE: u32 = 1 << 23;
/// Daily bread (`CampaignOptions::daily_bread`).
const DAILY_BREAD: u32 = 1 << 24;
/// Children and the law (`CampaignOptions::minors`).
const MINORS: u32 = 1 << 25;
<<<<<<< HEAD
/// Thrift in buying grain (`CampaignOptions::thrift`).
const THRIFT: u32 = 1 << 26;
=======
/// Lodgers counted in the house their hosts move to (`CampaignOptions::lodgers`).
const LODGERS: u32 = 1 << 26;
>>>>>>> origin/main
const KNOWN_MORE: u32 = NECESSITY
    | HANDS
    | POSTS
    | HOLDINGS
    | GOODS
    | PSYCHE
    | PROMOTIONS
    | SURPRISES
    | CHILDHOOD
    | DRIVE
    | ERA_STEPS
    | PROVISION
    | TEMPER
    | CHILDHOOD_SURPRISES
    | TIES
    | LORE
    | DEALS
    | LANDLORDS
    | SURVIVAL
    | REFUGE
    | REMEMBRANCE
    | CUSTOMS
    | BOSSES
    | FISH_TRADE
    | DAILY_BREAD
    | MINORS
<<<<<<< HEAD
    | THRIFT;
=======
    | LODGERS;
>>>>>>> origin/main
/// Which of its rules the inner life plays by. A save records it, so later rules can take the next
/// level and still replay the games of this one. Levels 1 and 2 were the layer on trial, before new
/// games had it: their rules are gone, and a save made with `--mente` then is refused instead of
/// replayed into another history. The first level after this one has to keep in `Campaign` the level a
/// game is played by, and archive the `psyche.json` of this one, as surprises do.
pub const PSYCHE_LEVEL: u32 = 3;
/// Indexation (`CampaignOptions::indexation`).
const INDEXATION: u32 = 1 << 25;
const KNOWN_EXTRA: u32 = TRAITS
    | CODES
    | ERA_RULES
    | DISCOVERIES
    | LAND
    | OFFICES
    | LATER_ERAS
    | LETTERS
    | POLITICS
    | LEARNED_HEALTH
    | TREASURY
    | POSITO
    | HAMLETS
    | BUILDING
    | HUSBANDRY
    | WOUNDS
    | LARGESSE
    | CHARTERS
    | LENGTH
    | PRICE_SIGNAL
    | MINT
    | ECOLOGY
    | DISTRICTS
    | DISEASES
    | INDEXATION
    | EMPTY_HAMLETS
    | CLIMATE
    | DIET
    | CREDIT
    | CHOICES
    | MORE;

/// Whether a loaded save rebuilt the world it was saved in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fidelity {
    /// Same world as when it was saved.
    Verified,
    /// Another world, and the rules changed since the save: expected after an update.
    RulesChanged,
    /// Another world under the same rules: a determinism bug.
    Diverged,
    /// A save from before layout 2, which records nothing to compare against.
    Unverified,
}

impl Fidelity {
    /// What the game should tell the player, if anything.
    pub fn notice(self) -> Option<&'static str> {
        match self {
            Fidelity::Verified | Fidelity::Unverified => None,
            Fidelity::RulesChanged => Some(
                "Las reglas del juego cambiaron desde que se guardó esta partida: la historia \
                 cargada no es la misma que la guardada.",
            ),
            Fidelity::Diverged => Some(
                "La partida cargada no coincide con la guardada aunque las reglas son las \
                 mismas. Es un error de la simulación.",
            ),
        }
    }
}

/// What a layout-2 save says about the world it was saved in.
pub(super) struct Expected {
    rules: [u32; 2],
    state: [u32; 2],
}

impl Expected {
    pub(super) fn judge(&self, world: &World) -> Fidelity {
        if state_digest(world) == self.state {
            Fidelity::Verified
        } else if self.rules != rule_files::fingerprint() {
            Fidelity::RulesChanged
        } else {
            Fidelity::Diverged
        }
    }
}

pub(super) fn write(world: &World, parts: &Parts) -> Vec<u8> {
    let campaign = world.campaign().expect("layout 2 holds campaigns");
    let bit = |on: bool, bit: u32| if on { bit } else { 0 };
    let extra = bit(campaign.traits_enabled(), TRAITS)
        | bit(campaign.codes_enabled(), CODES)
        | bit(campaign.era_bundle().is_some(), ERA_RULES)
        | bit(campaign.discoveries_enabled(), DISCOVERIES)
        | bit(campaign.land_enabled(), LAND)
        | bit(campaign.offices_enabled(), OFFICES)
        | bit(campaign.later_eras_enabled(), LATER_ERAS)
        | bit(campaign.letters_enabled(), LETTERS)
        | bit(campaign.politics_enabled(), POLITICS)
        | bit(campaign.learned_health_enabled(), LEARNED_HEALTH)
        | bit(campaign.treasury_enabled(), TREASURY)
        | bit(campaign.posito_enabled(), POSITO)
        | bit(campaign.hamlets_enabled(), HAMLETS)
        | bit(campaign.building_enabled(), BUILDING)
        | bit(campaign.husbandry_enabled(), HUSBANDRY)
        | bit(campaign.wounds_enabled(), WOUNDS)
        | bit(campaign.largesse_enabled(), LARGESSE)
        | bit(campaign.charters_enabled(), CHARTERS)
        | bit(campaign.long_game(), LENGTH)
        | bit(campaign.price_signal_enabled(), PRICE_SIGNAL)
        | bit(campaign.mint_enabled(), MINT)
        | bit(campaign.ecology_enabled(), ECOLOGY)
        | bit(campaign.districts_enabled(), DISTRICTS)
        | bit(campaign.diseases_enabled(), DISEASES)
        | bit(campaign.indexation_enabled(), INDEXATION)
        | bit(campaign.empty_hamlets_enabled(), EMPTY_HAMLETS)
        | bit(campaign.climate_enabled(), CLIMATE)
        | bit(campaign.diet_enabled(), DIET)
        | bit(campaign.credit_enabled(), CREDIT)
        | bit(campaign.choices_enabled(), CHOICES);
    let more = bit(campaign.necessity_enabled(), NECESSITY)
        | bit(campaign.hands_enabled(), HANDS)
        | bit(campaign.posts_enabled(), POSTS)
        | bit(campaign.holdings_enabled(), HOLDINGS)
        | bit(campaign.goods_enabled(), GOODS)
        | bit(campaign.promotions_enabled(), PROMOTIONS)
        | bit(campaign.surprises_enabled(), SURPRISES)
        | bit(campaign.temper_enabled(), TEMPER)
        | bit(campaign.provision_enabled(), PROVISION)
        | bit(campaign.psyche_enabled(), PSYCHE)
        | bit(campaign.childhood_enabled(), CHILDHOOD)
        | bit(campaign.drive_enabled(), DRIVE)
        | bit(campaign.era_steps_enabled(), ERA_STEPS)
        | bit(campaign.childhood_surprises_enabled(), CHILDHOOD_SURPRISES)
        | bit(campaign.ties_enabled(), TIES)
        | bit(campaign.lore_enabled(), LORE)
        | bit(campaign.deals_enabled(), DEALS)
        | bit(campaign.landlords_enabled(), LANDLORDS)
        | bit(campaign.lodgers_enabled(), LODGERS)
        | bit(campaign.survival_enabled(), SURVIVAL)
        | bit(campaign.refuge_enabled(), REFUGE)
        | bit(campaign.remembrance_enabled(), REMEMBRANCE)
        | bit(campaign.customs_enabled(), CUSTOMS)
        | bit(campaign.bosses_enabled(), BOSSES)
        | bit(campaign.fish_trade_enabled(), FISH_TRADE)
        | bit(campaign.daily_bread_enabled(), DAILY_BREAD)
        | bit(campaign.minors_enabled(), MINORS)
        | bit(campaign.thrift_enabled(), THRIFT);
    let extra = extra | bit(more != 0, MORE);
    let era = campaign
        .era_bundle()
        .map_or(0, |(_, fingerprint)| fingerprint);
    let rules = rule_files::fingerprint();
    let state = state_digest(world);
    let mut bytes =
        Vec::with_capacity(MAX_HEADER_BYTES + parts.records.len() * ORDER_BYTES + HASH_BYTES);
    bytes.extend_from_slice(MAGIC);
    for value in [
        parts.version,
        world.seed(),
        world.founders(),
        world.tick(),
        parts.flags,
        extra,
        era,
        u32::from(campaign.balance_revision()) | u32::from(campaign.surprise_level()) << 8,
        rules[0],
        rules[1],
        state[0],
        state[1],
    ] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    if campaign.long_game() {
        bytes.extend_from_slice(&world.end_month().to_le_bytes());
    }
    if more != 0 {
        bytes.extend_from_slice(&more.to_le_bytes());
    }
    if more & PSYCHE != 0 {
        bytes.extend_from_slice(&PSYCHE_LEVEL.to_le_bytes());
    }
    for &(tick, tag, target) in &parts.records {
        bytes.extend_from_slice(&tick.to_le_bytes());
        bytes.push(tag);
        bytes.extend_from_slice(&target.to_le_bytes());
    }
    for part in Hasher::default().bytes(&bytes).digest_parts() {
        bytes.extend_from_slice(&part.to_le_bytes());
    }
    bytes
}

pub(super) fn read(bytes: &[u8]) -> Result<(Save<'_>, Expected), &'static str> {
    if !(HEADER_BYTES + HASH_BYTES..=MAX_SAVE_BYTES).contains(&bytes.len()) {
        return Err("Tamaño de partida inválido.");
    }
    let (data, checksum) = bytes.split_at(bytes.len() - HASH_BYTES);
    if Hasher::default().bytes(data).digest_parts() != [word(checksum), word(&checksum[4..])] {
        return Err("Partida dañada.");
    }
    let at = |index: usize| word(&data[MAGIC.len() + 4 * index..]);
    let version = at(0);
    let extra = at(5);
    if !(DAILY_RULESET..=SETTLEMENT_RULESET).contains(&version) || extra & !KNOWN_EXTRA != 0 {
        return Err("La partida pertenece a otra versión de la simulación.");
    }
    let flags = at(4);
    if flags & !FLAGS != 0 {
        return Err("Archivo de partida inválido.");
    }
    let era_rules = extra & ERA_RULES != 0;
    let era = at(6);
    if era_rules && !crate::campaign::era_fingerprint_known(era) || !era_rules && era != 0 {
        return Err("La partida usa otras reglas de era.");
    }
    let [revision, surprise_level, 0, 0] = at(7).to_le_bytes() else {
        return Err("Archivo de partida inválido.");
    };
    let (end_month, records) = if extra & LENGTH == 0 {
        (END_MONTH, &data[HEADER_BYTES..])
    } else {
        let (length, records) = data[HEADER_BYTES..]
            .split_at_checked(4)
            .ok_or("Archivo de partida inválido.")?;
        if word(length) != LONG_END_MONTH {
            return Err("Duración de partida desconocida.");
        }
        (LONG_END_MONTH, records)
    };
    // The second flag word, in saves whose first one says so. A save never writes an empty one.
    let (more, records) = if extra & MORE == 0 {
        (0, records)
    } else {
        let (more, records) = records
            .split_at_checked(4)
            .ok_or("La partida pertenece a otra versión de la simulación.")?;
        let more = word(more);
        if more == 0 || more & !KNOWN_MORE != 0 {
            return Err("La partida pertenece a otra versión de la simulación.");
        }
        (more, records)
    };
    let psyche = more & PSYCHE != 0;
    let records = if psyche {
        let (level, records) = records
            .split_at_checked(4)
            .ok_or("Archivo de partida inválido.")?;
        if word(level) != PSYCHE_LEVEL {
            return Err("La partida usa otra versión de la mente de los vecinos.");
        }
        records
    } else {
        records
    };
    if !records.len().is_multiple_of(ORDER_BYTES) {
        return Err("Archivo de partida inválido.");
    }
    let save = Save {
        version,
        map_tags: true,
        record_bytes: ORDER_BYTES,
        records,
        flags,
        traits: extra & TRAITS != 0,
        codes: extra & CODES != 0,
        era_rules,
        era_fingerprint: era,
        discoveries: extra & DISCOVERIES != 0,
        land: extra & LAND != 0,
        offices: extra & OFFICES != 0,
        later_eras: extra & LATER_ERAS != 0,
        letters: extra & LETTERS != 0,
        politics: extra & POLITICS != 0,
        learned_health: extra & LEARNED_HEALTH != 0,
        treasury: extra & TREASURY != 0,
        posito: extra & POSITO != 0,
        hamlets: extra & HAMLETS != 0,
        building: extra & BUILDING != 0,
        husbandry: extra & HUSBANDRY != 0,
        wounds: extra & WOUNDS != 0,
        largesse: extra & LARGESSE != 0,
        charters: extra & CHARTERS != 0,
        districts: extra & DISTRICTS != 0,
        empty_hamlets: extra & EMPTY_HAMLETS != 0,
        indexation: extra & INDEXATION != 0,
        mint: extra & MINT != 0,
        ecology: extra & ECOLOGY != 0,
        price_signal: extra & PRICE_SIGNAL != 0,
        diseases: extra & DISEASES != 0,
        climate: extra & CLIMATE != 0,
        diet: extra & DIET != 0,
        credit: extra & CREDIT != 0,
        choices: extra & CHOICES != 0,
        necessity: more & NECESSITY != 0,
        hands: more & HANDS != 0,
        posts: more & POSTS != 0,
        goods: more & GOODS != 0,
        promotions: more & PROMOTIONS != 0,
        surprises: more & SURPRISES != 0,
        temper: more & TEMPER != 0,
        provision: more & PROVISION != 0,
        psyche,
        childhood: more & CHILDHOOD != 0,
        childhood_surprises: more & CHILDHOOD_SURPRISES != 0,
        drive: more & DRIVE != 0,
        era_steps: more & ERA_STEPS != 0,
        holdings: more & HOLDINGS != 0,
        ties: more & TIES != 0,
        refuge: more & REFUGE != 0,
        survival: more & SURVIVAL != 0,
        deals: more & DEALS != 0,
        landlords: more & LANDLORDS != 0,
        lodgers: more & LODGERS != 0,
        remembrance: more & REMEMBRANCE != 0,
        bosses: more & BOSSES != 0,
        daily_bread: more & DAILY_BREAD != 0,
        thrift: more & THRIFT != 0,
        customs: more & CUSTOMS != 0,
        lore: more & LORE != 0,
        fish_trade: more & FISH_TRADE != 0,
        minors: more & MINORS != 0,
        revision,
        surprise_level,
        end_month,
        seed: at(1),
        founders: at(2),
        target_tick: at(3),
    };
    let expected = Expected {
        rules: [at(8), at(9)],
        state: [at(10), at(11)],
    };
    Ok((save, expected))
}
