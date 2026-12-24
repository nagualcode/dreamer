//! One struck drum, computed as it rings.
//!
//! The body is a set of damped modes, each a point turning on a shrinking
//! circle. The skin's tension bends them all together; a hand may stop them.
//! The rustle is noise (or the plate) through the bands of `bands.rs`, each
//! following its own envelope. Slow things (tension, hands, envelopes) move
//! once per tick and glide in between; everything is counted from the strike,
//! so a hit sounds the same wherever it falls in the host's block.

use super::bands::{self, Air, BANDS, Gains, LANES, SILENT, position};
use super::body::Body;

/// Samples between two looks at the slow things.
pub const TICK: usize = 16;
/// Groups of eight modes a drum may have.
const GROUPS: usize = 8;
/// What is quieter than this is not computed: a group of modes at once, and
/// a group of bands after its last moment above it.
const HUSH: f32 = 1e-5;
const HUSH_DB: f32 = -96.0;
/// How fast a sound is cut at `Body::cut`, seconds.
const CUT_S: f32 = 0.001;
/// How fast the last trace of a drum is faded, seconds.
const LAST_S: f32 = 0.002;
/// The first moments of a hit belong to the stick, not to the drum: making
/// the drum ring longer or shorter leaves them alone, seconds.
const ATTACK_S: f32 = 0.01;

/// Everything about one hit.
#[derive(Clone, Copy)]
pub struct Strike {
    pub body: &'static Body,
    /// Played faster or slower, as a tape would: pitch and length together.
    pub rate: f32,
    /// Rings longer (2 = twice) without changing pitch.
    pub decay: f32,
    /// Brighter or duller, dB per octave away from the body's pivot.
    pub tone: f32,
    /// −1 only the body, 0 as it is, 1 only the rustle.
    pub blend: f32,
    pub gain: f32,
    /// Which grain of noise.
    pub grain: u32,
}

#[derive(Clone, Copy)]
struct Group {
    re: [f32; LANES],
    im: [f32; LANES],
    /// One sample's turn and shrinkage, as a complex factor.
    c: [f32; LANES],
    s: [f32; LANES],
    /// The same at rest: angle per sample, and radius.
    w: [f32; LANES],
    r: [f32; LANES],
}

impl Group {
    const EMPTY: Self =
        Self { re: [0.0; LANES], im: [0.0; LANES], c: [0.0; LANES], s: [0.0; LANES], w: [0.0; LANES], r: [0.0; LANES] };

    /// Aim at `bend` times the resting pitch.
    #[inline]
    fn turn(&mut self, bend: f32) {
        for l in 0..LANES {
            // sin and cos of an angle in 0..pi, around pi/2, brought back to
            // exactly unit length so that no mode grows or shrinks by it.
            let z = self.w[l] * bend - std::f32::consts::FRAC_PI_2;
            let q = z * z;
            let sn = 1.0 + q * (-0.5 + q * (1.0 / 24.0 + q * (-1.0 / 720.0 + q * (1.0 / 40_320.0 - q / 3_628_800.0))));
            let cs = -z * (1.0 + q * (-1.0 / 6.0 + q * (1.0 / 120.0 + q * (-1.0 / 5_040.0 + q / 362_880.0))));
            let k = self.r[l] * (1.5 - 0.5 * (sn * sn + cs * cs));
            self.c[l] = cs * k;
            self.s[l] = sn * k;
        }
    }
}

