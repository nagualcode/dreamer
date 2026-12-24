//! The drum computer: sixteen pads, a handful of voices, one plate.
//!
//! No samples, no tables to load, no latency: a hit is a few hundred numbers
//! (`body.rs`) set in motion (`voice.rs`). Nothing here allocates after
//! `Engine::new`, and a silent machine does no work at all.

#![forbid(unsafe_code)]
// Lanes are counted, not iterated: that is what the compiler turns into SIMD.
#![allow(clippy::needless_range_loop)]

pub mod bands;
pub mod body;
pub mod voice;

use bands::{BANDS, Plate};
use voice::{Strike, Voice};

pub const PADS: usize = 16;
/// One voice per pad, and four for sounds that are being let go.
const VOICES: usize = PADS + 4;
/// Longest stretch computed at once.
const SPAN: usize = 64;
const HITS: usize = 64;

#[derive(Clone, Copy)]
struct Hit {
    at: u32,
    pad: u8,
    strike: Strike,
}

pub struct Engine {
    fs: f32,
    voices: Vec<Voice>,
    plate: Plate,
    hits: [Option<Hit>; HITS],
    waiting: usize,
    /// Left and right gain of every pad, now.
    mix: [(f32, f32); PADS],
    fresh: bool,
}

/// The mix for one block: gains per pad (left, right).
pub type Mix = [(f32, f32); PADS];

impl Engine {
    pub fn new(fs: f64) -> Self {
        Self {
            fs: fs as f32,
            voices: vec![Voice::default(); VOICES],
            plate: Plate::new(fs as f32),
            hits: [None; HITS],
            waiting: 0,
            mix: [(0.0, 0.0); PADS],
            fresh: true,
        }
    }

    pub fn sample_rate(&self) -> f64 {
        f64::from(self.fs)
    }

    /// Nothing sounds and nothing is waiting.
    pub fn asleep(&self) -> bool {
        self.waiting == 0 && self.voices.iter().all(Voice::idle)
    }

    /// How many drums are sounding.
    pub fn sounding(&self) -> usize {
        self.voices.iter().filter(|v| !v.idle()).count()
    }

    /// What an instance keeps in memory, bytes. The drums themselves are in
    /// the program, once for all instances.
    pub fn memory(&self) -> usize {
        size_of::<Self>() + size_of_val(self.voices.as_slice()) + bands::PLATE_HEAP
    }

    /// Strike `pad`, `at` samples into the next block.
    pub fn hit(&mut self, at: u32, pad: usize, strike: Strike) {
        if self.waiting < HITS && pad < PADS {
            // Kept in order of time; equal times keep their order of arrival.
            let mut k = self.waiting;
            while k > 0 && self.hits[k - 1].is_some_and(|h| h.at > at) {
                self.hits[k] = self.hits[k - 1];
                k -= 1;
            }
            self.hits[k] = Some(Hit { at, pad: pad as u8, strike });
            self.waiting += 1;
        }
    }

    /// Everything stops at once.
    pub fn silence(&mut self) {
        for v in &mut self.voices {
            v.stop();
        }
        self.hits = [None; HITS];
        self.waiting = 0;
        self.plate.stop();
    }

    /// A hand on every drum: whatever sounds is gone within ten milliseconds,
    /// without a click.
    pub fn hush(&mut self) {
        for v in self.voices.iter_mut().filter(|v| !v.idle()) {
            v.release(0.003, self.fs);
        }
    }

    /// Let the sounds of `pad` go within `seconds`.
    fn let_go(&mut self, pad: u8, seconds: f32) {
        for v in self.voices.iter_mut().filter(|v| !v.idle() && v.pad == pad) {
            v.release(seconds, self.fs);
        }
    }

    fn start(&mut self, h: Hit, choke: Option<u8>) {
        // A drum has one skin: the new hit takes over from the old one. The
        // closed hat also closes the open one.
        self.let_go(h.pad, 0.003);
        if let Some(p) = choke {
            self.let_go(p, 0.008);
        }
        // The plate starts anew when no cymbal is ringing on it.
        if h.strike.body.metal > 0.0 && !self.voices.iter().any(|v| !v.idle() && v.metal) {
            self.plate.stop();
        }
        let free = self.voices.iter().position(Voice::idle);
        let v = free.unwrap_or_else(|| {
            // All busy: the oldest of those already leaving, or the oldest.
            let oldest = |leaving: bool| {
                (0..VOICES).filter(|&k| self.voices[k].leaving() == leaving).max_by_key(|&k| self.voices[k].age())
            };
            oldest(true).or_else(|| oldest(false)).unwrap_or(0)
        });
        self.voices[v].strike(&h.strike, h.pad, self.fs);
    }

    /// Add nothing, replace everything: `l` and `r` receive the block.
    /// `choke(pad)` names the pad a hit silences.
    pub fn process(&mut self, target: &Mix, choke: impl Fn(u8) -> Option<u8>, l: &mut [f32], r: &mut [f32]) {
        let n = l.len().min(r.len());
        l[..n].fill(0.0);
        r[..n].fill(0.0);
        if self.asleep() {
            // Faders may move while nothing sounds.
            self.mix = *target;
            self.fresh = false;
            return;
        }
        if self.fresh {
            self.mix = *target;
            self.fresh = false;
        }
        let mut at = 0;
        let mut next = 0;
        while at < n {
            while next < self.waiting {
                let Some(h) = self.hits[next].filter(|h| h.at as usize <= at) else { break };
                self.start(h, choke(h.pad));
                next += 1;
            }
            let until = if next < self.waiting { self.hits[next].map_or(n, |h| h.at as usize).min(n) } else { n };
            let m = (until - at).min(SPAN);
            self.span(target, &mut l[at..at + m], &mut r[at..at + m]);
            at += m;
        }
        // Hits past the end wait for the next block.
        let mut k = 0;
        for j in next..self.waiting {
            if let Some(mut h) = self.hits[j] {
                h.at = h.at.saturating_sub(n as u32);
                self.hits[k] = Some(h);
                k += 1;
            }
        }
        self.waiting = k;
    }

    fn span(&mut self, target: &Mix, l: &mut [f32], r: &mut [f32]) {
        let m = l.len();
        let mut bronze = [[0.0f32; BANDS]; SPAN];
        let heard = self
            .voices
            .iter()
            .map(Voice::listens)
            .fold([false; bands::GROUPS], |a, b| std::array::from_fn(|g| a[g] | b[g]));
        if self.voices.iter().any(|v| !v.idle() && v.metal) {
            self.plate.run(&mut bronze[..m], heard);
        }
        // Faders and pans arrive within about 5 ms, in straight lines.
        let follow = 1.0 - (-(m as f32) / (0.005 * self.fs)).exp();
        let per = 1.0 / m as f32;
        let before = self.mix;
        for (now, to) in self.mix.iter_mut().zip(target) {
            let step = |a: f32, b: f32| if (b - a).abs() < 1e-5 { b } else { a + (b - a) * follow };
            *now = (step(now.0, to.0), step(now.1, to.1));
        }
        let mut mono = [0.0f32; SPAN];
        for v in self.voices.iter_mut().filter(|v| !v.idle()) {
            mono[..m].fill(0.0);
            v.run(&mut mono[..m], &bronze[..m]);
            let ((mut gl, mut gr), (tl, tr)) = (before[v.pad as usize], self.mix[v.pad as usize]);
            let (dl, dr) = ((tl - gl) * per, (tr - gr) * per);
            for k in 0..m {
                gl += dl;
                gr += dr;
                l[k] += mono[k] * gl;
                r[k] += mono[k] * gr;
            }
        }
    }
}
