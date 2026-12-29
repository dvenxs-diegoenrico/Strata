//! What comes again to somebody who already remembers something like it, or whose mind has no room:
//! a love still bends them, and the same thing over and over does not go on doing it whole.
use super::loves::{bent, born, couple, is_born, wed};
use super::memory::memory;
use super::view::view;
use super::*;

/// They stand at the middle again, and a day has gone by.
fn next(world: &mut World, person: usize) {
    campaign(world).day += 1;
    campaign(world).psyche.minds[person].character = [128; 12];
}

fn career(world: &mut World, person: usize, tone: i8) -> usize {
    let event = tell(world, EventKind::Career, 0, &[person]);
    campaign(world).psyche_tone(event, tone);
    day_ends(world);
    event
}

/// Whether it was their own or a housemate's before, it is not their partner's.
#[test]
fn a_partners_rise_or_fall_bends_whoever_remembers_another() {
    use Disposition::{Ambition, Belonging};
    for (tone, side) in [(1, Ambition), (-1, Belonging)] {
        for own in [true, false] {
            let mut world = island(1_100);
            let [one, other, mate] = couple(&mut world);
            // So that a fall is shame to all of them.
            make(&mut world, other, Disposition::SelfEsteem, 0);
            born(&mut world, other, &[(side, 160)]);
            career(&mut world, if own { other } else { mate }, tone);
            assert_eq!(mind(&world, other).memories.len(), 1);
            next(&mut world, other);
            make(&mut world, other, Disposition::SelfEsteem, 0);
            let event = career(&mut world, one, tone);
            assert!(bent(&world, other)(side) > 0, "{tone} {own}");
            let memories = &mind(&world, other).memories;
            assert_eq!(memories.len(), 2, "{tone} {own}");
            assert_eq!(memories[1].event, event);
        }
    }
}

/// Whoever remembers a birth or a wedding at home, from when they were a child: the next ones under their roof still bend them,
/// each no more than the one before.
#[test]
fn births_and_weddings_at_home_bend_again_and_less() {
    use Disposition::Belonging;
    for kind in [EventKind::Birth, EventKind::Marriage] {
        let mut world = island(1_100);
        let [one, other, mate] = couple(&mut world);
        born(&mut world, mate, &[(Belonging, 160)]);
        let children = neighbours(&world, 0, 6)[2..].to_vec();
        let mut moved = Vec::new();
        for child in children {
            aged(&mut world, mate, if moved.is_empty() { 8 } else { 30 });
            next(&mut world, mate);
            match kind {
                EventKind::Birth => is_born(&mut world, one, other, child),
                _ => wed(&mut world, [one, other]),
            }
            moved.push(bent(&world, mate)(Belonging));
        }
        assert_eq!(mind(&world, mate).memories.len(), 1, "{kind:?}");
        assert!(moved[1] > 0 && moved[2] > 0, "{kind:?}: {moved:?}");
        assert!(moved[0] > moved[1], "{kind:?}: {moved:?}");
        assert!(moved.is_sorted_by(|a, b| a >= b), "{kind:?}: {moved:?}");
    }
}

/// How far ten of the same thing take somebody, with room to remember them or without.
#[test]
fn a_full_mind_is_not_bent_whole_every_time() {
    for kind in [EventKind::Illness, EventKind::Hunger, EventKind::Marriage] {
        let [room, full] = [false, true].map(|full| {
            let mut world = island(1_100);
            let people = neighbours(&world, 0, 2);
            aged(&mut world, people[0], 30);
            if full {
                let old = tell(&mut world, EventKind::Weather, 0, &[]);
                // What marked them as a child gives way to nothing.
                let child = Memory {
                    young: true,
                    ..memory(old, 200, true)
                };
                campaign(&mut world).psyche.minds[people[0]].memories = vec![child; 12];
            }
            let mut far = 0;
            for turn in 0..10 {
                next(&mut world, people[0]);
                tell(&mut world, kind, 0, &people);
                day_ends(&mut world);
                let bent = bent(&world, people[0]);
                let by: i32 = Disposition::ALL.map(|side| bent(side).abs()).iter().sum();
                assert!(turn > 0 || by > 0, "{kind:?}: the first one bends them");
                far += by;
            }
            far
        });
        assert!(
            full <= room,
            "{kind:?}: {full} with no room, {room} with it"
        );
    }
}

/// With the memory of the first child gone, the page does not put down to a later one what only a
/// first child does: it names nobody.
#[test]
fn a_later_child_never_passes_for_the_first() {
    use Disposition::Pride;
    let mut world = island(1_100);
    let [mother, father, _] = couple(&mut world);
    born(&mut world, mother, &[(Pride, 170)]);
    for child in neighbours(&world, 0, 4)[2..].to_vec() {
        is_born(&mut world, mother, father, child);
    }
    make(&mut world, mother, Pride, 100);
    let behind = |world: &World| {
        let changes = view(world, mother).changes;
        changes.iter().find(|(side, ..)| *side == Pride).unwrap().2
    };
    let first = mind(&world, mother).memories[0].event;
    assert_eq!(behind(&world), Some(first));
    campaign(&mut world).psyche.minds[mother].memories.remove(0);
    assert_eq!(mind(&world, mother).memories.len(), 1);
    assert_eq!(behind(&world), None);
}