#[derive(Clone)]
pub struct Voice {
    body: Option<&'static Body>,
    pub pad: u8,
    /// Samples since the strike, and until the next tick.
    n: u32,
    left: usize,
    /// Seconds of the drum's own time per sample.
    dt: f32,
    /// How fast its envelopes run after the attack (1 / `decay`).
    pace: f32,
    groups: [Group; GROUPS],
    alive: usize,
    bending: bool,
    /// Gain of the whole body, and its step.
    ring: f32,
    dring: f32,
    /// What the stick still holds back, and how much of it is left a sample later.
    held: f32,
    lift: f32,
    air: Air,
    gain: Gains,
    dgain: Gains,
    /// The bands' own gains one tick from now, how they change per tick, and
    /// the node of the envelope they are coming from.
    air_to: [f32; BANDS],
    air_by: [f32; BANDS],
    plate_to: [f32; BANDS],
    plate_by: [f32; BANDS],
    node: usize,
    /// Per band: what the strike (gain, tone, blend) adds, dB.
    trim: [f32; BANDS],
    has_air: bool,
    pub metal: bool,
    /// When each group of bands has faded for good, seconds: noise and plate.
    noise_until: [f32; bands::GROUPS],
    plate_until: [f32; bands::GROUPS],
    /// The groups of noise that count until the next tick.
    heard: [bool; bands::GROUPS],
    /// The plate's share in the bands.
    plate: Gains,
    dplate: Gains,
    /// How far, in bands, the plate's levels are read from their place.
    shift: f32,
    share: (f32, f32),
    /// Being let go: gain per tick, and the gain now.
    fade: f32,
    faded: f32,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            body: None,
            pad: 0,
            n: 0,
            left: 0,
            dt: 0.0,
            pace: 1.0,
            groups: [Group::EMPTY; GROUPS],
            alive: 0,
            bending: false,
            ring: 0.0,
            dring: 0.0,
            held: 0.0,
            lift: 0.0,
            air: Air::STILL,
            gain: SILENT,
            dgain: SILENT,
            air_to: [0.0; BANDS],
            air_by: [1.0; BANDS],
            plate_to: [0.0; BANDS],
            plate_by: [1.0; BANDS],
            node: usize::MAX,
            trim: [0.0; BANDS],
            has_air: false,
            metal: false,
            noise_until: [0.0; bands::GROUPS],
            plate_until: [0.0; bands::GROUPS],
            heard: [false; bands::GROUPS],
            plate: SILENT,
            dplate: SILENT,
            shift: 0.0,
            share: (0.0, 1.0),
            fade: 1.0,
            faded: 1.0,
        }
    }
}

fn from_db(db: f32) -> f32 {
    // 10^(db / 20) as a power of two.
    (db * 0.166_096_4).exp2()
}

impl Voice {
    pub fn idle(&self) -> bool {
        self.body.is_none()
    }

    /// Already being let go.
    pub fn leaving(&self) -> bool {
        self.fade < 1.0
    }

    pub fn age(&self) -> u32 {
        self.n
    }

    /// Let go within about `seconds`.
    pub fn release(&mut self, seconds: f32, fs: f32) {
        self.fade = self.fade.min((-(TICK as f32) / (seconds * 0.25 * fs)).exp());
    }

    pub fn stop(&mut self) {
        self.body = None;
    }

