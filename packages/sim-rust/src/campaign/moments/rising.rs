//! The moment of a rising: a town takes arms against its government (`rebellion.rs`). Most of its
//! adults stay with their group; a few cross over, declare themselves or keep out. The followed
//! one is asked.
use super::*;

#[cfg(test)]
mod tests;

/// Answers to a rising, in the order of the card.
pub(super) const JOIN: usize = 0;
pub(super) const DEFEND: usize = 1;
pub(super) const KEEP_OUT: usize = 2;
/// What most do, and no answer of the card: to stand with their group and say nothing.
pub(super) const UNDECLARED: usize = 3;

/// The council's group that rises; the other two stand with the government.
const PEOPLE: usize = 1;

/// The side someone took.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Stance {
    Rebels,
    Government,
    Out,
}

/// Who took a side in each town at war.
#[derive(Clone, Default, PartialEq, Eq)]
pub(super) struct Stances([BTreeMap<usize, Stance>; MAX_TOWNS]);

/// What residents chose is told to nobody.
impl std::fmt::Debug for Stances {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Stances").finish_non_exhaustive()
    }
}

/// Whether someone of these groups (`Campaign::grouping`) is of the people, who rise.
fn rises(groups: &[Vec<usize>; 3], id: usize) -> bool {
    groups[PEOPLE].binary_search(&id).is_ok()
}

/// What character does with this throw of the dice (0 to 999).
fn usual_side(dice: u32, rises: bool) -> usize {
    let rule = &rules::surprises().rising;
    let [own, other] = if rises {
        [JOIN, DEFEND]
    } else {
        [DEFEND, JOIN]
    };
    let declare = rule.cross_permille + rule.declare_permille;
    if dice < rule.cross_permille {
        other
    } else if dice < declare {
        own
    } else if dice < declare + rule.out_permille {
        KEEP_OUT
    } else {
        UNDECLARED
    }
}

impl Campaign {
    /// A town has just risen: one throw of `campaign.surprises` for each of its adults but the
    /// two who have chosen already, whoever leads it and whoever rules. The first fighting is a
    /// month away, so it matters to nobody how soon the followed life answers.
    pub(in super::super) fn take_sides(
        &mut self,
        world: &mut World,
        town: usize,
        groups: &[Vec<usize>; 3],
    ) {
        let Some(war) = self.rebellion(town).filter(|_| self.surprises_on) else {
            return;
        };
        let mut adults = groups.concat();
        adults.sort_unstable();
        adults.retain(|&id| !self.has_chosen(town, id));
        for person in adults {
            let dice = throw(world);
            let moment = Moment {
                person,
                usual: usual_side(dice, rises(groups, person)),
                about: About::Rising {
                    town,
                    event: war.event,
                },
            };
            self.arise(world, moment);
        }
    }

    /// Whether this is who leads the rising of the town or who rules it now.
    fn has_chosen(&self, town: usize, id: usize) -> bool {
        self.rebellion(town).is_some_and(|war| war.organizer == id)
            || self.seat(town).is_some_and(|seat| seat.ruler == id)
    }

    /// The side an adult of the town took, if it still counts.
    fn stance(&self, town: usize, id: usize) -> Option<Stance> {
        let stance = self.moments.stances.0[town].get(&id).copied();
        stance.filter(|_| !self.has_chosen(town, id))
    }

    /// The adults of the town on each side, rebels and government: their groups, without those who
    /// crossed over or keep out, and then those who came from the other side.
    pub(in super::super) fn sides(&self, town: usize, groups: &[Vec<usize>; 3]) -> [Vec<usize>; 2] {
        let [owners, people, faithful] = groups;
        let government: Vec<usize> = owners.iter().chain(faithful).copied().collect();
        let pick = |from: &[usize], keep: &dyn Fn(Option<Stance>) -> bool| -> Vec<usize> {
            let from = from.iter().copied();
            from.filter(|&id| keep(self.stance(town, id))).collect()
        };
        let [mut rebels, mut loyal] = [
            pick(people, &|s| s.is_none_or(|s| s == Stance::Rebels)),
            pick(&government, &|s| s.is_none_or(|s| s == Stance::Government)),
        ];
        rebels.extend(pick(&government, &|s| s == Some(Stance::Rebels)));
        loyal.extend(pick(people, &|s| s == Some(Stance::Government)));
        [rebels, loyal]
    }

    /// The power that those who declared for each side add to it.
    pub(in super::super) fn declared_power(
        &self,
        town: usize,
        sides: &[Vec<usize>; 2],
    ) -> [i64; 2] {
        let rule = &rules::surprises().rising;
        sides.each_ref().map(|side| {
            let declared = side.iter().filter(|&&id| self.stance(town, id).is_some());
            (declared.count() as i64 * rule.strength).min(rule.strength_cap)
        })
    }

