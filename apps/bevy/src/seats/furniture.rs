//! What stands indoors, as each era makes it. The same table is split logs, turned wood, steel
//! tube or a white shell; what lies on it says how the home is doing.
use crate::kit::ailments;
use crate::scenery::Builder;

mod bakehouse;
mod coin;
mod hearth;
mod home;
mod library;
mod realm;
mod rites;
mod rule;
mod tables;

use bakehouse::{boiler, casks, hand_mill, millstones, oven, rack, trough, tub};
pub use bakehouse::{CELLAR, RACK, RISING};
use coin::{bank_front, bench, counter, deeds, tallies, vault};
pub use coin::{DEEDS, TALLIES};
use hearth::{hanging, hearth};
use home::{bed, chest, cradle, rug, shelf};
use library::{door, reading_table};
use realm::{books, lore, map, peak, tide};
use rites::{altar, arch, candle, toys, vase};
use rule::{laws, sacks, throne};
pub use rule::{DAIS, PILE};
use tables::{board, desk, form, stool, table, workbench};

type Color = [f32; 4];

/// A thing of a room. The numbers say how much: food on the table, coins in the chest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Thing {
    /// A table for four: 0 bare bowls, 1 a heel of bread, 2 bread and stew, 3 a feast.
    Table(u8),
    /// The same in a home without bread: the pot of boiled grain in the middle.
    Gruel(u8),
    Stool,
    /// A long seat for three, with no back.
    Form,
    Bed,
    /// With a child in it or not.
    Cradle(bool),
    /// Where the home cooks and warms itself.
    Hearth,
    /// Books, or jars of herbs when it is a healer's.
    Shelf(bool),
    /// 0 empty and open, 1 a few coins, 2 half full, 3 heaped.
    Chest(u8),
    Rug,
    Desk,
    Altar,
    Workbench,
    Board,
    Vase,
    /// An arch of green and flowers, for a wedding.
    Arch,
    Toys,
    Candle,
    /// What hangs on the wall: pots and herbs, a picture and a clock, a screen, moss.
    Hanging,
    /// The chair of whoever rules, from 3 (it stands firm) to 0 (a pole holds it up).
    Throne(u8),
    /// The four laws of the council, and how far each goes (0 to 2).
    Laws([u8; 4]),
    /// So many sacks of grain in a pile.
    Sacks(u8),
    /// A round table with the island on it.
    Map,
    /// A shelf for a field of knowledge, and how many of its four boards are full.
    Lore(u8, u8),
    /// So many books of the archive in a heap, black at the edges and still burning.
    Books(u8),
    /// The sea come close, with its edge at the front of the scene.
    Tide,
    /// An oven for bread, lit or cold.
    Oven(bool),
    /// An oven that is being made: 0 the first stones, up to one less than `RISING`.
    OvenRising(u8),
    /// A mill turned by hand, at work or not.
    HandMill(bool),
    /// The stones of the town's mill, turning or not.
    Millstones(bool),
    Trough,
    /// Shelves with so many loaves, up to `RACK`.
    Rack(u8),
    /// Where the beer is boiled, lit or cold.
    Boiler(bool),
    /// Where it works, full or empty.
    Tub(bool),
    /// So many casks, up to `CELLAR`.
    Casks(u8),
    /// A basin of water with a cloth over its rim, for a fever.
    Basin,
    /// A pail and a jug, for the flux.
    Pail,
    /// Salves and a roll of linen, for the pox.
    Salves,
    /// Live coals against the cold of the lungs.
    Brazier,
    /// Mosquitoes in the air.
    Gnats,
    /// Still water and what it breeds.
    Pool,
    /// Rats at the grain.
    Rats,
    /// Dirty water and a pail tipped into it.
    Foul,
    /// A few boards on trestles, to be heard from.
    Platform,
    /// The volcano, as it is seen from the houses.
    Peak,
    /// Where a loan is agreed, over notched sticks or over papers with their seals.
    Loans(bool),
    /// A notched stick for each home that owes, up to `TALLIES`.
    Tallies(u8),
    /// A paper for each home that owes, up to `DEEDS`.
    Deeds(u8),
    /// The counter of a bank.
    Counter,
    /// Its safe, from 0 (bare shelves) to 3 (no room for more).
    Vault(u8),
    /// The bank from the street, shut with boards or open.
    BankFront(bool),
    /// A way in from inside: open, or barred and locked.
    Door(bool),
    /// A long table with what is being read on it.
    ReadingTable,
    /// A market stall, as full as that and in that household's color.
    Stall(crate::kit::stalls::Level, &'static str),
}

/// How high tables and beds are.
pub const TABLE: f32 = 0.034;
pub const BED: f32 = 0.022;

/// What an era makes its furniture of.
struct Style {
    top: &'static str,
    leg: &'static str,
    cloth: &'static str,
    metal: &'static str,
}