    pub fn strike(&mut self, h: &Strike, pad: u8, fs: f32) {
        let b = h.body;
        self.body = Some(b);
        self.pad = pad;
        self.n = 0;
        self.left = 0;
        self.dt = h.rate / fs;
        self.pace = 1.0 / h.decay;
        self.fade = 1.0;
        self.faded = 1.0;
        // Most strokes leave tone and length alone; those need no logarithms.
        let tilt = |hz: f32| h.tone * (hz / b.pivot).log2().clamp(-6.0, 6.0);
        let (tilted, stretched) = (h.tone != 0.0, h.decay != 1.0);

        // The body.
        let gain = h.gain * (1.0 - h.blend.max(0.0));
        self.alive = 0;
        for (g, modes) in self.groups.iter_mut().zip(b.modes.chunks(LANES)) {
            *g = Group::EMPTY;
            for (l, m) in modes.iter().enumerate() {
                let w = std::f32::consts::TAU * m.hz() * self.dt;
                // What would fold back over the top of the band stays silent.
                if w * (1.0 + b.bend.0.max(0.0)) > 3.0 {
                    continue;
                }
                let (mut db, mut fall) = (m.db(), m.fall());
                if tilted {
                    // A mode that dies at once is a click: it is heard as high
                    // as it is short, whatever its pitch.
                    db += tilt(m.hz().hypot(1.0 / (std::f32::consts::TAU * fall)));
                }
                if stretched {
                    fall *= h.decay.powf(((fall / (0.2 * ATTACK_S)).log2() / 5f32.log2()).clamp(0.0, 1.0));
                }
                let a = gain * from_db(db);
                let (sn, cs) = m.phase().sin_cos();
                g.re[l] = a * cs;
                g.im[l] = a * sn;
                g.w[l] = w;
                g.r[l] = (-self.dt / fall).exp();
            }
            g.turn(1.0);
            self.alive += 1;
        }
        self.bending = b.bend.0 != 0.0;
        self.ring = 1.0;
        (self.held, self.lift) = if b.touch > 0.0 { (1.0, (-self.dt / b.touch).exp()) } else { (0.0, 0.0) };

        // The rustle.
        self.has_air = !b.times.is_empty() && h.blend > -0.999 && h.gain > 0.0;
        if self.has_air {
            let level = 20.0 * h.gain.max(1e-9).log10()
                + if h.blend >= 0.0 { 9.0 * h.blend } else { 20.0 * (1.0 + h.blend).log10() };
            for (k, t) in self.trim.iter_mut().enumerate() {
                *t = b.loud + level + if tilted { tilt(bands::centre(k)) } else { 0.0 };
            }
            self.metal = b.metal > 0.0;
            // Noise is spread to half the host's rate: the same band holds
            // less of it at a higher one.
            self.share = (b.metal.sqrt(), (1.0 - b.metal).sqrt() * (fs / 48_000.0).sqrt());
            if self.share.1 > 0.0 {
                self.air.start(h.grain, h.rate, fs);
            }
            // Band k of the plate stands for the drum's band k - shift.
            self.shift = if h.rate == 1.0 { 0.0 } else { position(1000.0 * h.rate) - position(1000.0) };
            let (dry, wet) = (20.0 * self.share.1.max(1e-9).log10(), 20.0 * self.share.0.max(1e-9).log10());
            self.noise_until = self.fades(b, |k| k, dry);
            self.plate_until =
                self.fades(b, |k| ((k as f32 - self.shift).round().clamp(0.0, (BANDS - 1) as f32)) as usize, wet);
            self.node = usize::MAX;
            self.follow(0.0);
            for k in 0..BANDS {
                let (g, l) = (k / LANES, k % LANES);
                (self.gain[g][l], self.plate[g][l]) = (self.air_to[k], self.plate_to[k]);
            }
        } else {
            self.metal = false;
        }
        self.dring = 0.0;
    }

    /// When each group of bands, reading the drum's bands through `from` with
    /// `more` dB on top, falls below `HUSH_DB` for good.
    fn fades(&self, b: &Body, from: impl Fn(usize) -> usize, more: f32) -> [f32; bands::GROUPS] {
        std::array::from_fn(|g| {
            let level = |row: &[u8; BANDS]| {
                (g * LANES..(g + 1) * LANES)
                    .map(&from)
                    .map(|k| self.trim[k] - 0.5 * f32::from(row[k]) + more)
                    .fold(-999.0, f32::max)
            };
            let Some(j) = b.air.iter().rposition(|row| level(row) > HUSH_DB) else { return 0.0 };
            let Some(next) = b.air.get(j + 1) else { return f32::INFINITY };
            // Somewhere between this node and the next.
            let (p, q) = (level(&b.air[j]), level(next));
            let (t0, t1) = (f32::from(b.times[j]), f32::from(b.times[j + 1]));
            1e-3 * (t0 + (t1 - t0) * (p - HUSH_DB) / (p - q))
        })
    }

