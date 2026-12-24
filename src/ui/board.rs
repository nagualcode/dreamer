//! The board: everything on the panel that stands still. It is drawn when
//! the kit, the size or the light changes, and kept as one mesh.

use super::colour::Look;
use super::parts::{Shapes, bundle, chip, logo, plate, pot, resistor, round, screw, shadow, via};
use super::plan::{Label, Plan, Seat};
use super::{ALL, RACK};
use crate::kits::{DISTRICTS, KITS};
use egui::epaint::{Mesh, TessellationOptions, Tessellator};
use egui::{Color32, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, pos2, vec2};
use std::sync::Arc;

/// What the sheet shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    /// The pots of the chosen pad.
    Pots,
    /// The instrument's own controls, where there is no rail for them.
    Groove,
    /// The directory of the town: all kits and presets.
    List,
}

/// A few numbers that are always the same for the same kit: they lay its streets.
struct Seed(u32);

impl Seed {
    fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(0x9E37_79B1).rotate_left(13) ^ 0x5EED;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
}

fn wire(out: &mut Shapes, path: Vec<Pos2>, width: f32, colour: Color32) {
    out.push(Shape::line(path, Stroke::new(width, colour)));
}

/// Draw the board of `kit` for one screen pixel being `px` points wide.
pub fn draw(plan: &Plan, kit: usize, page: Page, look: &Look, px: f32) -> Arc<Mesh> {
    let mut out = Shapes::new();
    let o = &mut out;
    let mut seed = Seed(kit as u32 + 1);
    let board = plan.rail.map_or(plan.all, |r| plan.all.with_max_y(r.top()));
    plate(o, plan.all, 0.0, look.lacquer);
    copper(o, plan, board, kit, page, look, &mut seed);

    // The brown board of the keys, and the cable.
    shadow(o, plan.keys, 4.0, 7.0, 130);
    plate(o, plan.keys, 4.0, look.base);
    if let Some(c) = &plan.ribbon {
        for (k, w) in c.wires.iter().enumerate() {
            // The cable hangs a little above the board.
            if k % 4 == 1 {
                wire(o, w.iter().map(|p| *p + vec2(0.0, 5.0)).collect(), 5.0 * c.pitch, Color32::from_black_alpha(28));
            }
        }
        for (k, w) in c.wires.iter().enumerate() {
            wire(o, w.clone(), c.pitch + 0.4, look.keys[super::family(KITS[kit].pads[k].1)].wire);
        }
        for (k, w) in c.wires.iter().enumerate() {
            let shine = if k % 2 == 0 { Color32::from_white_alpha(30) } else { Color32::from_black_alpha(26) };
            wire(o, w.clone(), 0.32 * c.pitch, shine);
        }
        for p in c.plugs {
            shadow(o, p, 1.5, 3.0, 120);
            plate(o, p, 1.5, look.cream);
            plate(o, p.shrink(2.2), 0.5, look.groove);
        }
    }

    // The aluminium rail along the bottom.
    if let Some(r) = plan.rail {
        shadow(o, r.with_max_y(r.top() + 6.0), 0.0, 7.0, 130);
        plate(o, r, 0.0, look.rail);
        for k in 0..(r.height() / 3.0) as usize {
            let y = r.top() + 2.0 + 3.0 * k as f32;
            let tint = if seed.roll() > 0.5 { Color32::from_white_alpha(20) } else { Color32::from_black_alpha(10) };
            o.push(Shape::line_segment([pos2(r.left(), y), pos2(r.right(), y)], Stroke::new(1.0_f32, tint)));
        }
        o.push(Shape::line_segment(
            [r.left_top() + vec2(0.0, 0.6), r.right_top() + vec2(0.0, 0.6)],
            Stroke::new(1.3_f32, Color32::from_white_alpha(150)),
        ));
        let e = 0.20 * r.height();
        for (k, x) in [r.left() + 1.05 * e, r.right() - 1.05 * e].into_iter().enumerate() {
            screw(o, pos2(x, r.center().y), 0.42 * e, 0.4 + 0.9 * k as f32, look);
        }
        for (s, (_, _, neutral)) in plan.groove.iter().zip(ALL) {
            on_the_rail(o, s, neutral, look);
        }
    }
    match page {
        Page::Pots => {
            for (s, (_, _, neutral)) in plan.pots.iter().zip(RACK) {
                pot(o, s.at, s.r, neutral, look);
            }
        }
        Page::Groove => {
            for (s, (_, _, neutral)) in plan.groove.iter().zip(ALL) {
                pot(o, s.at, s.r, neutral, look);
            }
        }
        Page::List => {}
    }
    keep(out, px)
}

