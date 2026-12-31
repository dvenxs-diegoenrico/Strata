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
    // Island 5, where all of this comes in forty years; since towns charter others, rulers strike
    // coin and eras bring their laws, no family sells its mill on island 9 (2026-12-31).
    let mut world = World::new_seeded_campaign(5, 1_100, Difficulty::Historical, ON);
    for _ in 0..40 * DAYS_PER_YEAR {
        world.advance_day();
    }
    let dropped = world.campaign().unwrap().psyche.tones.is_empty();
    assert!(dropped, "judged, and dropped");
    // One island in twelve opens a workshop in forty years: here somebody does.
    let somebody = neighbours(&world, 0, 1)[0];
    with(&mut world, |campaign, world| {
        campaign.test_opens_a_mill(world, somebody)
    });
    let campaign = world.campaign().unwrap();
    let mut given: BTreeMap<usize, Vec<i8>> = BTreeMap::new();
    for &(event, tone) in &campaign.psyche.given {
        given.entry(event).or_default().push(tone);
    }
    let mut seen = [0; 34];
    for event in campaign.events() {
        let tones = given.get(&event.id).map_or(&[][..], |tones| tones);
        let tone = tones.first().copied();
        let says = |words: &[&str]| words.iter().any(|word| event.text.contains(word));
        let expected = match event.kind {
            EventKind::Career if says(&["ascendió", "recuperó"]) => (Some(1), Some(0)),
            EventKind::Career if says(&["y bajó"]) => (Some(-1), Some(1)),
            EventKind::Bond if says(&["amistad"]) => (Some(1), Some(2)),
            EventKind::Bond => (Some(-1), None),
            EventKind::Justice => (Some(-1), Some(3)),
            // What the guards stopped; what was taken has no tone.
            EventKind::Crime if says(&["intentó llevarse"]) => (Some(-1), None),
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
            // The seat of a town, and not its laws or its gifts; a workshop opened by someone.
            EventKind::Politics if says(&[" gobierna "]) => (Some(2), Some(9)),
            EventKind::Goods
                if says(&["abre su molino", "abre su horno", "abre su cervecería"]) =>
            {
                (Some(1), Some(10))
            }
            // A workshop that closes on somebody, and one left to whoever learnt there.
            EventKind::Goods if says(&["Cierra "]) => (tone.and(Some(-1)), Some(23)),
            EventKind::Goods if says(&["que aprendió allí con"]) => (Some(2), None),
            // Nothing for whoever is left it that very day (`tests/workshops.rs`).
            EventKind::Goods if says(&["se hace cargo de"]) => (tone.and(Some(3)), None),
            // Whom the ones above or the town passed over, and who was given a post or lost it.
            EventKind::Career if says(&["tenía más mérito", " no quiso que "]) => {
                (Some(-2), None)
            }
            EventKind::Politics if says(&["queda al frente"]) => (Some(1), None),
            EventKind::Politics if says(&["deja de estar al frente"]) => (Some(-1), None),
            EventKind::Politics if says(&["se quedó sin el cargo"]) => (Some(-2), None),
            // What someone did to another: helped or not, let down, seen off or dared.
            EventKind::Choice if says(&[" no ayudó a "]) => (Some(-1), None),
            EventKind::Choice if says(&["siguió con lo suyo mientras", " no salió a"]) => {
                (Some(-3), None)
            }
            // The truth of who fought, told at home.
            EventKind::Death if says(&["se quitó la vida"]) => (Some(-1), None),
            EventKind::Feeling if says(&["no se apartó de"]) => (Some(1), None),
            // Bread given, a warning, a debt never paid and a wedding that was not to be.
            EventKind::Choice if says(&[" nunca pagó a "]) => (Some(-3), None),
            EventKind::Choice if says(&[" dio ", " avisó a "]) => (Some(1), None),
            EventKind::Choice if says(&["no quiso casarse"]) => (Some(-5), None),
            // Property: a sale only when it is somebody's first or takes what they used.
            EventKind::Holding if says(&["levantar casa propia"]) => (Some(1), None),
            EventKind::Holding if says(&["vende una casa"]) => (tone.and(Some(1)), Some(11)),
            EventKind::Holding if says(&["vende un campo"]) => (tone.and(Some(2)), Some(12)),
            EventKind::Holding
                if says(&["vende el molino", "vende el horno", "vende la cervecería"]) =>
            {
                (tone.and(Some(7)), Some(26))
            }
            EventKind::Holding if says(&["heredan"]) => (Some(3), None),
            EventKind::Holding if says(&["perdona a", "da por perdida"]) => (Some(4), None),
            EventKind::Holding if says(&["arreglan una deuda"]) => (Some(5), Some(14)),
            // Only the followed life asks for time; everybody else is given it without a word.
            EventKind::Holding if says(&[" da tiempo a "]) => (Some(6), None),
            EventKind::Holding if says(&["no da más tiempo"]) => (Some(-4), None),
            EventKind::Holding if says(&["debe tres meses"]) => (Some(-1), None),
            EventKind::Holding if says(&["echa de casa"]) => (Some(-2), Some(13)),
            EventKind::Holding if says(&["no pagó la herencia"]) => (Some(-3), None),
            EventKind::Choice if says(&["quien se peleó"]) => (Some(-4), None),
            EventKind::Choice if says(&["se quedó a cuidar", "cargó con la culpa"]) => {
                (Some(1), None)
            }
            EventKind::Choice if says(&[" salió a despedir", "prometieron escribirse"]) => {
                (Some(2), None)
            }
            EventKind::Choice if says(&["aceptó un reto", "plantó cara a"]) => (Some(3), None),
            // Children alone, a home short of bread, and coming of age with nobody.
            EventKind::Survival if says(&["Sin nadie mayor"]) => (Some(-1), Some(15)),
            EventKind::Survival if says(&["no alcanza"]) => (Some(-2), Some(16)),
            EventKind::Survival => (Some(1), None),
            // Whom nobody could take in, whom the town sent, and who found a door, a parent or bread.
            EventKind::Refuge if says(&["Nadie puede acoger"]) => (Some(-1), Some(17)),
            EventKind::Refuge if says(&["El pueblo manda"]) => (Some(-2), None),
            EventKind::Refuge if says(&["le queda de sus padres"]) => (Some(4), Some(18)),
            EventKind::Refuge if says(&["abre su casa", "acoge en su casa"]) => (Some(1), Some(19)),
            EventKind::Refuge if says(&["da de comer"]) => (Some(2), Some(20)),
            EventKind::Refuge if says(&["prefiere salir adelante"]) => (Some(3), None),
            // Under the boss of a workshop. Few of them have to come in forty years: `tests/work.rs`
            // has them all, and this list only says what each is told as.
            EventKind::Work if says(&["busca a otra persona"]) && says(&["está de duelo"]) => {
                (Some(-2), None)
            }
            EventKind::Work if says(&["busca a otra persona"]) => (Some(-1), None),
            EventKind::Work if says(&["despide a"]) => (Some(-3), None),
            EventKind::Work if says(&["guarda a"]) => (Some(1), None),
            EventKind::Work if says(&["para pagar los sueldos"]) => (Some(2), None),
            EventKind::Work if says(&["entra de aprendiz"]) => (Some(3), Some(24)),
            EventKind::Work if says(&["termina su aprendizaje"]) => (Some(4), Some(25)),
            EventKind::Work if says(&["no aguanta más"]) => (Some(5), None),
            // A day of remembrance: kept, a feast, or the last time that anybody has it in mind.
            EventKind::Remembrance
                if says(&["guarda por primera vez", "recuerda el", "recuerda la"]) =>
            {
                (Some(-1), Some(21))
            }
            // Neither has to come in forty years: `tests/anniversary.rs` has both, and this list only
            // says what each is told as (`at_the_feast_…`, `the_last_time_…`).
            EventKind::Remembrance if says(&["Fiesta en", "hace fiesta"]) => (Some(1), None),
            EventKind::Remembrance => (Some(-3), None),
            // A table for the hungry, told once for each part of it: what was the first is here.
            EventKind::Custom if says(&["empieza en"]) => (Some(1), Some(27)),
            EventKind::Custom if says(&["Se acaba en"]) => (None, None),
            EventKind::Custom if says(&["y se deja"]) => (Some(-2), None),
            // Whoever ate comes first, then whoever took it on, then whoever kept it or paid.
            EventKind::Custom if says(&[": come", "comen "]) => (Some(2), Some(28)),
            EventKind::Custom if says(&[" toma de "]) => (Some(4), Some(29)),
            EventKind::Custom if says(&["no puede poner"]) => (Some(-1), Some(30)),
            EventKind::Custom if says(&["y nadie pasa hambre"]) => (Some(3), Some(31)),
            _ => (None, None),
        };
        assert_eq!(tone, expected.0, "{}", event.text);
        if event.kind == EventKind::Custom {
            // And then each of the rest, once: only who eats or takes it on leaves any.
            let rest = tones.get(1..).unwrap_or_default();
            let others: &[&[i8]] = match (tone, says(&[" toma de "])) {
                (Some(2), true) => &[&[4, 3], &[4]],
                (Some(2), false) => &[&[3], &[]],
                _ => &[&[]],
            };
            assert!(others.contains(&rest), "{rest:?}: {}", event.text);
            seen[32] += usize::from(rest == [3]);
            seen[33] += usize::from(rest == [4, 3]);
            if let Some(index) = expected.1 {
                seen[index] += 1;
            }
            continue;
        }
        // A day that is kept is told once more, to the children who hear of it for the first time.
        if let Some(again) = tones.get(1..).filter(|again| !again.is_empty()) {
            assert!(expected.1 == Some(21) && again == [-2], "{}", event.text);
            seen[22] += 1;
        }
        if let Some(index) = expected.1 {
            seen[index] += 1;
        }
    }
    assert!(seen.iter().all(|&count| count > 0), "{seen:?}");
}