    /// The groups of the plate this drum still listens to.
    pub fn listens(&self) -> [bool; bands::GROUPS] {
        let now = self.clock(self.n as f32);
        self.plate_until.map(|t| self.metal && !self.idle() && now < t)
    }

    /// Where the envelopes are `n` samples after the strike, seconds.
    fn clock(&self, n: f32) -> f32 {
        let t = n * self.dt;
        if t <= ATTACK_S { t } else { ATTACK_S + (t - ATTACK_S) * self.pace }
    }

    /// The bands' envelopes at moment `t`. Between two nodes they are
    /// exponentials: one multiplication per tick.
    fn follow(&mut self, t: f32) {
        let Some(b) = self.body else { return };
        let ms = t * 1000.0;
        let last = b.times.len() - 1;
        let mut i = if self.node == usize::MAX { 0 } else { self.node };
        while i < last && ms >= f32::from(b.times[i + 1]) {
            i += 1;
        }
        if i == self.node {
            for k in 0..BANDS {
                self.air_to[k] *= self.air_by[k];
                self.plate_to[k] *= self.plate_by[k];
            }
            return;
        }
        self.node = i;
        let j = (i + 1).min(last);
        let (t0, t1) = (f32::from(b.times[i]), f32::from(b.times[j]));
        let per_ms = if t1 > t0 { 1.0 / (t1 - t0) } else { 0.0 };
        let u = (ms - t0) * per_ms;
        let tick_ms = TICK as f32 * self.dt * 1000.0 * if t < ATTACK_S { 1.0 } else { self.pace };
        // Level now and slope per tick, dB.
        let line = |k: usize| {
            let (p, q) = (f32::from(b.air[i][k]), f32::from(b.air[j][k]));
            (self.trim[k] - 0.5 * (p + (q - p) * u), -0.5 * (q - p) * per_ms * tick_ms)
        };
        let lines: [(f32, f32); BANDS] = std::array::from_fn(line);
        for k in 0..BANDS {
            self.air_to[k] = from_db(lines[k].0) * self.share.1;
            self.air_by[k] = from_db(lines[k].1);
        }
        if self.metal {
            for k in 0..BANDS {
                let x = (k as f32 - self.shift).clamp(0.0, (BANDS - 1) as f32);
                let (a, f) = (x as usize, x.fract());
                let c = (a + 1).min(BANDS - 1);
                self.plate_to[k] = from_db(lines[a].0 * (1.0 - f) + lines[c].0 * f) * self.share.0;
                self.plate_by[k] = from_db(lines[a].1 * (1.0 - f) + lines[c].1 * f);
            }
        }
    }

