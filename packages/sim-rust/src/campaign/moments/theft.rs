//! The moment of a temptation: a better-off house stands unwatched.
use super::*;

/// Answers to a temptation, in the order of the card.
pub(in super::super) const STEAL: usize = 0;
pub(super) const LEAVE: usize = 1;
pub(super) const WARN: usize = 2;

impl Campaign {
    /// Counts a temptation of the followed life; `true` when it is put aside for the player.
    pub(in super::super) fn tempted(
        &mut self,
        person: usize,
        victim: usize,
        noticed: bool,
        usual: usize,
    ) -> bool {
        if !self.has_seat(person) {
            return false;
        }
        self.moments.totals.temptations += 1;
        self.moments.totals.asked[MomentKind::Temptation as usize] += 1;
        let asked = self.is_asked(person, MomentKind::Temptation);
        if asked {
            self.moments.waiting.push(Moment {
                person,
                usual,
                about: About::Theft { victim, noticed },
            });
        }
        asked
    }

    /// Someone was tempted and character held: they pass by, or warn the owner.
    pub(in super::super) fn resist(&mut self, world: &mut World, person: usize, pool: &[usize]) {
        let home = self.lives[person].household;
        let own = world.rng.stream("campaign.choices").expect("choice stream");
        let warns = roll(own, 1_000) < rules().warn_permille;
        let mut victim = None;
        if warns {
            victim = self.easy_home(pool, home, own);
        } else if self.has_seat(person) {
            let seat = world.rng.stream("campaign.seat").expect("seat stream");
            victim = self.easy_home(pool, home, seat);
        }
        let Some(victim) = victim else { return };
        if self.has_seat(person) {
            let seat = world.rng.stream("campaign.seat").expect("seat stream");
            let noticed = u64::from(roll(seat, 1_000)) < self.watch[world.people[person].town];
            let usual = if warns { WARN } else { LEAVE };
            if self.tempted(person, victim, noticed, usual) {
                return;
            }
        }
        if warns {
            self.warn(world, person, victim);
        }
    }

    fn warn(&mut self, world: &World, person: usize, victim: usize) {
        let owner = self.homes[victim].members[0];
        let points = &rules().warn_opinion;
        change_opinion(&mut self.lives[owner].opinions, person, points.owner);
        change_opinion(&mut self.lives[person].opinions, owner, points.own);
        self.moments.totals.warned += 1;
        let text = format!(
            "{} avisó a {} de que su casa estaba sin guardar.",
            world.people[person].name(person),
            world.people[owner].name(owner)
        );
        self.told(world, &[person, owner], self.present_hunger(person), text);
    }

    pub(super) fn theft_stands(&self, world: &World, person: usize, victim: usize) -> bool {
        !self.homes[victim].members.is_empty()
            && self.homes[victim].town == world.people[person].town
            && self.lives[person].household != victim
            && self.theft_terms(victim).0 > 0
    }

    pub(super) fn act_theft(
        &mut self,
        world: &World,
        person: usize,
        victim: usize,
        noticed: bool,
        option: usize,
        chosen: bool,
    ) {
        let owner = self.homes[victim].members[0];
        let name = world.people[person].name(person);
        let other = world.people[owner].name(owner);
        match option {
            STEAL => {
                let cause = chosen.then(|| {
                    self.event_add(
                        EventKind::Choice,
                        Some(world.people[person].town),
                        &[person],
                        self.present_hunger(person),
                        format!("{name} decidió entrar en la casa de {other}."),
                    )
                });
                let offence = self.steal(world, person, victim, noticed, cause);
                self.moments.offences.extend(offence);
            }
            WARN => self.warn(world, person, victim),
            _ if chosen => {
                let text = format!("{name} pudo robar en la casa de {other} y lo dejó.");
                self.told(world, &[person], self.present_hunger(person), text);
            }
            _ => {}
        }
    }

    pub(super) fn theft_face(&self, world: &World, person: usize, victim: usize) -> Face {
        let texts = &rules().temptation;
        let owner = self.homes[victim].members[0];
        let names = |text: &str| {
            text.replace("{name}", &world.people[person].name(person))
                .replace("{other}", &world.people[owner].name(owner))
        };
        let (take, fine) = self.theft_terms(victim);
        let fine = fine.min(self.homes[self.lives[person].household].coins);
        let watch = self.watch[world.people[person].town];
        Face {
            choices: &texts.options,
            situation: names(if self.desperate(person) {
                &texts.desperate
            } else {
                &texts.situation
            }),
            costs: vec![
                format!("+{take} monedas; si te ven, −{fine} y mala fama"),
                names(&texts.options[LEAVE].cost),
                names(&texts.options[WARN].cost),
            ],
            blocked: vec![None; texts.options.len()],
            risk: if watch < rules().medium_risk_from {
                Risk::Low
            } else if watch < rules().high_risk_from {
                Risk::Medium
            } else {
                Risk::High
            },
        }
    }
}