const STYLES: [Style; 7] = [
    Style {
        top: "wood_light",
        leg: "wood_dark",
        cloth: "cloth_undyed",
        metal: "rock_mid",
    },
    Style {
        top: "wood_light",
        leg: "wood_mid",
        cloth: "cloth_madder",
        metal: "rock_dark",
    },
    Style {
        top: "wood_mid",
        leg: "wood_dark",
        cloth: "cloth_moss",
        metal: "brass",
    },
    Style {
        top: "terracotta",
        leg: "rock_light",
        cloth: "cloth_ochre",
        metal: "rock_light",
    },
    Style {
        top: "bone",
        leg: "wood_light",
        cloth: "cloth_indigo",
        metal: "warm_charcoal",
    },
    Style {
        top: "bone",
        leg: "plaster_shadow",
        cloth: "cloth_slate",
        metal: "cloth_slate_light",
    },
    Style {
        top: "wood_light",
        leg: "bone",
        cloth: "cloth_moss_light",
        metal: "bone",
    },
];

struct Make {
    look: u8,
    top: Color,
    leg: Color,
    cloth: Color,
    metal: Color,
}

impl Thing {
    pub fn moves(self) -> bool {
        matches!(
            self,
            Thing::Hearth
                | Thing::Cradle(_)
                | Thing::Candle
                | Thing::Books(_)
                | Thing::Oven(true)
                | Thing::HandMill(true)
                | Thing::Millstones(true)
                | Thing::Trough
                | Thing::ReadingTable
                | Thing::Boiler(true)
                | Thing::Tub(true)
                | Thing::Brazier
                | Thing::Gnats
                | Thing::Pool
                | Thing::Rats
                | Thing::Foul
        )
    }

    pub(crate) fn draw(self, b: &mut Builder, look: u8) {
        let look = look.min(STYLES.len() as u8 - 1);
        let style = &STYLES[usize::from(look)];
        let make = Make {
            look,
            top: b.color(style.top),
            leg: b.color(style.leg),
            cloth: b.color(style.cloth),
            metal: b.color(style.metal),
        };
        match self {
            Thing::Table(food) => table(b, &make, food, true),
            Thing::Gruel(food) => table(b, &make, food, false),
            Thing::Oven(lit) => oven(b, &make, lit, RISING),
            Thing::Door(locked) => door(b, &make, locked),
            Thing::ReadingTable => reading_table(b, &make),
            Thing::Stall(level, dye) => {
                use crate::kit::stalls::{stall, Ware};
                stall(b, make.look, Ware::Grain, level, dye);
            }
            Thing::OvenRising(part) => oven(b, &make, false, part.min(RISING - 1)),
            Thing::HandMill(works) => hand_mill(b, &make, works),
            Thing::Millstones(works) => millstones(b, &make, works),
            Thing::Trough => trough(b, &make),
            Thing::Rack(loaves) => rack(b, &make, loaves),
            Thing::Boiler(lit) => boiler(b, &make, lit),
            Thing::Tub(full) => tub(b, &make, full),
            Thing::Casks(count) => casks(b, &make, count),
            Thing::Stool => stool(b, &make),
            Thing::Form => form(b, &make),
            Thing::Bed => bed(b, &make),
            Thing::Cradle(baby) => cradle(b, &make, baby),
            Thing::Hearth => hearth(b, &make),
            // Before there are books, shelves hold jars.
            Thing::Shelf(jars) => shelf(b, &make, jars || look == 0),
            Thing::Chest(coins) => chest(b, &make, coins),
            Thing::Rug => rug(b, &make),
            Thing::Desk => desk(b, &make),
            Thing::Altar => altar(b, &make),
            Thing::Workbench => workbench(b, &make),
            Thing::Board => board(b, &make),
            Thing::Vase => vase(b),
            Thing::Arch => arch(b, &make),
            Thing::Toys => toys(b),
            Thing::Candle => candle(b, &make),
            Thing::Hanging => hanging(b, &make),
            Thing::Throne(firm) => throne(b, &make, firm),
            Thing::Laws(levels) => laws(b, &make, levels),
            Thing::Sacks(count) => sacks(b, count),
            Thing::Map => map(b, &make),
            Thing::Books(count) => books(b, &make, count),
            Thing::Tide => tide(b),
            Thing::Basin => ailments::basin(b, make.metal),
            Thing::Pail => ailments::pail(b, make.leg, make.metal),
            Thing::Salves => ailments::salves(b, make.leg),
            Thing::Brazier => ailments::brazier(b),
            Thing::Gnats => ailments::gnats(b, [0.0; 3], 0.045),
            Thing::Pool => ailments::pool(b),
            Thing::Rats => ailments::rats(b),
            Thing::Foul => ailments::foul(b),
            Thing::Platform => {
                let (board, edge) = (b.color("wood_light"), b.color("wood_dark"));
                for x in [-0.045, 0.045] {
                    b.block([x, 0.0, 0.0], 0.0, [0.008, 0.018, 0.075], edge, None);
                }
                for n in 0..4 {
                    let z = -0.0315 + 0.021 * n as f32;
                    let plank = b.tint(board);
                    b.block(
                        [0.0, 0.017, z],
                        0.0,
                        [0.115, 0.005, 0.0195],
                        board,
                        Some(plank),
                    );
                }
            }
            Thing::Peak => peak(b),
            Thing::Loans(papers) => bench(b, &make, papers),
            Thing::Tallies(count) => tallies(b, &make, count),
            Thing::Deeds(count) => deeds(b, &make, count),
            Thing::Counter => counter(b, &make),
            Thing::Vault(full) => vault(b, &make, full),
            Thing::BankFront(shut) => bank_front(b, &make, shut),
            Thing::Lore(field, full) => lore(b, &make, field, full),
        }
    }
}
