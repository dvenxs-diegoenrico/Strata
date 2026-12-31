//! The inner life in the summary of a world (`replay::state_digest`), so that a load which reaches
//! other minds is another history. Everything is taken apart by its fields, with nothing left out by
//! name: a field that is added and not written here does not compile without a warning.
use super::anniversary::{Remembered, Stirred};
use super::crises::{Fall, InnerNews};
use super::memory::Reason;
use super::mourning::Grief;
use super::worst::Company;
use super::*;
use crate::hash::Hasher;

impl Campaign {
    /// Every mind and what people think of each other; nothing with the layer off.
    pub(crate) fn write_minds(&self, hash: &mut Hasher) {
        if !self.psyche.on {
            return;
        }
        for life in &self.lives {
            hash.u32(life.opinions.len() as u32);
            for &(peer, opinion) in &life.opinions {
                hash.u32(peer as u32).u32(opinion as u32);
            }
        }
        self.psyche.write(hash);
    }
}

/// One that is there is never taken for one that is not.
fn maybe(hash: &mut Hasher, value: Option<u32>) {
    match value {
        Some(value) => hash.u32(1).u32(value),
        None => hash.u32(0),
    };
}

fn place(hash: &mut Hasher, id: Option<usize>) {
    maybe(hash, id.map(|id| id as u32));
}

/// Something that happened and the event that tells it, or a day and an event.
fn pair(hash: &mut Hasher, of: Option<(u32, usize)>) {
    maybe(hash, of.map(|(what, _)| what));
    place(hash, of.map(|(_, event)| event));
}

fn all(hash: &mut Hasher, ids: &[usize]) {
    hash.u32(ids.len() as u32);
    for &id in ids {
        hash.u32(id as u32);
    }
}

fn bytes(hash: &mut Hasher, of: &[u8]) {
    for word in of.chunks(4) {
        let mut four = [0; 4];
        four[..word.len()].copy_from_slice(word);
        hash.u32(u32::from_le_bytes(four));
    }
}

impl Psyche {
    fn write(&self, hash: &mut Hasher) {
        let Self {
            on: _,
            minds,
            seen,
            late,
            tones,
            unnamed,
            before,
            opined,
            // It comes from the reasons and the opinions.
            stray: _,
            // And so does this from the opinions.
            minded_by: _,
            mourning,
            news,
            rulers,
            days,
            partings,
            #[cfg(test)]
                given: _,
        } = self;
        hash.u32(minds.len() as u32).u32(*seen as u32);
        hash.u32(u32::from(*late));
        for mind in minds {
            mind.write(hash);
        }
        hash.u32(tones.len() as u32);
        for (&event, &tone) in tones {
            hash.u32(event as u32).u32(tone as u32);
        }
        hash.u32(unnamed.len() as u32);
        for (&event, (subjects, others)) in unnamed {
            hash.u32(event as u32);
            all(hash, subjects);
            all(hash, others);
        }
        hash.u32(before.len() as u32);
        for (&(person, peer), &opinion) in before {
            hash.u32(person as u32).u32(peer as u32).u32(opinion as u32);
        }
        hash.u32(opined.len() as u32);
        for &(event, person) in opined {
            hash.u32(event as u32).u32(person as u32);
        }
        mourning.write(hash);
        hash.u32(news.len() as u32);
        for (&event, news) in news {
            hash.u32(event as u32).u32(match news {
                InnerNews::Change => 0,
                InnerNews::Mourning => 1,
                InnerNews::Stayed => 2,
                InnerNews::Crisis(crisis) => 3 + *crisis as u32,
            });
        }
        hash.u32(rulers.len() as u32);
        for (&death, &ruler) in rulers {
            hash.u32(death as u32).u32(ruler as u32);
        }
        hash.u32(days.len() as u32);
        for (
            &event,
            Remembered {
                kind,
                year,
                before,
                hears,
            },
        ) in days
        {
            hash.u32(event as u32)
                .u32(*kind as u32)
                .u32(*year)
                .u32(*before);
            all(hash, hears);
        }
        hash.u32(partings.len() as u32);
        for &(person, loss) in partings {
            hash.u32(person as u32).u32(loss as u32);
        }
    }
}

impl MourningTotals {
    fn write(&self, hash: &mut Hasher) {
        let Self {
            courses,
            extremes,
            lifted,
            stayed,
            lost,
        } = self;
        for &count in courses.iter().chain(extremes).chain(lifted) {
            hash.u32(count);
        }
        hash.u32(*stayed).u32(*lost);
    }
}

