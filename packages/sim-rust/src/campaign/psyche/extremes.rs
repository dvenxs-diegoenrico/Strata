//! What a long mourning comes to in a few, a year or more after the death, by who they are and whom
//! they blame: they are consumed by whoever they hold guilty, bury themselves in work, or shut
//! themselves away. It ends with the mourning, by what lifts it (`mourning.rs`), and that is told.
use super::crises::{Crisis, Over};
use super::mourning::Grief;
use super::rules::rules;
use super::wrongs::says;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extreme {
    /// They live for whoever they hold guilty: a person, the ruler or God.
    Blame,
    /// They work without rest, and what they carry never drains.
    Toil,
    /// They stay at home and see nobody.
    Shut,
}

impl Extreme {
    pub const ALL: [Self; 3] = [Self::Blame, Self::Toil, Self::Shut];

    /// Its id in the data.
    pub fn key(self) -> &'static str {
        ["blame", "toil", "shut"][self as usize]
    }
}

/// Whom somebody holds guilty of a death.
#[derive(Clone, Copy)]
enum Guilty {
    Person(usize),
    Ruler(usize),
    God,
}

impl Campaign {
    /// Those in a long mourning for a year come to what their character leads them to, if anywhere:
    /// once for each loss, and one at a time. Blame comes first, whichever of their dead it is for;
    /// when it would break them it waits for the quiet after their last crisis, and so does the rest.
    /// Whether they have come to one today.
    pub(super) fn go_to_extremes(&mut self, world: &World, person: usize) -> bool {
        let rule = &rules().mourning;
        let mind = &self.psyche.minds[person];
        let ripe = |grief: &&Grief| grief.is_long() && self.day >= grief.day + rule.extreme_after;
        if mind.extreme().is_some()
            || !mind.griefs.iter().any(|grief| ripe(&grief))
            || world.people[person].age(self.day / DAYS_PER_MONTH) < rule.extreme_age
        {
            return false;
        }
        let ripe: Vec<Grief> = mind.griefs.iter().filter(ripe).copied().collect();
        let suits = |extreme: Extreme| rule.extremes[extreme as usize].suits(&mind.character);
        if suits(Extreme::Blame) {
            let since = self.days_since_crisis(person);
            let quiet = since.is_none_or(|days| days >= rules().crises.quiet_days);
            let blames = ripe.iter().filter_map(|grief| {
                let guilty = self.guilty(world, person, grief)?;
                Some((*grief, guilty))
            });
            let blames: Vec<(Grief, Guilty)> = blames.collect();
            let ready =
                |(_, guilty): &&(Grief, Guilty)| quiet || matches!(guilty, Guilty::Ruler(_));
            if let Some(&(grief, guilty)) = blames.iter().find(ready) {
                self.be_consumed(world, person, &grief, guilty);
                return true;
            }
            if !blames.is_empty() {
                return false;
            }
        }
        let Some(&grief) = ripe.first() else {
            return false;
        };
        let mut others = [Extreme::Toil, Extreme::Shut].into_iter();
        let Some(extreme) = others.find(|e| suits(*e)) else {
            return false;
        };
        let text = &rule.extremes[extreme as usize].text;
        let told = self.tell_of_mourning(world, text, &grief, person, grief.event);
        self.enter(person, &grief, extreme, told, None);
        if extreme == Extreme::Shut {
            self.cool_towards_others(person, told);
        }
        true
    }

    fn enter(
        &mut self,
        person: usize,
        grief: &Grief,
        extreme: Extreme,
        told: usize,
        guilty: Option<usize>,
    ) {
        self.psyche.mourning.extremes[extreme as usize] += 1;
        let mind = &mut self.psyche.minds[person];
        let felt = mind.feelings[Feeling::Grief as usize];
        let mut griefs = mind.griefs.iter_mut();
        let theirs = griefs.find(|of| of.event == grief.event);
        let theirs = theirs.expect("they mourn them");
        (theirs.extreme, theirs.guilty) = (Some((extreme, told)), guilty);
        theirs.most = felt;
    }

