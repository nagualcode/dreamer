//! What a drum is made of: the numbers, and nothing recorded.

use super::bands::BANDS;

/// One way the struck body vibrates, in eight bytes.
#[derive(Clone, Copy, Debug)]
pub struct Mode {
    /// Twentieths of a hertz up to 1 kHz, then whole hertz.
    pitch: u16,
    /// Five-hundredths of a millisecond up to 60 ms, then fifths.
    fall: u16,
    /// Hundredths of a decibel under +40 dB.
    level: u16,
    /// 4096ths of a turn.
    phase: u16,
}

/// A mode from its frequency at rest (Hz), the time it takes to fall by
/// 8.7 dB (ms), its level at the strike (dB) and its phase (turns / 4096).
pub const fn m(hz: f32, ms: f32, db: f32, phase: u16) -> Mode {
    Mode {
        pitch: if hz < 1000.0 { (hz * 20.0 + 0.5) as u16 } else { 20_000 + (hz - 999.5) as u16 },
        fall: if ms < 60.0 { (ms * 500.0 + 0.5) as u16 } else { 30_000 + ((ms - 60.0) * 5.0 + 0.5) as u16 },
        level: ((40.0 - db) * 100.0 + 0.5) as u16,
        phase,
    }
}

impl Mode {
    pub fn hz(&self) -> f32 {
        let p = f32::from(self.pitch);
        if self.pitch < 20_000 { p * 0.05 } else { p - 19_000.0 }
    }
    /// Seconds to fall by 8.7 dB.
    pub fn fall(&self) -> f32 {
        let f = f32::from(self.fall);
        1e-3 * if self.fall < 30_000 { f * 0.002 } else { 60.0 + (f - 30_000.0) * 0.2 }
    }
    pub fn db(&self) -> f32 {
        40.0 - 0.01 * f32::from(self.level)
    }
    /// Radians.
    pub fn phase(&self) -> f32 {
        f32::from(self.phase) * (std::f32::consts::TAU / 4096.0)
    }
}

/// No such moment: the drum is never damped, or never cut.
pub const NEVER: f32 = f32::INFINITY;

/// A drum: a body that rings, and the air, wires or beads that rustle with it.
#[derive(Debug)]
pub struct Body {
    /// Longest-ringing first, so whole groups can be dropped as they die.
    pub modes: &'static [Mode],
    /// How long the stick stays on the skin: the time constant of the
    /// body's own attack, seconds.
    pub touch: f32,
    /// The skin tightens when struck: how much sharper the modes start
    /// (0.5 = half as high again), and how fast it relaxes, seconds.
    pub bend: (f32, f32),
    /// A hand on the skin: when it lands and how fast it stops the ringing, seconds.
    pub damp: (f32, f32),
    /// Where the whole sound is cut short, seconds.
    pub cut: f32,
    /// When nothing is left to hear, seconds.
    pub len: f32,
    /// How much of the rustle is the plate (dense, steady partials) instead
    /// of noise: 0 for wires, beads and hands, more for bronze.
    pub metal: f32,
    /// Which grain of noise: a digital drum repeats it at every hit.
    pub seed: u32,
    /// The pitch that stays put when the tone tilts, Hz.
    pub pivot: f32,
    /// The loudest any band of the rustle gets, dB.
    pub loud: f32,
    /// Milliseconds of the nodes of `air`.
    pub times: &'static [u16],
    /// Level of each band at each node, half-decibels under `loud`.
    pub air: &'static [[u8; BANDS]],
}

impl Body {
    /// How many numbers describe this drum.
    pub fn numbers(&self) -> usize {
        4 * self.modes.len() + (1 + BANDS) * self.times.len() + 11
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mode_keeps_what_it_is_given() {
        for (hz, ms, db, phase) in [
            (35.4, 0.152, 21.37, 0),
            (999.9, 59.998, -47.01, 4095),
            (1000.0, 60.0, 0.0, 17),
            (17_321.0, 3999.8, -90.0, 2048),
        ] {
            let q = m(hz, ms, db, phase);
            assert!((q.hz() - hz).abs() < 1e-2, "{hz} {}", q.hz());
            assert!((q.fall() * 1000.0 - ms).abs() < 2e-3 * ms.max(1.0), "{ms} {}", q.fall());
            assert!((q.db() - db).abs() < 6e-3, "{db} {}", q.db());
            assert!((q.phase() / std::f32::consts::TAU * 4096.0 - f32::from(phase)).abs() < 1e-2);
        }
    }
}
