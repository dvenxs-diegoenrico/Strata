//! The two-lane, non-cryptographic hash used by Strata replays and snapshots.

const C1: u32 = 0xcc9e2d51;
const C2: u32 = 0x1b873593;

#[derive(Clone, Debug)]
pub struct Hasher {
    h1: u32,
    h2: u32,
    words: u32,
}

impl Default for Hasher {
    fn default() -> Self {
        Self {
            h1: 0x9747b28c,
            h2: 0x2545f491,
            words: 0,
        }
    }
}

impl Hasher {
    pub fn u32(&mut self, word: u32) -> &mut Self {
        let first = word.wrapping_mul(C1).rotate_left(15).wrapping_mul(C2);
        self.h1 = (self.h1 ^ first)
            .rotate_left(13)
            .wrapping_mul(5)
            .wrapping_add(0xe6546b64);

        let second = word.wrapping_mul(C2).rotate_left(16).wrapping_mul(C1);
        self.h2 = (self.h2 ^ second)
            .rotate_left(17)
            .wrapping_mul(5)
            .wrapping_add(0x52dce729);

        self.words = self.words.wrapping_add(1);
        self
    }

    /// Hashes finite floats and represents both signed zeros identically.
    pub fn f64(&mut self, value: f64) -> Result<&mut Self, &'static str> {
        if !value.is_finite() {
            return Err("Hasher::f64 requires a finite value");
        }
        let bits = if value == 0.0 { 0 } else { value.to_bits() };
        Ok(self.u32(bits as u32).u32((bits >> 32) as u32))
    }

    pub fn str(&mut self, value: &str) -> &mut Self {
        let units = value.encode_utf16();
        self.u32(units.clone().count() as u32);
        for unit in units {
            self.u32(u32::from(unit));
        }
        self
    }

    pub fn bytes(&mut self, value: &[u8]) -> &mut Self {
        self.u32(value.len() as u32);
        for chunk in value.chunks(4) {
            let mut word = [0; 4];
            word[..chunk.len()].copy_from_slice(chunk);
            self.u32(u32::from_le_bytes(word));
        }
        self
    }

    pub fn digest_parts(&self) -> [u32; 2] {
        let a = self.h1 ^ self.words;
        let b = self.h2 ^ self.words;
        let a = a.wrapping_add(b);
        let b = b.wrapping_add(a);
        let a = mix(a);
        let b = mix(b);
        let a = a.wrapping_add(b);
        let b = b.wrapping_add(a);
        [a, b]
    }

    pub fn digest(&self) -> String {
        let [a, b] = self.digest_parts();
        format!("{a:08x}{b:08x}")
    }

    pub fn state(&self) -> [u32; 3] {
        [self.h1, self.h2, self.words]
    }

    pub fn restore(&mut self, [h1, h2, words]: [u32; 3]) {
        *self = Self { h1, h2, words };
    }
}

fn mix(mut value: u32) -> u32 {
    value ^= value >> 16;
    value = value.wrapping_mul(0x85ebca6b);
    value ^= value >> 13;
    value = value.wrapping_mul(0xc2b2ae35);
    value ^ (value >> 16)
}
