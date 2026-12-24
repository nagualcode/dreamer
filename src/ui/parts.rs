//! The parts: what is inside a drum machine, seen from above. Each function
//! puts shapes on a list; `board.rs` keeps what stands still, `mod.rs` draws
//! what moves.

use super::colour::{Key, Look, mix};
use egui::epaint::{CornerRadius, Mesh, RectShape, Vertex, WHITE_UV};
use egui::{Color32, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};
use std::f32::consts::{FRAC_PI_2, PI, SQRT_2, TAU};

pub type Shapes = Vec<Shape>;

pub fn round(r: f32) -> CornerRadius {
    CornerRadius::same(r.clamp(0.0, 255.0) as u8)
}

pub fn plate(out: &mut Shapes, r: Rect, radius: f32, fill: Color32) {
    out.push(RectShape::filled(r, round(radius), fill).into());
}

fn line(out: &mut Shapes, points: &[Pos2], width: f32, colour: Color32) {
    out.push(match points {
        &[a, b] => Shape::line_segment([a, b], Stroke::new(width, colour)),
        _ => Shape::line(points.to_vec(), Stroke::new(width, colour)),
    });
}

fn disc(out: &mut Shapes, at: Pos2, r: f32, fill: Color32) {
    out.push(Shape::circle_filled(at, r, fill));
}

/// The shadow under something that stands `high` above the board.
pub fn shadow(out: &mut Shapes, r: Rect, radius: f32, high: f32, dark: u8) {
    let r = r.translate(vec2(0.0, 0.45 * high));
    out.push(RectShape::filled(r, round(radius), Color32::from_black_alpha(dark)).with_blur_width(1.6 * high).into());
}

/// Light around a point.
pub fn glow(out: &mut Shapes, at: Pos2, r: f32, colour: Color32) {
    out.push(
        RectShape::filled(Rect::from_center_size(at, Vec2::splat(r)), round(0.5 * r), colour).with_blur_width(r).into(),
    );
}

/// Light from above on a hollow face: from one tint at the top to another at
/// the bottom.
fn sheen(out: &mut Shapes, r: Rect, radius: f32, top: Color32, bottom: Color32) {
    let radius = radius.min(0.5 * r.width().min(r.height())).max(0.0);
    let tint = |y: f32| {
        let t = ((y - r.top()) / r.height()).clamp(0.0, 1.0);
        let [a, b] = [top, bottom].map(|c| c.to_array());
        let c: [u8; 4] = std::array::from_fn(|k| (f32::from(a[k]) + (f32::from(b[k]) - f32::from(a[k])) * t) as u8);
        Color32::from_rgba_premultiplied(c[0], c[1], c[2], c[3])
    };
    let mut m = Mesh::default();
    let mut dot = |pos: Pos2| m.vertices.push(Vertex { pos, uv: WHITE_UV, color: tint(pos.y) });
    dot(r.center());
    for (k, corner) in [r.right_bottom(), r.left_bottom(), r.left_top(), r.right_top()].into_iter().enumerate() {
        let inward = r.center() - corner;
        let middle = corner + radius * vec2(inward.x.signum(), inward.y.signum());
        for i in 0..=4 {
            dot(middle + radius * Vec2::angled((k as f32 + i as f32 / 4.0) * FRAC_PI_2));
        }
    }
    let n = m.vertices.len() as u32 - 1;
    for i in 0..n {
        m.indices.extend([0, 1 + i, 1 + (i + 1) % n]);
    }
    out.push(Shape::mesh(m));
}

/// A keycap, seen a little from the front: `depth` 0 is up, 1 is down. The
/// face, for what is written on it.
pub fn key(out: &mut Shapes, r: Rect, depth: f32, radius: f32, travel: f32, k: &Key) -> Rect {
    let down = travel * depth.clamp(-0.25, 1.0);
    let face = Rect::from_min_max(pos2(r.left(), r.top() + down), pos2(r.right(), r.bottom() - travel + down));
    shadow(out, Rect::from_min_max(face.min, r.max), radius, 0.6 * travel + 0.9 * (travel - down), 120);
    plate(out, Rect::from_min_max(pos2(face.left(), face.center().y), r.max), radius, k.side);
    plate(out, face, radius, k.face);
    let edge = 0.08 * face.width().min(face.height());
    sheen(out, face.shrink(edge), radius - 0.4 * edge, Color32::from_black_alpha(20), Color32::from_white_alpha(26));
    let y = face.top() + 0.7;
    line(out, &[pos2(face.left() + radius, y), pos2(face.right() - radius, y)], 1.3, Color32::from_white_alpha(105));
    face
}

