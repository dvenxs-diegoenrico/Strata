//! The summary of a world sees every mind, field by field, and what people think of each other; and
//! without the layer it is what it was.
use super::super::anniversary::{Remembered, Stirred};
use super::super::extremes::Extreme;
use super::super::memory::Reason;
use super::super::mourning::Course;
use super::super::ties::Tie;
use super::super::worst::Company;
use super::mourning::long_mourning;
use super::*;
use crate::replay::state_digest;

/// Something in every place there is.
fn full() -> (World, usize) {
    let mut world = island(1_100);
    let (person, other, death) = long_mourning(&mut world);
    let campaign_ = campaign(&mut world);
    campaign_.lives[person].opinions = vec![(other, 40)];
    let psyche = &mut campaign_.psyche;
    psyche.tones.insert(death, 1);
    psyche.unnamed.insert(death, (vec![person], vec![other]));
    psyche.before.insert((person, other), 40);
    psyche.opined.insert((death, 0));
    psyche.news.insert(death, InnerNews::Change);
    psyche.rulers.insert(death, other);
    psyche.partings.push((person, death));
    let hears = vec![other];
    let (kind, year) = (Calamity::Hunger, 2);
    let before = 1;
    let day = Remembered {
        kind,
        year,
        before,
        hears,
    };
    psyche.days.insert(death, day);
    let mind = &mut psyche.minds[person];
    mind.stirred = Some(Stirred {
        event: death,
        day: 5,
        feeling: Feeling::Joy,
        amount: 7,
        role: Role::Subject,
        tone: 1,
        kind,
        year,
    });
    mind.company.push(Company {
        who: other,
        times: 1,
        day: 3,
    });
    mind.reasons.push(Reason {
        peer: other,
        event: death,
        change: 4,
        ill: false,
    });
    assert!(!mind.memories.is_empty());
    (world, person)
}

type Alter = fn(&mut Campaign, usize);

fn remembered(campaign: &mut Campaign) -> &mut Remembered {
    campaign.psyche.days.values_mut().next().unwrap()
}

/// One change to one place, for each there is. `digest.rs` takes every struct apart whole, so that
/// one that is added has to be written there, and then here.
const CHANGES: &[(&str, Alter)] = &[
    ("opinion", |c, p| c.lives[p].opinions[0].1 = 41),
    ("whose", |c, p| c.lives[p].opinions[0].0 += 1),
    ("seen", |c, _| c.psyche.seen -= 1),
    ("minds", |c, _| c.psyche.minds.truncate(5)),
    ("tones", |c, _| {
        *c.psyche.tones.values_mut().next().unwrap() = -1
    }),
    ("days", |c, _| c.psyche.days.clear()),
    ("days.kind", |c, _| remembered(c).kind = Calamity::War),
    ("days.year", |c, _| remembered(c).year += 1),
    ("days.before", |c, _| remembered(c).before += 1),
    ("days.hears", |c, _| remembered(c).hears.clear()),
    ("unnamed", |c, _| {
        c.psyche.unnamed.values_mut().next().unwrap().1.clear()
    }),
    ("before", |c, _| {
        *c.psyche.before.values_mut().next().unwrap() = 30
    }),
    ("news", |c, _| {
        *c.psyche.news.values_mut().next().unwrap() = InnerNews::Stayed
    }),
    ("rulers", |c, _| {
        *c.psyche.rulers.values_mut().next().unwrap() += 1
    }),
    ("opined", |c, _| c.psyche.opined.clear()),
    ("partings", |c, _| c.psyche.partings.clear()),
    ("courses", |c, _| c.psyche.mourning.courses[0] += 1),
    ("extremes", |c, _| c.psyche.mourning.extremes[2] += 1),
    ("lifted", |c, _| c.psyche.mourning.lifted[5] += 1),
    ("stayed", |c, _| c.psyche.mourning.stayed += 1),
    ("lost", |c, _| c.psyche.mourning.lost += 1),
];

type Touch = fn(&mut Mind);

fn stirred(mind: &mut Mind) -> &mut Stirred {
    mind.stirred.as_mut().unwrap()
}

