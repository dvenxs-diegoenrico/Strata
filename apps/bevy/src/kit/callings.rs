//! What those who live off the land and those who hold a post in a town wear (the ladders of
//! `careers_land.json` and `careers_offices.json`). One row per calling and era says it all, so
//! that the figure seen up close (`figures::villager`) and the drawing seen from afar
//! (`wardrobe`) are dressed by the same words. Each calling keeps one sign of its own through
//! every era: the shepherd's crook, the miner's lamp, the envoy's sash, the judge's bands.
use super::ailments::Pen;
use super::figures::{outfit, Hat, Tool, Trade};
use super::gear;
use super::tools;
use super::{Builder, Model};

type Color = &'static str;

/// Something worn over the clothes. The color is a name of the palette.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Extra {
    Cloak(Color),
    Sash(Color),
    /// A breastplate with its shoulder plates.
    Plate(Color),
    /// Two belts crossed over the chest.
    Belts(Color),
    Kerchief(Color),
    /// Padded, against drowning.
    Float(Color),
    Straps(Color),
    Satchel,
    Badge,
    Epaulettes,
    /// A fishing net over one shoulder.
    Net,
    /// The two white bands of whoever judges.
    Bands,
    Rosette,
    /// A coil of rope across the body.
    Coil,
    /// A pass hung from the neck.
    Pass,
    /// The square collar of those who sail.
    Collar,
    // On the head.
    Lamp,
    Plume(Color),
    Glasses,
    Shades,
    Visor(Color),
    Muffs,
    Band(Color),
    Paint(Color),
}

/// Every calling in every era, for the catalog.
macro_rules! outfits {
    ($(($id:literal, $trade:ident, $name:literal),)*) => {
        &[$(
            outfits!(@era $id, "0", $trade, $name, "orígenes", 0),
            outfits!(@era $id, "1", $trade, $name, "agraria", 1),
            outfits!(@era $id, "2", $trade, $name, "industrial", 2),
            outfits!(@era $id, "3", $trade, $name, "electricidad", 3),
            outfits!(@era $id, "4", $trade, $name, "internet", 4),
            outfits!(@era $id, "5", $trade, $name, "automatización", 5),
            outfits!(@era $id, "6", $trade, $name, "horizonte", 6),
        )*]
    };
    (@era $id:literal, $n:literal, $trade:ident, $name:literal, $era:literal, $look:literal) => {
        Model {
            id: concat!("calling_", $id, "_", $n),
            nombre: concat!($name, " · ", $era),
            build: |b| outfit(b, Trade::$trade, $look),
        }
    };
}

pub const MODELS: &[Model] = outfits![
    ("farm", Farm, "Labranza"),
    ("herd", Herd, "Pastoreo"),
    ("fish", Fish, "Pesca"),
    ("forest", Forest, "Bosque"),
    ("mine", Mine, "Minería"),
    ("clerk", Clerk, "Administración"),
    ("tax", Tax, "Recaudación"),
    ("envoy", Envoy, "Diplomacia"),
    ("politics", Politics, "Política"),
    ("judge", Judge, "Judicatura"),
    ("soldier", Soldier, "Milicia"),
    ("sailor", Sailor, "Marinería"),
    ("guard", Guard, "Guardia"),
    ("mercenary", Mercenary, "Mercenarios"),
    ("spy", Spy, "Espionaje"),
];

/// How a calling dresses in an era. What it leaves out is as the era dresses everybody.
#[derive(Clone, Copy)]
pub(crate) struct Dress {
    pub hat: Hat,
    pub hat_color: Color,
    /// A cloth family in place of the household's dye.
    pub cloth: Option<Color>,
    pub legs: Option<Color>,
    pub apron: Option<Color>,
    pub robe: bool,
    pub overall: bool,
    pub(super) tool: (Tool, f32),
    pub carries: bool,
    pub extras: &'static [Extra],
}

impl Dress {
    /// A tool that is swung at work, held at `grip`.
    fn works(tool: Tool, grip: f32, extras: &'static [Extra]) -> Self {
        Self {
            hat: Hat::None,
            hat_color: "bone",
            cloth: None,
            legs: None,
            apron: None,
            robe: false,
            overall: false,
            tool: (tool, grip),
            carries: false,
            extras,
        }
    }

    /// Something only carried.
    fn bears(tool: Tool, grip: f32, extras: &'static [Extra]) -> Self {
        Self {
            carries: true,
            ..Self::works(tool, grip, extras)
        }
    }

    fn hat(mut self, hat: Hat, color: Color) -> Self {
        (self.hat, self.hat_color) = (hat, color);
        self
    }

    fn cloth(mut self, cloth: Color) -> Self {
        self.cloth = Some(cloth);
        self
    }

    fn legs(mut self, legs: Color) -> Self {
        self.legs = Some(legs);
        self
    }

    fn apron(mut self, apron: Color) -> Self {
        self.apron = Some(apron);
        self
    }