    /// Look at the slow things: where every gain and pitch must be one tick
    /// from now. False when the drum is over.
    fn tick(&mut self) -> bool {
        let Some(b) = self.body else { return false };
        const PER: f32 = 1.0 / TICK as f32;
        let (n0, n1) = (self.n as f32, (self.n + TICK as u32) as f32);
        let t = self.clock(n1);
        if self.clock(n0) > b.len + 3.0 * LAST_S || self.faded < 1e-4 {
            self.body = None;
            return false;
        }
        // The cut, the last trace and the letting go act on everything.
        let mut all = 1.0;
        if t > b.cut {
            all *= (-(t - b.cut) / CUT_S).exp();
        }
        if t > b.len {
            all *= (-(t - b.len) / LAST_S).exp();
        }
        self.faded *= self.fade;
        all *= self.faded;

        if self.has_air {
            if self.pace != 1.0 && n0 * self.dt < ATTACK_S && n1 * self.dt >= ATTACK_S {
                // The pace changes here: look the envelopes up again.
                self.node = usize::MAX;
            }
            self.follow(t);
            let now = self.clock(n0);
            self.heard = self.noise_until.map(|t| now < t);
            for k in 0..BANDS {
                let (g, l) = (k / LANES, k % LANES);
                self.dgain[g][l] = (self.air_to[k] * all - self.gain[g][l]) * PER;
                self.dplate[g][l] = (self.plate_to[k] * all - self.plate[g][l]) * PER;
            }
        }
        if self.alive > 0 {
            if self.held < 1e-4 {
                self.held = 0.0;
            }
            let hand = if t > b.damp.0 { (-(t - b.damp.0) / b.damp.1).exp() } else { 1.0 };
            self.dring = (all * hand - self.ring) * PER;
            // Forget the groups that have died down.
            let mut g = 0;
            while g < self.alive {
                let q = &mut self.groups[g];
                let mut loud = 0.0f32;
                for l in 0..LANES {
                    let a = q.re[l].abs().max(q.im[l].abs());
                    // A mode long gone would sink into subnormal numbers,
                    // which some processors compute a hundred times slower.
                    let keep = if a > 1e-12 { 1.0 } else { 0.0 };
                    q.re[l] *= keep;
                    q.im[l] *= keep;
                    loud = loud.max(a);
                }
                if loud < HUSH {
                    self.alive -= 1;
                    self.groups.swap(g, self.alive);
                } else {
                    g += 1;
                }
            }
            if self.bending {
                // The mean pitch over the coming tick, exactly.
                let (amount, relax) = b.bend;
                let (a, z) = (n0 * self.dt, n1 * self.dt);
                let more = amount * relax * ((-a / relax).exp() - (-z / relax).exp()) / (z - a);
                self.bending = more.abs() > 2e-5;
                let bend = if self.bending { 1.0 + more } else { 1.0 };
                for q in &mut self.groups[..self.alive] {
                    q.turn(bend);
                }
            }
        }
        if self.alive == 0
            && !(self.has_air && (self.heard != [false; bands::GROUPS] || self.listens() != [false; bands::GROUPS]))
        {
            self.body = None;
            return false;
        }
        self.left = TICK;
        true
    }

    /// Add the drum to `out`. `plate` holds the plate's bands for the same samples.
    pub fn run(&mut self, out: &mut [f32], plate: &[[f32; BANDS]]) {
        let mut at = 0;
        while at < out.len() {
            if self.left == 0 && !self.tick() {
                return;
            }
            let m = self.left.min(out.len() - at);
            // Everything is added up eight lanes wide, and across them last.
            let mut sum = [[0.0f32; LANES]; TICK];
            let rows = &mut sum[..m];
            if self.alive > 0 {
                for q in &mut self.groups[..self.alive] {
                    let Group { re, im, c, s, .. } = q;
                    let (mut x, mut y) = (*re, *im);
                    for row in rows.iter_mut() {
                        for l in 0..LANES {
                            row[l] += x[l];
                            let t = x[l] * c[l] - y[l] * s[l];
                            y[l] = x[l] * s[l] + y[l] * c[l];
                            x[l] = t;
                        }
                    }
                    (*re, *im) = (x, y);
                }
                for row in rows.iter_mut() {
                    // The stick leaves the skin; the hand comes down on it.
                    let gain = self.ring * (1.0 - self.held);
                    self.held *= self.lift;
                    self.ring += self.dring;
                    for x in row {
                        *x *= gain;
                    }
                }
            }
            if self.has_air {
                self.air.run(rows, &mut self.gain, &self.dgain, self.heard);
            }
            if self.metal {
                for (row, bands) in rows.iter_mut().zip(&plate[at..at + m]) {
                    for (g, bands) in bands.chunks_exact(LANES).enumerate() {
                        for l in 0..LANES {
                            row[l] += bands[l] * self.plate[g][l];
                            self.plate[g][l] += self.dplate[g][l];
                        }
                    }
                }
            }
            for (o, r) in out[at..at + m].iter_mut().zip(&sum) {
                *o += ((r[0] + r[4]) + (r[1] + r[5])) + ((r[2] + r[6]) + (r[3] + r[7]));
            }
            self.left -= m;
            self.n += m as u32;
            at += m;
        }
    }
}