impl Mind {
    fn write(&self, hash: &mut Hasher) {
        let Self {
            born,
            character,
            feelings,
            stress,
            coping,
            crisis,
            fall,
            resting,
            memories,
            griefs,
            alone_since,
            company,
            stirred,
            reasons,
            told,
            habits,
        } = self;
        bytes(hash, born);
        bytes(hash, character);
        bytes(hash, feelings);
        hash.u32(u32::from(*stress)).u32(u32::from(*resting));
        maybe(hash, coping.map(|coping| coping as u32));
        pair(hash, crisis.map(|(crisis, told)| (crisis as u32, told)));
        fall.write(hash);
        // Their counts come from them.
        hash.u32(memories.len() as u32);
        for memory in memories.iter() {
            memory.write(hash);
        }
        hash.u32(griefs.len() as u32);
        for grief in griefs {
            grief.write(hash);
        }
        maybe(hash, *alone_since);
        hash.u32(u32::from(stirred.is_some()));
        if let Some(stirred) = stirred {
            let Stirred {
                event,
                day,
                feeling,
                amount,
                role,
                tone,
                kind,
                year,
            } = *stirred;
            hash.u32(event as u32).u32(day).u32(feeling as u32);
            hash.u32(amount.into()).u32(role as u32).u32(tone as u32);
            hash.u32(kind as u32).u32(year);
        }
        hash.u32(company.len() as u32);
        for &Company { who, times, day } in company {
            hash.u32(who as u32).u32(times).u32(day);
        }
        hash.u32(reasons.len() as u32);
        for reason in reasons {
            let &Reason {
                peer,
                event,
                change,
                ill,
            } = reason;
            hash.u32(peer as u32).u32(event as u32);
            hash.u32(u32::from(change)).u32(u32::from(ill));
        }
        hash.u32(*told);
        bytes(hash, habits.bytes());
    }
}

impl Fall {
    fn write(&self, hash: &mut Hasher) {
        let &Self {
            times,
            ended,
            hardened,
            turned,
            worn,
        } = self;
        for flag in [ended, hardened, turned] {
            hash.u32(u32::from(flag));
        }
        hash.u32(u32::from(times)).u32(u32::from(worn));
    }
}

impl Blame {
    fn write(self, hash: &mut Hasher) {
        match self {
            Self::Myself => hash.u32(0),
            Self::Group => hash.u32(1),
            Self::Ruler => hash.u32(2),
            Self::God => hash.u32(3),
            Self::Nobody => hash.u32(4),
            Self::Person(id) => hash.u32(5).u32(id as u32),
        };
    }
}

impl Memory {
    fn write(&self, hash: &mut Hasher) {
        let &Self {
            event,
            day,
            feeling,
            weight,
            blame,
            formative,
            young,
            role,
            dear,
            apart,
            kind,
            settled,
            sworn,
            reopened,
            latest,
            then: Then { alone, hard },
            first,
        } = self;
        hash.u32(event as u32).u32(day).u32(kind as u32);
        hash.u32(feeling as u32).u32(role as u32);
        hash.u32(u32::from(weight)).u32(u32::from(apart));
        blame.write(hash);
        for flag in [formative, young, settled, alone, hard, first] {
            hash.u32(u32::from(flag));
        }
        maybe(hash, dear.map(|tie| tie as u32));
        place(hash, sworn);
        maybe(hash, reopened);
        let Latest {
            event,
            day,
            blame,
            ruler,
            amount,
            role,
            tone,
        } = latest;
        hash.u32(event as u32).u32(day).u32(role as u32);
        hash.u32(u32::from(amount)).u32(tone as u32);
        place(hash, ruler);
        blame.write(hash);
    }
}

impl Grief {
    fn write(&self, hash: &mut Hasher) {
        let &Self {
            dead,
            event,
            day,
            course,
            feeling,
            role,
            blame,
            ruler,
            lifted,
            extreme,
            guilty,
            most,
        } = self;
        hash.u32(dead as u32).u32(event as u32).u32(day);
        hash.u32(course as u32).u32(feeling as u32).u32(role as u32);
        blame.write(hash);
        place(hash, ruler);
        pair(hash, lifted);
        pair(hash, extreme.map(|(extreme, told)| (extreme as u32, told)));
        place(hash, guilty);
        hash.u32(u32::from(most));
    }
}
