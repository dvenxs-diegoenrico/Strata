//! The sounds of the island, made by arithmetic: no recordings to carry, download or license. The
//! beds are loops a few seconds long whose end runs into their beginning; the calls are short and
//! play once. Pure: the same samples every time, with a noise of its own that has nothing to do
//! with the simulation's.
use std::f32::consts::TAU;

/// Samples a second.
pub const RATE: u32 = 24_000;

/// What sounds all the time, louder or softer (`mix`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bed {
    Sea,
    Wind,
    Birds,
    Crickets,
    Crowd,
    /// The smith at the anvil, while the smithy is open.
    Hammer,
    /// Over the shore by day.
    Gulls,
    /// At first light, in a town that keeps hens.
    Rooster,
}

impl Bed {
    pub const ALL: [Bed; 8] = [
        Bed::Sea,
        Bed::Wind,
        Bed::Birds,
        Bed::Crickets,
        Bed::Crowd,
        Bed::Hammer,
        Bed::Gulls,
        Bed::Rooster,
    ];

    pub fn samples(self) -> Vec<f32> {
        match self {
            Bed::Sea => sea(),
            Bed::Wind => wind(),
            Bed::Birds => birds(),
            Bed::Crickets => crickets(),
            Bed::Crowd => crowd(),
            Bed::Hammer => hammer(),
            Bed::Gulls => gulls(),
            Bed::Rooster => rooster(),
        }
    }
}

/// What sounds once, when something happens to the followed life or its town.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    /// A death: one low bell.
    Bell,
    /// A disaster that is certain, or an outbreak: two drum beats.
    Drum,
    /// A birth or a wedding: four notes going up.
    Chime,
    /// A step up in the trade: two notes.
    Rise,
    /// The town's bell at six, noon and six.
    Toll,
    /// The works whistle at the change of shift.
    Whistle,
    /// The pips of a public clock.
    Pips,
}

impl Cue {
    pub const ALL: [Cue; 7] = [
        Cue::Bell,
        Cue::Drum,
        Cue::Chime,
        Cue::Rise,
        Cue::Toll,
        Cue::Whistle,
        Cue::Pips,
    ];

    pub fn samples(self) -> Vec<f32> {
        match self {
            Cue::Bell => bell(),
            Cue::Drum => drum(),
            Cue::Chime => notes(&[523.25, 659.25, 783.99, 1046.5], 0.13, 0.9),
            Cue::Rise => notes(&[392.0, 523.25], 0.16, 0.7),
            Cue::Toll => notes(&[587.33, 587.33, 587.33], 0.5, 1.1),
            Cue::Whistle => blast(),
            Cue::Pips => notes(&[987.77, 987.77, 987.77, 1318.5], 0.28, 0.22),
        }
    }
}

/// White noise, by xorshift.
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }

    /// Between 0 and 1.
    fn part(&mut self) -> f32 {
        (self.next() + 1.0) / 2.0
    }
}

/// A filter that lets through what sounds near `pitch`; `tight` narrows it.
#[derive(Default)]
struct Band {
    low: f32,
    band: f32,
}

impl Band {
    fn pass(&mut self, input: f32, pitch: f32, tight: f32) -> f32 {
        let step = TAU * pitch / RATE as f32;
        self.low += step * self.band;
        let high = input - self.low - self.band / tight;
        self.band += step * high;
        self.band / tight
    }
}

fn seconds(n: f32) -> usize {
    (n * RATE as f32) as usize
}

fn time(sample: usize) -> f32 {
    sample as f32 / RATE as f32
}

/// The loudest sample at `peak`.
fn level(mut out: Vec<f32>, peak: f32) -> Vec<f32> {
    let top = out.iter().fold(0.0_f32, |top, x| top.max(x.abs()));
    if top > 0.0 {
        for x in &mut out {
            *x *= peak / top;
        }
    }
    out
}

/// A loop of `long` seconds: what comes after its end is blended into its beginning.
fn looped(long: f32, mut next: impl FnMut(f32) -> f32) -> Vec<f32> {
    let (n, blend) = (seconds(long), seconds(0.5));
    let mut out: Vec<f32> = (0..n + blend).map(|i| next(time(i))).collect();
    for i in 0..blend {
        let part = i as f32 / blend as f32;
        // Noises that do not know each other add up by their squares.
        out[i] = out[i] * part.sqrt() + out[n + i] * (1.0 - part).sqrt();
    }
    out.truncate(n);
    level(out, 0.8)
}