    /// Whom this person can hold guilty of a death: somebody alive whom an event they know names
    /// behind it, or whom they blamed for it when it came, God or whoever ruled that day while they
    /// live. Nobody else, and never what they made of another death.
    fn guilty(&self, world: &World, person: usize, grief: &Grief) -> Option<Guilty> {
        let rule = &rules().mourning;
        let mind = &self.psyche.minds[person];
        let next = |event: &&Event| event.cause.map(|cause| &self.events[cause]);
        let chain = std::iter::successors(Some(&self.events[grief.event]), next)
            .skip(1)
            // What was behind an earlier death is not behind this one.
            .take_while(|event| event.kind != EventKind::Death)
            .take(rules().appraisal.cause_steps);
        let mut behind = chain
            .filter(|event| rule.culprits.contains(&event.kind))
            .filter(|event| self.known(person, event.id).is_some())
            .flat_map(|event| event.actors.iter().map(move |&who| (event, who)))
            .filter(|&(event, who)| says(world, event, who))
            .map(|(_, who)| who);
        let someone = behind.find(|&who| {
            who != person
                && who != grief.dead
                && world.people[who].died.is_none()
                && self.lives[who].household != self.lives[person].household
                && !mind.has_sworn(who)
        });
        if let Some(who) = someone.filter(|_| mind.has_room_for(grief)) {
            return Some(Guilty::Person(who));
        }
        match grief.blame {
            // Whoever had no faith has none to lose.
            Blame::God if mind.character[Disposition::Devotion as usize] >= rule.faith_from => {
                Some(Guilty::God)
            }
            Blame::Ruler => {
                let ruler = grief.ruler?;
                let alive = world.people[ruler].died.is_none();
                (ruler != person && alive).then_some(Guilty::Ruler(ruler))
            }
            _ => None,
        }
    }

    /// Consumed by it: a vow against somebody, the loss of a faith, or an anger at whoever ruled.
    fn be_consumed(&mut self, world: &World, person: usize, grief: &Grief, guilty: Guilty) {
        let over = |memory: Option<usize>, other: Option<usize>| Over {
            memory,
            event: grief.event,
            other,
            mourned: Some(grief.dead),
        };
        let (told, whom) = match guilty {
            Guilty::Person(who) => {
                let memory = self.psyche.minds[person].lay_at(grief, who);
                let over = over(Some(memory), Some(who));
                (
                    self.go_through(world, person, Crisis::Vow, &over),
                    Some(who),
                )
            }
            Guilty::God => {
                let memory = self.psyche.minds[person].death_memory(grief);
                let over = over(memory, None);
                (
                    self.go_through(world, person, Crisis::LossOfFaith, &over),
                    None,
                )
            }
            Guilty::Ruler(ruler) => {
                let text = &rules().mourning.extremes[Extreme::Blame as usize].text;
                let text = text.replace("{culpable}", &world.people[ruler].name(ruler));
                let told = self.tell_of_mourning(world, &text, grief, person, grief.event);
                let change = -rules().mourning.cools;
                self.move_opinion(person, ruler, change);
                self.give_reason(person, ruler, told, change);
                (told, Some(ruler))
            }
        };
        self.enter(person, grief, Extreme::Blame, told, whom);
    }

    /// Whoever sees nobody grows cold towards all but their own home, and this is why.
    fn cool_towards_others(&mut self, person: usize, told: usize) {
        let home = self.lives[person].household;
        let others = self.lives[person].opinions.iter();
        let others = others.filter(|&&(peer, by)| by > 0 && self.lives[peer].household != home);
        let others: Vec<(usize, i8)> = others.copied().collect();
        for (peer, by) in others {
            // They grow cold: they do not begin to hate.
            let change = -rules().mourning.cools.min(by);
            self.move_opinion(person, peer, change);
            if self.opinion(person, peer).is_some() {
                self.give_reason(person, peer, told, change);
            }
        }
    }

    pub(super) fn end_extreme(
        &mut self,
        world: &World,
        person: usize,
        grief: &Grief,
        extreme: Extreme,
        why: usize,
    ) {
        let text = &rules().mourning.extremes[extreme as usize].end;
        self.tell_of_mourning(world, text, grief, person, why);
    }

