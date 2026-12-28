//! The moment of an accusation: someone was robbed, nobody saw the thief, and they suspect this
//! person, rightly or not.
use super::*;

#[cfg(test)]
mod tests;

/// Answers to an accusation, in the order of the card.
pub(super) const QUIET: usize = 0;
pub(super) const DENY: usize = 1;
pub(super) const PAY_BACK: usize = 2;

impl rules::Accusation {
    /// Chance, in permille, that someone with this opinion of the accused believes a denial.
    fn believe_chance(&self, opinion: i8, guilty: bool) -> u32 {
        let lie = if guilty { self.believe_less_if_true } else { 0 };
        let chance = self.believe_permille + self.believe_per_opinion * i32::from(opinion) - lie;
        chance.clamp(self.believe_min, self.believe_max) as u32
    }
}

impl Campaign {
    /// A tale was born of a theft nobody saw, and `taken` coins are missed. Whoever it names
    /// answers: residents at once, the followed life when asked. The dice thrown are the same
    /// whoever that is.
    pub(in super::super) fn accused(&mut self, world: &mut World, tale: usize, taken: u64) {
        if !self.surprises_on {
            return;
        }
        let own = world
            .rng
            .stream("campaign.surprises")
            .expect("surprise stream");
        let belief = roll(own, 1_000);
        let temper = roll(own, 1_000);
        let person = self.tales[tale].subject;
        let guilty = !self.tales[tale].is_false();
        let opinion = self.lives[self.accuser(tale)]
            .opinions
            .iter()
            .find(|(peer, _)| *peer == person)
            .map_or(0, |(_, opinion)| *opinion);
        let rule = &rules::surprises().accusation;
        let moment = Moment {
            person,
            usual: self.usual_defence(person, guilty, temper),
            about: About::Accusation {
                tale,
                taken,
                believed: belief < rule.believe_chance(opinion, guilty),
            },
        };
        let home = &self.homes[self.lives[person].household];
        if world.people[person].age(world.month) >= 16
            && home.members.contains(&person)
            && self.stands(world, &moment)
        {
            self.arise(world, moment);
        }
    }

    /// What character does with this throw of the dice (0 to 999): the outgoing deny, and the
    /// scrupulous pay what they did take.
    fn usual_defence(&self, person: usize, guilty: bool, dice: u32) -> usize {
        let rule = &rules::surprises().accusation;
        let life = &self.lives[person];
        let deny = rule.deny_permille * u32::from(life.traits[2]) / 255;
        let pay = rule.pay_back_permille * justice::morals(life) as u32 / 255;
        if dice < deny {
            DENY
        } else if guilty && dice < deny + pay {
            PAY_BACK
        } else {
            QUIET
        }
    }

    /// Whoever was robbed and told the tale first.
    fn accuser(&self, tale: usize) -> usize {
        self.events[self.tales[tale].event].actors[0]
    }

    pub(super) fn accusation_stands(&self, world: &World, person: usize, tale: usize) -> bool {
        let accuser = &world.people[self.accuser(tale)];
        accuser.died.is_none()
            && accuser.town == world.people[person].town
            && self.belief(self.accuser(tale), tale) > 0
    }

    fn can_pay_back(&self, person: usize, taken: u64) -> bool {
        self.homes[self.lives[person].household].coins >= taken
    }

    /// Keeping quiet changes nothing, so nothing is told of it. Whoever would pay and cannot any
    /// more keeps quiet.
    pub(super) fn act_accusation(
        &mut self,
        world: &World,
        person: usize,
        tale: usize,
        taken: u64,
        believed: bool,
        option: usize,
    ) {
        let rule = &rules::surprises().accusation;
        let accuser = self.accuser(tale);
        let rumor = Some(self.tales[tale].event);
        let name = world.people[person].name(person);
        let other = world.people[accuser].name(accuser);
        match option {
            DENY => {
                let end = if believed {
                    self.forget(accuser, tale);
                    "le creyó"
                } else {
                    let opinions = &mut self.lives[accuser].opinions;
                    change_opinion(opinions, person, rule.disbelieved_opinion);
                    "no le creyó"
                };
                let text = format!("{name} negó haber robado a {other}, que {end}.");
                self.told(world, &[person, accuser], rumor, text);
            }
            PAY_BACK if self.can_pay_back(person, taken) => {
                let homes = [person, accuser].map(|id| self.lives[id].household);
                ledger::transfer(&mut self.homes, homes[0], homes[1], taken);
                let holders: Vec<usize> = self.hearsay.keys().copied().collect();
                for holder in holders {
                    self.forget(holder, tale);
                }
                self.shift_standing(person, [0, rule.pay_back_standing]);
                // Not `told`: it costs standing, so a later fall may be blamed on it.
                self.event_add(
                    EventKind::Choice,
                    Some(world.people[person].town),
                    &[person, accuser],
                    rumor,
                    format!("{name} pagó a {other} las {taken} monedas que le faltaban."),
                );
            }
            _ => {}
        }
    }

    fn forget(&mut self, person: usize, tale: usize) {
        if let Some(held) = self.hearsay.get_mut(&person) {
            held.retain(|heard| heard.tale != tale);
        }
    }

    pub(super) fn accusation_face(
        &self,
        world: &World,
        person: usize,
        tale: usize,
        taken: u64,
    ) -> Face {
        let texts = &rules::surprises().accusation;
        let accuser = self.accuser(tale);
        let truth = if self.tales[tale].is_false() {
            &texts.innocent
        } else {
            &texts.guilty
        };
        let names = |text: &str| {
            text.replace("{name}", &world.people[person].name(person))
                .replace("{other}", &world.people[accuser].name(accuser))
                .replace("{coins}", &taken.to_string())
                .replace("{truth}", truth)
        };
        let mut blocked = vec![None; texts.options.len()];
        if !self.can_pay_back(person, taken) {
            blocked[PAY_BACK] = Some(texts.no_coin.as_str());
        }
        Face {
            choices: &texts.options,
            situation: names(&texts.situation),
            costs: texts.options.iter().map(|o| names(&o.cost)).collect(),
            blocked,
            risk: Risk::Medium,
        }
    }
}
