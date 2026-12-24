//! The rustle: twenty-four bands spaced as the ear hears them, each fed by
//! noise (`Air`, one per voice) or by a dense bronze plate (`Plate`, shared).

use std::f32::consts::{PI, TAU};

pub const BANDS: usize = 24;
/// SIMD-friendly group of bands or modes.
pub const LANES: usize = 8;
pub const GROUPS: usize = BANDS / LANES;

/// Where the bands are, Hz: evenly spaced on the ear's own scale.
const CENTRE: [f32; BANDS] = [
    90.00001, 151.32408, 224.44315, 311.62595, 415.5773, 539.52264, 687.3076, 863.51733, 1073.6189, 1324.1316,
    1622.8274, 1978.9745, 2403.6228, 2909.947, 3513.656, 4233.4844, 5091.763, 6115.1216, 7335.3125, 8790.191,
    10524.903, 12593.268, 15059.464, 18000.002,
];
/// How sharp each filter is: two of them in a row are one spacing wide.
///
/// These four are written out because every stroke needs them, and working
/// them out took longer than the rest of it. The tests know the formulas.
const SHARP: [f32; BANDS] = [
    1.029454, 1.4516857, 1.8058063, 2.102803, 2.3518898, 2.5607965, 2.7360036, 2.8829477, 3.0061877, 3.1095479,
    3.1962345, 3.2689373, 3.329913, 3.381052, 3.4239414, 3.4599125, 3.4900813, 3.515383, 3.5366035, 3.5544007,
    3.569327, 3.581846, 3.5923448, 3.6011503,
];
/// The place of the lowest band on the ear's scale, and the way to the next, ERB.
const LOWEST: f32 = 3.0825555;
const SPACING: f32 = 1.634956;

/// Position on the ear's own frequency scale (ERB rate, Glasberg & Moore 1990).
fn erb_rate(hz: f32) -> f32 {
    21.4 * (0.004_37 * hz + 1.0).log10()
}
/// Centre of band `b`, Hz.
pub fn centre(b: usize) -> f32 {
    CENTRE[b]
}
/// Which band `hz` falls on, as a real number.
pub fn position(hz: f32) -> f32 {
    (erb_rate(hz) - LOWEST) / SPACING
}

/// White noise through twenty-four band-passes (two equal stages each).
#[derive(Clone, Copy)]
pub struct Air {
    dice: [[u32; LANES]; GROUPS],
    z: [[[f32; LANES]; 4]; GROUPS],
    /// What the dice are worth: unit power, and the gain of both stages.
    unit: [[f32; LANES]; GROUPS],
    a1: [[f32; LANES]; GROUPS],
    a2: [[f32; LANES]; GROUPS],
}

impl Air {
    pub const STILL: Self = Self {
        dice: [[1; LANES]; GROUPS],
        z: [[[0.0; LANES]; 4]; GROUPS],
        unit: [[0.0; LANES]; GROUPS],
        a1: [[0.0; LANES]; GROUPS],
        a2: [[0.0; LANES]; GROUPS],
    };

    /// Start from rest with grain `seed`, every band `rate` times higher.
    pub fn start(&mut self, seed: u32, rate: f32, fs: f32) {
        const EVEN: f32 = 1.732_050_8 / 2_147_483_648.0;
        self.z = [[[0.0; LANES]; 4]; GROUPS];
        for b in 0..BANDS {
            let (g, l) = (b / LANES, b % LANES);
            self.dice[g][l] = seed.wrapping_mul(2_654_435_761).wrapping_add(b as u32 * 40_503 + 12_345) | 1;
            let w = TAU * CENTRE[b] * rate / fs;
            if w > 0.9 * PI {
                (self.unit[g][l], self.a1[g][l], self.a2[g][l]) = (0.0, 0.0, 0.0);
                continue;
            }
            let alpha = w.sin() / (2.0 * SHARP[b]);
            let k = 1.0 / (1.0 + alpha);
            self.unit[g][l] = EVEN * (alpha * k).powi(2);
            self.a1[g][l] = -2.0 * w.cos() * k;
            self.a2[g][l] = (1.0 - alpha) * k;
        }
    }

    /// Add the next samples to `out`, each band at its gain (`gain`, moving
    /// by `step` per sample). Only the groups that are `heard` are computed.
    #[inline]
    pub fn run(&mut self, out: &mut [[f32; LANES]], gain: &mut Gains, step: &Gains, heard: [bool; GROUPS]) {
        for g in (0..GROUPS).filter(|&g| heard[g]) {
            let mut dice = self.dice[g];
            let mut z = self.z[g];
            let mut gn = gain[g];
            let (unit, a1, a2, st) = (&self.unit[g], &self.a1[g], &self.a2[g], &step[g]);
            for row in out.iter_mut() {
                for l in 0..LANES {
                    let mut d = dice[l];
                    d ^= d << 13;
                    d ^= d >> 17;
                    d ^= d << 5;
                    dice[l] = d;
                    let x = d as i32 as f32 * unit[l];
                    let y = x + z[0][l];
                    z[0][l] = z[1][l] - a1[l] * y;
                    z[1][l] = -x - a2[l] * y;
                    let x = y;
                    let y = x + z[2][l];
                    z[2][l] = z[3][l] - a1[l] * y;
                    z[3][l] = -x - a2[l] * y;
                    row[l] += y * gn[l];
                    gn[l] += st[l];
                }
            }
            self.dice[g] = dice;
            self.z[g] = z;
            gain[g] = gn;
        }
    }
}

