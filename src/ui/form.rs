//! Shape: every drum has one, and another it jumps to when struck. All are
//! outlines around a centre, so any two can melt into each other.

use crate::kits::Kind;
use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{Color32, Pos2, Shape, vec2};
use std::f32::consts::{PI, TAU};

/// Points around an outline.
const POINTS: usize = 144;
type Outline = [f32; POINTS];

/// A polygon with soft corners: the higher `edge`, the harder.
fn polygon(t: f32, sides: f32, turn: f32, edge: f32) -> f32 {
    let sum: f32 = (0..sides as usize).map(|k| (t - turn - k as f32 * TAU / sides).cos().max(0.0).powf(edge)).sum();
    sum.powf(-1.0 / edge)
}
/// Any straight sides, each facing an angle at a distance.
fn facets(t: f32, sides: &[(f32, f32)], edge: f32) -> f32 {
    sides.iter().map(|&(a, d)| ((t - a).cos().max(0.0) / d).powf(edge)).sum::<f32>().powf(-1.0 / edge)
}
/// Round lobes with creases between them.
fn petals(t: f32, n: f32, depth: f32) -> f32 {
    1.0 - depth * (1.0 - ((0.5 * n * t).cos().powi(2) + 0.02).sqrt())
}
/// Points with round valleys between them.
fn rays(t: f32, n: f32, depth: f32) -> f32 {
    1.0 - depth * ((0.5 * n * t).sin().powi(2) + 0.02).sqrt()
}
/// A gentle scallop.
fn wave(t: f32, n: f32, depth: f32) -> f32 {
    1.0 - depth * (0.5 - 0.5 * (n * t).cos())
}
/// A pill leaning by `turn`, `flat` as thick as it is long.
fn pill(t: f32, turn: f32, flat: f32) -> f32 {
    let (s, c) = (t - turn).sin_cos();
    (c.abs().powf(3.4) + (s.abs() / flat).powf(3.4)).powf(-1.0 / 3.4)
}

/// A cowbell: wider at the mouth.
const BELL: [(f32, f32); 4] = [(PI / 2.0, 0.78), (-PI / 2.0, 0.78), (-0.24, 0.72), (PI + 0.24, 0.72)];

/// At rest and struck. Angles run clockwise from the right, as on a screen.
fn drawn(kind: Kind, struck: bool, t: f32) -> f32 {
    const UP: f32 = -PI / 2.0;
    match (kind, struck) {
        (Kind::Kick, false) => 1.0,
        (Kind::Kick, true) => petals(t, 8.0, 0.30),
        (Kind::Snare, false) => polygon(t, 4.0, 0.0, 5.0),
        (Kind::Snare, true) => rays(t, 12.0, 0.26),
        (Kind::Rim, false) => polygon(t, 4.0, PI / 4.0, 7.0),
        (Kind::Rim, true) => polygon(t, 4.0, 0.0, 9.0),
        (Kind::Clap, false) => petals(t + UP, 5.0, 0.30),
        (Kind::Clap, true) => rays(t + UP, 10.0, 0.34),
        (Kind::Closed, false) => polygon(t, 6.0, 0.0, 12.0),
        (Kind::Closed, true) => rays(t, 6.0, 0.36),
        (Kind::Open, false) => wave(t, 8.0, 0.16),
        (Kind::Open, true) => rays(t, 8.0, 0.42),
        (Kind::Crash, false) => rays(t, 12.0, 0.17),
        (Kind::Crash, true) => rays(t, 12.0, 0.44),
        (Kind::Ride, false) => wave(t, 12.0, 0.09),
        (Kind::Ride, true) => petals(t, 12.0, 0.22),
        (Kind::Tom, false) => polygon(t, 5.0, UP + PI, 9.0),
        (Kind::Tom, true) => petals(t + UP, 5.0, 0.22),
        (Kind::Conga, false) => pill(t, PI / 2.0, 0.84),
        (Kind::Conga, true) => pill(t, 0.0, 0.80),
        (Kind::Bell, false) => facets(t, &BELL, 10.0),
        (Kind::Bell, true) => facets(t - 0.4, &BELL, 10.0),
        (Kind::Jingle, false) => petals(t, 6.0, 0.24),
        (Kind::Jingle, true) => rays(t, 9.0, 0.36),
        (Kind::Shaker, false) => pill(t, -PI / 5.0, 0.76),
        (Kind::Shaker, true) => pill(t, PI / 5.0, 0.70),
        (Kind::Clave, false) => pill(t, 0.0, 0.70),
        (Kind::Clave, true) => petals(t, 4.0, 0.36),
    }
}

const KINDS: [Kind; 14] = [Kind::Kick, Kind::Snare, Kind::Rim, Kind::Clap, Kind::Closed, Kind::Open, Kind::Crash, Kind::Ride, Kind::Tom, Kind::Conga, Kind::Bell, Kind::Jingle, Kind::Shaker, Kind::Clave];

