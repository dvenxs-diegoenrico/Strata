//! The theft itself, by an adult or by a child: what is told and which coins move.
use super::*;

/// A theft about to be committed, and how it is told.
pub(in super::super) struct Attempt {
    pub thief: usize,
    /// The home it is from.
    pub victim: usize,
    /// The guards see it: it is foiled.
    pub noticed: bool,
    /// The event that led to it.
    pub cause: Option<usize>,
    /// The most coins the thief carries off, besides what limits any theft.
    pub cap: u64,
    /// The thief as the event names them, and what it says of why.
    pub who: String,
    pub why: String,
    /// Why, when it is a child's: it gets a file (`minors/file.rs`).
    pub reason: Option<minors::Reason>,
}

impl Campaign {
    /// A theft by an adult, a resident or by an answer (`cause`).
    pub(in super::super) fn steal(
        &mut self,
        world: &World,
        thief: usize,
        victim: usize,
        noticed: bool,
        cause: Option<usize>,
    ) -> Option<rumors::Offence> {
        let theft = Attempt {
            thief,
            victim,
            noticed,
            cause,
            cap: rules().theft.take_cap,
            who: world.people[thief].name(thief),
            why: String::new(),
            reason: None,
        };
        self.commit(world, theft)
    }

    /// The theft itself: seen, it is judged (a child's by somebody, `minors/judge.rs`) and nothing is
    /// taken; unseen, the coin changes homes. `None` when there is nothing left to take.
    pub(in super::super) fn commit(
        &mut self,
        world: &World,
        theft: Attempt,
    ) -> Option<rumors::Offence> {
        let Attempt {
            thief,
            victim,
            noticed,
            cause,
            cap,
            who,
            why,
            reason,
        } = theft;
        let town = world.people[thief].town;
        let home = self.lives[thief].household;
        let owner = *self.homes[victim].members.first()?;
        let take = self.theft_terms(victim).0.min(cap);
        if take == 0 {
            return None;
        }
        self.justice_totals.thefts += 1;
        let text = if noticed {
            format!("{who} intentó llevarse {take} monedas de un hogar vecino{why}.")
        } else if reason.is_some() {
            // Of a child it says only that: whoever was robbed, or their own people, may have seen.
            format!("{who} se llevó {take} monedas de un hogar vecino{why}. La guardia no lo vio.")
        } else {
            format!("{who} se llevó {take} monedas de un hogar vecino y nadie lo vio.")
        };
        // A child's case is judged once it has a file.
        let sentence =
            (noticed && reason.is_none()).then(|| self.sentence_for(world, thief, town, take));
        let cost = sentence.map_or([0; 2], |sentence| self.carry_out(thief, town, sentence));
        if noticed {
            self.justice_totals.thieves_caught += 1;
        } else {
            transfer(&mut self.homes, victim, home, take);
            self.justice_totals.stolen += take;
            // A child's counts for the ruler's watch as any other: the town does not know who it was.
            self.unseen_thefts[town] += 1;
        }
        let crime = self.event_add(EventKind::Crime, Some(town), &[thief, owner], cause, text);
        if let Some(reason) = reason {
            self.open_case(crime, reason, take, noticed);
        }
        if noticed {
            // Nothing was taken: a scare for that home, and not a robbery.
            self.psyche_tone(crime, -1);
            if reason.is_some() {
                self.judge_case(
                    world,
                    minors::Hearing {
                        theft: crime,
                        denied: false,
                        helped: false,
                    },
                );
            }
        }
        if let Some(sentence) = sentence {
            let text = self.sentence_text(world, [thief, owner], town, sentence);
            let actors = [thief, owner];
            let event = self.event_add(EventKind::Justice, Some(town), &actors, Some(crime), text);
            if let Some(tone) = sentence.tone() {
                self.psyche_tone(event, tone);
            }
            self.keep_case(minors::Case {
                thief,
                owner,
                town,
                sentence,
                cost,
                event,
            });
        }
        Some(rumors::Offence {
            thief,
            victim: owner,
            crime,
            town,
            noticed,
            taken: if noticed { 0 } else { take },
        })
    }

    /// What a sentence does at once: the fine goes from the thief's home to the town's
    /// treasury, and standing falls. Gives back what standing it really cost, which has a floor.
    pub(in super::super) fn carry_out(
        &mut self,
        thief: usize,
        town: usize,
        sentence: minors::Sentence,
    ) -> [i8; 2] {
        let fine = sentence.fine();
        self.homes[self.lives[thief].household].coins -= fine;
        self.treasury[town] += fine;
        self.justice_totals.fines += fine;
        let shift = Self::sentence_standing(sentence);
        if shift == [0; 2] {
            return shift;
        }
        let before = self.standing(thief);
        self.shift_standing(thief, shift);
        let after = self.standing(thief);
        std::array::from_fn(|place| after[place].saturating_sub(before[place]))
    }
}