    fn robe(mut self) -> Self {
        self.robe = true;
        self
    }

    fn overall(mut self) -> Self {
        self.overall = true;
        self
    }
}

/// What a calling wears in an era, and nothing for the four base trades, which `figures` knows.
pub(crate) fn dress(trade: Trade, era: u8) -> Option<Dress> {
    use Extra::*;
    let works = Dress::works;
    let bears = Dress::bears;
    let eras = match trade {
        Trade::None | Trade::Commerce | Trade::Craft | Trade::Faith | Trade::Medicine => {
            return None
        }
        // Whoever farms the land shades their head in every era.
        Trade::Farm => [
            works(tools::hoe, 5.9, &[Band("thatch_dark")]),
            works(tools::scythe, 5.9, &[Kerchief("cloth_madder")]).hat(Hat::Straw, "thatch_mid"),
            works(tools::pitchfork, 5.9, &[Straps("wood_dark")]).hat(Hat::Straw, "sand_light"),
            works(tools::pitchfork, 5.9, &[Straps("cloth_undyed")])
                .hat(Hat::Cap, "cloth_moss")
                .cloth("indigo")
                .overall(),
            works(tools::shovel, 5.9, &[])
                .hat(Hat::Cap, "cloth_moss_light")
                .apron("cloth_moss_dark"),
            bears(tools::tablet, 2.6, &[]).hat(Hat::Straw, "bone"),
            bears(tools::tablet, 2.6, &[Straps("cloth_moss")]).hat(Hat::Straw, "thatch_mid"),
        ],
        Trade::Herd => [
            bears(gear::crook, 5.9, &[Cloak("wood_light")]),
            bears(gear::crook, 5.9, &[Cloak("cloth_undyed")]).hat(Hat::Brim, "wood_mid"),
            bears(gear::crook, 5.9, &[Cloak("cloth_undyed_dark")]).hat(Hat::Brim, "warm_charcoal"),
            bears(gear::crook, 5.9, &[Kerchief("cloth_madder")]).hat(Hat::Brim, "wood_light"),
            bears(gear::crook, 5.9, &[Satchel]).hat(Hat::Brim, "cloth_moss_dark"),
            bears(gear::crook, 5.9, &[Cloak("bone")]).hat(Hat::Brim, "plaster_shadow"),
            bears(gear::crook, 5.9, &[Cloak("cloth_undyed")]),
        ],
        Trade::Fish => [
            bears(tools::spear, 5.9, &[Net, Band("cloth_undyed_dark")]),
            bears(tools::rod, 5.0, &[Net]).hat(Hat::Straw, "thatch_mid"),
            bears(tools::rod, 5.0, &[Net])
                .hat(Hat::Brim, "pale_gold")
                .apron("pale_gold"),
            bears(tools::rod, 5.0, &[Net])
                .hat(Hat::Beret, "cloth_indigo_dark")
                .apron("pale_gold"),
            bears(tools::rod, 5.0, &[Net, Float("cloth_madder")]).hat(Hat::Beret, "cloth_madder"),
            bears(tools::rod, 5.0, &[Net])
                .hat(Hat::Beret, "bone")
                .apron("pale_gold"),
            bears(tools::rod, 5.0, &[Net, Float("pale_gold")]),
        ],
        Trade::Forest => [
            works(tools::axe, 5.0, &[Belts("wood_dark")]).hat(Hat::Hood, "wood_mid"),
            works(tools::axe, 5.0, &[Belts("wood_dark")]).hat(Hat::Cap, "cloth_moss"),
            works(tools::axe, 5.0, &[Straps("cloth_madder")]).hat(Hat::Beret, "cloth_moss_dark"),
            bears(gear::chainsaw, 3.0, &[Straps("cloth_madder")]).hat(Hat::Helmet, "cloth_moss"),
            bears(gear::chainsaw, 3.0, &[Muffs])
                .hat(Hat::Helmet, "cloth_madder")
                .apron("cloth_moss"),
            bears(gear::chainsaw, 3.0, &[Muffs, Visor("water_shallow")])
                .hat(Hat::Helmet, "cloth_madder"),
            bears(gear::chainsaw, 3.0, &[Muffs, Straps("cloth_moss")]),
        ],
        Trade::Mine => [
            works(tools::pick, 5.0, &[Band("wood_dark"), Paint("rock_dark")]),
            works(tools::pick, 5.0, &[Lamp, Kerchief("cloth_undyed_dark")])
                .hat(Hat::Hood, "wood_dark"),
            works(tools::pick, 5.0, &[Lamp, Kerchief("cloth_undyed")])
                .hat(Hat::Helmet, "rock_mid")
                .cloth("charcoal"),
            bears(gear::drill, 5.8, &[Lamp, Straps("wood_dark")])
                .hat(Hat::Helmet, "pale_gold")
                .cloth("charcoal")
                .overall(),
            bears(gear::drill, 5.8, &[Lamp, Muffs])
                .hat(Hat::Helmet, "pale_gold")
                .cloth("charcoal")
                .apron("cloth_madder"),
            bears(gear::drill, 5.8, &[Lamp, Visor("water_shallow")]).hat(Hat::Helmet, "pale_gold"),
            bears(gear::drill, 5.8, &[Band("soft_black"), Lamp]).cloth("charcoal"),
        ],
        // Whoever keeps the books of a town: the eyes go with the years at a desk.
        Trade::Clerk => [
            bears(gear::tally, 3.0, &[Kerchief("cloth_indigo")]),
            bears(gear::scroll, 2.0, &[Satchel]).hat(Hat::Beret, "cloth_indigo_dark"),
            bears(tools::ledger, 3.0, &[Glasses]).cloth("undyed"),
            bears(tools::ledger, 3.0, &[Glasses, Badge]).cloth("undyed"),
            bears(tools::tablet, 2.6, &[Glasses, Pass]).legs("cloth_charcoal"),
            bears(tools::tablet, 2.6, &[Glasses, Pass]),
            bears(tools::tablet, 2.6, &[Glasses, Sash("cloth_indigo")]),
        ],
        // Whoever collects never goes without a bag for it.
        Trade::Tax => [
            bears(gear::purse, 4.2, &[Satchel, Band("cloth_madder")]),
            bears(gear::purse, 4.2, &[Satchel]).hat(Hat::Brim, "soft_black"),
            bears(gear::purse, 4.2, &[Satchel, Badge]).hat(Hat::Top, "warm_charcoal"),
            bears(tools::briefcase, 3.1, &[Satchel, Badge])
                .hat(Hat::Brim, "warm_charcoal")
                .cloth("charcoal"),
            bears(tools::briefcase, 3.1, &[Satchel, Pass]).legs("cloth_charcoal"),
            bears(tools::tablet, 2.6, &[Satchel, Badge]),
            bears(tools::tablet, 2.6, &[Satchel, Badge]),
        ],
        // The sash says who they speak for before they open their mouth.
        Trade::Envoy => [
            bears(
                tools::banner,
                5.9,
                &[Sash("cloth_ochre"), Band("cloth_ochre")],
            ),
            bears(gear::scroll, 2.0, &[Sash("cloth_ochre"), Plume("bone")])
                .hat(Hat::Beret, "cloth_berry_dark"),
            bears(gear::scroll, 2.0, &[Sash("cloth_ochre")]).hat(Hat::Top, "soft_black"),
            bears(tools::briefcase, 3.1, &[Sash("cloth_ochre")]).cloth("charcoal"),
            bears(tools::briefcase, 3.1, &[Sash("cloth_ochre")]).legs("cloth_charcoal"),
            bears(gear::scroll, 2.0, &[Sash("pale_gold")]),
            bears(gear::scroll, 2.0, &[Sash("pale_gold"), Epaulettes]),
        ],
        Trade::Politics => [
            bears(tools::staff, 5.9, &[Cloak("cloth_madder")]),
            bears(tools::banner, 5.9, &[Rosette, Cloak("cloth_madder")])
                .hat(Hat::Beret, "cloth_madder_dark"),
            bears(gear::scroll, 2.0, &[Rosette, Glasses]).hat(Hat::Top, "warm_charcoal"),
            bears(gear::megaphone, 1.4, &[Rosette]).hat(Hat::Brim, "cloth_undyed_dark"),
            bears(gear::megaphone, 1.4, &[Rosette]),
            bears(gear::megaphone, 1.4, &[Rosette]),
            bears(gear::megaphone, 1.4, &[Rosette]),
        ],
        Trade::Judge => [
            bears(tools::staff, 5.9, &[Cloak("bone"), Band("bone")]),
            works(gear::gavel, 1.6, &[Bands])
                .hat(Hat::Beret, "soft_black")
                .cloth("madder")
                .robe(),
            works(gear::gavel, 1.6, &[Bands])
                .hat(Hat::Wig, "bone")
                .cloth("charcoal")
                .robe(),
            works(gear::gavel, 1.6, &[Bands]).cloth("charcoal").robe(),
            works(gear::gavel, 1.6, &[Bands, Glasses])
                .cloth("charcoal")
                .robe(),
            works(gear::gavel, 1.6, &[Bands, Sash("water_shallow")])
                .cloth("charcoal")
                .robe(),
            works(gear::gavel, 1.6, &[Bands, Sash("pale_gold")])
                .cloth("undyed")
                .robe(),
        ],
        Trade::Soldier => [
            bears(
                tools::spear,
                5.9,
                &[Paint("cloth_madder"), Straps("cloth_madder")],
            )
            .hat(Hat::Hood, "wood_mid"),
            bears(tools::spear, 5.9, &[Plate("rock_light")]).hat(Hat::Helmet, "rock_mid"),
            bears(tools::musket, 4.4, &[Belts("bone"), Epaulettes])
                .hat(Hat::Peaked, "cloth_moss_dark")
                .cloth("moss"),
            bears(tools::rifle, 4.4, &[Belts("wood_mid")])
                .hat(Hat::Helmet, "cloth_moss_dark")
                .cloth("moss")
                .overall(),
            bears(tools::rifle, 4.4, &[Plate("cloth_moss_dark")])
                .hat(Hat::Helmet, "cloth_moss_dark")
                .cloth("moss")
                .legs("cloth_moss"),
            bears(tools::prod, 4.4, &[Plate("bone"), Visor("water_shallow")])
                .hat(Hat::Helmet, "bone")
                .cloth("moss"),
            bears(
                tools::prod,
                4.4,
                &[Plate("cloth_moss_light"), Visor("water_foam")],
            )
            .cloth("moss"),
        ],
        Trade::Sailor => [
            bears(
                gear::rope,
                4.0,
                &[Kerchief("cloth_indigo"), Band("cloth_indigo")],
            ),
            bears(gear::rope, 4.0, &[Coil, Kerchief("cloth_undyed")])
                .hat(Hat::Scarf, "cloth_madder"),
            bears(gear::spyglass, 2.0, &[Collar])
                .hat(Hat::Beret, "bone")
                .cloth("indigo"),
            bears(gear::spyglass, 2.0, &[Collar])
                .hat(Hat::Peaked, "bone")
                .cloth("indigo")
                .legs("bone"),
            bears(gear::rope, 4.0, &[Float("cloth_madder")]).hat(Hat::Beret, "cloth_indigo_dark"),
            bears(gear::rope, 4.0, &[Collar, Float("pale_gold")]).cloth("indigo"),
            bears(gear::spyglass, 2.0, &[Collar]).cloth("indigo"),
        ],
        // The watch wears blue and carries a light, then a badge.
        Trade::Guard => [
            bears(tools::torch, 4.0, &[Cloak("wood_dark")]),
            bears(gear::lantern, 4.9, &[Cloak("cloth_indigo_dark")]).hat(Hat::Helmet, "rock_light"),
            bears(gear::lantern, 4.9, &[Badge, Cloak("cloth_indigo_dark")])
                .hat(Hat::Peaked, "cloth_indigo_dark")
                .cloth("indigo"),
            bears(gear::baton, 1.4, &[Badge])
                .hat(Hat::Peaked, "cloth_indigo_dark")
                .cloth("indigo"),
            bears(gear::baton, 1.4, &[Badge])
                .hat(Hat::Peaked, "soft_black")
                .cloth("indigo")
                .apron("pale_gold"),
            bears(gear::baton, 1.4, &[Badge, Visor("water_shallow")]).cloth("indigo"),
            bears(gear::baton, 1.4, &[Badge, Epaulettes]).cloth("indigo"),
        ],
        // Paid by whoever pays: good steel, and nobody's colors but black and red.
        Trade::Mercenary => [
            works(
                tools::axe,
                5.0,
                &[Paint("soft_black"), Belts("cloth_madder_dark")],
            ),
            bears(
                gear::sword,
                1.4,
                &[Plate("rock_mid"), Plume("cloth_madder")],
            )
            .hat(Hat::Brim, "soft_black")
            .cloth("charcoal"),
            bears(
                gear::sword,
                1.4,
                &[Belts("cloth_madder_dark"), Plume("cloth_madder")],
            )
            .hat(Hat::Brim, "wood_dark")
            .cloth("charcoal"),
            bears(
                tools::rifle,
                4.4,
                &[Belts("wood_mid"), Kerchief("cloth_madder")],
            )
            .hat(Hat::Beret, "cloth_madder")
            .cloth("charcoal")
            .overall(),
            bears(tools::rifle, 4.4, &[Plate("soft_black"), Shades])
                .hat(Hat::Beret, "soft_black")
                .cloth("charcoal")
                .legs("cloth_charcoal"),
            bears(
                tools::prod,
                4.4,
                &[Plate("soft_black"), Visor("cloth_madder")],
            )
            .cloth("charcoal"),
            bears(
                tools::prod,
                4.4,
                &[Plate("soft_black"), Kerchief("cloth_madder")],
            )
            .cloth("charcoal"),
        ],
        // Nothing to remember them by, which is what gives them away.
        Trade::Spy => [
            bears(tools::cane, 5.9, &[Cloak("wood_dark")]).hat(Hat::Hood, "wood_dark"),
            bears(gear::lantern, 4.9, &[Cloak("cloth_charcoal")]).hat(Hat::Hood, "cloth_charcoal"),
            bears(gear::spyglass, 2.0, &[Cloak("soft_black")])
                .hat(Hat::Brim, "soft_black")
                .cloth("charcoal"),
            bears(gear::scroll, 2.0, &[Shades])
                .hat(Hat::Brim, "wood_mid")
                .cloth("undyed")
                .robe(),
            bears(tools::tablet, 2.6, &[Shades])
                .hat(Hat::Hood, "cloth_charcoal")
                .cloth("charcoal"),
            bears(
                tools::tablet,
                2.6,
                &[Visor("soft_black"), Cloak("cloth_charcoal")],
            ),
            bears(tools::tablet, 2.6, &[Cloak("cloth_charcoal")])
                .hat(Hat::Hood, "cloth_charcoal")
                .cloth("charcoal"),
        ],
    };
    Some(eras[usize::from(era.min(6))])
}

