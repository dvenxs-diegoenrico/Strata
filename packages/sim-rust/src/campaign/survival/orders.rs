//! What the player decides for the followed life: how to find food when the home has no bread, and
//! whether to be taken in if left alone. The same dice and rules as for everyone else.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fend {
    /// Always by this way, 0 to 3.
    Way(u8),
    /// By whatever suits them best, as residents do.
    BestWay,
    TakenIn,
    Alone,
    /// To be taken in or not, as their character says.
    AsTheyAre,
}

impl Fend {
    /// A place here is what a save records.
    pub const ALL: [Self; WAYS + 4] = [
        Self::Way(0),
        Self::Way(1),
        Self::Way(2),
        Self::Way(3),
        Self::BestWay,
        Self::TakenIn,
        Self::Alone,
        Self::AsTheyAre,
    ];

    pub(crate) fn place(self) -> u32 {
        let place = Self::ALL.iter().position(|&known| known == self);
        place.expect("every order is in the list") as u32
    }
}

impl World {
    /// How the followed person fends for themselves. A command, so it is replayed.
    pub fn fend(&mut self, person: usize, choice: Fend) -> Result<(), &'static str> {
        self.seat_order(|campaign, world| campaign.fend(world, person, choice))
    }
}

impl Campaign {
    /// The way the player chose for this person, if any.
    pub fn chosen_way(&self, person: usize) -> Option<usize> {
        let wits = self.survival.wits.get(person)?;
        wits.way.filter(|_| wits.chosen).map(usize::from)
    }

    fn fend(&mut self, world: &World, person: usize, choice: Fend) -> Result<(), &'static str> {
        if self.followed != Some(person) || world.people[person].died.is_some() {
            return Err("Solo se decide por la vida que sigues.");
        }
        match choice {
            Fend::Way(_) | Fend::BestWay => {
                if !self.survival.on {
                    return Err("En esta partida nadie se busca la vida.");
                }
                if world.people[person].age(world.month) < rules().from_age {
                    return Err("Todavía es muy pequeño para eso.");
                }
                let Some(wits) = self.survival.wits.get_mut(person) else {
                    return Err("El día aún no ha empezado.");
                };
                wits.chosen = choice != Fend::BestWay;
                wits.way = match choice {
                    Fend::Way(way) => Some(way),
                    _ => None,
                };
            }
            Fend::TakenIn | Fend::Alone | Fend::AsTheyAre => {
                if !self.refuge_enabled() {
                    return Err("En esta partida nadie acoge a nadie.");
                }
                let alone = match choice {
                    Fend::AsTheyAre => None,
                    _ => Some(choice == Fend::Alone),
                };
                self.choose_alone(person, alone);
            }
        }
        self.inputs.push(Input::Fend {
            tick: self.day * HOURS_PER_DAY,
            person,
            choice,
        });
        Ok(())
    }
}