pub fn led(out: &mut Shapes, at: Pos2, r: f32, lamp: Color32, on: f32) {
    let on = on.clamp(0.0, 1.0);
    if on > 0.01 {
        glow(out, at, 4.6 * r, lamp.gamma_multiply(0.85 * on));
    }
    disc(out, at, 1.35 * r, Color32::from_black_alpha(120));
    disc(out, at, r, mix(mix(lamp, Color32::BLACK, 0.72), lamp, on.sqrt()));
    disc(
        out,
        at - Vec2::splat(0.28 * r),
        (0.30 + 0.32 * on) * r,
        Color32::from_white_alpha((70.0 + 170.0 * on * on) as u8),
    );
}

/// Where a pot points, as an angle clockwise from the right: a horseshoe,
/// open at the bottom.
pub fn angle(v: f32) -> f32 {
    (0.75 + 1.5 * v) * PI
}

fn arc(out: &mut Shapes, at: Pos2, r: f32, width: f32, from: f32, to: f32, colour: Color32) {
    // Finer where it is larger: the corners stay within a tenth of a point.
    let n = ((to - from).abs() * 1.15 * r.sqrt()) as usize + 2;
    let points: Vec<Pos2> = (0..=n).map(|k| at + r * Vec2::angled(from + (to - from) * k as f32 / n as f32)).collect();
    line(out, &points, width, colour);
}

/// Where the track of a pot runs, and how wide it is, in radii.
const TRACK: (f32, f32) = (0.69, 0.21);

/// An open pot as it stands on the board: lugs, tin, carbon track and scale.
/// `neutral` is where the scale has its long mark.
pub fn pot(out: &mut Shapes, at: Pos2, r: f32, neutral: f32, look: &Look) {
    let square = Rect::from_center_size(at, Vec2::splat(2.0 * r));
    shadow(out, square, r, 0.16 * r, 120);
    for k in [-1.0, 0.0, 1.0] {
        let lug = Rect::from_center_size(at + vec2(0.30 * k * r, 1.0 * r), vec2(0.14 * r, 0.30 * r));
        plate(out, lug, 0.05 * r, look.gold);
    }
    // Tin shines in fans, wherever one looks from; its edge is darker.
    disc(out, at, r, mix(look.dull, Color32::BLACK, 0.25));
    let mut m = Mesh::default();
    m.colored_vertex(at, look.dull);
    for k in 0..=64 {
        let a = k as f32 / 64.0 * TAU;
        let shine = 0.5 + 0.5 * (2.0 * a + 0.9).cos() * (0.75 + 0.25 * (3.0 * a).sin());
        m.colored_vertex(at + (r - 1.0) * Vec2::angled(a), mix(look.dull, look.tin, shine));
    }
    for k in 1..=64 {
        m.add_triangle(0, k, k + 1);
    }
    out.push(Shape::mesh(m));
    disc(out, at, 0.87 * r, look.base);
    arc(out, at, TRACK.0 * r, TRACK.1 * r, angle(0.0), angle(1.0), look.carbon);
    arc(out, at, 0.45 * r, 0.05 * r, 0.0, TAU + 0.1, mix(look.gold, look.base, 0.35));
    for k in 0..=10 {
        let v = k as f32 / 10.0;
        let long = if (v - neutral).abs() < 0.01 { 0.17 } else { 0.07 };
        let way = Vec2::angled(angle(v));
        line(out, &[at + 1.09 * r * way, at + (1.09 + long) * r * way], if long > 0.1 { 1.8 } else { 1.1 }, look.print);
    }
}

/// How far a pot is turned.
pub struct Turned {
    pub v: f32,
    pub neutral: f32,
    /// Its colour, from `neutral` to `v`.
    pub lit: Color32,
    /// 1 in a hand.
    pub grip: f32,
}

