//! The moment of a match: two people of a town could make a home together.
use super::*;

/// Answers to a match, in the order of the card.
pub(super) const MARRY: usize = 0;
pub(super) const WAIT: usize = 1;
pub(super) const REFUSE: usize = 2;

impl Moments {
    /// Whether this person has not put marrying off.
    pub(in super::super) fn free_to_match(&self, id: usize, day: u32) -> bool {
        self.waits.get(&id).is_none_or(|&until| day >= until)
    }

    /// Whether neither ever said no to the other.
    pub(in super::super) fn may_match(&self, a: usize, b: usize) -> bool {
        !self.refused.contains(&[a.min(b), a.max(b)])
    }
}

impl Campaign {
    /// A couple was matched. Without the layer they marry; with it one of the two, at random, may
    /// put it off or say no, and the followed life is asked unless the other already did.
    pub(in super::super) fn court(&mut self, world: &mut World, groom: usize, bride: usize) {
        if !self.choices_on {
            self.marry(world, groom, bride, None);
            return;
        }
        let rule = &rules().matches;
        let r = roll(
            world.rng.stream("campaign.choices").expect("choice stream"),
            1_000,
        );
        let usual = if r < rule.wait_permille {
            WAIT
        } else if r < rule.wait_permille + rule.refuse_permille {
            REFUSE
        } else {
            MARRY
        };
        let (person, other) = if r.is_multiple_of(2) {
            (groom, bride)
        } else {
            (bride, groom)
        };
        let seat = [person, other].into_iter().find(|&id| self.has_seat(id));
        if let Some(seat) = seat.filter(|&seat| usual == MARRY || seat == person) {
            self.moments.totals.matches += 1;
            self.moments.totals.asked[MomentKind::Match as usize] += 1;
            if self.is_asked(seat, MomentKind::Match) {
                let other = if seat == person { other } else { person };
                self.moments.waiting.push(Moment {
                    person: seat,
                    usual,
                    about: About::Match { other },
                });
                return;
            }
        }
        if usual == MARRY {
            self.marry(world, groom, bride, None);
        } else {
            self.act_match(world, person, other, usual, false);
        }
    }

    pub(in super::super) fn match_stands(
        &self,
        world: &World,
        person: usize,
        other: usize,
    ) -> bool {
        let single = |id: usize| {
            let person = &world.people[id];
            person.died.is_none()
                && person
                    .partner
                    .is_none_or(|peer| world.people[peer].died.is_some())
        };
        single(person) && single(other) && world.people[person].town == world.people[other].town
    }

    pub(super) fn act_match(
        &mut self,
        world: &mut World,
        person: usize,
        other: usize,
        option: usize,
        chosen: bool,
    ) {
        let name = world.people[person].name(person);
        let peer = world.people[other].name(other);
        match option {
            MARRY => {
                let cause = chosen.then(|| {
                    let text = format!("{name} decidió casarse con {peer}.");
                    self.told(world, &[person], None, text)
                });
                // The groom moves first, as in any other wedding.
                let (groom, bride) = if world.people[person].female {
                    (other, person)
                } else {
                    (person, other)
                };
                let left = [groom, bride].map(|id| self.lives[id].household);
                self.marry(world, groom, bride, cause);
                // The month's guardians were found before this answer, and a child may be alone
                // since. With `choices` alone it waits a month for them, as its saves replay.
                // Whoever has a parent in a home that can take them goes there, as after a
                // resident's wedding; the others take turns, and theirs starts again here, so they
                // can go to another home, and so can those placed after them that month.
                if self.surprises_on {
                    self.guardians(world, Some(left));
                }
            }
            WAIT => {
                let until = self.day + rules().matches.wait_days;
                self.moments.waits.extend([(person, until), (other, until)]);
                if chosen {
                    let text = format!("{name} prefirió esperar antes de casarse con {peer}.");
                    self.told(world, &[person, other], None, text);
                }
            }
            _ => {
                let couple = [person.min(other), person.max(other)];
                self.moments.refused.insert(couple);
                let points = rules().matches.refuse_opinion;
                self.move_opinion(other, person, points);
                let text = format!("{name} no quiso casarse con {peer}.");
                let event = self.told(world, &[person, other], None, text);
                self.psyche_tone(event, REJECTED);
            }
        }
    }

    /// A wedding that cannot be any more is told; a dead life's is not.
    pub(super) fn withdraw_match(&mut self, world: &World, person: usize, other: usize) {
        if world.people[person].died.is_none() {
            let text = format!(
                "La boda de {} y {} ya no puede ser.",
                world.people[person].name(person),
                world.people[other].name(other)
            );
            self.told(world, &[person], None, text);
        }
    }

    pub(super) fn match_face(&self, world: &World, person: usize, other: usize) -> Face {
        let texts = &rules().matches;
        let share = |id: usize| {
            let home = &self.homes[self.lives[id].household];
            home.coins / home.members.len().max(1) as u64
        };
        let trade = self.job(other).map_or_else(
            || texts.no_trade.clone(),
            |job| rank_title(usize::from(job.track), usize::from(job.rank)).to_lowercase(),
        );
        let regard = texts.regard.of(self.opinion_of(other, person));
        let names = |text: &str| {
            text.replace("{name}", &world.people[person].name(person))
                .replace("{other}", &world.people[other].name(other))
                .replace("{age}", &world.people[other].age(world.month).to_string())
                .replace("{trade}", &trade)
                .replace("{regard}", regard)
                .replace("{coins}", &(share(person) + share(other)).to_string())
                .replace("{months}", &(texts.wait_days / DAYS_PER_MONTH).to_string())
        };
        Face {
            choices: &texts.options,
            situation: names(&texts.situation),
            costs: texts.options.iter().map(|o| names(&o.cost)).collect(),
            blocked: vec![None; texts.options.len()],
            risk: vec![],
        }
    }
}
