//! A bad data file is refused by the name of its field.
use super::*;

mod young;

const TEXT: &str = include_str!("../../../../../../data/people/psyche.json");

#[test]
fn a_source_is_a_place_in_a_life() {
    assert_eq!(source("trait:riskAppetite"), Some(Source::Trait(5)));
    assert_eq!(source("value:faith"), Some(Source::Value(3)));
    assert_eq!(source("gene:2"), Some(Source::Gene(2)));
    for wrong in ["faith", "trait:faith", "value:", "gene:7", "gene:x"] {
        assert_eq!(source(wrong), None, "{wrong}");
    }
}

#[test]
fn a_bad_file_is_refused_by_the_name_of_its_field() {
    assert!(parse(TEXT).is_ok());
    for (from, to, field) in [
        ("value:faith\": 180", "value:fe\": 180", "devotion.value:fe"),
        (
            "\"value:faith\": 180",
            "\"value:faith\": 1800",
            "devotion.value:faith",
        ),
        (
            "\"devotion\": {",
            "\"piety\": {",
            "character.birth.devotion",
        ),
        ("\"envy\": ", "\"spite\": ", "names.feelings.envy"),
        ("[0, 200]", "[1, 200]", "character.plasticity"),
        ("[12, 130]", "[6, 130]", "character.plasticity"),
        ("\"plasticity\"", "\"plastic\"", "plastic"),
        ("\"floor\": 40", "\"floor\": 140", "appraisal.floor"),
        ("\"rival\": -50", "\"rival\": 50", "appraisal.rival"),
        (
            "\"kind\": \"Birth\"",
            "\"kind\": \"Born\"",
            "appraisals.Born",
        ),
        (
            "\"kind\": \"Fire\"",
            "\"kind\": \"Flood\"",
            "Flood: listed twice",
        ),
        (
            "\"kind\": \"Rumor\", \"subject\": \"last\"",
            "\"kind\": \"Rumor\", \"subject\": \"second\"",
            "appraisals.Rumor.subject",
        ),
        ("\"War\": [", "\"Wars\": [", "appraisals.Death.ifCause.Wars"),
        ("\"group\"]", "\"rich\"]", "appraisals.Death.ifCause.War"),
        (
            "\"rival\": { \"feel\": \"envy\", \"amount\": 20",
            "\"foe\": { \"feel\": \"envy\", \"amount\": 20",
            "appraisals.Marriage.reach.foe",
        ),
        (
            "\"feel\": \"envy\", \"amount\": 20",
            "\"feel\": \"spite\", \"amount\": 20",
            "appraisals.Marriage.reach.rival",
        ),
        (
            "\"tone\": -1, \"wears\": \"day\"",
            "\"tone\": -1, \"wears\": \"week\"",
            "appraisals.Remembrance.wears",
        ),
        (
            "\"tone\": 3, \"wears\": \"day\"",
            "\"tone\": 3, \"wears\": \"day\", \"countedApart\": true",
            "appraisals.Custom.wears: what is remembered",
        ),
        (
            "\"tone\": 1, \"wears\": \"whole\"",
            "\"tone\": 1, \"wears\": \"day\"",
            "appraisals.Custom.wears: what is remembered",
        ),
        (
            "\"kind\": \"Fire\"",
            "\"wears\": \"day\", \"kind\": \"Fire\"",
            "appraisals.Fire.wears",
        ),
        (
            "\"kind\": \"Fire\"",
            "\"wears\": \"never\", \"kind\": \"Fire\"",
            "appraisals.Fire.wears: what is remembered",
        ),
        (
            "\"tone\": -1, \"wears\": \"day\"",
            "\"tone\": -1, \"wears\": \"day\", \"countedApart\": true",
            "appraisals.Remembrance.wears: what is remembered",
        ),
        (
            "\"kind\": \"Fire\"",
            "\"sparesNamed\": true, \"kind\": \"Fire\"",
            "appraisals.Fire.sparesNamed",
        ),
        (
            "\"amount\": 160",
            "\"amount\": 260",
            "appraisals.Death.reach.household.amount",
        ),
        (
            "\"ease\": { \"feel\": \"grief\"",
            "\"ease\": { \"feel\": \"sorrow\"",
            "appraisals.Funeral.reach.subject.ease",
        ),
        (
            "\"rank6\": {",
            "\"rank7\": {",
            "appraisals.Career.reach.subject.marks.rank7: no such mark",
        ),
        (
            "\"betrayal\": { \"feel\": 175",
            "\"betrayal\": { \"feel\": 1750",
            "appraisal.betrayal.feel",
        ),
        (
            "; {nombre} era {lazo}",
            "; {nombre}",
            "view.lines.betrayed: {lazo} missing",
        ),
        ("\"sibling\": [", "\"cousin\": [", "view.ties.sibling"),
        ("\"most\": 12", "\"most\": 0", "memory.most"),
        ("\"step\": 20", "\"step\": 2", "appraisal.step"),
        (
            "\"hardenedAfter\": 3",
            "\"hardenedAfter\": 16",
            "bends.hardenedAfter",
        ),
        (
            "\"woundPercent\": 50",
            "\"woundPercent\": 150",
            "memory.woundPercent",
        ),
        (
            "\"feel\": [\"guilt\"]",
            "\"feel\": [\"regret\"]",
            "bends.rows[",
        ),
        (
            "\"kind\": \"Hunger\", \"before\"",
            "\"kind\": \"Thirst\", \"before\"",
            "no such kind of event as Thirst",
        ),
        ("\"share\": 50", "\"share\": 150", "proud.share"),
        (
            "\"more\": [\"más ambicioso\"",
            "\"most\": [\"más ambicioso\"",
            "most",
        ),
        (
            "\"ambition\": { \"more\"",
            "\"drive\": { \"more\"",
            "marked.words.ambition",
        ),
        ("\"grief\": 3,", "\"grief\": 0,", "stress.fadePerWeek.grief"),
        ("\"tiltPer\": 64", "\"tiltPer\": 0", "stress.tiltPer"),
        ("\"copeFrom\": 300", "\"copeFrom\": 3000", "stress.copeFrom"),
        ("\"fromAge\": 13, ", "", "missing field `fromAge`"),
        ("\"base\": 500", "\"base\": 5000", "crises.base"),
        (
            "\"envy\": { \"work\": 3",
            "\"envy\": { \"toil\": 3",
            "stress.tilts.envy.toil",
        ),
        (
            "\"pull\": { \"devotion\": 100 }",
            "\"pull\": { \"piety\": 100 }",
            "stress.coping.pray.pull.piety",
        ),
        ("\"withdraw\": {", "\"hide\": {", "stress.coping.withdraw"),
        (
            "{nombre} juró no perdonar a {otro}.",
            "{nombre} juró no perdonar.",
            "crises.kinds.vow.text",
        ),
        (
            "{nombre} se vino abajo.",
            "Alguien se vino abajo.",
            "crises.kinds.collapse.text",
        ),
        (
            "\"secondWind\": {",
            "\"newLife\": {",
            "crises.kinds.secondWind",
        ),
        (
            "{nombre} hizo las paces con {otro}.",
            "{nombre} hizo las paces.",
            "crises.kinds.reconciliation.text",
        ),
        (
            "\"secondWind\", \"collapse\"]",
            "\"collapse\", \"secondWind\"]",
            "crises.order: must end in collapse",
        ),
        (
            "\"order\": [\"lossOfFaith\", ",
            "\"order\": [",
            "crises: lossOfFaith must be listed once",
        ),
        (
            "[\"hardening\", \"acceptance\"]",
            "[\"forgetting\", \"acceptance\"]",
            "crises.endings",
        ),
        ("\"pride\": [0, 100]", "\"pride\": [100, 0]", "any.pride"),
        ("\"peace\": 20", "\"peace\": 0", "crises.peace"),
        ("\"most\": 180", "\"most\": 20", "crises.mark"),
        ("\"hardened\": 50", "\"hardened\": 100", "crises.mark"),
        ("\"calmWeeks\": 24", "\"calmWeeks\": 0", "crises.mark"),
        (
            "\"longFrom\": 60",
            "\"longFrom\": 40",
            "mourning.recoversFrom",
        ),
        ("\"unknown\": 40", "\"unknown\": 400", "mourning.sum"),
        (
            "[\"accident\", ",
            "[\"thunder\", ",
            "mourning.sum.suddenCauses",
        ),
        (
            "\"culprits\": [\"War\"]",
            "\"culprits\": [\"Peace\"]",
            "mourning.extremes.culprits",
        ),
        ("\"longWeeks\": 4", "\"longWeeks\": 0", "mourning.longWeeks"),
        (
            "\"fadedYears\": 3",
            "\"fadedYears\": 1",
            "mourning.fadedYears",
        ),
        (
            "\"byYears\": \"con los años\"",
            "\"byYears\": \"\"",
            "view.lines.byYears: empty",
        ),
        (
            "encerró en su duelo por {otro}",
            "encerró en su duelo",
            "mourning.extremes.kinds.shut",
        ),
        (
            "\"fromAge\": 18, \"afterDays\": 1344",
            "\"fromAge\": 17, \"afterDays\": 1344",
            "mourning.worst",
        ),
        (
            "\"settlesAt\": 100",
            "\"settlesAt\": 30",
            "mourning.settlesAt",
        ),
        (
            "\"drains\": 50",
            "\"drains\": 100",
            "mourning.extremes.drains",
        ),
        ("\"warnDays\": 84", "\"warnDays\": 77", "mourning.worst"),
        (
            "\"visits\": 4, \"withinDays\": 28",
            "\"visits\": 1, \"withinDays\": 28",
            "mourning.worst.company",
        ),
        (
            "\"visits\": 4, \"withinDays\": 28",
            "\"visits\": 7, \"withinDays\": 28",
            "mourning.worst.company",
        ),
        (
            "\"visits\": 4, \"withinDays\": 28",
            "\"visits\": 4, \"withinDays\": 6",
            "mourning.worst.company",
        ),
        (
            "\"toil\": \"no para",
            "\"work\": \"no para",
            "view.lines: unknown field `work`",
        ),
        (
            "juró no perdonar a {culpable}",
            "juró no perdonar a nadie",
            "mourning.extremes.vow",
        ),
        (
            "no perdonaba a {culpable}",
            "no perdonaba a nadie",
            "view.gone.extremes.guilty: {culpable} missing",
        ),
        (
            "\"lifting\": \"Va saliendo del duelo por {otro}\"",
            "\"lifting\": \"Va saliendo\"",
            "view.lines.lifting",
        ),
        ("\"grief\": \"el duelo\", ", "", "view.weighs.grief"),
        ("\"load\": [300, 500]", "\"load\": [500, 300]", "view.load"),
        ("[0, \"leve\"]", "[1, \"leve\"]", "view.strengths"),
        (
            "[\"hope\", \"grief\"]",
            "[\"hope\", \"sorrow\"]",
            "view.pulls",
        ),
        ("\"lean\": \"apoy", "\"trust\": \"apoy", "view.coping.lean"),
        (
            "\"pride\": { \"high\"",
            "\"ego\": { \"high\"",
            "view.traits.pride",
        ),
        (
            "\"fear\": { \"god\"",
            "\"fear\": { \"gods\"",
            "view.blamed.fear",
        ),
        (
            "\"Levy\": { \"own\"",
            "\"War\": { \"own\"",
            "view.about.Levy",
        ),
        (
            "\"Levy\": { \"own\"",
            "\"Tax\": { \"own\"",
            "view.about.Tax",
        ),
        (
            "\"now\": \"Ahora: {texto}.\"",
            "\"now\": \"Ahora.\"",
            "view.lines.now: {texto} missing",
        ),
        (
            "; puede más: {gana}\"",
            "\"",
            "view.lines.sides: {gana} missing",
        ),
        (
            "desde {texto}",
            "desde",
            "view.lines.since: {texto} missing",
        ),
        ("año {año}", "año", "view.lines.when: {año} missing"),
        (
            "por la boda de {nombre} y {otro}",
            "por la boda de {nombre}",
            "view.about.Marriage.other: {otro} missing",
        ),
        (
            "por haber robado a {nombre}",
            "por haber robado",
            "view.about.Crime.fault: {nombre} missing",
        ),
        (
            "por el hambre de {nombre}",
            "por el hambre de otro",
            "view.about.Hunger.other: {nombre} missing",
        ),
        (
            "\"from\": 16, \"before\": 45, \"temper\": { \"belonging\": [128",
            "\"from\": 45, \"before\": 45, \"temper\": { \"belonging\": [128",
            "from: under before",
        ),
        (
            "\"-2\": { \"own\": \"por el puesto",
            "\"-3\": { \"own\": \"por el puesto",
            "view.about.Career.tones.-3: nothing is told in that tone",
        ),
        (
            "contra {nombre}",
            "contra {nombre} {motivo}",
            "view.blamed.anger.person: {motivo}",
        ),
        (
            "\"built\": \"que se ha ido acumulando con el tiempo\"",
            "\"built\": \" \"",
            "view.lines.built: empty",
        ),
        (
            "\"built\": \"que se fue acumulando con el tiempo\"",
            "\"built\": \"\"",
            "view.gone.built: empty",
        ),
        (
            "\"wronged\": \"por el robo\"",
            "\"wronged\": \"\"",
            "view.about.Justice.wronged: empty",
        ),
        (
            "contra {nombre}",
            "contra alguien",
            "view.blamed.anger.person: {nombre} missing",
        ),
    ] {
        assert!(TEXT.contains(from), "{from}");
        let error = parse(&TEXT.replace(from, to)).unwrap_err();
        assert!(error.contains(field), "{field}: {error}");
    }
}