/// What turns: the arm on the track, which is lit from its neutral place to
/// here, and the shaft, cut for a screwdriver.
pub fn wiper(out: &mut Shapes, at: Pos2, r: f32, Turned { v, neutral, lit, grip }: Turned, look: &Look) {
    if (v - neutral).abs() > 0.003 {
        if look.light < 0.99 {
            arc(
                out,
                at,
                TRACK.0 * r,
                1.9 * TRACK.1 * r,
                angle(neutral),
                angle(v),
                lit.gamma_multiply(0.18 * (1.0 - look.light)),
            );
        }
        arc(out, at, TRACK.0 * r, 0.8 * TRACK.1 * r, angle(neutral), angle(v), lit);
    }
    let way = Vec2::angled(angle(v));
    let end = at + 0.80 * r * way;
    line(out, &[at, end + vec2(0.0, 0.05 * r)], 0.17 * r, Color32::from_black_alpha(90));
    line(out, &[at, end], 0.13 * r, look.tin);
    disc(out, at + TRACK.0 * r * way, 0.085 * r, mix(look.dull, Color32::BLACK, 0.3));
    let shaft = (0.36 + 0.035 * grip) * r;
    shadow(out, Rect::from_center_size(at, Vec2::splat(2.0 * shaft)), shaft, 0.14 * r, 130);
    disc(out, at, shaft, look.cream);
    line(out, &[at - 0.62 * shaft * way, at + 0.80 * shaft * way], 0.09 * r, look.groove);
}

/// A slide switch in its tin frame; `x` is 0 on the left, 1 on the right.
pub fn slide(out: &mut Shapes, r: Rect, x: f32, look: &Look) {
    let h = r.height();
    shadow(out, r, 2.0, 0.14 * h, 110);
    plate(out, r, 2.0, look.tin);
    let slot = r.shrink2(vec2(0.13 * h, 0.17 * h));
    plate(out, slot, 1.5, look.hole);
    let w = 0.5 * slot.width();
    let thumb = Rect::from_min_size(
        pos2(slot.left() + x.clamp(-0.03, 1.03) * (slot.width() - w), slot.top()),
        vec2(w, slot.height()),
    )
    .shrink(1.0);
    plate(out, thumb, 1.0, look.cream);
    for k in -1..=1 {
        let x = thumb.center().x + k as f32 * 0.2 * w;
        line(out, &[pos2(x, thumb.top() + 2.0), pos2(x, thumb.bottom() - 2.0)], 1.0, look.groove);
    }
}

/// Label tape, stuck on.
pub fn tape(out: &mut Shapes, r: Rect, fill: Color32) {
    shadow(out, r, 1.0, 0.07 * r.height(), 130);
    plate(out, r, 1.5, fill);
    let shine = Rect::from_min_max(r.min + vec2(0.0, 1.0), pos2(r.right(), r.top() + 0.42 * r.height()));
    sheen(out, shine, 0.0, Color32::from_white_alpha(38), Color32::from_white_alpha(6));
    line(
        out,
        &[r.left_bottom() - vec2(0.0, 1.0), r.right_bottom() - vec2(0.0, 1.0)],
        1.0,
        Color32::from_black_alpha(70),
    );
}

/// A chip and its legs, for something written on it.
pub fn chip(out: &mut Shapes, r: Rect, fill: Color32, look: &Look) {
    let legs = ((r.width() - 6.0) / 10.0).floor().max(2.0);
    let step = r.width() / legs;
    for k in 0..legs as usize {
        let x = r.left() + (k as f32 + 0.5) * step;
        plate(out, Rect::from_center_size(pos2(x, r.center().y), vec2(3.6, r.height() + 7.0)), 0.8, look.tin);
    }
    shadow(out, r, 1.5, 2.0, 110);
    plate(out, r, 1.5, fill);
    line(out, &[r.left_top() + vec2(1.5, 0.6), r.right_top() + vec2(-1.5, 0.6)], 1.0, Color32::from_white_alpha(46));
    let n = r.left_center();
    let notch: Vec<Pos2> = (0..=8).map(|k| n + 0.16 * r.height() * Vec2::angled((k as f32 / 8.0 - 0.5) * PI)).collect();
    out.push(Shape::convex_polygon(notch, mix(fill, Color32::BLACK, 0.45), Stroke::NONE));
}