/// Partials per band of the plate.
const PER_BAND: usize = 16;
const PLATE_SEED: u32 = 0x1D_7EA3;
/// Samples between two looks at the partials, for each group of bands: the
/// higher the band, the wider, and the faster its sixteen drift apart.
const PACE: [usize; GROUPS] = [16, 16, 4];

/// Points turning on circles, eight at a time.
#[derive(Clone, Copy)]
struct Wheels {
    re: [f32; LANES],
    im: [f32; LANES],
}

impl Wheels {
    const STILL: Self = Self { re: [0.0; LANES], im: [0.0; LANES] };

    #[inline]
    fn turn(&mut self, by: &Self) {
        for l in 0..LANES {
            let re = self.re[l] * by.re[l] - self.im[l] * by.im[l];
            self.im[l] = self.re[l] * by.im[l] + self.im[l] * by.re[l];
            self.re[l] = re;
        }
    }
}

/// The parts of the plate that move.
#[derive(Clone, Copy)]
struct Motion {
    /// One wheel per band at audio rate: the middle of its partials.
    hub: [Wheels; GROUPS],
    /// The partials themselves, as they turn around their hub.
    rim: [[Wheels; PER_BAND]; GROUPS],
    /// Their sum, now, and how it changes per sample until the next look.
    sum: [Wheels; GROUPS],
    drift: [Wheels; GROUPS],
    left: [usize; GROUPS],
}

/// A bronze plate: 384 steady partials, sixteen to a band, that every cymbal
/// listens to. It only runs while one of them rings, and starts again from
/// the same place each time.
///
/// The sixteen partials of a band are close together, so only one wheel per
/// band turns at audio rate; the others are followed at leisure, as they
/// slide past it. That is a third of the work of 384 oscillators.
pub struct Plate {
    now: Motion,
    first: Box<Motion>,
    /// The turn of the hubs per sample and of the rims per look.
    hub_by: [Wheels; GROUPS],
    rim_by: [[Wheels; PER_BAND]; GROUPS],
    /// The groups somebody has listened to since it was last still: they ring
    /// on until it is still again, so what it plays depends on the hits alone.
    on: [bool; GROUPS],
}

/// What a plate keeps beside itself, bytes.
pub const PLATE_HEAP: usize = size_of::<Motion>();

impl Plate {
    pub fn new(fs: f32) -> Self {
        let rim = [[Wheels::STILL; PER_BAND]; GROUPS];
        let still = Motion {
            hub: [Wheels::STILL; GROUPS],
            rim,
            sum: [Wheels::STILL; GROUPS],
            drift: [Wheels::STILL; GROUPS],
            left: [0; GROUPS],
        };
        let mut first = Box::new(still);
        let mut p = Self {
            now: still,
            first: Box::new(still),
            hub_by: [Wheels::STILL; GROUPS],
            rim_by: rim,
            on: [false; GROUPS],
        };
        let mut d = PLATE_SEED;
        let mut roll = || {
            d ^= d << 13;
            d ^= d >> 17;
            d ^= d << 5;
            f64::from(d) / 4_294_967_296.0
        };
        let (at0, sp) = (f64::from(LOWEST), f64::from(SPACING));
        let hz_at = |e: f64| (10f64.powf(e / 21.4) - 1.0) / 0.004_37;
        let angle = |hz: f64| std::f64::consts::TAU * hz / f64::from(fs);
        let put = |w: &mut Wheels, l: usize, size: f64, angle: f64| {
            (w.re[l], w.im[l]) = ((size * angle.cos()) as f32, (size * angle.sin()) as f32)
        };
        for b in 0..BANDS {
            let (g, l) = (b / LANES, b % LANES);
            let mut line = [(0.0f64, 0.0f64, 0.0f64); PER_BAND];
            for (k, s) in line.iter_mut().enumerate() {
                // One partial somewhere in each sixteenth of the band.
                let u = (k as f64 + roll()) / PER_BAND as f64;
                let e = (at0 + b as f64 * sp + (u - 0.5) * sp).max(0.3);
                *s = (hz_at(e), (-(1.0 - 0.98 * roll()).ln()).sqrt(), std::f64::consts::TAU * roll());
            }
            // Together they carry unit power.
            let norm = (line.iter().map(|s| s.1 * s.1).sum::<f64>() / 2.0).sqrt().recip();
            let hub = angle(hz_at(at0 + b as f64 * sp));
            put(&mut first.hub[g], l, 1.0, 0.0);
            put(&mut p.hub_by[g], l, 1.0, hub);
            for (k, (hz, a, ph)) in line.into_iter().enumerate() {
                let w = angle(hz);
                if w > 0.95 * std::f64::consts::PI {
                    continue;
                }
                let by = (w - hub) * PACE[g] as f64;
                // A chord is shorter than its arc: make up for it.
                let chord = (1.0 - (1.0 - by.cos()) / 3.0).sqrt();
                put(&mut p.rim_by[g][k], l, 1.0, by);
                put(&mut first.rim[g][k], l, a * norm / chord, ph);
                first.sum[g].re[l] += first.rim[g][k].re[l];
                first.sum[g].im[l] += first.rim[g][k].im[l];
            }
        }
        p.first = first;
        p
    }

