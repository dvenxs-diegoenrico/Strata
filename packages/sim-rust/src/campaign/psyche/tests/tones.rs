//! Which events are good or bad news, and who says so.
use super::*;

/// Warnings, signs and false alarms carry no tone; the blow does.
#[test]
fn an_alarm_frightens_nobody_and_the_strike_does() {
    for kind in [
        EventKind::Flood,
        EventKind::Fire,
        EventKind::Volcano,
        EventKind::Epidemic,
    ] {
        let mut world = island(1_100);
        let (person, far) = (neighbours(&world, 0, 1)[0], neighbours(&world, 1, 1)[0]);
        for _ in 0..3 {
            tell(&mut world, kind, 0, &[]);
        }
        day_ends(&mut world);
        assert_eq!(feels(&world, person, Feeling::Fear), 0, "{kind:?}");
        let strike = tell(&mut world, kind, 0, &[]);
        campaign(&mut world).psyche_tone(strike, -1);
        day_ends(&mut world);
        assert_eq!(feels(&world, person, Feeling::Fear), 60, "{kind:?}");
        assert_eq!(feels(&world, far, Feeling::Fear), 0, "{kind:?}");
    }
}

/// The kinds that can be good or bad news say which where they happen, and only they do.
#[test]
fn the_emit_sites_tell_good_news_from_bad() {
    let mut world = World::new_seeded_campaign(9, 1_100, Difficulty::Historical, ON);
    for _ in 0..40 * DAYS_PER_YEAR {
        world.advance_day();
    }
    let campaign = world.campaign().unwrap();
    assert!(campaign.psyche.tones.is_empty(), "judged, and dropped");
    let given: BTreeMap<usize, i8> = campaign.psyche.given.iter().copied().collect();
    let mut seen = [0; 9];
    for event in campaign.events() {
        let tone = given.get(&event.id).copied();
        let says = |words: &[&str]| words.iter().any(|word| event.text.contains(word));
        let expected = match event.kind {
            EventKind::Career if says(&["ascendió", "recuperó"]) => (Some(1), Some(0)),
            EventKind::Career if says(&["y bajó"]) => (Some(-1), Some(1)),
            EventKind::Bond if says(&["amistad"]) => (Some(1), Some(2)),
            EventKind::Bond => (Some(-1), None),
            EventKind::Justice => (Some(-1), Some(3)),
            // Comfort is the only talk that is told: given, or put off to whoever asked for it.
            EventKind::Talk if says(&["consoló"]) => (Some(1), None),
            EventKind::Talk => (Some(-1), None),
            // The blow alone, and not its warnings, its false alarms or its count of ruins.
            EventKind::Flood if says(&["golpea"]) => (Some(-1), Some(4)),
            EventKind::Fire if says(&["golpea"]) => (Some(-1), Some(5)),
            EventKind::Volcano if says(&["entra en erupción"]) => (Some(-1), Some(6)),
            EventKind::Epidemic if says(&["Brote"]) => (Some(-1), Some(7)),
            // Whom a default names first is the debtor, unless nobody is left in that home.
            EventKind::Default if !says(&["Un hogar"]) => (Some(-1), Some(8)),
            _ => (None, None),
        };
        assert_eq!(tone, expected.0, "{}", event.text);
        if let Some(index) = expected.1 {
            seen[index] += 1;
        }
    }
    assert!(seen.iter().all(|&count| count > 0), "{seen:?}");
}
