//! What a body does while it lives: the drawings of eating, grieving, arguing, praying or working
//! the ground, twelve to a loop (`motion::STEPS`). The catalog and the crowd of the island ask
//! here for the same ones, so what is looked at up close is what the island shows.
//!
//! Every gesture is made with the whole back and not only with an arm: people bend over what
//! hurts or feeds them, lean into a quarrel and drop their weight behind a hoe.
use super::ailments::Ailment;
use super::figures::{Arms, Pose};
use super::motion::STEPS;

/// The value of a held drawing: each entry of `drawings` in turn, the loop shared among them.
fn held<const N: usize>(step: u32, drawings: [f32; N]) -> f32 {
    drawings[(step % STEPS) as usize * N / STEPS as usize]
}

/// Bread to the mouth, a bite with the head coming down to meet it, and chewing.
pub fn eating(step: u32) -> Pose {
    Pose {
        arms: Arms::Mouth,
        swing: held(step, [0.0, 0.0, 0.5, 1.0, 1.0, 0.5]),
        nod: held(step, [0.16, 0.16, 0.05, 0.0, 0.07, 0.0]),
        ..Pose::REST
    }
}

/// Bent over with the face in the hands, the shoulders shaken by two sobs and then a long breath.
pub fn grieving(step: u32) -> Pose {
    Pose {
        arms: Arms::Face,
        bow: held(step, [0.2, 0.26, 0.2, 0.26, 0.22, 0.2]),
        nod: 0.22,
        bob: held(step, [0.0, 0.18, 0.0, 0.18, 0.05, 0.0]),
        shut: true,
        ..Pose::REST
    }
}

/// Leaning into it with a fist that comes down on every word, and then drawn back to hear.
pub fn arguing(step: u32) -> Pose {
    Pose {
        arms: Arms::RightUp,
        swing: held(step, [0.0, 0.7, 0.0, 0.7, 0.3, 0.1]),
        bow: held(step, [0.06, 0.2, 0.08, 0.2, -0.04, -0.06]),
        turn: held(step, [-0.12, 0.14, -0.08, 0.14, 0.0, -0.1]),
        ..Pose::REST
    }
}

/// A hand on somebody's shoulder, with the head bent to them, and a pat now and then.
pub fn consoling(step: u32) -> Pose {
    Pose {
        arms: Arms::Reach,
        swing: held(step, [0.0, 0.0, 0.0, 0.5, 0.0, 0.5]),
        bow: 0.1,
        nod: held(step, [0.14, 0.2, 0.2, 0.18, 0.14, 0.1]),
        ..Pose::REST
    }
}

/// Close to an ear with a hand by the mouth, and a look round for whoever may hear.
pub fn whispering(step: u32) -> Pose {
    Pose {
        arms: Arms::Cup,
        bow: held(step, [0.16, 0.2, 0.18, 0.2, 0.06, 0.06]),
        nod: held(step, [0.02, 0.08, 0.02, 0.08, 0.0, 0.0]),
        look: held(step, [0.0, 0.0, 0.0, 0.0, 0.5, -0.4]),
        ..Pose::REST
    }
}

/// Asking for something: the hands together, the head low and a look up to see how it goes.
pub fn pleading(step: u32) -> Pose {
    Pose {
        arms: Arms::Pray,
        bow: held(step, [0.12, 0.16, 0.2, 0.2, 0.14, 0.12]),
        nod: held(step, [0.2, 0.24, 0.24, 0.1, -0.06, -0.06]),
        ..Pose::REST
    }
}

/// A few flowers held out, and the eyes down on them out of shyness.
pub fn courting(step: u32) -> Pose {
    Pose {
        arms: Arms::Posy,
        bow: held(step, [0.0, 0.06, 0.1, 0.1, 0.06, 0.0]),
        nod: held(step, [0.0, 0.0, 0.18, 0.18, 0.0, 0.0]),
        look: held(step, [0.0, 0.0, 0.22, 0.22, 0.0, 0.0]),
        ..Pose::REST
    }
}

/// On the knees, looking up, with a ring held out.
pub fn proposing(step: u32) -> Pose {
    Pose {
        kneel: true,
        arms: Arms::Offer,
        bow: held(step, [0.0, 0.03, 0.06, 0.06, 0.03, 0.0]),
        nod: held(step, [-0.22, -0.2, -0.16, -0.16, -0.2, -0.22]),
        ..Pose::REST
    }
}

/// Arms crossed, stiff, the face turned away; a glance back to see whether they are still there.
pub fn sulking(step: u32) -> Pose {
    Pose {
        arms: Arms::Hug,
        bow: -0.05,
        nod: held(step, [-0.06, -0.06, -0.06, -0.02, -0.02, -0.06]),
        look: held(step, [0.35, 0.35, 0.35, -0.3, -0.3, 0.35]),
        ..Pose::REST
    }
}

