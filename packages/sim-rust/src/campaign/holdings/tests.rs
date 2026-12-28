use super::*;
use crate::demo_world::World;

const ON: CampaignOptions = CampaignOptions {
    holdings: true,
    ..CampaignOptions::GAME
};

/// Twenty arable tiles give forty plots, for more families than that.
#[test]
fn a_town_short_of_plots_leaves_the_last_families_without() {
    let mut world = World::new_seeded_campaign(1, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
    let mut campaign = world.campaign.take().unwrap();
    let mut left = 20;
    for land in &mut campaign.terrain.tiles {
        if land.town == 1 && land.yields().food > 0 {
            if left == 0 {
                land.town = 0;
            } else {
                left -= 1;
            }
        }
    }
    campaign.holdings_found(&world);
    let of = |kind, private: bool| {
        let all = campaign.holdings().iter();
        all.filter(|h| h.town == 0 && h.kind == kind)
            .filter(|h| (h.parts[0].owner != Owner::Common) == private)
            .count()
    };
    let families = of(HoldingKind::House, true);
    assert!(families > 40, "{families}");
    assert_eq!(of(HoldingKind::Field, true), 40);
    assert_eq!(of(HoldingKind::Field, false), 0);
    let told = |words: &str| {
        let events = campaign.events().filter(|e| e.town == Some(0));
        events.filter(|e| e.text.contains(words)).count()
    };
    assert_eq!(told("ya no quedaba tierra"), families - 40);
}

#[test]
fn shares_of_a_thing_add_up() {
    for owners in 1..=4 {
        let parts = shared(&(0..owners).collect::<Vec<_>>());
        assert_eq!(parts.iter().map(|p| p.permille).sum::<u16>(), 1_000);
        assert!(parts.windows(2).all(|p| p[0].permille >= p[1].permille));
    }
}

#[test]
fn bad_data_is_refused() {
    let good = include_str!("../../../../../data/world/holdings.json");
    assert!(parse(good).is_ok());
    let bad = [
        ("\"plotsPerTile\": 2", "\"plotsPerTile\": 0"),
        ("\"foundingPermille\": 1500", "\"foundingPermille\": 900"),
        ("\"ownerPermille\": 250", "\"ownerPermille\": 1250"),
        ("\"upTo\": 255", "\"upTo\": 200"),
        ("\"upTo\": 35", "\"upTo\": 5"),
    ];
    for (from, to) in bad {
        assert!(good.contains(from), "{from}");
        assert!(parse(&good.replace(from, to)).is_err(), "{to}");
    }
    assert!(ON.holdings);
}
