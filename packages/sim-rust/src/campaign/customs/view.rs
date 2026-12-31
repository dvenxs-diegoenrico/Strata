//! What others can ask about customs, and the digest of a save. Nothing here changes the game.
use super::*;

impl Campaign {
    /// All of it as numbers, for the digest of a save. Nothing without the layer.
    pub(crate) fn what_is_customary(&self) -> Vec<u32> {
        let mut out = Vec::new();
        for custom in &self.customs.kept {
            out.extend([custom.town as u32, custom.kind as u32, custom.event as u32]);
            out.extend([custom.founder as u32, custom.keeper as u32, custom.since]);
            out.extend([custom.times, custom.missed, custom.fed]);
            out.push(custom.about.map_or(u32::MAX, |kind| kind as u32));
            let homes = custom.homes.iter();
            out.extend(homes.flat_map(|&(home, years)| [home as u32, years]));
            out.push(custom.heir.map_or(u32::MAX, |id| id as u32));
            out.extend(custom.refused.iter().map(|&home| home as u32));
            for &(home, helps) in &custom.said {
                out.extend([home as u32, helps.map_or(2, u32::from)]);
            }
        }
        let seen = self.customs.hungry.iter();
        for seen in seen {
            out.extend([seen.person as u32, seen.event as u32, u32::from(seen.died)]);
            out.extend(seen.family.iter().map(|&id| id as u32));
        }
        if let Some(no) = self.customs.declined {
            out.extend([no.who as u32, no.day, u32::from(no.chosen)]);
        }
        let began = self.customs.began.iter();
        out.extend(began.flat_map(|(&town, &day)| [town as u32, day]));
        out
    }

    /// The customs of a town, in the order they began.
    pub fn customs(&self, town: usize) -> impl Iterator<Item = &Custom> {
        let kept = self.customs.kept.iter();
        kept.filter(move |custom| custom.town == town)
    }

    /// The table a town has laid today.
    pub fn table_today(&self, town: usize) -> Option<&Table> {
        let mut today = self.customs.today.iter();
        today.find(|table| table.custom.town == town)
    }

    /// The table an event of today tells of: a town may lay two on one day. Whoever dies later that day
    /// is still among those who ate.
    pub fn table_of(&self, event: usize) -> Option<&Table> {
        let mut today = self.customs.today.iter();
        today.find(|table| table.custom.last == Some(event))
    }

    /// How many days there are to the next time a custom's day comes, one at least.
    pub fn days_to_table(&self, custom: &Custom) -> u32 {
        let of_year = self.day_of_table(custom).unwrap_or(0);
        let to = (of_year + DAYS_PER_YEAR - self.day % DAYS_PER_YEAR) % DAYS_PER_YEAR;
        if to == 0 {
            DAYS_PER_YEAR
        } else {
            to
        }
    }

    /// The next table to come as it would be with things as they stand, and the days there are to it.
    pub fn next_table(&self, world: &World, town: usize) -> Option<(Table, u32)> {
        let customs = self
            .customs(town)
            .map(|custom| (custom, self.days_to_table(custom)));
        let (custom, to) = customs.min_by_key(|(_, to)| *to)?;
        Some((self.laying(world, custom), to))
    }

    /// Whether an event is of a table laid as every year.
    pub(in super::super) fn is_usual_table(&self, event: usize) -> bool {
        self.customs.routine.binary_search(&event).is_ok()
    }
}