    /// The war of a town is over, by any road: the winners remember who stood where, and nobody
    /// has a side any more.
    pub(in super::super) fn end_rising(
        &mut self,
        world: &World,
        town: usize,
        winner: Option<Stance>,
    ) {
        if let Some(winner) = winner.filter(|_| !self.moments.stances.0[town].is_empty()) {
            self.remember_sides(world, town, winner);
        }
        self.moments.stances.0[town].clear();
        self.rebellions[town] = None;
    }

    /// What the acquaintances of each person who took a side think of them now, among the winners.
    fn remember_sides(&mut self, world: &World, town: usize, winner: Stance) {
        let rule = &rules::surprises().rising;
        let [rebels, loyal] = self.sides(town, &self.grouping(world, town));
        let mut declared = Vec::new();
        for &id in rebels.iter().chain(&loyal) {
            if let Some(stance) = self.stance(town, id) {
                let change = if stance == winner {
                    rule.with_opinion
                } else {
                    rule.against_opinion
                };
                declared.push((id, change));
            }
        }
        // Whatever group they are of, the rebels follow the leader, and whoever rules, unless they
        // lead, is the government.
        let leader = self.rebellion(town).map(|war| war.organizer);
        let ruler = self.seat(town).map(|seat| seat.ruler);
        let (rebels, rulers): (Vec<usize>, Vec<usize>) = rebels
            .into_iter()
            .filter(|&id| Some(id) != leader)
            .partition(|&id| Some(id) != ruler);
        let winners: Vec<usize> = if winner == Stance::Rebels {
            rebels.into_iter().chain(leader).collect()
        } else {
            let loyal = loyal.into_iter().filter(|&id| Some(id) != leader);
            loyal.chain(rulers).collect()
        };
        for id in winners {
            for &(peer, change) in &declared {
                let mut opinions = self.lives[id].opinions.iter();
                if opinions.any(|(known, _)| *known == peer) {
                    self.move_opinion(id, peer, change);
                }
            }
        }
    }

    /// While that rising goes on under who started it, and they live in the town and neither lead
    /// it nor rule.
    pub(super) fn rising_stands(
        &self,
        world: &World,
        person: usize,
        town: usize,
        event: usize,
    ) -> bool {
        self.rebellion(town)
            .is_some_and(|war| war.event == event && world.people[war.organizer].died.is_none())
            && world.people[person].town == town
            && !self.has_chosen(town, person)
    }

    pub(super) fn act_rising(
        &mut self,
        world: &World,
        person: usize,
        (town, event): (usize, usize),
        option: usize,
        chosen: bool,
    ) {
        let (stance, does) = match option {
            JOIN => (Stance::Rebels, "se une al alzamiento de"),
            DEFEND => (Stance::Government, "se pone del lado del gobierno en"),
            KEEP_OUT => (Stance::Out, "se mantiene al margen del alzamiento de"),
            _ => return,
        };
        self.moments.stances.0[town].insert(person, stance);
        if self.has_seat(person) {
            let name = world.people[person].name(person);
            let text = format!("{name} {does} {}.", TOWN_NAMES[town]);
            let told = self.told(world, &[person], Some(event), text);
            // What the player declares is for all to see, and news to whoever has them against. A side
            // that character takes is as quiet as any resident's.
            let against = match stance {
                Stance::Rebels => self
                    .seat(town)
                    .map(|seat| seat.ruler)
                    // A ruler can lead the rising: whoever joins is with them.
                    .filter(|&ruler| self.rebellion(town).map(|war| war.organizer) != Some(ruler)),
                Stance::Government => self.rebellion(town).map(|war| war.organizer),
                Stance::Out => None,
            };
            if let Some(against) = against.filter(|_| chosen) {
                self.psyche_tone(told, -2);
                self.psyche_befell(told, vec![against]);
            }
        }
    }

    pub(super) fn rising_face(&self, world: &World, person: usize, town: usize) -> Face {
        let texts = &rules::surprises().rising;
        let name = |id: Option<usize>| id.map_or_else(String::new, |id| world.people[id].name(id));
        let groups = self.grouping(world, town);
        let group = groups.iter().position(|group| group.contains(&person));
        let leader = self.rebellion(town).map(|war| war.organizer);
        let ruler = self.seat(town).map(|seat| seat.ruler);
        let situation = if leader == ruler {
            &texts.ruler_leads
        } else {
            &texts.situation
        };
        let situation = situation
            .replace("{group}", group.map_or("", |group| &texts.groups[group]))
            .replace("{name}", &name(Some(person)))
            .replace("{leader}", &name(leader))
            .replace("{ruler}", &name(ruler))
            .replace("{town}", TOWN_NAMES[town]);
        Face {
            choices: &texts.options,
            situation,
            costs: texts.options.iter().map(|o| o.cost.clone()).collect(),
            blocked: vec![None; texts.options.len()],
            risk: vec![(JOIN, Risk::High), (DEFEND, Risk::High)],
        }
    }
}
