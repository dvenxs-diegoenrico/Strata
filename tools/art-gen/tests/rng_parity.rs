//! Python parity vectors (generated with CPython 3.13: `canvas.seeded_rng("effect_x", "y")` etc.).
use strata_art::rng::{seeded_rng, PyRandom};

#[test]
fn seeded_stream_matches_cpython() {
    let mut r = seeded_rng(&["effect_x", "y"]);
    let f: Vec<f64> = (0..3).map(|_| r.random()).collect();
    assert_eq!(
        f,
        [0.9758098688638771, 0.5257627085408955, 0.945719691648858]
    );
    assert_eq!(r.randrange(0, 24), 12);
    assert_eq!(r.randint(-1, 1), 1);
    assert_eq!(r.choice(&[10, 20, 30, 40, 50]), 50);
    assert_eq!(r.uniform(-0.25, 0.25), -0.2125469033212382);
    let mut l: Vec<i32> = (0..10).collect();
    r.shuffle(&mut l);
    assert_eq!(l, [8, 5, 3, 0, 2, 1, 6, 9, 7, 4]);
}

#[test]
fn integer_seeds_match_cpython() {
    let mut r = PyRandom::from_int(0);
    assert_eq!(r.random(), 0.8444218515250481);
    assert_eq!(r.randrange(5, 100), 58);
    // seeds wider than 32 bits use two key limbs
    assert_eq!(
        PyRandom::from_int((1u64 << 40) + 12345).random(),
        0.31036222241287226
    );
}
