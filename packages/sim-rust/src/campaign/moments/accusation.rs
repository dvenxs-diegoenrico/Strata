//! The moment of an accusation: someone was robbed, nobody saw the thief, and they suspect this
//! person, rightly or not. Once the tale has run through the town, one of those who believe it asks
//! them as well (`askerBelievers`).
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
    /// Whether whoever came to believe this tale just now is the one who asks about it: it is about
    /// a theft nobody saw, and with them it has been believed as many times as `askerBelievers`,
    /// long before the chronicle says that the town talks of it (`rumors.json`).
    pub(in super::super) fn believer_asks(&self, tale: usize) -> bool {
        let asks = self.surprise_rules().accusation.asker_believers;
        let tale = &self.tales[tale];
        self.surprises_on && tale.taken > 0 && asks > 0 && tale.believers == asks
    }

    /// Those who ask today, each about a tale: it was born today, of a theft nobody saw, or enough
    /// people believe it by now. They are answered once the day's gossip is over, residents at once
    /// and the followed life when asked, before anyone talks again, so the same answer does the
    /// same: all are weighed before any is answered. The first rules weighed each after the
    /// answers of residents to those before it.
    pub(in super::super) fn ask_the_accused(
        &mut self,
        world: &mut World,
        accusations: Vec<(usize, usize)>,
    ) {
        if self.surprise_level == 0 {
            for (tale, asker) in accusations {
                self.accused(world, tale, asker);
            }
            return;
        }
        let asked: Vec<Moment> = accusations
            .into_iter()
            .filter_map(|(tale, asker)| self.accusation(world, tale, asker))
            .collect();
        for moment in asked {
            // A resident's answer may have ended the tale.
            if self.stands(world, &moment) {
                self.arise(world, moment);
            }
        }
    }

    fn accused(&mut self, world: &mut World, tale: usize, asker: usize) {
        if let Some(moment) = self.accusation(world, tale, asker) {
            self.arise(world, moment);
        }
    }

    /// A tale of a theft nobody saw was born today, or enough people believe it, and `asker` wants to
    /// hear it from whoever it names. The dice thrown are the same whoever that is, asked or not.
    fn accusation(&self, world: &mut World, tale: usize, asker: usize) -> Option<Moment> {
        if !self.surprises_on {
            return None;
        }
        let belief = throw(world);
        let temper = throw(world);
        let person = self.tales[tale].subject;
        let guilty = !self.tales[tale].is_false();
        let opinion = self.opinion_of(asker, person);
        let rule = &self.surprise_rules().accusation;
        let moment = Moment {
            person,
            usual: self.usual_defence(person, guilty, temper),
            about: About::Accusation {
                tale,
                asker,
                believed: belief < rule.believe_chance(opinion, guilty),
            },
        };
        let home = &self.homes[self.lives[person].household];
        let there = world.people[person].age(world.month) >= 16
            && home.members.contains(&person)
            && self.stands(world, &moment);
        there.then_some(moment)
    }

    /// What character does with this throw of the dice (0 to 999): the outgoing deny, and the
    /// scrupulous pay what they did take.
    fn usual_defence(&self, person: usize, guilty: bool, dice: u32) -> usize {
        let rule = &self.surprise_rules().accusation;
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
    pub(super) fn accuser(&self, tale: usize) -> usize {
        self.events[self.tales[tale].event].actors[0]
    }

    /// While whoever asks believes it, and both they and the one robbed live in the same town but
    /// not in the same home: people of one home have nothing to pay each other.
    pub(super) fn accusation_stands(
        &self,
        world: &World,
        person: usize,
        tale: usize,
        asker: usize,
    ) -> bool {
        let near = |id: usize| {
            let other = &world.people[id];
            other.died.is_none()
                && other.town == world.people[person].town
                && self.lives[id].household != self.lives[person].household
        };
        near(self.accuser(tale)) && near(asker) && self.belief(asker, tale) > 0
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
        asker: usize,
        believed: bool,
        option: usize,
    ) {
        let rule = &self.surprise_rules().accusation;
        let accuser = self.accuser(tale);
        let taken = self.tales[tale].taken;
        let rumor = Some(self.tales[tale].event);
        let name = world.people[person].name(person);
        let other = world.people[accuser].name(accuser);
        match option {
            DENY => {
                let end = if believed {
                    self.forget(asker, tale);
                    "le creyó"
                } else {
                    self.move_opinion(asker, person, rule.disbelieved_opinion);
                    "no le creyó"
                };
                let text = if asker == accuser {
                    format!("{name} negó haber robado a {other}, que {end}.")
                } else {
                    let asker = world.people[asker].name(asker);
                    format!("{name} negó haber robado a {other} ante {asker}, que {end}.")
                };
                self.told(world, &[person, asker], rumor, text);
            }
            PAY_BACK if self.can_pay_back(person, taken) => {
                let homes = [person, accuser].map(|id| self.lives[id].household);
                ledger::transfer(&mut self.homes, homes[0], homes[1], taken);
                let holders: Vec<usize> = self.hearsay.keys().copied().collect();
                for holder in holders {
                    self.forget(holder, tale);
                }
                self.shift_standing(person, [0, rule.pay_back_standing]);
                let missing = match taken {
                    1 => "la moneda que le faltaba".to_owned(),
                    _ => format!("las {taken} monedas que le faltaban"),
                };
                let text = format!("{name} pagó a {other} {missing}.");
                self.told(world, &[person, accuser], rumor, text);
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
        asker: usize,
    ) -> Face {
        let texts = &self.surprise_rules().accusation;
        let accuser = self.accuser(tale);
        let taken = self.tales[tale].taken;
        let truth = if self.tales[tale].is_false() {
            &texts.innocent
        } else {
            &texts.guilty
        };
        let names = |text: &str| {
            text.replace("{name}", &world.people[person].name(person))
                .replace("{other}", &world.people[asker].name(asker))
                .replace("{victim}", &world.people[accuser].name(accuser))
                .replace("{coins}", &coins(taken))
                .replace("{truth}", truth)
        };
        let mut blocked = vec![None; texts.options.len()];
        if !self.can_pay_back(person, taken) {
            blocked[PAY_BACK] = Some(texts.no_coin.as_str());
        }
        Face {
            choices: &texts.options,
            situation: names(if asker == accuser {
                &texts.situation
            } else {
                &texts.heard
            }),
            costs: texts.options.iter().map(|o| names(&o.cost)).collect(),
            blocked,
            risk: vec![(QUIET, Risk::Medium)],
        }
    }
}