/// A pot in a hole of the rail: its scale is printed on aluminium.
fn on_the_rail(o: &mut Shapes, s: &Seat, neutral: f32, look: &Look) {
    debug_assert!(s.label == Label::Beside);
    let mut bright = *look;
    bright.print = look.on_rail;
    pot(o, s.at, s.r, neutral, &bright);
}

/// Everything flat: planes, streets, tracks and holes, and the few parts
/// that are only there because they would be.
fn copper(o: &mut Shapes, plan: &Plan, board: Rect, kit: usize, page: Page, look: &Look, seed: &mut Seed) {
    let u = plan.u;
    let sheet = plan.sheet.all;
    let thin = (1.25 * u).max(1.0);
    let pitch = (4.4 * u).max(3.4);

    // Copper areas under the lacquer, their corners cut.
    let cut = |r: Rect, c: f32| {
        vec![
            r.left_top() + vec2(c, 0.0),
            r.right_top() - vec2(c, 0.0),
            r.right_top() + vec2(0.0, c),
            r.right_bottom() - vec2(0.0, c),
            r.right_bottom() - vec2(c, 0.0),
            r.left_bottom() + vec2(c, 0.0),
            r.left_bottom() - vec2(0.0, c),
            r.left_top() + vec2(0.0, c),
        ]
    };
    let area = |o: &mut Shapes, r: Rect, c: f32| o.push(Shape::convex_polygon(cut(r, c), look.plane, Stroke::NONE));
    let deep = sheet.top() + (0.30 + 0.35 * seed.roll()) * sheet.height();
    area(
        o,
        Rect::from_min_max(pos2(sheet.left() - 6.0, plan.sheet.body.top() - 4.0), pos2(board.right() - 4.0, deep)),
        16.0 * u,
    );
    area(
        o,
        Rect::from_min_max(
            pos2(sheet.left() + (0.1 + 0.4 * seed.roll()) * sheet.width(), deep + 12.0 * u),
            pos2(board.right() - 4.0, board.bottom() - 4.0),
        ),
        16.0 * u,
    );

    // A bus from under the label to the lamp.
    let h = &plan.head;
    let lines = 3 + (3.0 * seed.roll()) as usize;
    let (y0, y1) = (h.tape.top() + 0.18 * h.tape.height(), h.tape.bottom() - 0.2 * h.tape.height());
    let turn = h.tape.left() + (0.25 + 0.6 * seed.roll()) * (h.lamp.left() - h.tape.left());
    for p in bundle(
        &[pos2(h.tape.left() + 8.0, y1), pos2(turn, y1), pos2(turn, y0), pos2(h.lamp.center().x, y0)],
        lines,
        pitch,
        0.4 * (y1 - y0),
    ) {
        wire(o, p, thin, look.trace);
    }

    if page == Page::Pots {
        tracks(o, plan, look, seed, thin, pitch);
    }

    // The street: bare metal, past the kit's note and down the side.
    if let Some(s) = h.street {
        let side = (0.5 * (board.right() - sheet.right())).clamp(4.0, 8.0);
        let x = board.right() - side;
        let c = 0.5 * s.height() + 8.0;
        let end = board.bottom() - side;
        let back = sheet.left() + (0.15 + 0.5 * seed.roll()) * sheet.width();
        // The directory lies over the rest of it.
        if page != Page::List {
            wire(
                o,
                vec![
                    pos2(s.right() - 30.0, s.center().y),
                    pos2(x - c, s.center().y),
                    pos2(x, s.center().y + c),
                    pos2(x, end - c),
                    pos2(x - c, end),
                    pos2(back, end),
                ],
                side,
                look.street,
            );
            via(o, pos2(back, end), 0.75 * side, look);
        }
        let main = Rect::from_min_max(pos2(board.left(), s.top()), pos2(x - c, s.bottom()));
        let tip = main.right() + 0.5 * s.height();
        o.push(Shape::convex_polygon(
            vec![
                main.left_top(),
                pos2(main.right(), main.top()),
                pos2(tip, s.center().y),
                pos2(main.right(), main.bottom()),
                main.left_bottom(),
            ],
            look.street,
            Stroke::NONE,
        ));
    }
    if let Some(l) = h.logo {
        logo(o, l, look);
    }
    if let (Some(r), Page::Pots) = (plan.spare, page) {
        let s = Spare::new(r, u);
        chip(o, s.chip, look.epoxy, look);
        // The bands of the resistor are the area code of the district.
        resistor(o, s.resistor, s.long, DISTRICTS[KITS[kit].district as usize].3, look);
        for at in s.cans {
            can(o, at, 9.5 * u, look);
        }
    }
}