    /// Nobody listens: the next cymbal finds the plate as new.
    pub fn stop(&mut self) {
        self.on = [false; GROUPS];
    }

    /// Add the next samples of the bands somebody hears to `out`.
    pub fn run(&mut self, out: &mut [[f32; BANDS]], heard: [bool; GROUPS]) {
        for g in 0..GROUPS {
            if heard[g] && !self.on[g] {
                self.on[g] = true;
                let (now, first) = (&mut self.now, &self.first);
                (now.hub[g], now.rim[g], now.sum[g], now.left[g]) = (first.hub[g], first.rim[g], first.sum[g], 0);
            }
            if !self.on[g] {
                continue;
            }
            let mut at = 0;
            while at < out.len() {
                if self.now.left[g] == 0 {
                    self.look(g);
                }
                let m = self.now.left[g].min(out.len() - at);
                let (by, drift) = (&self.hub_by[g], &self.now.drift[g]);
                let (mut hub, mut sum) = (self.now.hub[g], self.now.sum[g]);
                for row in &mut out[at..at + m] {
                    let row: &mut [f32; LANES] = (&mut row[g * LANES..(g + 1) * LANES]).try_into().unwrap();
                    for l in 0..LANES {
                        row[l] += sum.re[l] * hub.re[l] - sum.im[l] * hub.im[l];
                        sum.re[l] += drift.re[l];
                        sum.im[l] += drift.im[l];
                    }
                    hub.turn(by);
                }
                (self.now.hub[g], self.now.sum[g]) = (hub, sum);
                self.now.left[g] -= m;
                at += m;
            }
        }
    }

    /// Where the partials of group `g` will be at the next look.
    fn look(&mut self, g: usize) {
        let mut to = Wheels::STILL;
        for (w, by) in self.now.rim[g].iter_mut().zip(&self.rim_by[g]) {
            w.turn(by);
            for l in 0..LANES {
                to.re[l] += w.re[l];
                to.im[l] += w.im[l];
            }
        }
        let (now, per) = (&mut self.now, 1.0 / PACE[g] as f32);
        for l in 0..LANES {
            now.drift[g].re[l] = (to.re[l] - now.sum[g].re[l]) * per;
            now.drift[g].im[l] = (to.im[l] - now.sum[g].im[l]) * per;
        }
        now.left[g] = PACE[g];
    }
}

/// Bands, as groups of lanes.
pub type Gains = [[f32; LANES]; GROUPS];
pub const SILENT: Gains = [[0.0; LANES]; GROUPS];

#[cfg(test)]
mod tests {
    use super::*;

    /// From 90 Hz to 18 kHz, evenly on the ear's scale.
    #[test]
    fn the_tables_are_what_the_formulas_say() {
        let close = |a: f32, b: f32| assert!((a / b - 1.0).abs() < 2e-6, "{a} {b}");
        close(LOWEST, erb_rate(90.0));
        close(SPACING, (erb_rate(18_000.0) - erb_rate(90.0)) / (BANDS - 1) as f32);
        for b in 0..BANDS {
            let hz = (10f32.powf((LOWEST + b as f32 * SPACING) / 21.4) - 1.0) / 0.004_37;
            // The ear's own filter is this wide, and the bands are SPACING of them apart.
            let wide = 24.7 * (0.004_37 * hz + 1.0) * SPACING;
            close(CENTRE[b], hz);
            close(SHARP[b], hz / wide * (std::f32::consts::SQRT_2 - 1.0).sqrt());
            assert!((position(hz) - b as f32).abs() < 1e-3);
        }
    }

    /// The plate's bands carry unit power, wherever the host's rate is.
    #[test]
    fn the_plate_rings_at_unit_power() {
        for fs in [44_100.0, 48_000.0, 96_000.0] {
            let mut p = Plate::new(fs);
            let mut sum = [0.0f64; BANDS];
            let n = 2000;
            for _ in 0..n {
                let mut buf = [[0.0f32; BANDS]; 64];
                p.run(&mut buf, [true; GROUPS]);
                for row in &buf {
                    for b in 0..BANDS {
                        sum[b] += f64::from(row[b]).powi(2);
                    }
                }
            }
            for (b, s) in sum.iter().enumerate().take(23) {
                let power = s / (n * 64) as f64;
                assert!((power - 1.0).abs() < 0.12, "band {b} at {fs}: {power}");
            }
        }
    }
}