/// What is worn on the body. Low things are drawn no lower than the ground, for who sits on it.
pub(super) fn on_body(b: &mut Builder, pen: &Pen, extras: &[Extra]) {
    let ground = |y: f32| y.max(0.1 - pen.bob);
    for extra in extras {
        match *extra {
            Extra::Cloak(name) => {
                let cloth = b.color(name);
                let (dark, light, brass) = (b.shade(cloth), b.tint(cloth), b.color("brass"));
                let foot = ground(1.7);
                pen.soft(b, [0.0, 7.7, -0.15], [7.4, 1.7, 3.9], 0.7, cloth, light);
                pen.solid(b, [0.0, foot, -2.35], [6.6, 8.6 - foot, 0.6], cloth);
                pen.solid(b, [0.0, foot, -2.55], [6.9, 0.7, 0.7], dark);
                for x in [-1.9, 0.0, 1.9] {
                    pen.solid(b, [x, foot + 0.7, -2.68], [0.5, 6.4 - foot, 0.2], dark);
                }
                pen.solid(b, [0.0, 8.3, 1.85], [0.9, 0.8, 0.35], brass);
            }
            Extra::Sash(name) => {
                let (cloth, gold) = (b.color(name), b.color("brass"));
                for z in [1.8, -1.8] {
                    pen.beam(b, [2.35, 8.9, z], [-2.35, 4.9, z], 1.0, cloth);
                }
                pen.solid(b, [-2.3, 3.4, 1.75], [0.9, 1.6, 0.3], cloth);
                pen.solid(b, [-2.3, 3.2, 1.8], [1.0, 0.35, 0.3], gold);
                pen.solid(b, [-2.2, 4.6, 1.95], [1.0, 0.9, 0.3], gold);
            }
            Extra::Plate(name) => {
                let metal = b.color(name);
                let (dark, light) = (b.shade(metal), b.tint(metal));
                pen.soft(b, [0.0, 5.3, 0.0], [5.8, 3.9, 3.9], 0.6, metal, light);
                pen.solid(b, [0.0, 5.6, 1.95], [0.45, 3.0, 0.2], light);
                pen.solid(b, [0.0, 5.1, 0.0], [5.9, 0.45, 4.0], dark);
                for side in [-1.0, 1.0] {
                    pen.soft(
                        b,
                        [side * 3.2, 8.0, 0.0],
                        [2.2, 1.4, 3.1],
                        0.5,
                        metal,
                        light,
                    );
                    pen.solid(b, [side * 3.4, 7.6, 0.0], [2.1, 0.4, 2.9], dark);
                }
            }
            Extra::Belts(name) => {
                let (leather, brass) = (b.color(name), b.color("brass"));
                for z in [1.78, -1.78] {
                    for side in [-1.0, 1.0] {
                        pen.beam(b, [side * 2.3, 8.9, z], [side * -2.3, 4.9, z], 0.7, leather);
                    }
                }
                pen.solid(b, [0.0, 6.4, 1.95], [1.1, 1.0, 0.3], brass);
            }
            Extra::Kerchief(name) => {
                let cloth = b.color(name);
                let light = b.tint(cloth);
                pen.soft(b, [0.0, 8.7, 0.0], [4.0, 0.95, 3.4], 0.35, cloth, light);
                pen.solid(b, [0.0, 7.6, 1.8], [1.5, 1.2, 0.3], cloth);
                pen.solid(b, [0.0, 7.0, 1.8], [0.7, 0.7, 0.3], cloth);
            }
            Extra::Float(name) => {
                let cloth = b.color(name);
                let (light, strap) = (b.tint(cloth), b.color("soft_black"));
                for side in [-1.0, 1.0] {
                    let front = [side * 1.4, 5.1, 1.55];
                    pen.soft(b, front, [2.4, 3.9, 1.3], 0.45, cloth, light);
                }
                pen.soft(b, [0.0, 5.1, -1.6], [5.1, 4.0, 1.0], 0.4, cloth, light);
                for y in [5.8, 7.4] {
                    pen.solid(b, [0.0, y, 0.0], [5.6, 0.4, 4.6], strap);
                }
            }
            Extra::Straps(name) => {
                let (cloth, brass) = (b.color(name), b.color("brass"));
                for side in [-1.0, 1.0] {
                    for z in [1.72, -1.72] {
                        pen.solid(b, [side * 1.35, 5.0, z], [0.6, 4.3, 0.25], cloth);
                    }
                    pen.solid(b, [side * 1.35, 9.1, 0.0], [0.6, 0.35, 3.6], cloth);
                    pen.solid(b, [side * 1.35, 5.2, 1.88], [0.7, 0.45, 0.2], brass);
                }
            }
            Extra::Satchel => {
                let (leather, dark, brass) =
                    (b.color("wood_mid"), b.color("wood_dark"), b.color("brass"));
                for z in [1.8, -1.8] {
                    pen.beam(b, [2.2, 9.0, z], [-2.6, 4.9, z], 0.5, dark);
                }
                let y = ground(2.3);
                pen.soft(b, [-3.0, y, 1.0], [1.5, 2.5, 2.9], 0.25, leather, leather);
                pen.solid(b, [-3.1, y + 1.3, 1.0], [1.6, 1.3, 3.0], dark);
                pen.solid(b, [-3.9, y + 1.0, 1.0], [0.25, 0.6, 0.6], brass);
            }
            Extra::Badge => {
                let (gold, bright) = (b.color("brass"), b.color("pale_gold"));
                pen.solid(b, [1.45, 7.0, 1.85], [1.2, 1.2, 0.3], gold);
                pen.solid(b, [1.45, 6.75, 1.85], [0.6, 0.4, 0.3], gold);
                pen.solid(b, [1.45, 7.3, 2.0], [0.6, 0.6, 0.25], bright);
            }
            Extra::Epaulettes => {
                let (gold, bright) = (b.color("brass"), b.color("pale_gold"));
                for side in [-1.0, 1.0] {
                    pen.soft(
                        b,
                        [side * 3.15, 9.1, 0.0],
                        [2.2, 0.5, 2.7],
                        0.2,
                        gold,
                        bright,
                    );
                    for z in [-0.9, 0.0, 0.9] {
                        pen.solid(b, [side * 4.15, 8.2, z], [0.3, 1.1, 0.5], bright);
                    }
                }
            }
            Extra::Net => {
                let (cord, cork) = (b.color("thatch_dark"), b.color("sand_light"));
                pen.solid(b, [-2.3, 9.2, 0.0], [2.3, 0.4, 3.8], cord);
                for z in [1.95, -1.95] {
                    for n in 0..4 {
                        let x = -3.3 + 0.75 * n as f32;
                        pen.beam(b, [x, 9.3, z], [x + 0.5, 4.0, z], 0.2, cord);
                        let y = 8.4 - 1.25 * n as f32;
                        pen.beam(b, [-3.4, y, z], [-0.6, y - 0.4, z], 0.2, cord);
                    }
                    for x in [-2.7, -1.4] {
                        pen.solid(b, [x, 3.6, z], [0.6, 0.6, 0.5], cork);
                    }
                }
            }
            Extra::Bands => {
                let linen = b.color("bone");
                pen.solid(b, [0.0, 8.7, 0.0], [3.6, 0.6, 3.5], linen);
                for side in [-1.0, 1.0] {
                    pen.beam(
                        b,
                        [side * 0.35, 8.8, 1.85],
                        [side * 0.7, 6.4, 1.9],
                        0.65,
                        linen,
                    );
                }
            }
            Extra::Rosette => {
                let (red, white, gold) = (
                    b.color("cloth_madder"),
                    b.color("bone"),
                    b.color("pale_gold"),
                );
                for side in [-1.0, 1.0] {
                    let tail = [1.5 + side * 0.55, 5.6, 1.85];
                    pen.beam(b, [1.5, 7.4, 1.85], tail, 0.5, red);
                }
                pen.solid(b, [1.5, 6.9, 1.9], [1.7, 1.3, 0.3], red);
                pen.solid(b, [1.5, 6.7, 1.9], [1.3, 1.7, 0.3], red);
                pen.solid(b, [1.5, 7.05, 2.05], [1.0, 1.0, 0.3], white);
                pen.solid(b, [1.5, 7.3, 2.2], [0.5, 0.5, 0.25], gold);
            }
            Extra::Coil => {
                let hemp = b.color("thatch_mid");
                let at = |n: usize| {
                    let (s, c) = (n as f32 * std::f32::consts::TAU / 10.0).sin_cos();
                    [2.9 * c, 7.0 + 2.2 * c, 2.1 * s]
                };
                for n in 0..10 {
                    pen.beam(b, at(n), at(n + 1), 0.75, hemp);
                }
            }
            Extra::Pass => {
                let (tape, card, ink) = (
                    b.color("water_shallow"),
                    b.color("bone"),
                    b.color("cloth_indigo"),
                );
                for side in [-1.0, 1.0] {
                    pen.beam(b, [side * 1.2, 9.0, 1.75], [0.0, 6.7, 1.9], 0.3, tape);
                }
                pen.solid(b, [0.0, 5.3, 1.9], [1.3, 1.5, 0.25], card);
                pen.solid(b, [0.0, 6.2, 2.0], [0.9, 0.3, 0.2], ink);
            }
            Extra::Collar => {
                let (flap, stripe, knot) = (
                    b.color("cloth_indigo_dark"),
                    b.color("bone"),
                    b.color("cloth_madder"),
                );
                pen.solid(b, [0.0, 9.0, 0.0], [4.6, 0.35, 3.6], flap);
                pen.solid(b, [0.0, 7.0, -1.85], [4.8, 2.2, 0.35], flap);
                pen.solid(b, [0.0, 7.2, -2.0], [4.4, 0.3, 0.3], stripe);
                for side in [-1.0, 1.0] {
                    pen.beam(
                        b,
                        [side * 1.9, 9.1, 1.75],
                        [side * 0.3, 7.2, 1.85],
                        0.9,
                        flap,
                    );
                    pen.beam(
                        b,
                        [side * 1.5, 9.0, 2.2],
                        [side * 0.2, 7.5, 2.25],
                        0.22,
                        stripe,
                    );
                }
                pen.solid(b, [0.0, 6.2, 2.0], [0.9, 1.3, 0.35], knot);
            }
            Extra::Lamp
            | Extra::Plume(_)
            | Extra::Glasses
            | Extra::Shades
            | Extra::Visor(_)
            | Extra::Muffs
            | Extra::Band(_)
            | Extra::Paint(_) => {}
        }
    }
}

