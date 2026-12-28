use super::*;
use crate::{Kind, View};
use std::sync::OnceLock;
use strata_sim::campaign::{technique_ids, CampaignOptions, Difficulty};

const GOODS: CampaignOptions = CampaignOptions {
    goods: true,
    ..CampaignOptions::GAME
};

fn start(options: CampaignOptions) -> World {
    World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options)
}

/// An island on the way: worlds of the same game, one with somebody baking for the street and no
/// town oven yet, and one with an oven open.
fn island() -> &'static [(World, usize); 2] {
    static ISLAND: OnceLock<[(World, usize); 2]> = OnceLock::new();
    ISLAND.get_or_init(|| {
        let mut world = start(GOODS);
        let mut hand = None;
        for _ in 0..12 * 60 {
            world.advance();
            let campaign = world.campaign().unwrap();
            for town in 0..world.town_count() {
                let step = campaign.goods_step(town);
                if hand.is_none()
                    && step == GoodsStep::GoodHand
                    && !campaign.good_hands(town).is_empty()
                {
                    hand = Some((world.clone(), town));
                }
                if let Some(hand) = &hand {
                    if campaign.shop_works(town, WorkshopKind::Bakery)
                        && campaign.bread_ways(town).town_oven > 0
                    {
                        return [hand.clone(), (world, town)];
                    }
                }
            }
        }
        panic!("no oven in sixty years");
    })
}

fn words(world: &World, town: usize) -> String {
    sheet(world, town).unwrap().words().join("\n")
}

#[test]
fn there_is_no_panel_before_there_is_anything_to_show() {
    let label = "Del campo a la mesa";
    let shows = |world: &World, town: usize| {
        let sheet = View::new(Kind::Government, town).sheet(world);
        sheet.buttons.iter().any(|(text, _)| text == label)
    };
    for options in [GOODS, CampaignOptions::GAME] {
        let mut world = start(options);
        world.advance();
        assert!(sheet(&world, 0).is_none() && !shows(&world, 0));
    }
    let (world, town) = &island()[0];
    assert!(shows(world, *town));
    let mut view = View::new(Kind::Government, *town);
    let first = view.sheet(world);
    view.press(Action::Goods, &first);
    let page = view.sheet(world);
    assert_eq!(page.title, label);
    view.press(Action::Goods, &page);
    assert_eq!(view.sheet(world), first);
}

#[test]
fn the_chain_names_its_people() {
    let (world, town) = &island()[0];
    let campaign = world.campaign().unwrap();
    let hand = campaign.good_hands(*town)[0];
    let told = words(world, *town);
    assert!(told.contains(&world.person(hand).name(hand)), "{told}");
    assert!(told.contains("El primer horno de"), "{told}");
    let (world, town) = &island()[1];
    let campaign = world.campaign().unwrap();
    let told = words(world, *town);
    for shop in campaign.workshops(*town) {
        for &id in &shop.workers {
            assert!(told.contains(&world.person(id).name(id)), "{told}");
        }
    }
    let ways = campaign.bread_ways(*town);
    assert!(told.contains(&format!("Horno del pueblo {}", ways.town_oven)));
    let homes = ways.boiled + ways.own_oven + ways.lent_oven + ways.neighbour + ways.town_oven;
    let meters = sheet(world, *town).unwrap().right.into_iter();
    let sum: u32 = meters
        .filter_map(|item| match item {
            Item::Meter { value, max, .. } => {
                assert_eq!(max, homes);
                Some(value)
            }
            _ => None,
        })
        .sum();
    assert_eq!(sum, homes);
}

#[test]
fn the_next_step_says_what_is_missing() {
    let (world, town) = &island()[0];
    let campaign = world.campaign().unwrap();
    let needs = campaign.goods_needs(*town);
    assert!(!needs.is_empty());
    let told = words(world, *town).replace('\n', " ");
    for need in needs {
        assert!(told.contains(&need.to_lowercase()), "{need}: {told}");
    }
    let (world, town) = &island()[1];
    let campaign = world.campaign().unwrap();
    let told = words(world, *town).replace('\n', " ");
    for kind in WorkshopKind::ALL {
        let has = campaign.workshops(*town).iter().any(|s| s.kind == kind);
        if let Some(what) = campaign.shop_missing(world, *town, kind).filter(|_| !has) {
            if what != Missing::Room {
                assert!(told.contains(lack(what)), "{what:?}: {told}");
            }
        }
    }
}

#[test]
fn an_order_says_its_price_and_is_only_offered_when_it_can_be_given() {
    let (world, town) = &island()[1];
    let campaign = world.campaign().unwrap();
    let page = sheet(world, *town).unwrap();
    let mut closes = 0;
    for item in page.right.iter().chain(&page.left) {
        let Item::Row { text, action, .. } = item else {
            continue;
        };
        let Action::Run(command) = *action else {
            continue;
        };
        if let Command::Workshop(of, kind, true) = command {
            let cost = campaign.can_open(world, of, kind).unwrap();
            assert!(text.contains(&coins(cost)), "{text}");
        }
        closes += u32::from(matches!(command, Command::Workshop(_, _, false)));
        assert!(command.run(&mut world.clone()).is_ok(), "{text}");
    }
    assert!(closes > 0, "its oven can be closed");
}

#[test]
fn one_coin_is_a_coin() {
    assert_eq!([coins(1), coins(2)], ["1 moneda", "2 monedas"]);
}

#[test]
fn no_technique_id_reaches_the_screen() {
    for (world, _) in island() {
        for town in 0..world.town_count() {
            let Some(page) = sheet(world, town) else {
                continue;
            };
            let told = page.words().join("\n");
            for id in technique_ids() {
                assert!(!told.contains(id), "{id}: {told}");
            }
            for item in &page.left {
                if let Item::Line(text, _) = item {
                    assert!(text.chars().count() <= LEFT, "{text}");
                }
            }
            for item in &page.right {
                if let Item::Line(text, _) = item {
                    assert!(text.chars().count() <= RIGHT, "{text}");
                }
            }
        }
    }
}
