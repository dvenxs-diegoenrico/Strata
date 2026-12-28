//! The moment of leaving: a town has been in crisis for months and this home is about to go
//! (`migration.rs` says which, and where to). Almost all go; the followed home is asked.
use super::*;

#[cfg(test)]
mod tests;

/// Answers to leaving, in the order of the card.
pub(super) const GO: usize = 0;
pub(super) const STAY: usize = 1;

/// A home about to leave its town.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Leaving {
    pub home: usize,
    /// The town it was in when it was chosen.
    pub origin: usize,
    pub destination: usize,
    /// The month it was chosen in.
    pub month: u32,
}

impl Moments {
    /// Whether this home chose to stay not long ago.
    pub(in super::super) fn stays_home(&self, home: usize, month: u32) -> bool {
        self.stays.get(&home).is_some_and(|&until| month < until)
    }

    /// A home that lives in another town owes nothing to what it said about the last one.
    pub(in super::super) fn left_town(&mut self, home: usize) {
        self.stays.remove(&home);
    }
}

impl Campaign {
    /// The departures of a month, after everything else of its last day: the followed life
    /// answers once the day is over, and finds everything as residents did. Pleas come first, so
    /// that both are asked and answered in the order in which residents do them.
    pub(in super::super) fn monthly_leavings(&mut self, world: &mut World) {
        if !self.surprises_on || !self.migration_on || !self.day.is_multiple_of(DAYS_PER_MONTH) {
            return;
        }
        let month = self.day / DAYS_PER_MONTH;
        self.moments.stays.retain(|_, until| month < *until);
        self.departures(world);
    }

    /// A home was chosen to leave: one throw of `campaign.surprises`, whoever lives in it.
    pub(in super::super) fn think_of_leaving(
        &mut self,
        world: &mut World,
        home: usize,
        destination: usize,
        month: u32,
    ) {
        let own = world.rng.stream("campaign.surprises");
        let dice = roll(own.expect("surprise stream"), 1_000);
        let usual = if dice < rules::surprises().leaving.stay_permille {
            STAY
        } else {
            GO
        };
        let leaving = Leaving {
            home,
            origin: self.homes[home].town,
            destination,
            month,
        };
        let Some(person) = self.seat_in(world, home) else {
            return self.act_leaving(world, leaving, usual);
        };
        let moment = Moment {
            person,
            usual,
            about: About::Leaving(leaving),
        };
        self.arise(world, moment);
    }

    /// The other homes whose question waits, which count as gone for the rest of the month.
    fn bound(&self, home: usize) -> impl Iterator<Item = Leaving> + '_ {
        let waiting = self.moments.waiting.iter();
        waiting.filter_map(move |moment| match moment.about {
            About::Leaving(leaving) if leaving.home != home => Some(leaving),
            _ => None,
        })
    }

    /// The places a town has for this home, with those of the homes whose question waits.
    pub(in super::super) fn room_for(&self, world: &World, town: usize, home: usize) -> u32 {
        let place = &world.towns[town];
        let (mut capacity, mut people) = (place.capacity, place.population);
        for leaving in self.bound(home) {
            let members = self.homes[leaving.home].members.len() as u32;
            if leaving.destination == town {
                people += members;
            } else if leaving.origin == town {
                capacity += members;
            }
        }
        capacity.saturating_sub(people)
    }

    /// The town someone lives in, or is bound for while the question of their home waits.
    pub(in super::super) fn bound_town(&self, world: &World, person: usize, home: usize) -> usize {
        let own = self.lives[person].household;
        self.bound(home)
            .find(|leaving| leaving.home == own)
            .map_or(world.people[person].town, |leaving| leaving.destination)
    }

    /// While the home is where it was and the destination still takes it.
    pub(super) fn leaving_stands(&self, world: &World, leaving: Leaving) -> bool {
        let home = &self.homes[leaving.home];
        !home.members.is_empty()
            && home.town == leaving.origin
            && self
                .pull(world, leaving.destination, leaving.home)
                .is_some()
    }

    pub(super) fn act_leaving(&mut self, world: &mut World, leaving: Leaving, option: usize) {
        let home = leaving.home;
        if option == GO {
            self.migrate(world, home, leaving.destination, leaving.month);
            // The day has already looked at who holds a post and at what each town has.
            self.end_posts(world);
            self.refresh_markets(world);
            return;
        }
        let until = leaving.month + rules::surprises().leaving.stay_months;
        self.moments.stays.insert(home, until);
        let members = self.homes[home].members.clone();
        let text = format!(
            "El hogar de {} ({} personas) se queda en {} aunque la crisis lleva {} meses.",
            world.people[members[0]].name(members[0]),
            members.len(),
            TOWN_NAMES[leaving.origin],
            self.crisis[leaving.origin]
        );
        let cause = self.weather_causes[leaving.origin];
        self.told(world, &members, cause, text);
    }

    /// When whoever was asked died, those left at home do what character would have done.
    pub(super) fn withdraw_leaving(
        &mut self,
        world: &mut World,
        person: usize,
        leaving: Leaving,
        usual: usize,
    ) {
        if world.people[person].died.is_some() && self.leaving_stands(world, leaving) {
            self.act_leaving(world, leaving, usual);
        }
    }

    pub(super) fn leaving_face(&self, world: &World, person: usize, leaving: Leaving) -> Face {
        let texts = &rules::surprises().leaving;
        let friends = self.friends_in(world, leaving.destination, leaving.home);
        let friends = match friends.collect::<BTreeSet<_>>().len() {
            0 => texts.no_friends.clone(),
            1 => texts.one_friend.clone(),
            count => texts.friends.replace("{count}", &count.to_string()),
        };
        let fill = |text: &str| {
            text.replace(
                "{here}",
                &town_state(leaving.origin, self.lacks(world, leaving.origin)),
            )
            .replace(
                "{there}",
                &town_state(leaving.destination, self.lacks(world, leaving.destination)),
            )
            .replace("{friends}", &friends)
            .replace("{name}", &world.people[person].name(person))
            .replace("{origin}", TOWN_NAMES[leaving.origin])
            .replace("{destination}", TOWN_NAMES[leaving.destination])
            .replace("{months}", &self.crisis[leaving.origin].to_string())
        };
        Face {
            choices: &texts.options,
            situation: fill(&texts.situation),
            costs: texts.options.iter().map(|o| fill(&o.cost)).collect(),
            blocked: vec![None; texts.options.len()],
            risk: (STAY, Risk::Medium),
        }
    }
}

/// What anyone can see that a town lacks (`Campaign::lacks`).
fn town_state(town: usize, lacks: [bool; 3]) -> String {
    let texts = &rules::surprises().leaving;
    let missing: Vec<&str> = texts
        .lacks
        .iter()
        .zip(lacks)
        .filter_map(|(text, lacks)| lacks.then_some(text.as_str()))
        .collect();
    let state = match missing.split_last() {
        None => texts.fine.clone(),
        Some((last, [])) => (*last).to_owned(),
        Some((last, rest)) => format!("{} y {last}", rest.join(", ")),
    };
    texts
        .town
        .replace("{town}", TOWN_NAMES[town])
        .replace("{state}", &state)
}