/// What is worn on the head, over the hat.
pub(super) fn on_head(b: &mut Builder, pen: &Pen, extras: &[Extra]) {
    for extra in extras {
        match *extra {
            Extra::Lamp => {
                let (brass, light) = (b.color("brass"), b.color("pale_gold"));
                pen.solid(b, [0.0, 13.3, 2.8], [1.5, 1.4, 0.6], brass);
                pen.solid(b, [0.0, 13.5, 3.15], [1.0, 1.0, 0.3], light);
            }
            Extra::Plume(name) => {
                let feather = b.color(name);
                let light = b.tint(feather);
                pen.beam(b, [-2.3, 14.7, 0.4], [-2.8, 16.6, -0.6], 0.8, feather);
                pen.beam(b, [-2.8, 16.5, -0.5], [-2.4, 17.2, -2.2], 0.95, light);
                pen.beam(b, [-2.4, 17.2, -2.1], [-2.0, 16.2, -3.4], 0.7, feather);
            }
            Extra::Glasses => {
                let rim = b.color("brass");
                for side in [-1.0, 1.0] {
                    let x = side * 1.05;
                    for y in [11.02, 12.2] {
                        pen.solid(b, [x, y, 2.35], [1.5, 0.16, 0.2], rim);
                    }
                    for edge in [-0.72, 0.72] {
                        pen.solid(b, [x + edge, 11.02, 2.35], [0.16, 1.3, 0.2], rim);
                    }
                    pen.solid(b, [side * 2.3, 11.7, 1.0], [0.16, 0.2, 2.6], rim);
                }
                pen.solid(b, [0.0, 11.7, 2.4], [0.7, 0.16, 0.2], rim);
            }
            Extra::Shades => {
                let (glass, shine) = (b.color("soft_black"), b.color("cloth_indigo_light"));
                for side in [-1.0, 1.0] {
                    pen.solid(b, [side * 1.05, 11.05, 2.3], [1.6, 1.2, 0.35], glass);
                    pen.solid(b, [side * 0.8, 11.9, 2.5], [0.5, 0.2, 0.1], shine);
                    pen.solid(b, [side * 2.3, 11.7, 1.0], [0.2, 0.3, 2.6], glass);
                }
                pen.solid(b, [0.0, 11.8, 2.3], [0.8, 0.3, 0.3], glass);
            }
            Extra::Visor(name) => {
                let glass = b.color(name);
                let (light, frame) = (b.tint(glass), b.color("warm_charcoal"));
                pen.soft(b, [0.0, 11.0, 2.2], [4.9, 1.4, 0.8], 0.25, glass, light);
                pen.solid(b, [0.0, 12.4, 0.2], [5.1, 0.3, 4.9], frame);
                pen.solid(b, [-1.2, 11.9, 2.62], [1.2, 0.2, 0.1], light);
            }
            Extra::Muffs => {
                let (cup, band) = (b.color("cloth_madder"), b.color("soft_black"));
                let light = b.tint(cup);
                for side in [-1.0, 1.0] {
                    pen.soft(
                        b,
                        [side * 2.75, 10.4, -0.1],
                        [1.0, 2.1, 2.1],
                        0.3,
                        cup,
                        light,
                    );
                    pen.solid(b, [side * 2.75, 12.4, -0.1], [0.4, 2.9, 0.6], band);
                }
                pen.solid(b, [0.0, 15.1, -0.1], [5.8, 0.35, 0.7], band);
            }
            Extra::Band(name) => {
                let cloth = b.color(name);
                pen.solid(b, [0.0, 12.85, 0.05], [5.0, 0.75, 4.95], cloth);
                pen.solid(b, [1.0, 11.6, -2.6], [0.7, 1.6, 0.3], cloth);
            }
            Extra::Paint(name) => {
                let color = b.color(name);
                for side in [-1.0, 1.0] {
                    pen.dab(b, [side * 1.5, 10.85], [1.1, 0.24], 0.06, color);
                    pen.dab(b, [side * 1.5, 10.45], [0.9, 0.24], 0.06, color);
                }
            }
            _ => {}
        }
    }
}

