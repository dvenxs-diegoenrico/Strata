//! Of whom a town tells its children (`campaign/fame.rs`), under «Memoria»: what is said beside what
//! happened, how many tell it and how the followed life heard it.
use strata_sim::campaign::{rank_title, track_name, Campaign, Fame};
use strata_sim::demo_world::World;

pub fn told(world: &World, campaign: &Campaign, fame: &Fame) -> String {
    let who = world.person(fame.person);
    let name = who.name(fame.person);
    let trade = fame.fact.rank.map_or_else(String::new, |(track, rank)| {
        let (track, rank) = (usize::from(track), usize::from(rank));
        format!(", {} ({})", rank_title(track, rank), track_name(track))
    });
    let unit = fame.fact.unit;
    let happened = unit.count(fame.fact.number);
    let said = campaign.fame_said(world, fame);
    let tale = if said.least == said.most && said.figure == fame.fact.number {
        "se cuenta tal como fue".to_owned()
    } else if said.least == said.most {
        format!("se cuenta que {}", unit.count(said.figure))
    } else {
        let (least, most) = (said.least, unit.count(said.most));
        format!("quien menos dice, {least}; quien más, {most}")
    };
    let share = said.hold * 100 / said.of.max(1);
    let lived = match said.lived {
        0 => "ya no queda nadie que lo viera".to_owned(),
        1 => "1 lo vio".to_owned(),
        many => format!("{many} lo vieron"),
    };
    let heard = campaign.followed().and_then(|id| {
        let mut told = campaign.fame_told(id);
        let heard = told.find(|heard| heard.event == fame.event)?;
        let from = heard.from?;
        let me = world.person(id).name(id);
        let from = world.person(from).name(from);
        let figure = unit.count(heard.figure(&fame.fact));
        Some(format!(" {me} se lo oyó a {from}: {figure}."))
    });
    let kind = fame.kind.name();
    format!(
        "{kind}: {name}{trade}. Fueron {happened}; {tale}. Lo sabe el {share} % del pueblo; {lived}.{}",
        heard.unwrap_or_default()
    )
}

#[cfg(test)]
mod tests {
    use crate::government::sheet;
    use crate::sheet::Item;
    use strata_sim::campaign::{CampaignOptions, Difficulty};
    use strata_sim::demo_world::World;

    #[test]
    fn a_town_puts_what_is_said_beside_what_happened() {
        let options = CampaignOptions {
            fame: true,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(1, 1_100, Difficulty::Gentle, options);
        // Until some child has grown up on a story: whoever is followed is one of them.
        let (town, child) = loop {
            for _ in 0..336 {
                world.advance_day();
            }
            let campaign = world.campaign().unwrap();
            let heard = (0..world.town_count()).find_map(|town| {
                let fame = campaign.fames(town).next()?;
                let mut here = world.residents(town);
                let child = here.find(|&id| {
                    let mut told = campaign.fame_told(id);
                    told.any(|heard| heard.event == fame.event && heard.from.is_some())
                })?;
                Some((town, child))
            });
            if let Some(found) = heard {
                break found;
            }
            assert!(world.month() < 60 * 12, "sixty years and nobody told of");
        };
        world.follow(child).unwrap();
        let lines = sheet(&world, town).right.into_iter();
        let lines = lines.filter_map(|item| match item {
            Item::Line(text, _) => Some(text),
            _ => None,
        });
        let text = lines.collect::<Vec<_>>().join(" ");
        let campaign = world.campaign().unwrap();
        for fame in campaign.fames(town) {
            let name = world.person(fame.person).name(fame.person);
            let happened = fame.fact.unit.count(fame.fact.number);
            assert!(text.contains(fame.kind.name()), "{text}");
            assert!(text.contains(&name), "{text}");
            assert!(text.contains(&format!("Fueron {happened};")), "{text}");
        }
        assert!(text.contains(" se lo oyó a "), "{text}");
    }
}