/// Up in the air with both arms thrown high, and down with bent back to jump again.
pub fn celebrating(step: u32) -> Pose {
    Pose {
        arms: Arms::BothUp,
        swing: held(step, [0.8, 0.2, 0.0, 0.0, 0.3, 0.8]),
        hop: held(step, [0.0, 1.2, 2.0, 1.6, 0.4, 0.0]),
        bow: held(step, [0.14, 0.0, -0.1, -0.1, 0.0, 0.14]),
        nod: held(step, [0.0, -0.12, -0.2, -0.2, -0.1, 0.0]),
        ..Pose::REST
    }
}

/// On the knees with the eyes shut: down over the joined hands, a while there, and up.
pub fn praying(step: u32) -> Pose {
    Pose {
        kneel: true,
        arms: Arms::Pray,
        bow: held(step, [0.04, 0.12, 0.26, 0.36, 0.36, 0.2]),
        nod: held(step, [0.1, 0.16, 0.24, 0.28, 0.28, 0.18]),
        shut: true,
        ..Pose::REST
    }
}

/// Sitting over a book: the head follows the lines from side to side, and a page is turned.
pub fn reading(step: u32) -> Pose {
    Pose {
        sit: true,
        arms: Arms::Read,
        swing: held(step, [0.0, 0.0, 0.0, 0.0, 0.5, 1.0]),
        bow: 0.08,
        nod: 0.24,
        look: held(step, [-0.14, -0.05, 0.05, 0.14, 0.05, -0.05]),
        ..Pose::REST
    }
}

/// Sick on the doorstep: sunk over the knees, a cough that shakes the back, and sunk again.
pub fn ailing(step: u32) -> Pose {
    Pose {
        sit: true,
        bow: held(step, [0.16, 0.18, 0.18, 0.34, 0.2, 0.34]),
        nod: held(step, [0.24, 0.26, 0.26, 0.12, 0.2, 0.12]),
        shut: held(step, [0.0, 0.0, 1.0, 1.0, 1.0, 1.0]) > 0.5,
        ..Pose::REST
    }
}

/// How an illness sits: sweating it out, doubled over, coughing, scratching, shivering, or with
/// no strength to hold the head. `None` is a wound: still, and minding the arm.
pub fn ill_with(step: u32, ill: Option<Ailment>) -> Pose {
    let sat = Pose {
        sit: true,
        ..Pose::REST
    };
    match ill {
        None => Pose {
            bow: held(step, [0.12, 0.14, 0.14, 0.12]),
            nod: held(step, [0.16, 0.24, 0.24, 0.16]),
            look: held(step, [0.0, -0.2, -0.2, 0.0]),
            ..sat
        },
        Some(Ailment::Fever) => Pose {
            arms: Arms::Brow,
            bow: held(step, [0.06, 0.09, 0.13, 0.13, 0.09, 0.06]),
            nod: -0.05,
            look: held(step, [-0.12, -0.04, 0.08, 0.08, 0.0, -0.12]),
            shut: held(step, [1.0, 1.0, 1.0, 0.0, 0.0, 1.0]) > 0.5,
            ..sat
        },
        Some(Ailment::Flux) => Pose {
            arms: Arms::Belly,
            bow: held(step, [0.2, 0.24, 0.38, 0.38, 0.32, 0.24]),
            nod: held(step, [-0.12, -0.1, 0.0, 0.0, -0.05, -0.1]),
            shut: held(step, [0.0, 0.0, 1.0, 1.0, 1.0, 0.0]) > 0.5,
            ..sat
        },
        Some(Ailment::Lung) => Pose {
            arms: Arms::Cough,
            nod: held(step, [0.0, 0.0, 0.02, -0.04, 0.0, -0.04]),
            ..ailing(step)
        },
        Some(Ailment::Pox) => Pose {
            arms: Arms::Scratch,
            swing: held(step, [0.0, 1.0, 0.0, 1.0, 0.0, 0.0]),
            bow: 0.12,
            nod: held(step, [0.04, 0.06, 0.04, 0.06, 0.0, 0.0]),
            look: held(step, [-0.16, -0.16, -0.16, -0.16, 0.14, 0.14]),
            ..sat
        },
        Some(Ailment::Marsh) => Pose {
            arms: Arms::Hug,
            turn: held(step, [0.07, -0.07, 0.07, -0.07, 0.05, -0.05]),
            bob: held(step, [0.0, 0.1, 0.0, 0.1, 0.0, 0.0]),
            bow: 0.12,
            nod: 0.02,
            ..sat
        },
        Some(Ailment::Plague) => Pose {
            bow: held(step, [0.1, 0.13, 0.16, 0.16, 0.13, 0.1]),
            nod: held(step, [0.08, 0.14, 0.2, 0.2, 0.14, 0.08]),
            look: 0.3,
            shut: held(step, [0.0, 1.0, 1.0, 1.0, 1.0, 0.0]) > 0.5,
            ..sat
        },
    }
}

