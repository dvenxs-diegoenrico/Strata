//! How an island came to bake and brew: when each town took each step, what its homes have and
//! who works in its shops, and how much of what homes spend beyond grain bought a product.
use crate::campaign::{Campaign, GoodsStep, Owner, Style, Way, Workshop, WorkshopKind};
use crate::demo_world::{World, MAX_TOWNS, TOWN_NAMES};

use super::DAYS_PER_YEAR;

/// Years of each row of the spending table.
const SPAN: u32 = 25;

/// Looked at every month of a game (`note`), it tells the whole story at the end (`lines`).
#[derive(Debug, Clone, Default)]
pub struct GoodsWatch {
    /// Year each town first had a good hand, was ready for workshops and opened one.
    firsts: [[Option<u32>; 3]; MAX_TOWNS],
    /// Coins spent on a product and beyond grain, at the end of each span.
    spent: Vec<(u64, u64)>,
}

/// Coins that bought a product, and all that homes spent beyond their grain.
fn spending(campaign: &Campaign) -> (u64, u64) {
    let making: u64 = campaign.goods_totals().coins.iter().flatten().sum();
    let beer = campaign.beer_totals();
    let things = campaign.home_totals().coins;
    let bought = making + beer.coins + things;
    (bought, making + beer.treats + things)
}

/// Whose a workshop is, who runs it and how.
fn boss_line(world: &World, campaign: &Campaign, shop: &Workshop) -> Option<String> {
    let thing = &campaign.holdings()[shop.holding?];
    let name = |id: usize| world.person(id).name(id);
    let owner = match thing.parts[0].owner {
        Owner::Person(id) => name(id),
        _ => "el pueblo".into(),
    };
    let boss = shop.boss.map_or("nadie".into(), |id| {
        let style = match campaign.work_manner(id) {
            Style::Hard => "con dureza",
            Style::Even => "a la manera de siempre",
            Style::Kind => "con generosidad",
        };
        format!("{} {style}", name(id))
    });
    let learns = shop
        .apprentice
        .map_or(String::new(), |id| format!(" · aprende {}", name(id)));
    Some(format!("    de {owner} · lo lleva {boss}{learns}"))
}

impl GoodsWatch {
    pub fn note(&mut self, world: &World) {
        let Some(campaign) = world.campaign().filter(|c| c.goods_enabled()) else {
            return;
        };
        let year = campaign.day() / DAYS_PER_YEAR;
        for town in 0..world.town_count() {
            let step = campaign.goods_step(town);
            let now = [
                step >= GoodsStep::GoodHand,
                step >= GoodsStep::Workshops,
                !campaign.workshops(town).is_empty(),
            ];
            for (first, now) in self.firsts[town].iter_mut().zip(now) {
                if now {
                    first.get_or_insert(year);
                }
            }
        }
        let span = (campaign.day().saturating_sub(1) / (SPAN * DAYS_PER_YEAR)) as usize;
        self.spent.resize(span + 1, (0, 0));
        self.spent[span] = spending(campaign);
    }

    pub fn lines(&self, world: &World) -> Vec<String> {
        let Some(campaign) = world.campaign().filter(|c| c.goods_enabled()) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let year = |year: Option<u32>| year.map_or("nunca".to_owned(), |y| format!("año {y}"));
        for (town, name) in TOWN_NAMES.iter().enumerate().take(world.town_count()) {
            let [hand, ready, first] = self.firsts[town].map(year);
            out.push(format!(
                "{name} · hornea para otros {hand} · puede tener talleres {ready} · el primero {first}"
            ));
            let ways = campaign.bread_ways(town);
            out.push(format!(
                "  casas: hierven {} · horno propio {} · prestado {} · pan de un vecino {} · del pueblo {}",
                ways.boiled, ways.own_oven, ways.lent_oven, ways.neighbour, ways.town_oven
            ));
            for shop in campaign.workshops(town) {
                let workers: Vec<String> = shop
                    .workers
                    .iter()
                    .map(|&id| world.person(id).name(id))
                    .collect();
                let serves = match shop.kind {
                    WorkshopKind::Brewery => format!("quedan {} jarras", campaign.beer(town)),
                    _ => format!("sirve a {}", shop.served),
                };
                out.push(format!(
                    "  {} · {} · {} días por semana · {serves} · a {} · caja {}",
                    shop.kind.name(),
                    if workers.is_empty() {
                        "sin nadie".into()
                    } else {
                        workers.join(", ")
                    },
                    shop.days,
                    shop.price,
                    shop.till
                ));
                out.extend(boss_line(world, campaign, shop));
            }
        }
        if campaign.bosses_enabled() {
            let all = campaign.boss_totals();
            out.push(format!(
                "Talleres: dejaron a su dueño {} · puso de su casa {} · se fueron {} · sustituidos {} · sitios guardados {} · despedidos {} · aprendices {} · heredados por un aprendiz {}",
                all.earned, all.covered, all.left, all.replaced, all.kept, all.laid_off, all.apprentices, all.heirs
            ));
        }
        let made = campaign.home_totals();
        let ways: Vec<String> = [
            (Way::OwnHands, "con sus manos"),
            (Way::OwnMaterials, "con sus materiales y otro que lo hace"),
            (Way::OwnBuilding, "con materiales comprados"),
            (Way::Bought, "todo comprado"),
        ]
        .iter()
        .map(|&(way, name)| format!("{name} {}", made.made[way as usize]))
        .collect();
        out.push(format!(
            "Hornos y molinos de mano: {} · arreglados {} · heredados {} · rotos {} · quemados {}",
            ways.join(", "),
            made.mended,
            made.inherited,
            made.broken,
            made.burnt
        ));
        let shops = campaign.shop_totals();
        let each: Vec<String> = WorkshopKind::ALL
            .iter()
            .map(|&kind| {
                let kind_at = kind as usize;
                format!(
                    "{} {} abiertos y {} cerrados",
                    kind.name(),
                    shops.opened[kind_at],
                    shops.closed[kind_at]
                )
            })
            .collect();
        out.push(format!("Talleres: {}", each.join(" · ")));
        let mut before = (0, 0);
        for (span, &(bought, all)) in self.spent.iter().enumerate() {
            let share = (bought - before.0) * 1_000 / (all - before.1).max(1);
            let from = span as u32 * SPAN;
            out.push(format!(
                "Años {from}-{}: {share} ‰ de lo gastado además del grano fue en hacer, moler, cocer o beber",
                from + SPAN
            ));
            before = (bought, all);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::{CampaignOptions, Difficulty};

    #[test]
    fn the_watch_tells_each_town_and_only_with_the_rules_on() {
        for goods in [false, true] {
            let options = CampaignOptions {
                goods,
                ..CampaignOptions::GAME
            };
            let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
            let mut watch = GoodsWatch::default();
            for _ in 0..12 * 26 {
                world.advance();
                watch.note(&world);
            }
            let lines = watch.lines(&world);
            assert_eq!(lines.is_empty(), !goods);
            if goods {
                let told = lines.join("\n");
                assert!(TOWN_NAMES[..5].iter().all(|name| told.contains(name)));
                assert!(told.contains("Años 0-25") && told.contains("Años 25-50"));
                assert!(watch.spent.windows(2).all(|w| w[0].1 <= w[1].1));
                assert!(watch.spent.iter().all(|s| s.0 <= s.1));
            }
        }
    }
}
