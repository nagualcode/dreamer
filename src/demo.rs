//! Something to play, and a way to hear it without a host: used by
//! `dreamer-render` and by the tests.

use crate::dsp::{Engine, PADS};
use crate::kits;
use crate::params::DreamerParams;

/// A hit: when (seconds), which pad, how hard.
pub type Hit = (f64, usize, u8);

/// Two bars at 112 beats a minute.
pub fn beat() -> Vec<Hit> {
    let step = 60.0 / 112.0 / 4.0;
    let mut hits = Vec::new();
    for bar in 0..2 {
        for s in 0..16 {
            let t = (bar * 16 + s) as f64 * step;
            let second = bar == 1;
            let mut on = |pad: usize, v: u8, this: bool, steps: &[usize]| {
                if this && steps.contains(&s) {
                    hits.push((t, pad, v));
                }
            };
            on(0, 120, true, &[0, 7, 10]);
            on(1, 118, true, &[4, 12]);
            on(3, 100, second, &[12]);
            on(4, 105, true, &[0, 4, 8, 12]);
            on(4, 72, true, &[2, 6, 10]);
            on(5, 96, true, &[14]);
            on(6, 110, !second, &[0]);
            on(8, 110, second, &[13]);
            on(10, 110, second, &[15]);
        }
    }
    hits
}

/// The sixteen pads, a second apart.
pub fn pads() -> Vec<Hit> {
    (0..PADS).map(|p| (p as f64, p, 127)).collect()
}

/// Play `hits` with the knobs as they are, for `seconds`, in blocks of `block`.
pub fn play(params: &DreamerParams, hits: &[Hit], seconds: f64, fs: f64, block: usize) -> [Vec<f32>; 2] {
    let mut e = Engine::new(fs);
    let mix = params.mix();
    let n = (seconds * fs) as usize;
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    for (k, (l, r)) in l.chunks_mut(block).zip(r.chunks_mut(block)).enumerate() {
        let from = k * block;
        for &(t, pad, v) in hits {
            let at = (t * fs) as usize;
            if (from..from + l.len()).contains(&at) {
                e.hit((at - from) as u32, pad, params.strike(pad, v));
            }
        }
        e.process(&mix, kits::choke, l, r);
    }
    [l, r]
}