const IN_A_MIND: &[(&str, Touch)] = &[
    ("born", |m| m.born[11] ^= 1),
    ("character", |m| m.character[0] ^= 1),
    ("feelings", |m| m.feelings[9] ^= 1),
    ("stress", |m| m.stress += 1),
    ("coping", |m| m.coping = Some(Coping::ALL[0])),
    ("crisis", |m| m.crisis = Some((Crisis::Collapse, 0))),
    ("fall.times", |m| m.fall.times += 1),
    ("fall.ended", |m| m.fall.ended = true),
    ("fall.hardened", |m| m.fall.hardened = true),
    ("fall.turned", |m| m.fall.turned = true),
    ("fall.worn", |m| m.fall.worn += 1),
    ("resting", |m| m.resting += 1),
    ("alone_since", |m| m.alone_since = Some(0)),
    ("stirred", |m| m.stirred = None),
    ("stirred.event", |m| stirred(m).event += 1),
    ("stirred.day", |m| stirred(m).day += 1),
    ("stirred.feeling", |m| stirred(m).feeling = Feeling::Fear),
    ("stirred.amount", |m| stirred(m).amount += 1),
    ("stirred.role", |m| stirred(m).role = Role::Other),
    ("stirred.tone", |m| stirred(m).tone = -1),
    ("stirred.kind", |m| stirred(m).kind = Calamity::War),
    ("stirred.year", |m| stirred(m).year += 1),
    ("company.who", |m| m.company[0].who += 1),
    ("company.times", |m| m.company[0].times += 1),
    ("company.day", |m| m.company[0].day += 1),
    ("reasons.peer", |m| m.reasons[0].peer += 1),
    ("reasons.event", |m| m.reasons[0].event += 1),
    ("reasons.change", |m| m.reasons[0].change += 1),
    ("reasons.ill", |m| m.reasons[0].ill = true),
    ("told", |m| m.told ^= 1),
    ("habits", |m| *m.habits.bytes_mut().last_mut().unwrap() ^= 1),
    ("memories", |m| m.memories.clear()),
    ("event", |m| m.memories[0].event += 1),
    ("day", |m| m.memories[0].day += 1),
    ("feeling", |m| m.memories[0].feeling = Feeling::Envy),
    ("weight", |m| m.memories[0].weight ^= 1),
    ("blame", |m| m.memories[0].blame = Blame::Person(3)),
    ("formative", |m| m.memories[0].formative ^= true),
    ("young", |m| m.memories[0].young ^= true),
    ("role", |m| m.memories[0].role = Role::Rival),
    ("dear", |m| m.memories[0].dear = Some(Tie::Partner)),
    ("apart", |m| m.memories[0].apart += 1),
    ("kind", |m| m.memories[0].kind = EventKind::Bond),
    ("settled", |m| m.memories[0].settled ^= true),
    ("sworn", |m| m.memories[0].sworn = Some(0)),
    ("reopened", |m| m.memories[0].reopened = Some(0)),
    ("first", |m| m.memories[0].first ^= true),
    ("then.alone", |m| m.memories[0].then.alone ^= true),
    ("then.hard", |m| m.memories[0].then.hard ^= true),
    ("latest.event", |m| m.memories[0].latest.event += 1),
    ("latest.day", |m| m.memories[0].latest.day += 1),
    ("latest.blame", |m| {
        m.memories[0].latest.blame = Blame::Person(3)
    }),
    ("latest.ruler", |m| m.memories[0].latest.ruler = Some(3)),
    ("latest.amount", |m| m.memories[0].latest.amount ^= 1),
    ("latest.role", |m| m.memories[0].latest.role = Role::Rival),
    ("latest.tone", |m| m.memories[0].latest.tone -= 1),
    ("griefs", |m| m.griefs.clear()),
    ("grief.dead", |m| m.griefs[0].dead += 1),
    ("grief.event", |m| m.griefs[0].event += 1),
    ("grief.day", |m| m.griefs[0].day += 1),
    ("grief.course", |m| m.griefs[0].course = Course::HoldsUp),
    ("grief.feeling", |m| m.griefs[0].feeling = Feeling::Envy),
    ("grief.role", |m| m.griefs[0].role = Role::Rival),
    ("grief.blame", |m| m.griefs[0].blame = Blame::Person(3)),
    ("grief.ruler", |m| {
        let ruler = m.griefs[0].ruler;
        m.griefs[0].ruler = Some(ruler.map_or(0, |ruler| ruler + 1));
    }),
    ("grief.lifted", |m| m.griefs[0].lifted = Some((0, 0))),
    ("grief.extreme", |m| {
        m.griefs[0].extreme = Some((Extreme::Shut, 0))
    }),
    ("grief.guilty", |m| m.griefs[0].guilty = Some(0)),
    ("grief.most", |m| m.griefs[0].most ^= 1),
];

#[test]
fn every_part_of_a_mind_is_in_the_digest() {
    let (world, person) = full();
    let as_it_is = state_digest(&world);
    assert_eq!(state_digest(&world.clone()), as_it_is);
    let mut seen = vec![as_it_is];
    for (what, alter) in CHANGES {
        let mut other = world.clone();
        alter(campaign(&mut other), person);
        seen.push(state_digest(&other));
        assert_ne!(seen.last(), Some(&as_it_is), "{what}");
    }
    for (what, touch) in IN_A_MIND {
        let mut other = world.clone();
        touch(&mut campaign(&mut other).psyche.minds[person]);
        seen.push(state_digest(&other));
        assert_ne!(seen.last(), Some(&as_it_is), "{what}");
    }
    // Nor is one change taken for another.
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), 1 + CHANGES.len() + IN_A_MIND.len());
}

/// Without the layer a save made before says the same: opinions alone change nothing.
#[test]
fn without_the_layer_nothing_is_added() {
    let options = CampaignOptions {
        psyche: false,
        ..ON
    };
    let mut world = World::new_seeded_campaign(5, 1_100, Difficulty::Gentle, options);
    let before = state_digest(&world);
    campaign(&mut world).lives[0].opinions = vec![(1, 40)];
    assert_eq!(state_digest(&world), before);
}
