//! Time of day for the 3D relief. The campaign advances in whole days, so the
//! sim has no hour of the day: this cycle is presentation only and runs on the
//! host clock (`scene_time`). It never touches the simulation.
//! Only `+ - * /` are used so the blend is identical on desktop and wasm.

/// Real seconds for one full day-night cycle at normal speed.
pub const DAY_SECONDS: f32 = 96.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Dawn,
    Noon,
    Sunset,
    Night,
}

impl Phase {
    pub const ALL: [Phase; 4] = [Phase::Dawn, Phase::Noon, Phase::Sunset, Phase::Night];

    pub fn name(self) -> &'static str {
        ["Amanecer", "Mediodía", "Ocaso", "Noche"][self as usize]
    }

    /// Row of `palette_lut_3d.png` for this phase (manifest: noon 0, dawn 1,
    /// sunset 2, night 3).
    pub fn lut_row(self) -> u32 {
        [1, 0, 2, 3][self as usize]
    }

    /// Multiplier applied to every colour of the scene.
    fn tone(self) -> [f32; 3] {
        match self {
            Phase::Dawn => [1.04, 0.91, 0.78],
            Phase::Noon => [1.0, 1.0, 1.0],
            Phase::Sunset => [1.01, 0.78, 0.67],
            Phase::Night => [0.50, 0.66, 0.83],
        }
    }

    /// Strength of lantern light.
    fn glow(self) -> f32 {
        [0.5, 0.0, 0.6, 1.0][self as usize]
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Light {
    pub phase: Phase,
    pub tone: [f32; 3],
    /// 0 in daylight, 1 deep in the night: lantern and window strength.
    pub glow: f32,
}

impl Light {
    pub fn fixed(phase: Phase) -> Self {
        Self {
            phase,
            tone: phase.tone(),
            glow: phase.glow(),
        }
    }
}

/// Anchors over one day: `(clock, phase)` with clock 0 = midnight.
const ANCHORS: [(f32, Phase); 8] = [
    (0.0, Phase::Night),
    (0.20, Phase::Night),
    (0.26, Phase::Dawn),
    (0.33, Phase::Noon),
    (0.67, Phase::Noon),
    (0.74, Phase::Sunset),
    (0.82, Phase::Night),
    (1.0, Phase::Night),
];

/// Clock of the day (0..1, 0 = midnight) for a host time; the cycle starts at noon.
pub fn clock(seconds: f32) -> f32 {
    let t = 0.5 + seconds / DAY_SECONDS;
    t - t.floor()
}

/// Smoothly blended light for a clock value in 0..1 (values outside wrap).
pub fn at(clock: f32) -> Light {
    let t = clock - clock.floor();
    let mut index = 0;
    while index + 2 < ANCHORS.len() && t >= ANCHORS[index + 1].0 {
        index += 1;
    }
    let (t0, a) = ANCHORS[index];
    let (t1, b) = ANCHORS[index + 1];
    let w = ((t - t0) / (t1 - t0)).clamp(0.0, 1.0);
    let mix = |x: f32, y: f32| x + (y - x) * w;
    let (ta, tb) = (a.tone(), b.tone());
    Light {
        // The palette ramp changes at the middle of each transition.
        phase: if w < 0.5 { a } else { b },
        tone: [mix(ta[0], tb[0]), mix(ta[1], tb[1]), mix(ta[2], tb[2])],
        glow: mix(a.glow(), b.glow()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cycle_starts_at_noon_and_wraps() {
        assert_eq!(at(clock(0.0)).phase, Phase::Noon);
        assert_eq!(at(clock(DAY_SECONDS)).phase, Phase::Noon);
        assert_eq!(at(-0.25), at(0.75));
        assert_eq!(at(1.25), at(0.25));
    }

    #[test]
    fn every_phase_appears_in_order_over_one_day() {
        let mut seen = Vec::new();
        for step in 0..1_000 {
            let phase = at(step as f32 / 1_000.0).phase;
            if seen.last() != Some(&phase) {
                seen.push(phase);
            }
        }
        assert_eq!(
            seen,
            [
                Phase::Night,
                Phase::Dawn,
                Phase::Noon,
                Phase::Sunset,
                Phase::Night
            ]
        );
    }

    #[test]
    fn light_never_jumps_between_neighbouring_instants() {
        let mut last = at(0.0);
        for step in 1..=10_000 {
            let light = at(step as f32 / 10_000.0);
            for c in 0..3 {
                assert!((light.tone[c] - last.tone[c]).abs() < 0.01);
            }
            assert!((light.glow - last.glow).abs() < 0.01);
            last = light;
        }
        // The loop closes: end of the day equals its start.
        assert_eq!(at(1.0), at(0.0));
    }

    #[test]
    fn lanterns_burn_at_night_and_not_at_noon() {
        assert_eq!(at(0.5).glow, 0.0);
        assert_eq!(at(0.5).tone, [1.0, 1.0, 1.0]);
        assert_eq!(at(0.05).glow, 1.0);
        assert!(at(0.05).tone[0] < at(0.5).tone[0]);
        assert_eq!(Light::fixed(Phase::Night).glow, 1.0);
    }

    #[test]
    fn lut_rows_match_the_manifest() {
        let rows: Vec<u32> = Phase::ALL.iter().map(|p| p.lut_row()).collect();
        assert_eq!(rows, [1, 0, 2, 3]);
    }
}
