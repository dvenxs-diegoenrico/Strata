//! The file of a case: what came of a child's theft, step by step, and who knows of it. The law, the
//! owner and the home each add their step, and whoever tells of a case asks here who may hear it.
use super::*;

/// What comes of a theft.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// What the one robbed did about it.
    Owner(OwnerAnswer),
    /// The law's sentence.
    Judged,
    /// That sentence is harder than others were given for the same.
    Unjust,
    /// What their home did about it.
    Home(HomeAnswer),
    /// The child names who sent them.
    Named(usize),
    /// This friend owns up to having dared them.
    OwnedUp(usize),
    /// What was kept secret is known.
    CameOut,
    /// They go to live in this home for a time.
    Placed(usize),
    /// They are home again.
    Back,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnerAnswer {
    LetGo,
    Speak,
    Report,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HomeAnswer {
    Talk,
    Scold,
    Apologise,
    Cover,
    Deny,
}

/// Everything kept of a child's theft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaseFile {
    pub child: usize,
    pub owner: usize,
    pub town: usize,
    pub reason: Reason,
    /// Coins they took, or went to take.
    pub took: u64,
    /// Coins still out of the owner's home.
    pub missing: u64,
    /// The guards saw it, and it took nothing.
    pub foiled: bool,
    /// The whole town may know.
    pub public: bool,
    /// Whoever else knows, ascending.
    pub knows: Vec<usize>,
    /// The event of each step, in order.
    pub steps: Vec<(usize, Step)>,
    /// How it was judged, if it was.
    pub judged: Option<Judgement>,
}

impl Step {
    /// As the digest of a save writes it: which it is, and whom or what it says.
    fn written(self) -> [u32; 2] {
        match self {
            Self::Owner(answer) => [0, answer as u32],
            Self::Judged => [1, 0],
            Self::Unjust => [2, 0],
            Self::Home(answer) => [3, answer as u32],
            Self::Named(who) => [4, who as u32],
            Self::OwnedUp(friend) => [5, friend as u32],
            Self::CameOut => [6, 0],
            Self::Placed(home) => [7, home as u32],
            Self::Back => [8, 0],
        }
    }
}

impl CaseFile {
    /// Every field of it for the digest. Taken apart whole, so that a new one cannot be forgotten.
    pub(super) fn write(&self, out: &mut Vec<u32>) {
        let Self {
            child,
            owner,
            town,
            reason,
            took,
            missing,
            foiled,
            public,
            knows,
            steps,
            judged,
        } = self;
        out.extend([child, owner, town].map(|&id| id as u32));
        let whose = reason.whose().map_or(0, |id| id as u32 + 1);
        out.extend([reason.place() as u32, whose, *took as u32, *missing as u32]);
        out.extend([foiled, public].map(|&is| u32::from(is)));
        out.push(knows.len() as u32);
        out.extend(knows.iter().map(|&id| id as u32));
        out.push(steps.len() as u32);
        for &(event, step) in steps {
            out.push(event as u32);
            out.extend(step.written());
        }
        out.push(u32::from(judged.is_some()));
        if let Some(judged) = judged {
            judged.write(out);
        }
    }
}

impl Campaign {
    /// The file of a child's theft, by its event; an adult's has none.
    pub fn case_file(&self, theft: usize) -> Option<&CaseFile> {
        self.minors.files.get(&theft)
    }

    /// Every file with the event of its theft, oldest first.
    pub fn case_files(&self) -> impl Iterator<Item = (usize, &CaseFile)> + '_ {
        self.minors.files.iter().map(|(&theft, file)| (theft, file))
    }

    /// The theft an event is of: the theft itself, or a step of it.
    pub fn case_of(&self, event: usize) -> Option<usize> {
        let itself = self.minors.files.contains_key(&event).then_some(event);
        itself.or_else(|| self.minors.steps.get(&event).copied())
    }

    /// Whether this person may be told of an event of a case; true for any other event.
    pub fn may_know(&self, person: usize, event: usize) -> bool {
        let file = self.case_of(event).and_then(|theft| self.case_file(theft));
        file.is_none_or(|file| file.public || file.knows.binary_search(&person).is_ok())
    }

    /// Which step of its case an event is, if it is one.
    pub(super) fn step_told(&self, event: usize) -> Option<Step> {
        let file = self.case_file(*self.minors.steps.get(&event)?)?;
        let mut steps = file.steps.iter();
        steps.find(|&&(id, _)| id == event).map(|&(_, step)| step)
    }

    /// Opens the file of a theft that has just been told. What the guards see everybody may know;
    /// anything else is the child's secret.
    pub(in super::super) fn open_case(
        &mut self,
        theft: usize,
        reason: Reason,
        took: u64,
        foiled: bool,
    ) {
        let event = &self.events[theft];
        let (child, owner) = (event.actors[0], event.actors[1]);
        let file = CaseFile {
            child,
            owner,
            town: event.town.expect("a theft is in a town"),
            reason,
            took,
            missing: if foiled { 0 } else { took },
            foiled,
            public: foiled,
            knows: Vec::new(),
            steps: Vec::new(),
            judged: None,
        };
        self.minors.files.insert(theft, file);
        self.tell_of_case(theft, &[child]);
    }

    /// Tells what comes next in a case that has a file. It gives no tone: only the caller knows
    /// whether it is news for a mind. Nor does being one of its actors make anybody know of the
    /// case: that is only for `tell_of_case` to do.
    pub(in super::super) fn add_step(
        &mut self,
        theft: usize,
        step: Step,
        actors: &[usize],
        cause: usize,
        text: String,
    ) -> usize {
        let town = Some(self.minors.files[&theft].town);
        let event = self.event_add(EventKind::Justice, town, actors, Some(cause), text);
        self.minors.steps.insert(event, theft);
        let file = self.minors.files.get_mut(&theft).expect("read just now");
        file.steps.push((event, step));
        // A sentence is given before the whole town.
        file.public |= step == Step::Judged;
        event
    }

    /// These people learn of a case. It is their secret too: nobody else does.
    pub(super) fn tell_of_case(&mut self, theft: usize, people: &[usize]) {
        let Some(file) = self.minors.files.get_mut(&theft) else {
            return;
        };
        for &person in people {
            if let Err(place) = file.knows.binary_search(&person) {
                file.knows.insert(place, person);
            }
        }
    }
}