/// So do the layers that name, choose and ask, which a new game does not start with yet.
#[test]
fn what_people_decide_about_others_is_told_as_news() {
    let options = CampaignOptions {
        promotions: true,
        posts: true,
        choices: true,
        surprises: true,
        ..ON
    };
    let mut world = World::new_seeded_campaign(9, 1_100, Difficulty::Historical, options);
    for _ in 0..40 * DAYS_PER_YEAR {
        world.advance_day();
    }
    let campaign = world.campaign().unwrap();
    let given: BTreeMap<usize, i8> = campaign.psyche.given.iter().copied().collect();
    let mut seen = [0; 6];
    for event in campaign.events() {
        let says = |words: &str| event.text.contains(words);
        let (tone, index) = match event.kind {
            EventKind::Career if says("tenía más mérito") => (Some(-2), 0),
            EventKind::Politics if says("queda al frente") => (Some(1), 1),
            EventKind::Politics if says("se quedó sin el cargo") => (Some(-2), 2),
            EventKind::Politics if says(" gobierna ") => (Some(2), 3),
            EventKind::Choice if says(" no ayudó a ") => (Some(-1), 4),
            EventKind::Choice if says(" dio ") && says(", que no podía") => (Some(1), 5),
            _ => continue,
        };
        let told = given.get(&event.id).copied();
        assert_eq!(told, tone, "{}", event.text);
        seen[index] += 1;
    }
    assert!(seen.iter().all(|&count| count > 0), "{seen:?}");
}

/// Without children and the law, the law has one tone: the rows of the others are never looked up, and
/// the games played before them stay as they were.
#[test]
fn without_the_layer_the_law_has_one_tone() {
    const { assert!(!CampaignOptions::GAME.minors) };
    let options = CampaignOptions::GAME;
    let mut world = World::new_seeded_campaign(9, 1_100, Difficulty::Historical, options);
    for _ in 0..20 * DAYS_PER_YEAR {
        world.advance_day();
    }
    let campaign = world.campaign().unwrap();
    let is_law = |event: usize| campaign.events[event].kind == EventKind::Justice;
    let given = campaign.psyche.given.iter();
    let given: Vec<i8> = given
        .filter(|(event, _)| is_law(*event))
        .map(|&(_, tone)| tone)
        .collect();
    let minds = campaign.psyche.minds.iter();
    let remembered: Vec<i8> = minds
        .flat_map(|mind| mind.memories.iter())
        .filter(|memory| memory.kind == EventKind::Justice)
        .map(|memory| memory.latest.tone)
        .collect();
    for tones in [given, remembered] {
        assert!(!tones.is_empty() && tones.iter().all(|&tone| tone == -1));
    }
}
