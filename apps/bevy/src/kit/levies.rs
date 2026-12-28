//! Those who fight, for the island's wars and risings (DESIGN: levies are the townspeople): the
//! two sides of a war and the people who rise, in the arms and the clothes of each era.
use super::figures::{levy, Side};
use super::Model;

/// The figure of a side in an era's look; `other` is the second of the pair.
pub fn id(look: u8, side: Side, other: bool) -> &'static str {
    let look = usize::from(look.min(super::forms::LOOKS - 1));
    MODELS[look * 6 + side as usize * 2 + usize::from(other)].id
}

/// By era, then by side, then the two of each pair (`id`).
pub const MODELS: &[Model] = &[
    Model {
        id: "levy_0_marching",
        nombre: "Leva que ataca · era origen",
        build: |b| levy(b, 0, Side::Marching, false),
    },
    Model {
        id: "levy_0_marching_2",
        nombre: "Leva que ataca · era origen (2)",
        build: |b| levy(b, 0, Side::Marching, true),
    },
    Model {
        id: "levy_0_defending",
        nombre: "Leva que defiende · era origen",
        build: |b| levy(b, 0, Side::Defending, false),
    },
    Model {
        id: "levy_0_defending_2",
        nombre: "Leva que defiende · era origen (2)",
        build: |b| levy(b, 0, Side::Defending, true),
    },
    Model {
        id: "levy_0_risen",
        nombre: "Alzado · era origen",
        build: |b| levy(b, 0, Side::Risen, false),
    },
    Model {
        id: "levy_0_risen_2",
        nombre: "Alzado · era origen (2)",
        build: |b| levy(b, 0, Side::Risen, true),
    },
    Model {
        id: "levy_1_marching",
        nombre: "Leva que ataca · era agraria",
        build: |b| levy(b, 1, Side::Marching, false),
    },
    Model {
        id: "levy_1_marching_2",
        nombre: "Leva que ataca · era agraria (2)",
        build: |b| levy(b, 1, Side::Marching, true),
    },
    Model {
        id: "levy_1_defending",
        nombre: "Leva que defiende · era agraria",
        build: |b| levy(b, 1, Side::Defending, false),
    },
    Model {
        id: "levy_1_defending_2",
        nombre: "Leva que defiende · era agraria (2)",
        build: |b| levy(b, 1, Side::Defending, true),
    },
    Model {
        id: "levy_1_risen",
        nombre: "Alzado · era agraria",
        build: |b| levy(b, 1, Side::Risen, false),
    },
    Model {
        id: "levy_1_risen_2",
        nombre: "Alzado · era agraria (2)",
        build: |b| levy(b, 1, Side::Risen, true),
    },
    Model {
        id: "levy_2_marching",
        nombre: "Leva que ataca · era industrial",
        build: |b| levy(b, 2, Side::Marching, false),
    },
    Model {
        id: "levy_2_marching_2",
        nombre: "Leva que ataca · era industrial (2)",
        build: |b| levy(b, 2, Side::Marching, true),
    },
    Model {
        id: "levy_2_defending",
        nombre: "Leva que defiende · era industrial",
        build: |b| levy(b, 2, Side::Defending, false),
    },
    Model {
        id: "levy_2_defending_2",
        nombre: "Leva que defiende · era industrial (2)",
        build: |b| levy(b, 2, Side::Defending, true),
    },
    Model {
        id: "levy_2_risen",
        nombre: "Alzado · era industrial",
        build: |b| levy(b, 2, Side::Risen, false),
    },
    Model {
        id: "levy_2_risen_2",
        nombre: "Alzado · era industrial (2)",
        build: |b| levy(b, 2, Side::Risen, true),
    },
    Model {
        id: "levy_3_marching",
        nombre: "Leva que ataca · era eléctrica",
        build: |b| levy(b, 3, Side::Marching, false),
    },
    Model {
        id: "levy_3_marching_2",
        nombre: "Leva que ataca · era eléctrica (2)",
        build: |b| levy(b, 3, Side::Marching, true),
    },
    Model {
        id: "levy_3_defending",
        nombre: "Leva que defiende · era eléctrica",
        build: |b| levy(b, 3, Side::Defending, false),
    },
    Model {
        id: "levy_3_defending_2",
        nombre: "Leva que defiende · era eléctrica (2)",
        build: |b| levy(b, 3, Side::Defending, true),
    },
    Model {
        id: "levy_3_risen",
        nombre: "Alzado · era eléctrica",
        build: |b| levy(b, 3, Side::Risen, false),
    },
    Model {
        id: "levy_3_risen_2",
        nombre: "Alzado · era eléctrica (2)",
        build: |b| levy(b, 3, Side::Risen, true),
    },
    Model {
        id: "levy_4_marching",
        nombre: "Leva que ataca · era de la red",
        build: |b| levy(b, 4, Side::Marching, false),
    },
    Model {
        id: "levy_4_marching_2",
        nombre: "Leva que ataca · era de la red (2)",
        build: |b| levy(b, 4, Side::Marching, true),
    },
    Model {
        id: "levy_4_defending",
        nombre: "Leva que defiende · era de la red",
        build: |b| levy(b, 4, Side::Defending, false),
    },
    Model {
        id: "levy_4_defending_2",
        nombre: "Leva que defiende · era de la red (2)",
        build: |b| levy(b, 4, Side::Defending, true),
    },
    Model {
        id: "levy_4_risen",
        nombre: "Alzado · era de la red",
        build: |b| levy(b, 4, Side::Risen, false),
    },
    Model {
        id: "levy_4_risen_2",
        nombre: "Alzado · era de la red (2)",
        build: |b| levy(b, 4, Side::Risen, true),
    },
    Model {
        id: "levy_5_marching",
        nombre: "Leva que ataca · era automática",
        build: |b| levy(b, 5, Side::Marching, false),
    },
    Model {
        id: "levy_5_marching_2",
        nombre: "Leva que ataca · era automática (2)",
        build: |b| levy(b, 5, Side::Marching, true),
    },
    Model {
        id: "levy_5_defending",
        nombre: "Leva que defiende · era automática",
        build: |b| levy(b, 5, Side::Defending, false),
    },
    Model {
        id: "levy_5_defending_2",
        nombre: "Leva que defiende · era automática (2)",
        build: |b| levy(b, 5, Side::Defending, true),
    },
    Model {
        id: "levy_5_risen",
        nombre: "Alzado · era automática",
        build: |b| levy(b, 5, Side::Risen, false),
    },
    Model {
        id: "levy_5_risen_2",
        nombre: "Alzado · era automática (2)",
        build: |b| levy(b, 5, Side::Risen, true),
    },
    Model {
        id: "levy_6_marching",
        nombre: "Leva que ataca · era del horizonte",
        build: |b| levy(b, 6, Side::Marching, false),
    },
    Model {
        id: "levy_6_marching_2",
        nombre: "Leva que ataca · era del horizonte (2)",
        build: |b| levy(b, 6, Side::Marching, true),
    },
    Model {
        id: "levy_6_defending",
        nombre: "Leva que defiende · era del horizonte",
        build: |b| levy(b, 6, Side::Defending, false),
    },
    Model {
        id: "levy_6_defending_2",
        nombre: "Leva que defiende · era del horizonte (2)",
        build: |b| levy(b, 6, Side::Defending, true),
    },
    Model {
        id: "levy_6_risen",
        nombre: "Alzado · era del horizonte",
        build: |b| levy(b, 6, Side::Risen, false),
    },
    Model {
        id: "levy_6_risen_2",
        nombre: "Alzado · era del horizonte (2)",
        build: |b| levy(b, 6, Side::Risen, true),
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::forms::LOOKS;
    use crate::kit::motion::{build_at, STEPS, WALKING};
    use crate::kit::{bounds, build, find};
    use crate::palette::Palette;

    #[test]
    fn every_era_arms_its_levies_in_its_own_way() {
        let palette = Palette::load().unwrap();
        assert_eq!(MODELS.len(), usize::from(LOOKS) * 6);
        let mut seen = Vec::new();
        for look in 0..LOOKS {
            for side in [Side::Marching, Side::Defending, Side::Risen] {
                for other in [false, true] {
                    let id = id(look, side, other);
                    assert!(id.starts_with(&format!("levy_{look}_")), "{id}");
                    let model = find(id).unwrap();
                    let (mesh, missing) = build(model, &palette);
                    assert!(missing.is_empty(), "{id}: {missing:?}");
                    assert!(!seen.contains(&mesh), "{id} looks like another");
                    seen.push(mesh);
                    // The first drawing of the fight is standing ready; only what burns or glows
                    // (a torch, a prod) may already have moved.
                    if side != Side::Risen && look < 5 {
                        assert!(
                            build_at(model, &palette, 0) == *seen.last().unwrap(),
                            "{id}"
                        );
                    }
                    let march: Vec<_> = (0..STEPS)
                        .map(|step| build_at(model, &palette, step | WALKING))
                        .collect();
                    let fight: Vec<_> = (0..STEPS)
                        .map(|step| build_at(model, &palette, step))
                        .collect();
                    assert!(march[3] != march[9] && fight[2] != fight[3], "{id}");
                    for (n, now) in march.iter().chain(&fight).enumerate() {
                        let (low, high) = bounds(now);
                        assert!(now.positions.iter().flatten().all(|v| v.is_finite()));
                        assert!(low[1] > -0.004, "{id} sinks {} at {n}", low[1]);
                        assert!(high[1] < 0.16, "{id} reaches {}", high[1]);
                    }
                }
            }
        }
    }
}