/// The outlines, drawn once, and how wide a name may be inside each at rest.
pub struct Forms {
    drawn: [[Outline; 2]; KINDS.len()],
    room: [f32; KINDS.len()],
}

impl Default for Forms {
    fn default() -> Self {
        let drawn = KINDS.map(|kind| {
            [false, true].map(|struck| {
                let mut o: Outline = std::array::from_fn(|k| drawn(kind, struck, k as f32 * TAU / POINTS as f32));
                // All reach the same circle; thin ones a little beyond.
                let far = o.iter().fold(0.0f32, |a, &r| a.max(r));
                let area = o.iter().map(|r| (r / far).powi(2)).sum::<f32>() / POINTS as f32;
                let scale = (0.80 / area).sqrt().clamp(0.94, 1.08) / far;
                o.iter_mut().for_each(|r| *r *= scale);
                o
            })
        });
        // The narrowest the shape gets where the two lines of text are.
        let room = drawn.map(|[rest, _]| {
            let near = |(k, r): (usize, &f32)| {
                let (s, c) = (k as f32 * TAU / POINTS as f32).sin_cos();
                if (r * s).abs() < 0.26 { (r * c).abs() } else { 1.0 }
            };
            1.84 * rest.iter().enumerate().map(near).fold(1.0f32, f32::min)
        });
        Self { drawn, room }
    }
}

/// Where and how large.
#[derive(Clone, Copy)]
pub struct Place {
    pub at: Pos2,
    pub radius: f32,
    pub turn: f32,
}

impl Forms {
    /// How wide a name may be, for a shape of radius 1.
    pub fn room(&self, kind: Kind) -> f32 {
        self.room[kind as usize]
    }

    fn outline(&self, kind: Kind, struck: f32) -> impl Fn(usize) -> f32 + '_ {
        let [a, b] = &self.drawn[kind as usize];
        move |k| a[k] + (b[k] - a[k]) * struck
    }

    /// The shape, filled, its edge softened over one pixel (`px` points).
    pub fn fill(&self, kind: Kind, struck: f32, p: Place, px: f32, colour: Color32) -> Shape {
        let r = self.outline(kind, struck);
        let mut m = Mesh::default();
        m.reserve_vertices(1 + 2 * POINTS);
        m.reserve_triangles(3 * POINTS);
        m.vertices.push(Vertex { pos: p.at, uv: WHITE_UV, color: colour });
        ring(&mut m, p, |k| p.radius * r(k) - 0.5 * px, colour);
        ring(&mut m, p, |k| p.radius * r(k) + 0.5 * px, Color32::TRANSPARENT);
        let n = POINTS as u32;
        for k in 0..n {
            m.add_triangle(0, 1 + k, 1 + (k + 1) % n);
        }
        join(&mut m, 1);
        Shape::mesh(m)
    }

    /// Only its outline, `width` points wide.
    pub fn line(&self, kind: Kind, struck: f32, p: Place, px: f32, width: f32, colour: Color32) -> Shape {
        let r = self.outline(kind, struck);
        let mut m = Mesh::default();
        let half = 0.5 * width;
        for (off, c) in [(-half - px, Color32::TRANSPARENT), (-half, colour), (half, colour), (half + px, Color32::TRANSPARENT)] {
            ring(&mut m, p, |k| p.radius * r(k) + off, c);
        }
        for k in 0..3 {
            join(&mut m, k * POINTS as u32);
        }
        Shape::mesh(m)
    }
}

fn ring(m: &mut Mesh, p: Place, r: impl Fn(usize) -> f32, color: Color32) {
    for k in 0..POINTS {
        let (s, c) = (p.turn + k as f32 * TAU / POINTS as f32).sin_cos();
        m.vertices.push(Vertex { pos: p.at + r(k) * vec2(c, s), uv: WHITE_UV, color });
    }
}

/// Triangles between the ring that starts at vertex `a` and the next one.
fn join(m: &mut Mesh, a: u32) {
    let n = POINTS as u32;
    for k in 0..n {
        let (i, j) = (a + k, a + (k + 1) % n);
        m.add_triangle(i, j, i + n);
        m.add_triangle(j, j + n, i + n);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_fit_in_every_shape() {
        let f = Forms::default();
        for (i, k) in KINDS.iter().enumerate() {
            assert_eq!(*k as usize, i);
            assert!(f.room(*k) > 1.05, "{k:?}: {}", f.room(*k));
            for o in &f.drawn[i] {
                let (lo, hi) = o.iter().fold((9.0f32, 0.0f32), |(a, b), &r| (a.min(r), b.max(r)));
                assert!(lo > 0.5 && hi <= 1.09, "{k:?}: {lo}..{hi}");
            }
        }
    }
}
