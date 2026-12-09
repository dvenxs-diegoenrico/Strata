use strata_sim::{
    campaign::{Campaign, Difficulty, DroughtProtection, EventKind, WorkKind},
    demo_world::{Decree, World},
    replay,
};

fn riverside_site(game: &Campaign) -> usize {
    let terrain = game.terrain();
    game.founding_sites()
        .iter()
        .enumerate()
        .find(|&(tile, &allowed)| {
            allowed
                && tile != terrain.towns[0].tile
                && terrain.water_access(tile).unwrap().river == Some(1)
        })
        .unwrap()
        .0
}

#[test]
fn chosen_site_moves_only_puerto_and_uses_its_actual_water() {
    let mut world = World::new_seeded_campaign(42, 100, Difficulty::Gentle, Default::default());
    let campaign = world.campaign().unwrap();
    let before = campaign.terrain().clone();
    let chosen = riverside_site(campaign);
    assert!(world.found_puerto(usize::MAX).is_err());
    assert!(world.found_puerto(before.towns[1].tile).is_err());
    world.found_puerto(chosen).unwrap();
    assert!(world.found_puerto(chosen).is_err());
    let campaign = world.campaign().unwrap();
    let terrain = campaign.terrain();
    assert_eq!(terrain.towns[0].tile, chosen);
    assert_eq!(terrain.tiles[chosen].town, 1);
    assert_eq!(terrain.towns[1..], before.towns[1..]);
    assert_eq!(campaign.drought_protection(0), DroughtProtection::River);
    let saved = replay::restore(&replay::encode(&world)).unwrap();
    assert_eq!(saved.campaign().unwrap().terrain(), terrain);
    assert!(world.decree(0, Decree::Drought).is_err());
}

#[test]
fn works_need_the_right_tile_and_a_free_crew_and_survive_reload() {
    let mut world = World::new_seeded_campaign(42, 100, Difficulty::Gentle, Default::default());
    let center = riverside_site(world.campaign().unwrap());
    assert!(world.build_puerto(center, WorkKind::Farm).is_err());
    world.found_puerto(center).unwrap();
    let campaign = world.campaign().unwrap();
    let (tile, bonus) = (0..campaign.terrain().tiles.len())
        .find_map(|tile| {
            campaign
                .work_bonus(tile, WorkKind::Farm)
                .ok()
                .map(|bonus| (tile, bonus))
        })
        .unwrap();
    let base = campaign.grain_percent(0);
    world.build_puerto(tile, WorkKind::Farm).unwrap();
    assert!(world.build_puerto(tile, WorkKind::Fishery).is_err());
    let mut restored = replay::restore(&replay::encode(&world)).unwrap();
    let days = WorkKind::Farm.days();
    for _ in 1..days {
        world.advance_day();
        restored.advance_day();
    }
    assert_eq!(world.campaign().unwrap().grain_percent(0), base);
    world.advance_day();
    restored.advance_day();
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.grain_percent(0), base + bonus);
    assert_eq!(world.towns(), restored.towns());
    assert_eq!(campaign.works(), restored.campaign().unwrap().works());
    assert!(campaign.events().eq(restored.campaign().unwrap().events()));
    let ready = campaign
        .events()
        .find(|e| e.kind == EventKind::WorkFinished)
        .unwrap();
    assert_eq!(
        campaign.event(ready.cause.unwrap()).unwrap().kind,
        EventKind::WorkStarted
    );
    assert!(world.build_puerto(tile, WorkKind::Farm).is_err());
}

#[test]
fn a_fishery_uses_the_crew_then_improves_the_daily_catch() {
    let mut world = World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, Default::default());
    let center = riverside_site(world.campaign().unwrap());
    world.found_puerto(center).unwrap();
    let game = world.campaign().unwrap();
    let options = 0..game.terrain().tiles.len();
    let fishery = options
        .clone()
        .filter_map(|tile| {
            game.work_bonus(tile, WorkKind::Fishery)
                .ok()
                .map(|bonus| (bonus, tile))
        })
        .max()
        .unwrap()
        .1;
    let farm = options
        .filter(|&tile| tile != fishery)
        .find(|&tile| game.work_bonus(tile, WorkKind::Farm).is_ok())
        .unwrap();
    let mut control = replay::restore(&replay::encode(&world)).unwrap();
    world.build_puerto(fishery, WorkKind::Fishery).unwrap();
    assert_eq!(
        world.build_puerto(farm, WorkKind::Farm),
        Err("La cuadrilla está ocupada.")
    );
    world.advance_day();
    control.advance_day();
    let food = |w: &World| w.campaign().unwrap().food_report(0).unwrap();
    assert!(food(&world).harvest < food(&control).harvest);
    for _ in 0..WorkKind::Fishery.days() {
        world.advance_day();
        control.advance_day();
    }
    assert!(food(&world).fish_caught > food(&control).fish_caught);
    world.build_puerto(farm, WorkKind::Farm).unwrap();
}
