//! Motion: every moving thing on the panel is a weight on a spring, so it can
//! be pushed again at any moment without a jump.

/// How a spring pulls: stiffness, and damping (1 = no overshoot).
pub struct Feel(f32, f32);

/// Small things under a finger.
pub const QUICK: Feel = Feel(1400.0, 0.9);
/// Things that move or change shape.
pub const LIVELY: Feel = Feel(500.0, 0.55);
/// Large areas, and colour.
pub const CALM: Feel = Feel(110.0, 1.0);

#[derive(Clone, Copy, Default)]
pub struct Spring {
    pub x: f32,
    pub to: f32,
    v: f32,
}

impl Spring {
    pub fn at(x: f32) -> Self {
        Self { x, to: x, v: 0.0 }
    }

    /// Push it, in units per second.
    pub fn push(&mut self, v: f32) {
        self.v += v;
    }

    /// Advance by `dt` seconds, exactly, however long. True while it moves.
    pub fn step(&mut self, dt: f32, &Feel(k, z): &Feel) -> bool {
        let (x, v, w) = (self.x - self.to, self.v, k.sqrt());
        if x.abs() < 1e-3 && v.abs() < 1e-2 {
            *self = Self::at(self.to);
            return false;
        }
        let fade = (-z * w * dt).exp();
        let (x, v) = if z < 1.0 {
            let wd = w * (1.0 - z * z).sqrt();
            let (s, c) = (wd * dt).sin_cos();
            (fade * (x * c + (v + z * w * x) / wd * s), fade * (v * c - (z * w * v + w * w * x) / wd * s))
        } else {
            let u = v + w * x;
            (fade * (x + u * dt), fade * (v - w * u * dt))
        };
        (self.x, self.v) = (self.to + x, v);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spring_arrives_and_rests_whatever_the_frame_rate() {
        for feel in [QUICK, LIVELY, CALM] {
            let mut ends = vec![];
            for dt in [0.004, 0.016, 0.05] {
                let mut s = Spring { to: 1.0, ..Spring::default() };
                let mut t = 0.0;
                while t < 0.1 - 1e-6 {
                    s.step(dt, &feel);
                    t += dt;
                }
                if dt < 0.016 || t < 0.1005 {
                    ends.push(s.x);
                }
                let mut n = 0;
                while s.step(dt, &feel) {
                    n += 1;
                    assert!(n < 2000 && s.x.is_finite());
                }
                assert_eq!(s.x, 1.0);
            }
            assert!(ends.windows(2).all(|w| (w[0] - w[1]).abs() < 1e-2), "{ends:?}");
        }
    }
}