    pub(super) fn tell_of_mourning(
        &mut self,
        world: &World,
        text: &str,
        grief: &Grief,
        person: usize,
        why: usize,
    ) -> usize {
        let name = |id: usize| world.people[id].name(id);
        let text = text.replace("{nombre}", &name(person));
        let text = text.replace("{otro}", &name(grief.dead));
        let (town, actors) = (world.people[person].town, [person, grief.dead]);
        self.tell_inner(InnerNews::Mourning, (town, &actors), Some(why), text)
    }
}

impl Mind {
    /// The extreme they are in, with the grief that brought them to it and when it was told.
    pub(super) fn extreme(&self) -> Option<(Extreme, &Grief, usize)> {
        let mut griefs = self.griefs.iter().filter(|grief| grief.is_long());
        griefs.find_map(|grief| grief.extreme.map(|(extreme, told)| (extreme, grief, told)))
    }

    /// Their memory of that very death: the one that begins with it, or that it was the last to renew.
    pub(super) fn death_memory(&self, grief: &Grief) -> Option<usize> {
        let of =
            |memory: &Memory| memory.event == grief.event || memory.latest.event == grief.event;
        let mut memories = self.memories.iter();
        memories.position(|memory| memory.kind == EventKind::Death && of(memory))
    }

    /// Where they remember that death in a memory that can be laid at somebody's door: not in one it
    /// shares with another death they have already sworn over.
    fn free_memory(&self, grief: &Grief) -> Option<usize> {
        let place = self.death_memory(grief)?;
        let memory = &self.memories[place];
        let shared = memory.event != memory.latest.event;
        (memory.sworn.is_none() || !shared).then_some(place)
    }

    /// Whether they remember that death so, or there is a place to bring it back to.
    fn has_room_for(&self, grief: &Grief) -> bool {
        self.free_memory(grief).is_some()
            || self.memories.len() < rules().memory.most
            || self.memories.iter().any(|memory| !memory.formative)
    }

    /// They lay that death at somebody's door from now on, and only that one: a memory it did no
    /// more than renew keeps the blame it began with. One that was pushed out comes back, and one
    /// they had sworn over for another death is left to that other.
    fn lay_at(&mut self, grief: &Grief, who: usize) -> usize {
        let blame = Blame::Person(who);
        let Some(place) = self.free_memory(grief) else {
            if let Some(shared) = self.death_memory(grief) {
                self.leave_to_the_other(shared, grief);
            }
            return self.bring_back(grief, blame);
        };
        self.memories.change(|memories| {
            let memory = &mut memories[place];
            if memory.event == grief.event {
                memory.blame = blame;
            }
            if memory.latest.event == grief.event {
                memory.latest.blame = blame;
            }
        });
        place
    }

    /// A memory of two deaths is of one of them from now on: the one that is not this.
    fn leave_to_the_other(&mut self, place: usize, grief: &Grief) {
        let memory = &self.memories[place];
        let other = if memory.event == grief.event {
            memory.latest.event
        } else {
            memory.event
        };
        let mut theirs = self.griefs.iter().filter(|of| of.event == other);
        let ruler = theirs.next().and_then(|of| of.ruler);
        self.memories.change(|memories| {
            let memory = &mut memories[place];
            if memory.event == grief.event {
                let Latest {
                    event,
                    day,
                    blame,
                    role,
                    ..
                } = memory.latest;
                (memory.event, memory.day) = (event, day);
                (memory.blame, memory.role) = (blame, role);
            } else {
                memory.latest = Latest {
                    event: memory.event,
                    day: memory.day,
                    blame: memory.blame,
                    ruler,
                    amount: memory.weight,
                    role: memory.role,
                    tone: 0,
                };
            }
        });
    }

    /// Whoever lives for their blame is never less angry than this.
    pub(super) fn hold_on(&mut self) {
        if matches!(self.extreme(), Some((Extreme::Blame, ..))) {
            let felt = &mut self.feelings[Feeling::Anger as usize];
            *felt = (*felt).max(rules().mourning.anger);
        }
    }
}