/// Waves that go round a whole number of times in a loop of `long` seconds, so they meet.
fn sway(t: f32, long: f32, turns: [f32; 3]) -> f32 {
    let wave = |turns: f32, from: f32| (TAU * turns * t / long + from).sin();
    (wave(turns[0], 0.0) + 0.7 * wave(turns[1], 1.3) + 0.5 * wave(turns[2], 4.0)) / 2.2
}

/// Surf: a deep roll that swells and draws back, and the hiss of the foam on top of each swell.
fn sea() -> Vec<f32> {
    let long = 12.0;
    let mut noise = Noise(0x51EA_0001);
    let (mut deep, mut rumble, mut last) = (0.0, 0.0, 0.0);
    looped(long, |t| {
        let white = noise.next();
        deep += (white - deep) * 0.09;
        // What is too low for a small speaker is taken out: it would only eat the loudness.
        rumble += (deep - rumble) * 0.025;
        let hiss = white - last;
        last = white;
        let swell = (0.5 + 0.5 * sway(t, long, [2.0, 3.0, 5.0])).clamp(0.0, 1.0);
        let foam = (0.5 + 0.5 * sway(t - 0.6, long, [2.0, 3.0, 5.0])).clamp(0.0, 1.0);
        (deep - rumble) * (0.35 + 0.65 * swell) + hiss * 0.10 * foam * foam
    })
}

/// Wind: a breath of noise whose pitch wanders.
fn wind() -> Vec<f32> {
    let long = 14.0;
    let mut noise = Noise(0x0A1E_0002);
    let mut band = Band::default();
    looped(long, |t| {
        let gust = sway(t, long, [1.0, 2.0, 4.0]);
        band.pass(noise.next(), 420.0 + 170.0 * gust, 3.0) * (0.6 + 0.4 * gust)
    })
}

/// A smith at work: runs of ringing blows with a breath between them.
fn hammer() -> Vec<f32> {
    let long = 8.0;
    let mut noise = Noise(0x0A57_0006);
    let mut out = vec![0.0; seconds(long)];
    let mut at = 0.4;
    while at < long - 2.2 {
        let blows = 3 + (noise.part() * 3.0) as u32;
        for _ in 0..blows {
            let (from, loud) = (seconds(at), 0.6 + 0.4 * noise.part());
            for i in 0..seconds(0.35) {
                let t = time(i);
                let ring = (TAU * 1_180.0 * t).sin() + 0.6 * (TAU * 2_740.0 * t).sin();
                let knock = if t < 0.006 { noise.next() } else { 0.0 };
                out[from + i] += (ring * (-13.0 * t).exp() + knock) * (t / 0.001).min(1.0) * loud;
            }
            at += 0.42;
        }
        at += 0.8 + noise.part();
    }
    level(out, 0.6)
}

/// A voice that slides from one pitch to another, rough with its harmonics.
fn cry(out: &mut [f32], at: f32, long: f32, from: f32, to: f32, loud: f32) {
    let (start, n) = (seconds(at), seconds(long));
    let mut turn = 0.0;
    for i in 0..n {
        let part = i as f32 / n as f32;
        turn += (from + (to - from) * part) / RATE as f32;
        let tone =
            (turn * TAU).sin() + 0.45 * (turn * 2.0 * TAU).sin() + 0.2 * (turn * 3.0 * TAU).sin();
        let shape = (part * TAU / 2.0).sin();
        out[start + i] += tone * shape * loud;
    }
}

/// Gulls: falling cries, one bird answering another.
fn gulls() -> Vec<f32> {
    let long = 13.0;
    let mut noise = Noise(0x6011_0007);
    let mut out = vec![0.0; seconds(long)];
    let mut at = 0.6;
    while at < long - 2.5 {
        let pitch = 1_500.0 + 500.0 * noise.part();
        let loud = 0.4 + 0.6 * noise.part();
        for _ in 0..1 + (noise.part() * 3.0) as u32 {
            cry(&mut out, at, 0.34, pitch * 1.25, pitch * 0.8, loud);
            at += 0.42;
        }
        at += 0.9 + 2.0 * noise.part();
    }
    level(out, 0.6)
}

/// A rooster: the four syllables of a crow, the last one long and falling.
fn rooster() -> Vec<f32> {
    let long = 9.0;
    let mut out = vec![0.0; seconds(long)];
    for (at, loud) in [(0.3, 1.0), (4.8, 0.55)] {
        cry(&mut out, at, 0.16, 620.0, 780.0, loud);
        cry(&mut out, at + 0.22, 0.14, 760.0, 840.0, loud);
        cry(&mut out, at + 0.42, 0.30, 900.0, 1_050.0, loud);
        cry(&mut out, at + 0.78, 0.90, 1_080.0, 640.0, loud);
    }
    level(out, 0.6)
}