/// The few parts below the pots: a chip, a resistor and two capacitors.
pub struct Spare {
    pub chip: Rect,
    pub resistor: Pos2,
    pub long: f32,
    cans: [Pos2; 2],
}

impl Spare {
    pub fn new(r: Rect, u: f32) -> Self {
        let r = r.shrink2(vec2(9.0 * u, 0.0));
        let y = r.center().y + 1.0;
        let size = vec2((0.58 * r.width()).min(232.0 * u), 25.0 * u);
        let chip = Rect::from_min_size(pos2(r.left(), y - 0.5 * size.y), size);
        let left = pos2(chip.right() + 11.0 * u, y);
        let can = |k: f32| pos2(r.right() - (9.0 + 23.0 * k) * u, y);
        let long = (can(1.0).x - 16.0 * u - left.x).min(72.0 * u);
        Self {
            chip,
            resistor: pos2(0.5 * (left.x + can(1.0).x - 14.0 * u), y + 4.0 * u),
            long,
            cans: [can(0.0), can(1.0)],
        }
    }
}

/// Three tracks from the lugs of every pot, to the left, where they vanish
/// under the cable and the keys.
fn tracks(o: &mut Shapes, plan: &Plan, look: &Look, seed: &mut Seed, thin: f32, pitch: f32) {
    let sheet = plan.sheet.all;
    let start = plan.keys.right().min(sheet.left()) - 8.0;
    let rows: Vec<&[Seat]> = plan.pots.chunk_by(|a, b| (a.at.y - b.at.y).abs() < 1.0).collect();
    for row in rows {
        let lines = 3 * row.len();
        let low = row[0].hit.bottom() - 2.0;
        let pitch = pitch.min(0.17 * row[0].hit.height() / 3.0).max(2.6);
        // The nearest lug has the uppermost track, so that none cross.
        let top = low - pitch * (lines as f32 - 1.0);
        for (k, s) in row.iter().enumerate() {
            for lug in 0..3 {
                let n = 3 * k + lug;
                let (x, y) = (s.at.x + 0.30 * s.r * (lug as f32 - 1.0), top + pitch * n as f32);
                let c = (0.35 * s.r).min(y - s.at.y - 1.1 * s.r).max(3.0);
                wire(o, vec![pos2(start, y), pos2(x - c, y), pos2(x, y - c), pos2(x, s.at.y + s.r)], thin, look.trace);
            }
        }
        // Two that go on to the other side of the board, where there is room.
        let last = row[row.len() - 1];
        for k in (0..2).filter(|_| sheet.right() - last.at.x > 1.1 * last.r + 44.0) {
            let x = sheet.right() - (8.0 + 9.0 * k as f32 + 22.0 * seed.roll());
            let y = low - pitch * k as f32 * 3.0;
            wire(
                o,
                vec![pos2(last.at.x + 0.6 * last.r, y), pos2(x - 6.0, y), pos2(x, y - 6.0), pos2(x, y - 24.0)],
                thin,
                look.trace,
            );
            via(o, pos2(x, y - 24.0), 2.4, look);
        }
    }
}

/// A capacitor, from above.
fn can(o: &mut Shapes, at: Pos2, r: f32, look: &Look) {
    shadow(o, Rect::from_center_size(at, Vec2::splat(2.0 * r)), r, 0.5 * r, 130);
    o.push(Shape::circle_filled(at, r, look.epoxy));
    o.push(Shape::circle_filled(at, 0.80 * r, look.tin));
    for k in 0..2 {
        let way = 0.62 * r * Vec2::angled(0.5 + k as f32 * std::f32::consts::FRAC_PI_2);
        o.push(Shape::line_segment([at - way, at + way], Stroke::new(1.0_f32, look.dull)));
    }
}

/// Shapes to triangles, once.
fn keep(shapes: Shapes, px: f32) -> Arc<Mesh> {
    let mut mesh = Mesh::default();
    let mut t = Tessellator::new(1.0 / px, TessellationOptions::default(), [1, 1], vec![]);
    for s in shapes {
        t.tessellate_shape(s, &mut mesh);
    }
    Arc::new(mesh)
}

/// The board behind a district's kits in the list, cut from the same sheet.
pub fn offcut(o: &mut Shapes, r: Rect, look: &Look) {
    shadow(o, r, 3.0, 3.0, 110);
    plate(o, r, 3.0, look.lacquer);
    o.push(
        egui::epaint::RectShape::stroke(
            r.shrink(3.0),
            round(2.0),
            Stroke::new(1.0_f32, look.trace),
            StrokeKind::Inside,
        )
        .into(),
    );
}
