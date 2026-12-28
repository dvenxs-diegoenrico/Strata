//! The moments of a promotion: giving a free seat of the trade one leads, or being offered one.
use super::super::careers::Seat;
use super::*;

/// Answers of whoever gives the seat, in the order of the card.
const BEST: usize = 0;
const OTHER: usize = 1;
/// Answers of whoever is offered it.
const TAKE: usize = 0;

impl Campaign {
    /// Whether the player gives this seat.
    pub(in super::super) fn asks_judge(&self, judge: usize, target: usize) -> bool {
        Self::asks_from(target) && self.is_asked(judge, MomentKind::Promotion)
    }

    pub(in super::super) fn ask_judge(
        &mut self,
        judge: usize,
        seat: Seat,
        best: usize,
        other: Option<usize>,
        usual: usize,
    ) {
        self.count_promotion(judge);
        self.moments.totals.promotions += 1;
        self.moments.waiting.push(Moment {
            person: judge,
            usual,
            about: About::Seat { seat, best, other },
        });
    }

    /// The followed life gives a seat and character chooses for them.
    pub(in super::super) fn judged_alone(&mut self, judge: usize, target: usize) {
        if Self::asks_from(target) {
            self.count_promotion(judge);
        }
    }

    /// Counts a seat the followed life gives or is offered, asked or left to character.
    fn count_promotion(&mut self, person: usize) {
        if self.has_seat(person) {
            self.moments.totals.asked[MomentKind::Promotion as usize] += 1;
        }
    }

    /// Puts an offer aside when it is the player's to answer.
    pub(in super::super) fn ask_candidate(
        &mut self,
        person: usize,
        seat: Seat,
        next: Option<usize>,
        passed: Option<usize>,
    ) -> bool {
        self.count_promotion(person);
        let asked = self.is_asked(person, MomentKind::Promotion);
        if asked {
            self.moments.totals.promotions += 1;
            self.moments.waiting.push(Moment {
                person,
                usual: TAKE,
                about: About::Offer { seat, next, passed },
            });
        }
        asked
    }

    /// Everyone named on the card is still where they were.
    pub(super) fn seat_waits(
        &self,
        world: &World,
        seat: Seat,
        first: usize,
        second: Option<usize>,
    ) -> bool {
        [Some(first), second]
            .into_iter()
            .flatten()
            .all(|id| self.seat_stands(world, seat, id))
    }

    pub(super) fn act_seat(
        &mut self,
        world: &World,
        seat: Seat,
        best: usize,
        other: Option<usize>,
        option: usize,
    ) {
        match (option, other) {
            (BEST, _) => self.rise(world, seat, best, None),
            (OTHER, Some(other)) => self.rise(world, seat, other, Some(best)),
            _ => self.refuse(world, seat, best),
        }
    }

    pub(super) fn act_offer(
        &mut self,
        world: &World,
        person: usize,
        seat: Seat,
        [next, passed]: [Option<usize>; 2],
        option: usize,
    ) {
        if option == TAKE {
            self.rise(world, seat, person, passed);
            return;
        }
        let name = |id: usize| world.people[id].name(id);
        let mut who = vec![person];
        let mut text = format!("{} renunció a ser {}", name(person), seat.title());
        if let Some(next) = next {
            who.push(next);
            text += &format!(" en favor de {}", name(next));
        }
        text.push('.');
        self.told(world, &who, None, text);
        self.decline(world, seat, person, next);
    }

    pub(super) fn seat_face(
        &self,
        world: &World,
        person: usize,
        seat: Seat,
        best: usize,
        other: Option<usize>,
    ) -> Face {
        let texts = &rules().seat;
        let skill = |id: usize| self.jobs.get(&id).map_or(0, |job| job.skill).to_string();
        let name = |id: usize| world.people[id].name(id);
        let fill = |text: &str| {
            let text = text
                .replace("{name}", &name(person))
                .replace("{title}", seat.title())
                .replace("{best}", &name(best))
                .replace("{bestSkill}", &skill(best));
            other.map_or(text.clone(), |other| {
                text.replace("{other}", &name(other))
                    .replace("{otherSkill}", &skill(other))
            })
        };
        let mut costs: Vec<String> = texts.options.iter().map(|one| fill(&one.cost)).collect();
        let mut situation = fill(&texts.situation);
        let mut blocked = vec![None; texts.options.len()];
        if other.is_some() {
            situation += &fill(&texts.rival);
        } else {
            costs[OTHER].clear();
            blocked[OTHER] = Some(texts.nobody.as_str());
        }
        Face {
            choices: &texts.options,
            situation,
            costs,
            risk: (0, Risk::Low),
            blocked,
        }
    }

    pub(super) fn offer_face(
        &self,
        world: &World,
        person: usize,
        seat: Seat,
        next: Option<usize>,
    ) -> Face {
        let texts = &rules().offer;
        let name = |id: usize| world.people[id].name(id);
        let who = seat.judge.map_or_else(|| texts.workmates.clone(), name);
        let after = next.map_or_else(
            || texts.vacant.clone(),
            |next| texts.next.replace("{next}", &name(next)),
        );
        let months = Self::decline_months().to_string();
        let fill = |text: &str| {
            text.replace("{name}", &name(person))
                .replace("{title}", seat.title())
                .replace("{who}", &who)
                .replace("{after}", &after)
                .replace("{months}", &months)
        };
        Face {
            choices: &texts.options,
            situation: fill(&texts.situation),
            costs: texts.options.iter().map(|one| fill(&one.cost)).collect(),
            risk: (0, Risk::Low),
            blocked: vec![None; texts.options.len()],
        }
    }
}