/// A resistor whose bands spell `code`: black is 0, white is 9.
pub fn resistor(out: &mut Shapes, at: Pos2, long: f32, code: &str, look: &Look) {
    const BANDS: [u32; 10] =
        [0x1A1A1A, 0x6B3E1E, 0xC62A21, 0xEE7A1B, 0xF2CF2E, 0x2F9A4B, 0x2B62C4, 0x8D4BB8, 0x8D8D8D, 0xF6F6F2];
    let h = 0.24 * long;
    line(out, &[at - vec2(0.5 * long, 0.0), at + vec2(0.5 * long, 0.0)], 1.6, look.tin);
    via(out, at - vec2(0.5 * long, 0.0), 2.6, look);
    via(out, at + vec2(0.5 * long, 0.0), 2.6, look);
    let body = Rect::from_center_size(at, vec2(0.62 * long, h));
    shadow(out, body, 0.4 * h, 0.2 * h, 110);
    let clay = mix(Color32::from_rgb(214, 184, 136), Color32::BLACK, 0.45 * (1.0 - look.light));
    plate(out, body, 0.42 * h, clay);
    let gold = Color32::from_rgb(190, 146, 52);
    let bands = code.bytes().filter(u8::is_ascii_digit).map(|d| {
        let [_, r, g, b] = BANDS[usize::from(d - b'0')].to_be_bytes();
        Color32::from_rgb(r, g, b)
    });
    for (k, c) in bands.chain([gold]).enumerate() {
        let x = body.left() + (0.22 + 0.165 * k as f32 + if k == 3 { 0.07 } else { 0.0 }) * body.width();
        plate(
            out,
            Rect::from_center_size(pos2(x, at.y), vec2(0.085 * body.width(), h)),
            0.0,
            mix(c, Color32::BLACK, 0.4 * (1.0 - look.light)),
        );
    }
    sheen(out, body.shrink2(vec2(0.2 * h, 0.0)), 0.3 * h, Color32::from_white_alpha(56), Color32::from_black_alpha(40));
}

/// A hole through the board, with copper around it.
pub fn via(out: &mut Shapes, at: Pos2, r: f32, look: &Look) {
    disc(out, at, r, look.gold);
    disc(out, at, 0.48 * r, look.hole);
}

pub fn screw(out: &mut Shapes, at: Pos2, r: f32, turn: f32, look: &Look) {
    shadow(out, Rect::from_center_size(at, Vec2::splat(2.0 * r)), r, 0.3 * r, 120);
    disc(out, at, r, look.dull);
    disc(out, at - vec2(0.0, 0.05 * r), 0.90 * r, look.tin);
    for k in 0..2 {
        let way = 0.62 * r * Vec2::angled(turn + k as f32 * FRAC_PI_2);
        line(out, &[at - way, at + way], 0.24 * r, mix(look.dull, Color32::BLACK, 0.45));
    }
}

/// `n` lines side by side along `way`, whose corners are square, `pitch`
/// apart; every corner is cut at 45 degrees. Line 0 runs on the left.
pub fn bundle(way: &[Pos2], n: usize, pitch: f32, cut: f32) -> Vec<Vec<Pos2>> {
    let along: Vec<Vec2> = way.windows(2).map(|w| (w[1] - w[0]).normalized()).collect();
    let right_of = |v: Vec2| vec2(-v.y, v.x);
    (0..n)
        .map(|k| {
            let d = (k as f32 - 0.5 * (n as f32 - 1.0)) * pitch;
            let mut points = vec![way[0] + d * right_of(along[0])];
            for (j, w) in along.windows(2).enumerate() {
                let corner = way[j + 1] + d * (right_of(w[0]) + right_of(w[1]));
                let right = w[0].x * w[1].y - w[0].y * w[1].x;
                // The outer lines are cut deeper: the slanted parts stay as
                // far apart as the straight ones.
                let c = (cut - (2.0 - SQRT_2) * d * right).max(0.0);
                points.extend([corner - c * w[0], corner + c * w[1]]);
            }
            let last = along.len() - 1;
            points.push(way[last + 1] + d * right_of(along[last]));
            points
        })
        .collect()
}