/// The same in bed: nobody ill sleeps like the healthy.
pub fn in_bed(step: u32, ill: Option<Ailment>) -> Pose {
    let laid = Pose {
        lie: true,
        shut: true,
        ..Pose::REST
    };
    match ill {
        None => asleep(step),
        Some(Ailment::Fever) => Pose {
            look: held(step, [-0.35, -0.2, 0.1, 0.35, 0.2, -0.1]),
            ..laid
        },
        Some(Ailment::Flux) => Pose {
            arms: Arms::Belly,
            bow: held(step, [0.05, 0.08, 0.2, 0.2, 0.12, 0.05]),
            look: held(step, [0.1, 0.1, -0.15, -0.15, 0.0, 0.1]),
            shut: held(step, [0.0, 0.0, 1.0, 1.0, 1.0, 0.0]) > 0.5,
            ..laid
        },
        // The cough lifts them off the pillow.
        Some(Ailment::Lung) => Pose {
            arms: Arms::Cough,
            bow: held(step, [0.02, 0.02, 0.05, 0.3, 0.12, 0.3]),
            nod: held(step, [0.0, 0.0, 0.0, 0.14, 0.05, 0.14]),
            ..laid
        },
        Some(Ailment::Pox) => Pose {
            arms: Arms::Scratch,
            swing: held(step, [0.0, 1.0, 0.0, 1.0, 0.0, 0.0]),
            look: held(step, [0.2, 0.2, 0.2, 0.2, -0.1, -0.1]),
            shut: false,
            ..laid
        },
        Some(Ailment::Marsh) => Pose {
            arms: Arms::Hug,
            turn: held(step, [0.06, -0.06, 0.06, -0.06, 0.04, -0.04]),
            bow: 0.06,
            ..laid
        },
        Some(Ailment::Plague) => Pose {
            look: held(step, [0.3, 0.3, 0.34, 0.34, 0.3, 0.3]),
            shut: held(step, [0.0, 1.0, 1.0, 1.0, 1.0, 1.0]) > 0.5,
            ..laid
        },
    }
}

/// Resting on the ground, leaning back a little and looking at whoever goes by.
pub fn resting(step: u32) -> Pose {
    Pose {
        sit: true,
        bow: held(step, [-0.06, -0.05, -0.03, -0.03, -0.05, -0.06]),
        look: held(step, [0.0, 0.3, 0.3, 0.0, -0.3, -0.3]),
        shut: step.is_multiple_of(STEPS),
        ..Pose::REST
    }
}

/// Buying: the coin held out, and the head bent to look at what is on the counter.
pub fn buying(step: u32) -> Pose {
    Pose {
        arms: Arms::Offer,
        bow: held(step, [0.02, 0.12, 0.12, 0.05]),
        nod: held(step, [0.0, 0.2, 0.2, 0.08]),
        ..Pose::REST
    }
}

/// Asleep: the chest rises and falls, the eyes are shut.
pub fn asleep(step: u32) -> Pose {
    Pose {
        lie: true,
        shut: true,
        look: held(step, [0.0, 0.05, 0.1, 0.1, 0.05, 0.0]),
        ..Pose::REST
    }
}

/// The working swing of a tool with the back behind it: straight and drawn back as it goes up,
/// bent over it as it lands. `swing` is `Pose::swing`.
pub fn work(swing: f32) -> Pose {
    Pose {
        swing,
        bob: if swing < 0.0 { -0.3 } else { 0.2 },
        bow: if swing < 0.0 {
            -0.34 * swing
        } else {
            -0.1 * swing
        },
        nod: if swing < 0.0 { 0.12 } else { 0.0 },
        turn: 0.14 * swing,
        ..Pose::REST
    }
}

/// A walk under a sack: bent forward, looking up from under it.
pub fn laden(walk: Pose) -> Pose {
    Pose {
        load: true,
        bow: 0.24,
        nod: -0.18,
        ..walk
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_gesture_is_a_statue_and_none_jumps_at_the_end_of_its_loop() {
        type Gesture = fn(u32) -> Pose;
        let all: [(&str, Gesture); 16] = [
            ("eating", eating),
            ("grieving", grieving),
            ("arguing", arguing),
            ("consoling", consoling),
            ("whispering", whispering),
            ("pleading", pleading),
            ("courting", courting),
            ("proposing", proposing),
            ("sulking", sulking),
            ("celebrating", celebrating),
            ("praying", praying),
            ("reading", reading),
            ("ailing", ailing),
            ("resting", resting),
            ("buying", buying),
            ("asleep", asleep),
        ];
        for (name, gesture) in all {
            assert_eq!(gesture(0), gesture(STEPS), "{name} does not close");
            // Held drawings: more than one, and each kept long enough to be read.
            let changes = (0..STEPS)
                .filter(|&step| gesture(step) != gesture(step + 1))
                .count();
            assert!((2..=8).contains(&changes), "{name} changes {changes} times");
        }
        // Each illness has its own way of sitting and of lying, and none of them is a statue.
        for of in [ill_with, in_bed] {
            let ways: Vec<Vec<Pose>> = std::iter::once(None)
                .chain(Ailment::ALL.map(Some))
                .map(|ill| (0..STEPS).map(|step| of(step, ill)).collect())
                .collect();
            for (n, way) in ways.iter().enumerate() {
                let changes = (0..way.len())
                    .filter(|&step| way[step] != way[(step + 1) % way.len()])
                    .count();
                assert!((2..=8).contains(&changes), "{n} changes {changes} times");
                assert!(ways[..n].iter().all(|other| other != way), "{n}");
            }
        }
    }
}