/// Birds: phrases of quick whistles by three birds that take turns, with silence between them.
fn birds() -> Vec<f32> {
    let long = 16.0;
    let mut noise = Noise(0xB1BD_0003);
    let mut out = vec![0.0; seconds(long)];
    let mut at = 0.3;
    while at < long - 2.0 {
        // A bird: how high it sings, how far each whistle slides, how long and how many.
        let (pitch, slide, each, times) = match (noise.part() * 3.0) as u32 {
            0 => (3_100.0, 900.0, 0.09, 4),
            1 => (4_200.0, -1_300.0, 0.06, 6),
            _ => (2_300.0, 500.0, 0.16, 2),
        };
        let pitch = pitch * (0.92 + 0.16 * noise.part());
        let loud = 0.35 + 0.65 * noise.part();
        for _ in 0..times {
            let (from, n) = (seconds(at), seconds(each));
            let mut turn = 0.0;
            for i in 0..n {
                let part = i as f32 / n as f32;
                turn += (pitch + slide * part) / RATE as f32;
                let shape = (part * TAU / 2.0).sin();
                out[from + i] += (turn * TAU).sin() * shape * shape * loud;
            }
            at += each * 1.45;
        }
        at += 0.35 + 1.3 * noise.part();
    }
    level(out, 0.6)
}

/// Crickets: two of them, each a high note cut into three beats, not quite together.
fn crickets() -> Vec<f32> {
    let long = 6.0;
    // Whole beats in the loop, so that the end meets the beginning.
    let one = |t: f32, pitch: f32, each: f32, from: f32| {
        let beat = (t + from).rem_euclid(each) / 0.034;
        let part = beat.fract();
        if beat >= 3.0 {
            return 0.0;
        }
        (TAU * pitch * t).sin() * (part * TAU / 2.0).sin().powi(2)
    };
    let out = (0..seconds(long))
        .map(time)
        .map(|t| one(t, 4_300.0, 0.5, 0.0) + 0.55 * one(t, 4_750.0, 0.6, 0.21))
        .collect();
    level(out, 0.5)
}

/// A town: nine voices too far to be understood, each at its own height and pace.
fn crowd() -> Vec<f32> {
    let long = 10.0;
    let mut noise = Noise(0xC10D_0004);
    let mut voices: Vec<(Band, Band, f32, f32)> = (0..9)
        .map(|i| {
            let height = 330.0 + 45.0 * i as f32;
            let turns = 17.0 + 3.0 * i as f32;
            (Band::default(), Band::default(), height, turns)
        })
        .collect();
    looped(long, |t| {
        let mut sum = 0.0;
        for (i, (throat, mouth, height, turns)) in voices.iter_mut().enumerate() {
            let breath = noise.next();
            // Syllables, and longer pauses while another one talks.
            let word = (TAU * *turns * t / long + i as f32).sin().max(0.0);
            let turn = (TAU * (1.0 + (i % 3) as f32) * t / long + i as f32 * 2.1).sin();
            let voice =
                throat.pass(breath, *height, 7.0) + 0.4 * mouth.pass(breath, *height * 2.9, 6.0);
            sum += voice * word * (0.45 + 0.55 * turn).max(0.0);
        }
        sum
    })
}

fn bell() -> Vec<f32> {
    // The partials of a cast bell over its strike note.
    const PARTIALS: [(f32, f32, f32); 6] = [
        (0.5, 0.9, 1.0),
        (1.0, 1.0, 1.4),
        (1.19, 0.6, 1.9),
        (1.5, 0.4, 2.3),
        (2.0, 0.6, 2.8),
        (2.74, 0.25, 4.5),
    ];
    let out = (0..seconds(3.6))
        .map(time)
        .map(|t| {
            let ring: f32 = PARTIALS
                .iter()
                .map(|&(ratio, loud, fade)| {
                    (TAU * 208.0 * ratio * t).sin() * loud * (-fade * t).exp()
                })
                .sum();
            ring * (t / 0.004).min(1.0) * ((3.6 - t) / 0.4).min(1.0)
        })
        .collect();
    level(out, 0.8)
}