pub fn length(path: &[Pos2]) -> f32 {
    path.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// The stretch of `path` between two distances from its start.
pub fn stretch(path: &[Pos2], from: f32, to: f32) -> Vec<Pos2> {
    let mut out = Vec::new();
    let mut s = 0.0;
    for w in path.windows(2) {
        let long = w[0].distance(w[1]);
        let (a, b) = (((from - s) / long).clamp(0.0, 1.0), ((to - s) / long).clamp(0.0, 1.0));
        if b > a {
            if out.is_empty() {
                out.push(w[0].lerp(w[1], a));
            }
            out.push(w[0].lerp(w[1], b));
        }
        s += long;
    }
    out
}

/// A line of the logo, from corner to corner.
type Track = &'static [(f32, f32)];

/// The name of the town, laid out in copper.
pub fn logo(out: &mut Shapes, r: Rect, look: &Look) {
    const W: f32 = 0.70;
    let letters: [(f32, &[Track]); 6] = [
        (W, &[&[(0.0, 0.0), (0.42, 0.0), (0.70, 0.28), (0.70, 0.72), (0.42, 1.0), (0.0, 1.0), (0.0, 0.0), (0.2, 0.0)]]),
        (0.30, &[&[(0.0, 0.5), (0.30, 0.5)]]),
        (W, &[&[(0.0, 0.0), (0.70, 0.0)], &[(0.35, 0.0), (0.35, 1.0)]]),
        (
            W,
            &[&[
                (0.35, 0.0),
                (0.50, 0.0),
                (0.70, 0.20),
                (0.70, 0.80),
                (0.50, 1.0),
                (0.20, 1.0),
                (0.0, 0.80),
                (0.0, 0.20),
                (0.20, 0.0),
                (0.40, 0.0),
            ]],
        ),
        (
            0.96,
            &[
                &[(0.0, 0.0), (0.0, 0.76), (0.24, 1.0), (0.48, 0.76), (0.72, 1.0), (0.96, 0.76), (0.96, 0.0)],
                &[(0.48, 0.80), (0.48, 0.40)],
            ],
        ),
        (W, &[&[(0.0, 1.0), (0.0, 0.0)], &[(0.0, 0.15), (0.70, 0.85)], &[(0.70, 0.0), (0.70, 1.0)]]),
    ];
    const GAP: f32 = 0.30;
    let wide = letters.iter().map(|l| l.0).sum::<f32>() + GAP * (letters.len() - 1) as f32;
    let h = r.height().min(r.width() / (wide + 0.2));
    let mut x = r.left() + 0.1 * h;
    let top = r.center().y - 0.42 * h;
    for (w, strokes) in letters {
        for s in strokes {
            let points: Vec<Pos2> = s.iter().map(|&(a, b)| pos2(x + a * h, top + 0.84 * b * h)).collect();
            line(out, &points, 0.15 * h, look.gold);
        }
        x += (w + GAP) * h;
    }
    // A hole where a line goes through to the other side.
    let mut x = r.left() + 0.1 * h;
    for (k, (w, _)) in letters.iter().enumerate() {
        let ends: &[(f32, f32)] = match k {
            1 => &[(0.0, 0.5), (0.30, 0.5)],
            2 => &[(0.35, 1.0)],
            4 => &[(0.48, 0.40)],
            5 => &[(0.0, 1.0), (0.70, 0.0)],
            _ => &[],
        };
        for &(a, b) in ends {
            via(out, pos2(x + a * h, top + 0.84 * b * h), 0.135 * h, look);
        }
        x += (w + GAP) * h;
    }
}

/// How wide the logo is when it is `high`.
pub fn logo_width(high: f32) -> f32 {
    (4.0 * 0.70 + 0.30 + 0.96 + 5.0 * 0.30 + 0.2) * high
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wires_of_a_ribbon_keep_their_distance_round_the_corners() {
        let way = [pos2(0.0, 300.0), pos2(100.0, 300.0), pos2(100.0, 50.0), pos2(200.0, 50.0)];
        let wires = bundle(&way, 16, 3.0, 30.0);
        for w in wires.windows(2) {
            assert_eq!(w[0].len(), w[1].len());
            for (a, b) in w[0].windows(2).zip(w[1].windows(2)) {
                // Parallel, and `pitch` apart.
                let (u, v) = ((a[1] - a[0]).normalized(), (b[1] - b[0]).normalized());
                assert!((u - v).length() < 1e-3);
                assert!(((b[0] - a[0]).dot(u.rot90()).abs() - 3.0).abs() < 1e-2);
            }
        }
        // Turning left and then right by as much, all are equally long.
        assert!((length(&wires[0]) - length(&wires[15])).abs() < 0.1);
    }

    #[test]
    fn a_stretch_of_a_path_is_as_long_as_asked() {
        let path = [pos2(0.0, 0.0), pos2(10.0, 0.0), pos2(10.0, 30.0)];
        for (a, b) in [(2.0, 8.0), (5.0, 25.0), (12.0, 39.0)] {
            let s = stretch(&path, a, b);
            assert!((length(&s) - (b - a)).abs() < 1e-4);
        }
        assert_eq!(stretch(&path, 5.0, 20.0)[1], pos2(10.0, 0.0));
        assert!(length(&stretch(&path, -10.0, 4.0)) == 4.0 && stretch(&path, 41.0, 50.0).is_empty());
    }
}
