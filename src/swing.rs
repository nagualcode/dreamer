//! Swing: every second step of the host's grid arrives late.
//!
//! Notes are only ever delayed, so no latency is needed. Notes played off the
//! grid are left alone, and without a running transport there is no grid.

const WAITING: usize = 64;
/// A note belongs to a step when it is within this share of it.
const NEAR: f64 = 0.25;

#[derive(Clone, Copy, Debug)]
pub struct Clock {
    pub playing: bool,
    /// Beats per minute.
    pub tempo: f64,
    /// Beat at the first sample of the block.
    pub beat: f64,
}

/// Samples to hold back a note `offset` samples into the block. `share` is
/// the part of each pair of steps given to its first note: 0.5 is straight,
/// 2/3 a triplet.
pub fn delay(share: f64, eighths: bool, clock: &Clock, offset: usize, fs: f64) -> u64 {
    if !clock.playing || clock.tempo <= 0.0 || share <= 0.5005 {
        return 0;
    }
    let beats_per_sample = clock.tempo / 60.0 / fs;
    let step = if eighths { 0.5 } else { 0.25 };
    let at = (clock.beat + offset as f64 * beats_per_sample) / step;
    let nearest = at.round();
    if (at - nearest).abs() > NEAR || (nearest as i64).rem_euclid(2) == 0 {
        return 0;
    }
    ((share - 0.5) * 2.0 * step / beats_per_sample).round() as u64
}

/// Notes on hold: when they are due (absolute samples), note and velocity.
pub struct Queue {
    notes: [(u64, u8, u8); WAITING],
    len: usize,
}

impl Default for Queue {
    fn default() -> Self {
        Self { notes: [(0, 0, 0); WAITING], len: 0 }
    }
}

impl Queue {
    /// False when full: the caller then plays the note at once.
    pub fn hold(&mut self, due: u64, note: u8, velocity: u8) -> bool {
        if self.len == WAITING {
            return false;
        }
        self.notes[self.len] = (due, note, velocity);
        self.len += 1;
        true
    }

    /// Hand over every note due before `end`.
    pub fn release(&mut self, end: u64, mut play: impl FnMut(u64, u8, u8)) {
        let mut kept = 0;
        for i in 0..self.len {
            let (due, note, velocity) = self.notes[i];
            if due < end {
                play(due, note, velocity);
            } else {
                self.notes[kept] = self.notes[i];
                kept += 1;
            }
        }
        self.len = kept;
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FS: f64 = 48_000.0;
    // 120 beats a minute: a sixteenth is 6000 samples.
    fn at(beat: f64) -> Clock {
        Clock { playing: true, tempo: 120.0, beat }
    }

    #[test]
    fn only_the_second_step_of_a_pair_waits() {
        assert_eq!(delay(2.0 / 3.0, false, &at(0.0), 0, FS), 0);
        assert_eq!(delay(2.0 / 3.0, false, &at(0.25), 0, FS), 2000);
        assert_eq!(delay(2.0 / 3.0, false, &at(0.5), 0, FS), 0);
        assert_eq!(delay(2.0 / 3.0, true, &at(0.5), 0, FS), 4000);
        assert_eq!(delay(2.0 / 3.0, true, &at(0.25), 0, FS), 0);
        assert_eq!(delay(0.5, false, &at(0.25), 0, FS), 0);
    }

    #[test]
    fn the_offset_inside_the_block_counts() {
        assert_eq!(delay(0.6, false, &at(0.25 - 100.0 / 24_000.0), 100, FS), 1200);
    }

    #[test]
    fn off_the_grid_or_stopped_nothing_waits() {
        assert_eq!(delay(0.7, false, &at(0.25 + 0.08), 0, FS), 0);
        assert_eq!(delay(0.7, false, &Clock { playing: false, ..at(0.25) }, 0, FS), 0);
    }

    #[test]
    fn the_queue_gives_back_what_is_due_and_says_when_it_is_full() {
        let mut q = Queue::default();
        assert!(q.hold(10, 36, 100) && q.hold(5, 38, 90));
        let mut got = Vec::new();
        q.release(8, |t, n, _| got.push((t, n)));
        assert_eq!(got, [(5, 38)]);
        assert!(!q.is_empty());
        for _ in 1..WAITING {
            assert!(q.hold(99, 1, 1));
        }
        assert!(!q.hold(99, 1, 1));
    }
}
