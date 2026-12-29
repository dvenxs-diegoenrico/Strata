//! Named, repeatable random streams compatible with the TypeScript engine.

use crate::hash::Hasher;
use std::collections::BTreeMap;

const TWO32: u64 = 1 << 32;
const MAX_SEED: u64 = (1 << 53) - 1;

pub type RngState = [u32; 4];

#[derive(Clone, Debug)]
pub struct Rng {
    state: RngState,
}

impl Rng {
    pub fn from_state(state: RngState) -> Result<Self, &'static str> {
        if state == [0; 4] {
            return Err("xoshiro128: all-zero state is invalid");
        }
        Ok(Self { state })
    }

    pub fn state(&self) -> RngState {
        self.state
    }

    /// xoshiro128** 1.1, with all arithmetic modulo 2^32.
    pub fn next_u32(&mut self) -> u32 {
        let [mut s0, mut s1, mut s2, mut s3] = self.state;
        let result = s1.wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = s1 << 9;
        s2 ^= s0;
        s3 ^= s1;
        s1 ^= s2;
        s0 ^= s3;
        s2 ^= t;
        s3 = s3.rotate_left(11);
        self.state = [s0, s1, s2, s3];
        result
    }

    pub fn next_float(&mut self) -> f64 {
        f64::from(self.next_u32()) / TWO32 as f64
    }

    pub fn next_int(&mut self, bound: u64) -> Result<u32, &'static str> {
        if !(1..=TWO32).contains(&bound) {
            return Err("next_int requires a bound in [1, 2^32]");
        }
        let limit = TWO32 - TWO32 % bound;
        loop {
            let value = u64::from(self.next_u32());
            if value < limit {
                return Ok((value % bound) as u32);
            }
        }
    }

    pub fn next_range(&mut self, lo: i64, hi: i64) -> Result<i64, &'static str> {
        let span = hi
            .checked_sub(lo)
            .and_then(|delta| delta.checked_add(1))
            .and_then(|span| u64::try_from(span).ok())
            .ok_or("next_range: invalid bounds")?;
        Ok(lo + i64::from(self.next_int(span)?))
    }

    pub fn chance(&mut self, probability: f64) -> Result<bool, &'static str> {
        if !(0.0..=1.0).contains(&probability) {
            return Err("chance requires a probability in [0, 1]");
        }
        match probability {
            0.0 => Ok(false),
            1.0 => Ok(true),
            _ => Ok(self.next_float() < probability),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamSnapshot {
    pub name: String,
    pub state: RngState,
}

#[derive(Clone, Debug)]
pub struct RngStreams {
    seed: u64,
    streams: BTreeMap<String, Rng>,
}

impl RngStreams {
    pub fn new(seed: u64) -> Result<Self, &'static str> {
        if seed > MAX_SEED {
            return Err("seed exceeds the TypeScript safe integer limit");
        }
        Ok(Self {
            seed,
            streams: BTreeMap::new(),
        })
    }

    pub fn stream(&mut self, name: &str) -> Result<&mut Rng, &'static str> {
        // The name is copied and checked only when the stream is born: it is asked for by name
        // several times per person and day.
        if !self.streams.contains_key(name) {
            validate_name(name)?;
            let born = derive(self.seed, name);
            self.streams.insert(name.to_owned(), born);
        }
        self.streams.get_mut(name).ok_or("a missing stream")
    }

    pub fn export_states(&self) -> Vec<StreamSnapshot> {
        self.streams
            .iter()
            .map(|(name, rng)| StreamSnapshot {
                name: name.clone(),
                state: rng.state(),
            })
            .collect()
    }

    /// Replaces the current streams only after the full snapshot is validated.
    pub fn import_states(&mut self, states: &[StreamSnapshot]) -> Result<(), &'static str> {
        let mut streams = BTreeMap::new();
        for snapshot in states {
            validate_name(&snapshot.name)?;
            streams.insert(snapshot.name.clone(), Rng::from_state(snapshot.state)?);
        }
        self.streams = streams;
        Ok(())
    }
}

fn validate_name(name: &str) -> Result<(), &'static str> {
    let mut bytes = name.bytes();
    if name.len() > 64
        || !bytes.next().is_some_and(|byte| byte.is_ascii_lowercase())
        || !bytes.all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'.')
        })
    {
        return Err("invalid RNG stream name (use [a-z][a-z0-9_.]{0,63})");
    }
    Ok(())
}

fn derive(seed: u64, name: &str) -> Rng {
    let [a, b] = Hasher::default()
        .u32(0x53545241)
        .u32(seed as u32)
        .u32((seed >> 32) as u32)
        .str(name)
        .digest_parts();
    let mut seed = a ^ b.wrapping_mul(0x9e3779b1);
    let mut state = std::array::from_fn(|_| split_mix(&mut seed));
    if state == [0; 4] {
        state[3] = 1;
    }
    Rng { state }
}

fn split_mix(state: &mut u32) -> u32 {
    *state = state.wrapping_add(0x9e3779b9);
    let value = (*state ^ (*state >> 16)).wrapping_mul(0x21f0aaad);
    let value = (value ^ (value >> 15)).wrapping_mul(0x735a2d97);
    value ^ (value >> 15)
}