fn drum() -> Vec<f32> {
    let beat = |t: f32| {
        if t < 0.0 {
            return 0.0;
        }
        // The skin loosens after the blow, so the note falls.
        let turn = 88.0 * t + 1.9 * (1.0 - (-22.0 * t).exp());
        ((TAU * turn).sin() + 0.3 * (TAU * turn * 2.0).sin())
            * (-6.0 * t).exp()
            * (t / 0.003).min(1.0)
    };
    let out = (0..seconds(1.5))
        .map(time)
        .map(|t| (beat(t) + 0.8 * beat(t - 0.42)) * ((1.5 - t) / 0.2).min(1.0))
        .collect();
    level(out, 0.8)
}

/// A steam whistle: two high pipes not quite in tune, coming up and dying away.
fn blast() -> Vec<f32> {
    let long = 1.4;
    let mut noise = Noise(0x57EA_0009);
    let out = (0..seconds(long))
        .map(time)
        .map(|t| {
            let pipes = (TAU * 622.0 * t).sin() + (TAU * 740.0 * t).sin();
            let shape = (t / 0.12).min(1.0) * ((long - t) / 0.3).min(1.0);
            (pipes + 0.3 * noise.next()) * shape
        })
        .collect();
    level(out, 0.5)
}

/// Struck notes one after another, `apart` seconds, ringing for `ring`.
fn notes(pitches: &[f32], apart: f32, ring: f32) -> Vec<f32> {
    let long = apart * (pitches.len() - 1) as f32 + ring;
    let out = (0..seconds(long))
        .map(time)
        .map(|t| {
            let sum: f32 = pitches
                .iter()
                .enumerate()
                .map(|(i, pitch)| {
                    let t = t - apart * i as f32;
                    if t < 0.0 {
                        return 0.0;
                    }
                    let tone = (TAU * pitch * t).sin() + 0.22 * (TAU * pitch * 3.0 * t).sin();
                    tone * (-5.0 * t / ring).exp() * (t / 0.005).min(1.0)
                })
                .sum();
            sum * ((long - t) / 0.08).min(1.0)
        })
        .collect();
    level(out, 0.6)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn power(samples: &[f32]) -> f32 {
        (samples.iter().map(|x| x * x).sum::<f32>() / samples.len() as f32).sqrt()
    }

    /// How many times a second it crosses zero, by two: its pitch when it has one.
    fn pitch(samples: &[f32]) -> f32 {
        let turns = samples.windows(2).filter(|pair| pair[0] * pair[1] < 0.0);
        turns.count() as f32 / 2.0 / (samples.len() as f32 / RATE as f32)
    }

    #[test]
    fn every_sound_can_be_heard_and_none_breaks() {
        let beds = Bed::ALL.map(|bed| (format!("{bed:?}"), bed.samples()));
        let cues = Cue::ALL.map(|cue| (format!("{cue:?}"), cue.samples()));
        for (name, samples) in beds.into_iter().chain(cues) {
            assert!(
                samples.iter().all(|x| x.abs() <= 0.81),
                "{name} is too loud"
            );
            assert!(power(&samples) > 0.02, "{name}: {}", power(&samples));
            let mean = samples.iter().sum::<f32>() / samples.len() as f32;
            assert!(mean.abs() < 0.02, "{name} leans to one side: {mean}");
        }
    }

    #[test]
    fn a_bed_starts_where_it_ends_so_no_click_is_heard() {
        for bed in Bed::ALL {
            let samples = bed.samples();
            let step = |a: f32, b: f32| (a - b).abs();
            let usual = samples
                .windows(2)
                .map(|pair| step(pair[0], pair[1]))
                .fold(0.0_f32, f32::max);
            let seam = step(samples[samples.len() - 1], samples[0]);
            assert!(seam <= usual, "{bed:?}: {seam} against {usual}");
        }
    }

    #[test]
    fn each_sound_has_its_place_from_the_deep_to_the_high() {
        assert!(pitch(&Cue::Drum.samples()) < 200.0);
        assert!(pitch(&Bed::Wind.samples()) < 1_500.0);
        let crickets = Bed::Crickets.samples();
        let singing: Vec<f32> = crickets.into_iter().filter(|x| x.abs() > 1e-4).collect();
        assert!(pitch(&singing) > 3_000.0);
        assert!(pitch(&Bed::Sea.samples()) < pitch(&singing));
    }

    #[test]
    fn a_call_ends_in_silence() {
        for cue in Cue::ALL {
            let samples = cue.samples();
            let tail = &samples[samples.len() - 40..];
            assert!(tail.iter().all(|x| x.abs() < 0.02), "{cue:?}");
        }
    }
}
