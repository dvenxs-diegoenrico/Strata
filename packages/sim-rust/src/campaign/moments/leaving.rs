//! The moment of leaving: a town has been in crisis for months and this home is about to go
//! (`migration.rs` says which, and where to). Almost all go; the followed home is asked.
use super::*;

#[cfg(test)]
mod tests;

/// Answers to leaving, in the order of the card.
pub(super) const GO: usize = 0;
pub(super) const STAY: usize = 1;

/// The place of food among a town's troubles.
const FOOD: usize = 1;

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

/// Homes that would have left at once, were nobody in them awaited by a moment of the followed
/// life. Those moments come first, and the homes leave at dawn.
#[derive(Clone, Default)]
pub(super) struct Bound(Vec<Leaving>);

/// The player learns of it when they leave.
impl std::fmt::Debug for Bound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Bound").finish_non_exhaustive()
    }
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

    /// Keeps why each town is in crisis as it is counted: a grievance fades later that day.
    pub(in super::super) fn note_crises(&mut self, world: &World) {
        if self.surprises_on {
            for town in 0..self.town_count {
                self.moments.crises[town] = self.troubles(world, town, true);
            }
        }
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

    /// The homes but this one whose question waits or that leave at dawn: for the rest of the
    /// month they count as gone.
    fn bound(&self, but: Option<usize>) -> impl Iterator<Item = Leaving> + '_ {
        let waiting = self.moments.waiting.iter();
        let asked = waiting.filter_map(|moment| match moment.about {
            About::Leaving(leaving) => Some(leaving),
            _ => None,
        });
        let all = asked.chain(self.moments.bound.0.iter().copied());
        // One the player moved since is where it is.
        all.filter(move |leaving| {
            Some(leaving.home) != but && self.homes[leaving.home].town == leaving.origin
        })
    }

    /// The people of a town once every home but this one is where it is bound for.
    pub(in super::super) fn headcount(
        &self,
        world: &World,
        town: usize,
        but: Option<usize>,
    ) -> u32 {
        let (mut come, mut go) = (0, 0);
        for leaving in self.bound(but) {
            let members = self.homes[leaving.home].members.len() as u32;
            if leaving.destination == town {
                come += members;
            } else if leaving.origin == town {
                go += members;
            }
        }
        world.towns[town].population + come - go
    }

    /// The places a town has for this home, without those of the homes bound for it.
    pub(in super::super) fn room_for(&self, world: &World, town: usize, home: usize) -> u32 {
        let people = self.headcount(world, town, Some(home));
        world.towns[town].capacity.saturating_sub(people)
    }

    /// The town someone lives in, or is bound for when their home is.
    pub(in super::super) fn bound_town(&self, world: &World, person: usize, home: usize) -> usize {
        let own = self.lives[person].household;
        self.bound(Some(home))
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
        if option == GO && self.awaited(world, home) {
            self.moments.bound.0.push(leaving);
            return;
        }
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
            "El hogar de {} ({}) se queda en {} aunque la crisis lleva {} meses.",
            world.people[members[0]].name(members[0]),
            match members.len() {
                1 => "1 persona".to_owned(),
                count => format!("{count} personas"),
            },
            TOWN_NAMES[leaving.origin],
            self.crisis[leaving.origin]
        );
        let cause = self.weather_causes[leaving.origin];
        self.told(world, &members, cause, text);
    }

    /// Whether a moment that waits needs someone of this home, or the home, in the town.
    fn awaited(&self, world: &World, home: usize) -> bool {
        let mut waiting = self.moments.waiting.iter();
        waiting.any(|moment| self.involves(moment, home) && self.stands(world, moment))
    }

    /// Once nothing waits any more, the homes that were awaited leave if they still can.
    pub(super) fn leave_at_dawn(&mut self, world: &mut World) {
        for leaving in std::mem::take(&mut self.moments.bound.0) {
            if self.leaving_stands(world, leaving) {
                self.act_leaving(world, leaving, GO);
            }
        }
    }

    /// Whoever was asked is not of the home any more: those left do what character would have done.
    pub(super) fn withdraw_leaving(&mut self, world: &mut World, leaving: Leaving, usual: usize) {
        if self.leaving_stands(world, leaving) {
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
                &town_state(leaving.origin, self.moments.crises[leaving.origin], true),
            )
            .replace(
                "{there}",
                &town_state(
                    leaving.destination,
                    self.troubles(world, leaving.destination, false),
                    false,
                ),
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
            risk: vec![(STAY, Risk::Medium)],
        }
    }
}

/// What anyone can see is wrong in a town (`Campaign::troubles`), the one they would leave or not.
fn town_state(town: usize, troubles: [bool; 5], leaving: bool) -> String {
    let texts = &rules::surprises().leaving;
    let missing: Vec<&str> = texts
        .troubles
        .iter()
        .zip(troubles)
        .enumerate()
        .filter(|(_, (_, there))| *there)
        .map(|(index, (text, _))| match index {
            FOOD if !leaving => texts.little_food.as_str(),
            _ => text.as_str(),
        })
        .collect();
    let state = match missing.split_last() {
        None if leaving => texts.eased.clone(),
        None => texts.fine.clone(),
        Some((last, [])) => (*last).to_owned(),
        Some((last, rest)) => format!("{} y {last}", rest.join(", ")),
    };
    texts
        .town
        .replace("{town}", TOWN_NAMES[town])
        .replace("{state}", &state)
}
