//! A waiting moment as the card the player sees.
use super::rules::Choice;
use super::*;

/// What a card shows of a moment, beside the gut and the spouse's word.
pub(super) struct Face {
    /// Two or three, in the order their answers are numbered; `costs` and `blocked` follow it.
    pub choices: &'static [Choice],
    pub situation: String,
    pub costs: Vec<String>,
    /// Why an option cannot be taken now.
    pub blocked: Vec<Option<&'static str>>,
    /// Of the first option; the others are always low.
    pub risk: Risk,
}

impl Campaign {
    pub(super) fn face(&self, world: &World, moment: &Moment) -> Face {
        match moment.about {
            About::Theft { victim, .. } => self.theft_face(world, moment.person, victim),
            About::Match { other } => self.match_face(world, moment.person, other),
        }
    }

    pub(super) fn moment_card(&self, world: &World, person: usize) -> Option<Card> {
        let moment = &self.moments.waiting[self.waiting_for(world, person)?];
        let life = &self.lives[person];
        let face = self.face(world, moment);
        let choices = face.choices;
        let options = choices
            .iter()
            .zip(face.costs.into_iter().zip(face.blocked))
            .enumerate()
            .map(|(index, (choice, (cost, blocked)))| CardOption {
                label: &choice.label,
                cost,
                risk: if index == 0 { face.risk } else { Risk::Low },
                value: cards::VALUE_NAMES[choice.value()],
                blocked,
            })
            .collect();
        // The hunch follows temperament, not the usual answer: the card gives nothing away.
        let gut = choices
            .iter()
            .enumerate()
            .max_by_key(|(index, choice)| {
                (life.traits[choice.gut.index], std::cmp::Reverse(*index))
            })
            .map_or_else(String::new, |(_, choice)| choice.gut.text.clone());
        let advice = self.advice(
            world,
            person,
            choices
                .iter()
                .map(|choice| (&*choice.label, choice.value())),
        );
        Some(Card {
            person,
            situation: face.situation,
            options,
            gut,
            advice,
        })
    }
}
