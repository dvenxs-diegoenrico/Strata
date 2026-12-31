//! One game that asks the followed life about everything the rules can ask.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind, MomentKind};
use strata_sim::demo_world::World;

const MONTH: u32 = 28;
const KINDS: usize = MomentKind::ALL.len();

/// Plays with every kind of moment of a grown life until every kind of moment was answered, or `years` are
/// over. The seat goes to a grown-up, to another when they die, and to whoever the evening of a
/// month is about to ask what nobody was asked yet: a copy that lives it first says who. A levy is
/// asked about only when it is worth a day's bread, so until one is, whoever is richest has the seat.
pub fn play(seed: u32, years: u32) -> (World, [u32; KINDS]) {
    let options = CampaignOptions {
        choices: true,
        surprises: true,
        promotions: true,
        childhood: false,
        childhood_surprises: false,
        // The islands that meet every kind were found before hands, goods, era steps, the grain
        // layers, childhood, the inner life, the land and office careers, the days of remembrance and daily bread joined the game; `surprises_goods.rs` lives today's game.
        temper: false,
        provision: false,
        goods: false,
        hands: false,
        posts: false,
        ties: true,
        era_steps: false,
        holdings: false,
        psyche: false,
        land: false,
        offices: false,
        lore: false,
        survival: false,
        refuge: false,
        remembrance: false,
        daily_bread: false,
        customs: false,
        fame: false,
        // Nor charters, minting and the laws of an era, in the game since 2026-12-30.
        charters: false,
        districts: false,
        mint: false,
        era_rules: false,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    let (mut asked, mut answers) = ([0; KINDS], 0);
    while world.month() < years * 12 && !all_asked(&asked) {
        let followed = world.campaign().unwrap().followed();
        let someone = grown_up(&world).filter(|_| followed.is_none_or(|id| !world.alive(id)));
        let evening = (world.tick() / 24 + 1).is_multiple_of(MONTH);
        let awaited = evening.then(|| about_to_be_asked(&world, &asked)).flatten();
        let taxed = (evening && asked[MomentKind::Levy as usize] == 0).then(|| richest(&world));
        if let Some(id) = awaited
            .or(taxed.flatten())
            .or(someone)
            .filter(|&id| followed != Some(id))
        {
            world.follow(id).unwrap();
        }
        world.advance_day();
        let id = world.campaign().unwrap().followed().unwrap();
        while let Some(card) = world.moment(id) {
            asked[world.moment_kind(id).unwrap() as usize] += 1;
            let mut turn = (0..card.options.len()).cycle().skip(answers % 3);
            let option = turn.find(|&option| card.options[option].blocked.is_none());
            world.answer(id, option).unwrap();
            answers += 1;
        }
    }
    (world, asked)
}

/// Whether every kind came, but deals, rents and workshops, which need property, and customs: the tests
/// of `campaign/holdings/asked`, `tests/bosses.rs` and `campaign/customs` have theirs.
pub fn all_asked(asked: &[u32; KINDS]) -> bool {
    let elsewhere = [
        MomentKind::Deal,
        MomentKind::Rent,
        MomentKind::Shop,
        MomentKind::Custom,
    ];
    let mut kinds = MomentKind::ALL.into_iter();
    kinds.all(|kind| elsewhere.contains(&kind) || asked[kind as usize] > 0)
}

fn grown_up(world: &World) -> Option<usize> {
    let mut lives = (0..world.town_count()).flat_map(|town| world.residents(town));
    lives.find(|&id| (18..25).contains(&world.person(id).age(world.month())))
}

/// The first grown-up of the home that holds most coin.
pub fn richest(world: &World) -> Option<usize> {
    let campaign = world.campaign()?;
    let coins = |id| {
        let home = campaign.life(id)?.household;
        campaign.household(home).map(|home| home.coins)
    };
    let lives = (0..world.town_count()).flat_map(|town| world.residents(town));
    let grown = lives.filter(|&id| (18..45).contains(&world.person(id).age(world.month())));
    grown.max_by_key(|&id| (coins(id), std::cmp::Reverse(id)))
}

/// Whoever leads a home that leaves tonight, or lives where a rising breaks out.
fn about_to_be_asked(world: &World, asked: &[u32; KINDS]) -> Option<usize> {
    let before = world.campaign().unwrap().events().count();
    let mut night = world.clone();
    night.advance_day();
    let campaign = night.campaign().unwrap();
    let mut told = campaign.events().skip(before);
    told.find_map(|event| match event.kind {
        EventKind::Relocation if asked[MomentKind::Leaving as usize] == 0 => {
            event.text.contains(" emigra de ").then(|| event.actors[0])
        }
        EventKind::War if asked[MomentKind::Rising as usize] == 0 => {
            let at_war = |world: &World, town| world.campaign().unwrap().rebellion(town).is_some();
            let rises = |&town: &usize| at_war(&night, town) && !at_war(world, town);
            let town = event.town.filter(rises)?;
            let ruler = campaign.seat(town).map(|seat| seat.ruler);
            let adult = |id: usize| night.person(id).age(night.month()) >= 18;
            let mut lives = night.residents(town);
            lives.find(|&id| adult(id) && !event.actors.contains(&id) && ruler != Some(id))
        }
        _ => None,
    })
    .filter(|&id| world.alive(id))
}