/// The hats only a calling wears.
pub(super) fn on_top(b: &mut Builder, pen: &Pen, hat: Hat, name: &str) {
    let color = b.color(name);
    let (dark, light) = (b.shade(color), b.tint(color));
    let k = pen.k;
    let up = |y: f32| pen.at([0.0, y, 0.0]);
    match hat {
        Hat::Brim => {
            let band = b.color("soft_black");
            b.prism(up(14.1), 4.0 * k, 0.4 * k, 14, color, light, 0.2);
            pen.solid(b, [0.0, 14.4, 0.0], [4.9, 0.6, 4.7], band);
            pen.soft(b, [0.0, 14.9, 0.0], [4.8, 1.4, 4.6], 0.6, color, light);
            // The crease down the middle of the crown.
            pen.solid(b, [0.0, 16.2, 0.0], [0.7, 0.15, 3.2], dark);
        }
        Hat::Peaked => {
            let (peak, brass) = (b.color("soft_black"), b.color("pale_gold"));
            pen.solid(b, [0.0, 13.9, 0.0], [5.2, 0.9, 5.1], dark);
            pen.soft(b, [0.0, 14.7, -0.1], [6.2, 1.1, 6.0], 0.5, color, light);
            pen.solid(b, [0.0, 13.8, 3.0], [4.0, 0.3, 1.4], peak);
            pen.solid(b, [0.0, 14.1, 2.75], [0.9, 1.0, 0.4], brass);
        }
        Hat::Beret => {
            pen.solid(b, [0.0, 13.9, 0.0], [5.1, 0.5, 5.0], dark);
            pen.soft(b, [0.6, 14.3, -0.2], [6.1, 1.0, 5.7], 0.7, color, light);
            pen.solid(b, [0.6, 15.3, -0.2], [0.4, 0.4, 0.4], dark);
        }
        Hat::Top => {
            let band = b.color("cloth_madder_dark");
            b.prism(up(14.1), 3.6 * k, 0.35 * k, 14, color, light, 0.2);
            b.prism(up(14.4), 2.45 * k, 0.7 * k, 12, band, band, 0.2);
            b.prism(up(15.1), 2.4 * k, 2.5 * k, 12, color, light, 0.2);
        }
        Hat::Wig => {
            pen.soft(b, [0.0, 12.9, -0.1], [5.2, 1.9, 5.0], 0.7, color, light);
            pen.solid(b, [0.0, 9.2, -2.2], [5.0, 4.2, 1.1], color);
            // Rolls of curls down each side.
            for side in [-1.0, 1.0] {
                for n in 0..4 {
                    let y = 8.7 + 1.1 * n as f32;
                    let roll = [side * 2.7, y, -0.4];
                    pen.soft(b, roll, [1.0, 0.95, 2.9], 0.3, color, light);
                    pen.solid(b, [side * 2.7, y - 0.1, -0.4], [0.8, 0.15, 2.7], dark);
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// Each calling can be told from every other and from a neighbour in the same era, and by
    /// what it wears, not only by the color of the wool.
    #[test]
    fn every_calling_has_a_dress_of_its_own_in_every_era() {
        for era in 0..7 {
            let mut seen = BTreeSet::new();
            for trade in Trade::ALL {
                let Some(dress) = dress(trade, era) else {
                    assert!(!trade.is_calling(), "{trade:?}");
                    continue;
                };
                assert!(trade.is_calling());
                let signs = format!("{:?} {:?} {:?}", dress.hat, dress.extras, dress.apron);
                assert!(
                    dress.hat != Hat::None || !dress.extras.is_empty() || dress.apron.is_some(),
                    "{trade:?} in era {era} is dressed like anybody"
                );
                assert!(
                    seen.insert(signs),
                    "{trade:?} in era {era} is another calling"
                );
                // Or its foot would go into the ground.
                assert!(dress.tool.1 <= 5.9);
            }
        }
    }

    #[test]
    fn the_ladders_of_the_land_and_of_the_posts_are_all_dressed() {
        use strata_sim::campaign::{all_track_count, track_name};
        let trades: Vec<_> = (0..all_track_count())
            .map(|track| Trade::of_track(track_name(track)))
            .collect();
        assert!(!trades.contains(&Trade::None), "a ladder nobody dresses");
        assert_eq!(
            trades
                .iter()
                .map(|&t| t as usize)
                .collect::<BTreeSet<_>>()
                .len(),
            trades.len()
        );
    }
}
