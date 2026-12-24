//! The panel: a drum machine with its lid off. Sixteen keys, the cable that
//! leads from them to six open pots, and a rail for what belongs to the whole
//! instrument. The circuit board is the map of the town: every kit has its
//! own, in the colour of its district.
//!
//! `plan.rs` says where things go, `board.rs` draws what stands still and
//! `parts.rs` knows what everything looks like. This file is what happens. It
//! draws only while something moves; at rest `watch.rs` wakes it when a drum
//! is struck.

mod board;
mod colour;
mod parts;
mod plan;
mod spring;
mod typeface;
mod watch;

use crate::dsp::PADS;
use crate::kits::{self, DISTRICTS, KITS, Kind};
use crate::params::{AIR, DECAY, IDS, KNOBS, LEVEL, P, PAN, TONE, TUNE, TownParams};
use crate::presets::{self, PRESETS, Preset};
use board::Page;
use colour::{Key, Look, ON_EPOXY, PRESSED, mix};
use egui::epaint::{Mesh, TextShape};
use egui::text::LayoutJob;
use egui::{
    Align2, Color32, FontId, Id, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, TextFormat, Ui,
    UiBuilder, Vec2, pos2, vec2,
};
use plan::{Label, Plan, Seat, cell, letters};
use spring::{CALM, LIVELY, QUICK, Spring};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use truce::prelude::*;
use truce_egui::{EditorUi, EguiEditor};
use typeface::{display, text};
use watch::Watch;

type Ctx = PluginContext<TownParams>;

const SIZE: (u32, u32) = (960, 640);
const MIN: (u32, u32) = (320, 380);

pub fn editor(params: Arc<TownParams>) -> Box<dyn Editor> {
    Box::new(sized(params, SIZE, Face::default()))
}

fn sized(params: Arc<TownParams>, size: (u32, u32), face: Face) -> EguiEditor<TownParams> {
    EguiEditor::with_ui(params, size, face).resizable(true).maximizable(true).min_size(MIN)
}

/// The pots of a pad: knob, name, and where it is neutral.
const RACK: [(usize, &str, f32); KNOBS] = [
    (TUNE, "Tune", 0.5),
    (DECAY, "Decay", 0.5),
    (TONE, "Tone", 0.5),
    (AIR, "Air", 0.5),
    (LEVEL, "Level", 0.8),
    (PAN, "Pan", 0.5),
];
/// The pots of the whole instrument, after the pad's.
const ALL: [(P, &str, f32); 3] = [(P::Swing, "Swing", 0.0), (P::Drift, "Drift", 0.0), (P::Volume, "Volume", 0.8)];
const POTS: usize = KNOBS + ALL.len();
/// The slide switches: which steps swing, and which notes play the pads.
const SWITCHES: [(P, [&str; 2]); 2] = [(P::Eighths, ["1/16", "1/8"]), (P::White, ["Drum map", "White keys"])];

/// Small keys, by the place of their springs.
const STEPS: usize = 0;
const TABS: usize = 2;
const LAMP: usize = 4;
const RESET: usize = 5;
const TAPE: usize = 6;
const BUTTONS: usize = 7;

/// A finger's way from one end of a pot to the other, points.
const TURN: f32 = 210.0;

/// How a key is moving.
#[derive(Clone, Copy, Default)]
struct Beat {
    down: Spring,
    chosen: Spring,
    /// The light of the last hit; 0 = gone.
    glow: f32,
}

impl Beat {
    fn strike(&mut self, force: f32) {
        self.down.x = force.max(self.down.x);
        self.glow = force.max(self.glow);
    }

    fn step(&mut self, dt: f32) -> bool {
        self.glow = if self.glow > 0.01 { self.glow * (-dt / 0.13).exp() } else { 0.0 };
        self.down.step(dt, &QUICK) | self.chosen.step(dt, &QUICK) | (self.glow > 0.0)
    }
}

/// A hit on its way through the cable: which wire, how far, how hard.
#[derive(Clone, Copy)]
struct Pulse {
    pad: usize,
    at: f32,
    force: f32,
}

#[derive(Clone, Copy, Default)]
struct Button {
    press: Spring,
    on: Spring,
}

/// What the kept drawing of the board was made for.
type Drawn = (Rect, usize, Page, u8, u32);

/// What the panel remembers from one frame to the next.
#[derive(Default)]
pub struct Face {
    pads: [Beat; PADS],
    /// Hits seen so far, pad by pad.
    seen: [u32; PADS],
    pulses: Vec<Pulse>,
    /// Where the frame around the chosen key is: column and row.
    frame: [Spring; 2],
    kit: Option<usize>,
    /// The kit before, while its board is being taken out: 1 to 0.
    before: usize,
    swap: Spring,
    light: Spring,
    list: Spring,
    shown: [Spring; POTS],
    grip: [Spring; POTS],
    /// The pot in the hand, and where it would be without its neutral place.
    held: Option<(usize, f32)>,
    slides: [Spring; 2],
    buttons: [Button; BUTTONS],
    /// The second page of a narrow sheet.
    second: bool,
    plan: Option<Plan>,
    board: Option<(Drawn, Arc<Mesh>)>,
    old: Option<Arc<Mesh>>,
    watch: Option<Watch>,
}

/// One frame: what is drawn on, and with which colours.
struct Frame<'a> {
    ui: &'a mut Ui,
    ctx: &'a Ctx,
    look: Look,
    dt: f32,
    moving: bool,
}

impl Frame<'_> {
    /// Draw a few parts.
    fn put(&self, parts: impl FnOnce(&mut parts::Shapes)) {
        let mut out = Vec::with_capacity(16);
        parts(&mut out);
        self.ui.painter().extend(out);
    }
}

fn wide(p: &Painter, s: &str, font: &FontId) -> f32 {
    p.layout_no_wrap(s.to_owned(), font.clone(), Color32::WHITE).size().x
}

/// The largest size up to `font`'s at which `s` is at most `room` wide.
fn fit(p: &Painter, s: &str, font: &FontId, room: f32) -> f32 {
    font.size * (room / wide(p, s, font).max(1.0)).clamp(0.05, 1.0)
}

/// An open angle pointing along `along`, for "before", "next" and "more".
fn chevron(p: &Painter, at: Pos2, along: Vec2, size: f32, colour: Color32) {
    let tip = at + 0.5 * size * along;
    for side in [-1.0, 1.0] {
        let end = at - 0.5 * size * along + side * size * along.rot90();
        p.line_segment([tip, end], Stroke::new(0.4 * size, colour));
        p.circle_filled(end, 0.2 * size, colour);
    }
    p.circle_filled(tip, 0.2 * size, colour);
}

/// What is on a small key.
enum Mark<'a> {
    Text(&'a str),
    Before,
    Next,
    Lamp,
}

impl EditorUi<TownParams> for Face {
    fn ui(&mut self, ui: &mut Ui, ctx: &Ctx) {
        if !typeface::ready(ui) {
            // A new window. It has something to write with in the next pass.
            ui.add_plugin(watch::NoNews);
            return;
        }
        let dt = ui.input(|i| i.stable_dt).min(0.05);
        let mut moving = self.listen(ctx);
        moving |= self.light.step(dt, &CALM) | self.swap.step(dt, &CALM) | self.list.step(dt, &QUICK);
        for s in self.frame.iter_mut().chain(&mut self.slides) {
            moving |= s.step(dt, &LIVELY);
        }
        for b in &mut self.pads {
            moving |= b.step(dt);
        }
        let all = ui.max_rect();
        if self.plan.as_ref().is_none_or(|p| p.all != all) {
            self.plan = Some(Plan::new(all));
        }
        let Some(plan) = self.plan.take() else { return };
        let kit = self.kit.unwrap_or(0);
        let mut look = Look::new(kit, self.light.x);
        self.backdrop(ui, &plan, kit, &look);
        if self.swap.x > 0.0 {
            look = look.toward(&Look::new(self.before, self.light.x), self.swap.x);
        }
        let mut f = Frame { ui, ctx, look, dt, moving };
        self.cable(&mut f, &plan);
        self.head(&mut f, &plan);
        self.keys(&mut f, &plan);
        self.sheet(&mut f, &plan);
        if plan.rail.is_some() {
            let ink = f.look.on_rail;
            self.groove(&mut f, &plan, ink);
        }
        self.plan = Some(plan);

        if f.moving {
            f.ui.ctx().request_repaint();
        }
        if !self.watch.as_ref().is_some_and(|w| w.frame(f.ui.ctx())) {
            // The first frame, or the first in another window.
            self.watch = Some(Watch::new(f.ui.ctx(), f.ctx.params()));
        }
    }
}

impl Face {
    /// What happened outside since the last frame. True if anything did.
    fn listen(&mut self, ctx: &Ctx) -> bool {
        let p = ctx.params();
        let mut news = false;
        let first = self.kit.is_none();
        for (k, hits) in p.stage.hits.iter().enumerate() {
            let n = hits.load(Ordering::Relaxed);
            if n != self.seen[k] {
                self.seen[k] = n;
                if !first {
                    let force = 0.35 + 0.65 * (n & 127) as f32 / 127.0;
                    self.pads[k].strike(force);
                    if self.pulses.len() < 96 {
                        self.pulses.push(Pulse { pad: k, at: 0.0, force });
                    }
                    news = true;
                }
            }
        }
        let kit = p.kit_index();
        if self.kit != Some(kit) {
            if let Some(before) = self.kit {
                self.before = before;
                self.swap.x = 1.0;
                self.old = self.board.take().map(|b| b.1);
            }
            self.kit = Some(kit);
            news = true;
        }
        self.light.to = f32::from(u8::from(!p.dark.load()));
        self.list.to = f32::from(u8::from(p.stage.browsing.load(Ordering::Relaxed)));
        let pad = p.pad.load() as usize % PADS;
        (self.frame[0].to, self.frame[1].to) = ((pad % 4) as f32, (pad / 4) as f32);
        for (k, b) in self.pads.iter_mut().enumerate() {
            b.chosen.to = f32::from(u8::from(k == pad));
        }
        for (s, (id, _)) in self.slides.iter_mut().zip(SWITCHES) {
            s.to = ctx.get_param(id);
        }
        if first {
            for s in [&mut self.light, &mut self.list]
                .into_iter()
                .chain(&mut self.frame)
                .chain(&mut self.slides)
                .chain(self.pads.iter_mut().map(|b| &mut b.chosen))
            {
                s.x = s.to;
            }
        }
        news
    }

    /// Put a kit or a preset on the pads. What a preset does not mention, and
    /// a kit does not have, stays: volume, the notes, and with a kit the groove.
    fn load(ctx: &Ctx, kit: usize, preset: Option<&Preset>) {
        let there = presets::loaded(kit, preset);
        let groove = [P::Swing, P::Eighths, P::Drift].into_iter().filter(|_| preset.is_some());
        for id in std::iter::once(P::Kit).chain(groove).chain(IDS.into_iter().flatten()) {
            let to = there.get_normalized(id.into()).unwrap_or(0.0);
            if (f64::from(ctx.get_param(id)) - to).abs() > 1e-5 {
                ctx.automate(id, to);
            }
        }
    }

    fn page(&self, plan: &Plan) -> Page {
        match (self.list.x > 0.5, plan.rail.is_none() && self.second) {
            (true, _) => Page::List,
            (_, true) => Page::Groove,
            _ => Page::Pots,
        }
    }

    /// The board, drawn when it changes. A new one slides in over the old.
    fn backdrop(&mut self, ui: &Ui, plan: &Plan, kit: usize, look: &Look) {
        let px = 1.0 / ui.ctx().pixels_per_point();
        let page = self.page(plan);
        let made_for = (plan.all, kit, page, (look.light * 255.0) as u8, px.to_bits());
        let mesh = match &self.board {
            Some((k, m)) if *k == made_for => m.clone(),
            _ => {
                let m = board::draw(plan, kit, page, look, px);
                self.board = Some((made_for, m.clone()));
                m
            }
        };
        let p = ui.painter();
        if self.swap.x <= 0.0 {
            self.old = None;
        }
        if let Some(old) = &self.old {
            let edge = plan.all.left() + plan.all.width() * (1.0 - self.swap.x);
            p.with_clip_rect(plan.all.with_min_x(edge)).add(Shape::Mesh(old.clone()));
            p.with_clip_rect(plan.all.with_max_x(edge)).add(Shape::Mesh(mesh));
        } else {
            p.add(Shape::Mesh(mesh));
        }
    }

    /// The wire of the chosen pad is lit from end to end, and every hit runs
    /// through its own.
    fn cable(&mut self, f: &mut Frame, plan: &Plan) {
        let Some(c) = &plan.ribbon else { return self.pulses.clear() };
        let pads = &KITS[self.kit.unwrap_or(0)].pads;
        let long = parts::length(&c.wires[0]);
        let mut out = Vec::new();
        for (k, w) in c.wires.iter().enumerate() {
            let on = self.pads[k].chosen.x.clamp(0.0, 1.0);
            if on > 0.01 {
                let lit = f.look.keys[family(pads[k].1)].lit;
                out.push(Shape::line(w.clone(), Stroke::new(3.2 * c.pitch, lit.gamma_multiply(0.22 * on))));
                out.push(Shape::line(w.clone(), Stroke::new(1.2 * c.pitch, lit.gamma_multiply(on))));
            }
        }
        for p in &mut self.pulses {
            p.at += f.dt * long / 0.8;
            let lit = f.look.keys[family(pads[p.pad].1)].lit;
            // A bright head and a tail that fades.
            for k in 0..6 {
                let (tail, strong) = (13.0 * p.force * k as f32, (1.0 - k as f32 / 6.0).powi(2));
                let s = parts::stretch(&c.wires[p.pad], p.at - tail - 13.0 * p.force, p.at - tail);
                if s.len() > 1 {
                    out.push(Shape::line(
                        s.clone(),
                        Stroke::new((1.4 + 3.0 * p.force) * c.pitch, lit.gamma_multiply(0.34 * strong)),
                    ));
                    out.push(Shape::line(
                        s,
                        Stroke::new(1.3 * c.pitch, mix(lit, Color32::WHITE, 0.75).gamma_multiply(strong)),
                    ));
                }
            }
        }
        self.pulses.retain(|p| p.at < long + 80.0);
        f.moving |= !self.pulses.is_empty();
        f.ui.painter().extend(out);
    }

    /// The name of the kit on its label, and what leads to the others.
    fn head(&mut self, f: &mut Frame, plan: &Plan) {
        let (kit, h, u) = (self.kit.unwrap_or(0), &plan.head, plan.u);
        let (k, look) = (&KITS[kit], f.look);
        let p = f.ui.painter().clone();
        let preset = presets::current(f.ctx.params());
        let (name, note) = preset.map_or((k.name, k.note), |p| (p.name, p.note));

        let (_, city, _, code) = DISTRICTS[k.district as usize];
        if let Some(c) = h.city {
            p.text(
                c.left_center(),
                Align2::LEFT_CENTER,
                city,
                display(fit(&p, city, &display(15.0), c.width())),
                look.print,
            );
        }
        if let Some(s) = h.street {
            // The street has the name of its district at one end, and what
            // there is to say about the address at the other.
            let size = 0.70 * s.height();
            let end = s.right() - 2.2 * s.height();
            let x = h.tape.left().max(s.left() + 8.0);
            let room = end - x - 24.0 - wide(&p, city, &display(size));
            let both = fit(&p, note, &text(size), room) > 0.8 * size;
            if both {
                p.text(pos2(end, s.center().y), Align2::RIGHT_CENTER, city, display(size), look.on_street);
            }
            let x = if both { x } else { s.left() + 4.0 };
            let size = fit(&p, note, &text(size), if both { room } else { end - x });
            p.text(pos2(x, s.center().y), Align2::LEFT_CENTER, note, text(size), look.on_street);
        }
        if let (Some(r), Page::Pots) = (plan.spare, self.page(plan)) {
            let s = board::Spare::new(r, u);
            let words = "64 modes, 24 bands, no samples";
            let size = fit(&p, words, &text(0.52 * s.chip.height()), s.chip.width() - 20.0);
            p.text(s.chip.center() + vec2(3.0, 0.0), Align2::CENTER_CENTER, words, text(size), ON_EPOXY);
            p.text(
                s.resistor - vec2(0.0, 0.15 * s.long),
                Align2::CENTER_BOTTOM,
                format!("R{code}"),
                text((10.5 * u).max(10.0)),
                look.soft,
            );
        }

        // The label is a button: it opens the directory.
        let letters = |size: f32| {
            let format = TextFormat {
                font_id: display(size),
                color: PRESSED,
                extra_letter_spacing: 0.055 * size,
                ..Default::default()
            };
            p.layout_job(LayoutJob::single_section(name.to_uppercase(), format))
        };
        let size = 0.62 * h.tape.height();
        let spare = 2.05 * size;
        let galley = letters(size);
        let galley = if galley.size().x + spare > h.tape.width() {
            letters(size * (h.tape.width() - spare) / galley.size().x)
        } else {
            galley
        };
        let long = galley.size().x + spare;
        let x = if h.left { h.tape.left() } else { h.tape.center().x - 0.5 * long };
        let r = Rect::from_min_size(pos2(x, h.tape.top() + 0.05 * h.tape.height()), vec2(long, 0.9 * h.tape.height()));
        let resp =
            f.ui.interact(r.union(h.tape.shrink2(vec2(0.2 * h.tape.width(), 0.0))), Id::unique("tape"), Sense::click());
        let b = &mut self.buttons[TAPE];
        b.press.to = f32::from(u8::from(resp.is_pointer_button_down_on()));
        b.on.to = f32::from(u8::from(resp.hovered()));
        f.moving |= b.press.step(f.dt, &QUICK) | b.on.step(f.dt, &QUICK);
        if resp.clicked() {
            f.ctx.params().stage.browsing.fetch_xor(true, Ordering::Relaxed);
            f.moving = true;
        }
        // A new one is stuck on from the right.
        let r = r.translate(vec2(34.0 * self.swap.x, 1.5 * b.press.x));
        let fill = mix(look.tape, PRESSED, 0.10 * b.on.x);
        f.put(|o| parts::tape(o, r, fill));
        let left = pos2(r.left() + 0.42 * size, r.center().y - 0.5 * galley.size().y + 0.02 * size);
        p.add(
            TextShape::new(left + vec2(0.0, 1.2), galley.clone(), PRESSED)
                .with_override_text_color(Color32::from_black_alpha(110)),
        );
        p.galley(left, galley, PRESSED);
        let along = Vec2::angled((0.5 - self.list.x) * std::f32::consts::PI);
        chevron(&p, pos2(r.right() - 0.75 * size, r.center().y), along, 0.24 * size, PRESSED);

        let before = self.button(f, h.steps[0], STEPS, false, &Mark::Before).clicked();
        let next = self.button(f, h.steps[1], STEPS + 1, false, &Mark::Next).clicked();
        if before || next {
            Self::load(f.ctx, kits::walk(kit, if next { 1 } else { -1 }), None);
        }
        if self.button(f, h.lamp, LAMP, false, &Mark::Lamp).clicked() {
            let d = &f.ctx.params().dark;
            d.store(!d.load());
            f.moving = true;
        }
    }

    /// Four rows of four, the first at the bottom left.
    fn keys(&mut self, f: &mut Frame, plan: &Plan) {
        let params = f.ctx.params().clone();
        let kit = self.kit.unwrap_or(0);
        let white = params.white.value();
        let p = f.ui.painter().clone();
        let size = cell(plan.keys, 0).size();
        let small = size.x.min(size.y);
        let (gap, radius, travel) =
            ((0.032 * small).max(2.0), (0.085 * small).clamp(4.0, 12.0), (0.075 * small).clamp(3.5, 10.0));

        // A line on the board around the chosen key. It glides.
        let (first, col, row) = (cell(plan.keys, 0), self.frame[0].x, self.frame[1].x);
        let ring = first.translate(vec2(col * size.x, -row * size.y)).shrink(0.4 * gap);
        p.rect_stroke(
            ring,
            parts::round(radius + gap),
            Stroke::new((0.022 * small).clamp(1.6, 3.0), PRESSED),
            StrokeKind::Inside,
        );

        for k in 0..PADS {
            let (name, kind) = KITS[kit].pads[k];
            let r = cell(plan.keys, k);
            let resp = f.ui.interact(r, Id::unique(("pad", k)), Sense::click_and_drag());
            let held = resp.is_pointer_button_down_on();
            if let Some(to) =
                resp.interact_pointer_pos().filter(|_| held && f.ui.input(|i| i.pointer.primary_pressed()))
            {
                // Loud in the middle, soft at the rim.
                let far = (2.0 * (to - r.center()) / r.size()).length().min(1.0);
                params.stage.force.store((127.0 - 92.0 * far * far) as u32, Ordering::Relaxed);
                params.stage.knock.fetch_or(1 << k, Ordering::Relaxed);
                params.pad.store(k as u32);
                f.moving = true;
            }
            let b = &mut self.pads[k];
            b.down.to = if held { 1.0 } else { 0.42 * b.chosen.to };
            f.moving |= b.down.x != b.down.to;

            let key = &f.look.keys[family(kind)];
            let face = if resp.hovered() { mix(key.face, Color32::WHITE, 0.10) } else { key.face };
            let key = Key { face, ..*key };
            let mut out = Vec::with_capacity(16);
            let face = parts::key(&mut out, r.shrink(gap), b.down.x, radius, travel, &key);
            let pad = (0.085 * small).max(4.5);
            let led = (0.034 * small).clamp(1.8, 4.0);
            parts::led(
                &mut out,
                pos2(face.right() - pad - 0.6 * led, face.top() + pad + 0.8 * led),
                led,
                f.look.lamp,
                b.glow.max(0.32 * b.chosen.x),
            );
            p.extend(out);

            // The note at the top, the name at the bottom, in two lines if
            // one is too long.
            let room = face.width() - 1.9 * pad;
            let size = (0.150 * small + 1.5).clamp(10.5, 21.0);
            let lines: Vec<&str> =
                if fit(&p, name, &text(size), room) < 0.92 * size { name.split(' ').collect() } else { vec![name] };
            let size = lines.iter().map(|l| fit(&p, l, &text(size), room)).fold(size, f32::min);
            for (i, line) in lines.iter().rev().enumerate() {
                p.text(
                    pos2(face.left() + pad, face.bottom() - 0.72 * pad - i as f32 * 1.08 * size),
                    Align2::LEFT_BOTTOM,
                    line,
                    text(size),
                    key.ink,
                );
            }
            if let Some(n) = kits::note_of(k, white, kit) {
                p.text(
                    pos2(face.left() + pad, face.top() + 0.62 * pad),
                    Align2::LEFT_TOP,
                    note_name(n),
                    text((0.76 * size).max(9.5)),
                    mix(key.face, key.ink, 0.68),
                );
            }
        }
    }

    /// The chosen pad's pots, or the directory; in a narrow window the
    /// instrument's own controls too, on a second page.
    fn sheet(&mut self, f: &mut Frame, plan: &Plan) {
        let page = self.page(plan);
        if page == Page::List {
            return self.directory(f, plan);
        }
        let s = &plan.sheet;
        let params = f.ctx.params().clone();
        let pad = params.pad.load() as usize % PADS;
        let name = KITS[self.kit.unwrap_or(0)].pads[pad].0;

        // Put back what was turned.
        let touched = page == Page::Pots && params.touched(pad) && s.reset.width() > 0.0;
        let b = &mut self.buttons[RESET];
        b.on.to = f32::from(u8::from(touched));
        let there = b.on.x.clamp(0.0, 1.0);
        if there > 0.02 || touched {
            let r = Rect::from_min_max(
                pos2(s.reset.right() - s.reset.width() * there.max(0.25), s.reset.top()),
                s.reset.max,
            );
            if self.button(f, r, RESET, touched, &Mark::Text(if there > 0.7 { "Reset" } else { "" })).clicked() {
                for (knob, _, neutral) in RACK {
                    let id = IDS[pad][knob];
                    if (f.ctx.get_param(id) - neutral).abs() > 1e-4 {
                        f.ctx.automate(id, f64::from(neutral));
                    }
                }
            }
        }
        let title = s.title.with_max_x(s.title.right() - (s.reset.width() + 8.0) * there);
        if plan.rail.is_none() {
            let row = Rect::from_center_size(title.center(), vec2(title.width(), title.height().min(34.0)));
            let (a, b) = (wide(f.ui.painter(), name, &text(14.0)), wide(f.ui.painter(), "Groove", &text(14.0)));
            let split = row.left() + a + 0.5 * (row.width() - 5.0 - a - b);
            for (k, (r, s)) in
                [(row.with_max_x(split), name), (row.with_min_x(split + 5.0), "Groove")].into_iter().enumerate()
            {
                if self.button(f, r, TABS + k, self.second == (k == 1), &Mark::Text(s)).clicked() {
                    self.second = k == 1;
                    f.moving = true;
                }
            }
        } else {
            let p = f.ui.painter();
            let size = fit(p, name, &display((25.0 * plan.u).clamp(19.0, 34.0)), title.width());
            p.text(title.left_center(), Align2::LEFT_CENTER, name, display(size), f.look.print);
        }
        let ink = f.look.print;
        if page == Page::Groove {
            return self.groove(f, plan, ink);
        }
        for (k, seat) in plan.pots.iter().enumerate() {
            self.pot(f, seat, k, ink);
        }
    }

    /// What belongs to the whole instrument.
    fn groove(&mut self, f: &mut Frame, plan: &Plan, ink: Color32) {
        for (k, seat) in plan.groove.iter().enumerate() {
            self.pot(f, seat, KNOBS + k, ink);
        }
        for (k, r) in plan.slides.iter().enumerate() {
            self.switch(f, *r, k, ink);
        }
    }

    /// Everybody in town: the kits as chips on their district's board, the
    /// presets on tape.
    fn directory(&mut self, f: &mut Frame, plan: &Plan) {
        let r = plan.sheet.all.with_max_y(plan.rail.map_or(plan.all.bottom(), |b| b.top()) - 6.0);
        let current = self.kit.unwrap_or(0);
        let chosen = presets::current(f.ctx.params()).map(|p| p.name);
        let light = self.light.x;
        // It opens where the current kit is.
        let opening = self.list.x < 1.0;
        let mut picked: Option<(usize, Option<&Preset>)> = None;
        f.ui.scope_builder(UiBuilder::new().max_rect(r), |ui| {
            egui::ScrollArea::vertical()
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(ui, |ui| {
                    ui.set_width(r.width());
                    let p = ui.painter().clone();
                    let start = ui.max_rect().min;
                    let (inside, font) = (11.0, text(13.5));
                    let (high, step) = (24.0, 35.0);
                    let mut y = start.y;
                    for (district, title, about, _) in DISTRICTS {
                        let kits = || KITS.iter().enumerate().filter(move |(_, k)| k.district == district);
                        let look = Look::new(kits().next().map_or(0, |k| k.0), light);
                        // First where everything goes, then the board under it.
                        let mut places = Vec::new();
                        let (mut x, top) = (start.x + inside, y + 32.0);
                        y = top;
                        let mut seat = |name: &str, new_line: bool, y: &mut f32| {
                            let w = wide(&p, name, &font) + 25.0;
                            if new_line || x + w > start.x + r.width() - inside {
                                (x, *y) = (start.x + inside, *y + step);
                            }
                            x += w + 8.0;
                            Rect::from_min_size(pos2(x - w - 8.0, *y), vec2(w, high))
                        };
                        for (k, kit) in kits() {
                            places.push((seat(kit.name, false, &mut y), k, None));
                        }
                        for (i, q) in PRESETS.iter().filter(|q| KITS[q.kit()].district == district).enumerate() {
                            places.push((seat(q.name, i == 0, &mut y), q.kit(), Some(q)));
                        }
                        let end = y + high + inside;
                        let mut out = Vec::new();
                        board::offcut(
                            &mut out,
                            Rect::from_min_max(pos2(start.x, top - 32.0), pos2(start.x + r.width(), end)),
                            &look,
                        );
                        p.extend(out);
                        let t = p.text(
                            pos2(start.x + inside, top - 24.0),
                            Align2::LEFT_TOP,
                            title,
                            display(15.5),
                            look.print,
                        );
                        let size = fit(&p, about, &text(12.0), start.x + r.width() - inside - t.right() - 8.0);
                        p.text(t.right_bottom() + vec2(8.0, -0.8), Align2::LEFT_BOTTOM, about, text(size), look.soft);
                        for (place, k, preset) in places {
                            let on = k == current && preset.map(|q| q.name) == chosen;
                            if opening && on {
                                ui.scroll_to_rect(place.expand(46.0), None);
                            }
                            let resp = ui.interact(
                                place.expand(3.0),
                                Id::unique(("place", k, preset.map(|q| q.name))),
                                Sense::click(),
                            );
                            let name = preset.map_or(KITS[k].name, |q| q.name);
                            let mut out = Vec::new();
                            let fill = if preset.is_some() { look.tape } else { look.epoxy };
                            let fill = mix(
                                fill,
                                Color32::WHITE,
                                if resp.is_pointer_button_down_on() {
                                    0.22
                                } else if resp.hovered() {
                                    0.12
                                } else {
                                    0.0
                                },
                            );
                            if preset.is_some() {
                                parts::tape(&mut out, place, fill)
                            } else {
                                parts::chip(&mut out, place, fill, &look)
                            }
                            parts::led(
                                &mut out,
                                pos2(place.right() - 8.0, place.top() + 7.5),
                                2.4,
                                look.lamp,
                                f32::from(u8::from(on)),
                            );
                            p.extend(out);
                            let ink = if on || preset.is_some() { PRESSED } else { ON_EPOXY };
                            p.text(
                                pos2(place.left() + 9.0, place.center().y),
                                Align2::LEFT_CENTER,
                                name,
                                font.clone(),
                                ink,
                            );
                            if resp.clicked() {
                                picked = Some((k, preset));
                            }
                        }
                        y = end + 9.0;
                    }
                    ui.allocate_space(vec2(r.width(), y - start.y));
                });
        });
        if let Some((k, preset)) = picked {
            Self::load(f.ctx, k, preset);
            f.moving = true;
        }
    }

    /// A small key: down while pressed, half down while on.
    fn button(&mut self, f: &mut Frame, r: Rect, slot: usize, on: bool, mark: &Mark) -> Response {
        let resp = f.ui.interact(r, Id::unique(("button", slot)), Sense::click());
        let b = &mut self.buttons[slot];
        b.press.to = f32::from(u8::from(resp.is_pointer_button_down_on()));
        b.on.to = f32::from(u8::from(on));
        f.moving |= b.press.step(f.dt, &QUICK) | b.on.step(f.dt, &QUICK);
        let (g, h) = (&f.look.grey, r.height());
        // The page that is open has its key down; "Reset" is only there or not.
        let depth = b.press.x.max(if slot == RESET { 0.0 } else { 0.55 * b.on.x });
        let mut face =
            if slot == TABS || slot == TABS + 1 { mix(mix(g.face, g.side, 0.30), g.face, b.on.x) } else { g.face };
        if resp.hovered() {
            face = mix(face, Color32::WHITE, 0.14);
        }
        let mut out = Vec::with_capacity(8);
        let face = parts::key(
            &mut out,
            r.shrink(1.0),
            depth,
            (0.13 * h).clamp(3.0, 7.0),
            (0.10 * h).clamp(2.5, 6.0),
            &Key { face, ..*g },
        );
        let p = f.ui.painter().clone();
        p.extend(out);
        let c = face.center();
        match mark {
            Mark::Text(s) => {
                let size = fit(&p, s, &text((0.42 * h).clamp(12.5, 15.0)), r.width() - 10.0);
                p.text(c, Align2::CENTER_CENTER, s, text(size), g.ink);
            }
            Mark::Before => chevron(&p, c, -Vec2::X, 0.15 * h, g.ink),
            Mark::Next => chevron(&p, c, Vec2::X, 0.15 * h, g.ink),
            // Off, the lamp is a moon; on, its shadow leaves and rays come out.
            Mark::Lamp => {
                let (u, d) = (0.023 * h, self.light.x);
                p.circle_filled(c, (10.5 - 3.8 * d) * u, g.ink);
                p.circle_filled(c + vec2(5.0 + 14.0 * d, -3.8 - 11.0 * d) * u, 9.0 * u * (1.0 - d), g.face);
                for k in 0..8 {
                    let way = Vec2::angled(k as f32 * std::f32::consts::FRAC_PI_4 + 0.8 * d);
                    p.line_segment([c + 9.6 * u * d * way, c + 13.4 * u * d * way], Stroke::new(2.4 * u * d, g.ink));
                }
            }
        }
        resp
    }

    /// A slide switch between its two names; a name goes to its own side.
    fn switch(&mut self, f: &mut Frame, r: Rect, k: usize, ink: Color32) {
        let (id, names) = SWITCHES[k];
        let on = f.ctx.get_param(id) > 0.5;
        let resp = f.ui.interact(r, Id::unique(("switch", k)), Sense::click());
        let p = f.ui.painter().clone();
        let h = (0.52 * r.height()).clamp(16.0, 23.0);
        let body = vec2(1.9 * h, h);
        let size = (0.34 * r.height()).clamp(12.0, 15.0);
        let room = r.width() - body.x - 20.0;
        let both = wide(&p, names[0], &text(size)) + wide(&p, names[1], &text(size));
        let size = size * (room / both).clamp(0.5, 1.0);
        let [a, b] = names.map(|n| wide(&p, n, &text(size)));
        let left = r.center().x - 0.5 * (a + b + body.x + 14.0);
        let place = Rect::from_min_size(pos2(left + a + 7.0, r.center().y - 0.5 * h), body);
        if resp.clicked() {
            let to = resp.interact_pointer_pos().map_or(!on, |to| {
                if to.x < place.left() {
                    false
                } else if to.x > place.right() {
                    true
                } else {
                    !on
                }
            });
            if to != on {
                f.ctx.automate(id, f64::from(u8::from(to)));
                f.moving = true;
            }
        }
        f.put(|o| parts::slide(o, place, self.slides[k].x, &f.look));
        let ground = if ink == f.look.print { f.look.lacquer } else { f.look.rail };
        for (n, x, lit) in [(names[0], left, !on), (names[1], place.right() + 7.0, on)] {
            p.text(
                pos2(x, r.center().y),
                Align2::LEFT_CENTER,
                n,
                text(size),
                if lit { ink } else { mix(ink, ground, 0.34) },
            );
        }
    }

    /// A pot with its name and value. Slots 0..6 are the chosen pad's, then
    /// the instrument's.
    fn pot(&mut self, f: &mut Frame, s: &Seat, slot: usize, ink: Color32) {
        let ctx = f.ctx;
        let pad = ctx.params().pad.load() as usize % PADS;
        let ((id, name, neutral), lit) = if slot < KNOBS {
            let (knob, name, neutral) = RACK[slot];
            ((IDS[pad][knob], name, neutral), f.look.keys[family(KITS[self.kit.unwrap_or(0)].pads[pad].1)].lit)
        } else {
            (ALL[slot - KNOBS], f.look.neon)
        };
        let resp = f.ui.interact(s.hit, Id::unique(("pot", slot)), Sense::click_and_drag());
        let now = ctx.get_param(id);
        let down = resp.is_pointer_button_down_on();
        if down && self.held.is_none_or(|h| h.0 != slot) {
            self.held = Some((slot, now));
            ctx.begin_edit(id);
        }
        let mut set = now;
        if let Some((_, raw)) = self.held.as_mut().filter(|h| down && h.0 == slot) {
            let (way, fine) = f.ui.input(|i| (i.pointer.delta(), i.modifiers.shift));
            *raw = (*raw + (way.x - way.y) / if fine { 10.0 * TURN } else { TURN }).clamp(0.0, 1.0);
            // The neutral place holds on a little.
            set = if !fine && (*raw - neutral).abs() < 0.018 { neutral } else { *raw };
            if (set - now).abs() > 1e-6 && way != Vec2::ZERO {
                ctx.set_param(id, f64::from(set));
            } else {
                set = now;
            }
        }
        if !down && self.held.is_some_and(|h| h.0 == slot) {
            self.held = None;
            ctx.end_edit(id);
        }
        if resp.double_clicked() {
            set = neutral;
            self.held = None;
            ctx.automate(id, f64::from(neutral));
        }
        if resp.hovered() {
            let roll = f.ui.input(|i| i.smooth_scroll_delta.y);
            if roll != 0.0 {
                set = (now + roll * 0.0008).clamp(0.0, 1.0);
                ctx.automate(id, f64::from(set));
            }
        }

        // Pads and kits change under the pots: they turn there by themselves.
        let v = &mut self.shown[slot];
        v.to = set;
        if down || v.x == 0.0 {
            *v = Spring::at(set);
        }
        self.grip[slot].to = f32::from(u8::from(down));
        f.moving |= v.step(f.dt, &QUICK) | self.grip[slot].step(f.dt, &QUICK);
        let (v, grip) = (self.shown[slot].x.clamp(0.0, 1.0), self.grip[slot].x.clamp(0.0, 1.0));
        f.put(|o| parts::wiper(o, s.at, s.r, parts::Turned { v, neutral, lit, grip }, &f.look));

        let p = f.ui.painter();
        let (value, busy) = (ctx.format_param(id), down || (set - neutral).abs() > 1e-3);
        let ground = if ink == f.look.print { f.look.lacquer } else { f.look.rail };
        let soft = mix(ink, ground, if busy { 0.0 } else { 0.22 });
        let size = letters(s.r);
        match s.label {
            Label::Below(lines) => {
                let top = s.at.y + 1.16 * s.r + 4.0;
                let put = |s_: &str, line: usize, colour: Color32| {
                    let size = fit(p, s_, &text(size), s.hit.width() - 4.0);
                    p.text(
                        pos2(s.at.x, top + (line as f32 + 0.5) * 1.18 * size),
                        Align2::CENTER_CENTER,
                        s_,
                        text(size),
                        colour,
                    );
                };
                if lines == 2 {
                    put(name, 0, ink);
                    put(&value, 1, soft);
                } else {
                    let [a, b] = [name, &value].map(|s_| wide(p, s_, &text(size)));
                    let gap = 0.45 * size;
                    if a + gap + b < s.hit.width() - 4.0 {
                        let (x, y) = (s.at.x - 0.5 * (a + gap + b), top + 0.59 * size);
                        p.text(pos2(x, y), Align2::LEFT_CENTER, name, text(size), ink);
                        p.text(pos2(x + a + gap, y), Align2::LEFT_CENTER, &value, text(size), soft);
                    } else {
                        // Where only one of them fits, the name gives way to
                        // a value that is not the neutral one.
                        put(if busy { &value } else { name }, 0, ink);
                    }
                }
            }
            Label::Beside => {
                let x = s.at.x + 1.34 * s.r;
                let room = s.hit.right() - x - 2.0;
                let size = (0.52 * s.r + 3.0).clamp(11.5, 16.0);
                for (s_, up, colour) in [(name, -0.56, ink), (value.as_str(), 0.60, soft)] {
                    p.text(
                        pos2(x, s.at.y + up * 1.1 * size),
                        Align2::LEFT_CENTER,
                        s_,
                        text(fit(p, s_, &text(size), room)),
                        colour,
                    );
                }
            }
        }
    }
}

/// Families of drums: skins, metal, toms and hand drums, small things.
fn family(kind: Kind) -> usize {
    match kind {
        Kind::Kick | Kind::Snare | Kind::Rim | Kind::Clap => 0,
        Kind::Closed | Kind::Open | Kind::Crash | Kind::Ride => 1,
        Kind::Tom | Kind::Conga => 2,
        Kind::Bell | Kind::Jingle | Kind::Shaker | Kind::Clave => 3,
    }
}

fn note_name(n: u8) -> String {
    const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    format!("{}{}", NAMES[usize::from(n % 12)], i32::from(n / 12) - 2)
}

#[cfg(test)]
mod tests {
    use super::plan::tests::ROOMS;
    use super::*;
    use std::time::Duration;
    use truce_core::editor::{ClosureBridge, PluginContext as Context};

    /// The panel with a mouse and a clock, and nobody in front of it.
    struct Bench {
        params: Arc<TownParams>,
        ctx: Ctx,
        egui: egui::Context,
        face: Face,
        size: Vec2,
        time: f64,
        held: egui::Modifiers,
        /// When the last frame asked for the next one.
        next: Duration,
    }

    impl Bench {
        fn new(w: f32, h: f32) -> Self {
            let params = Arc::new(TownParams::new());
            let (set, get, plain, words) = (params.clone(), params.clone(), params.clone(), params.clone());
            let ctx = Context::from_closures(
                ClosureBridge {
                    begin_edit: Box::new(|_| {}),
                    set_param: Box::new(move |id, v| set.set_normalized(id, v)),
                    end_edit: Box::new(|_| {}),
                    request_resize: Box::new(|_, _| false),
                    get_param: Box::new(move |id| get.get_normalized(id).unwrap()),
                    get_param_plain: Box::new(move |id| plain.get_plain(id).unwrap()),
                    format_param: Box::new(move |id| words.format_value(id, words.get_plain(id).unwrap()).unwrap()),
                    get_meter: Box::new(|_| 0.0),
                    get_state: Box::new(Vec::new),
                    set_state: Box::new(|_| {}),
                    transport: Box::new(|| None),
                },
                params.clone(),
            )
            .with_params(params.clone());
            let mut b = Self {
                params,
                ctx,
                egui: egui::Context::default(),
                face: Face::default(),
                size: vec2(w, h),
                time: 0.0,
                held: egui::Modifiers::default(),
                next: Duration::ZERO,
            };
            b.wait(1.0);
            b
        }

        fn frame(&mut self, mut events: Vec<egui::Event>) -> Vec<egui::epaint::ClippedShape> {
            self.time += 1.0 / 60.0;
            // As the framework does it.
            events.push(egui::Event::ModifiersChanged(self.held));
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                time: Some(self.time),
                focused: true,
                events,
                ..Default::default()
            };
            let mut out = self.egui.run_ui(input, |ui| self.face.ui(ui, &self.ctx));
            // The letters would go to a graphics card now. There is none.
            out.textures_delta.clear();
            self.next = out.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
            out.shapes
        }

        fn wait(&mut self, seconds: f64) {
            for _ in 0..(seconds * 60.0) as usize {
                self.frame(vec![]);
            }
        }

        fn press(&mut self, pos: Pos2, pressed: bool) {
            self.frame(vec![egui::Event::PointerMoved(pos)]);
            self.frame(vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            }]);
        }

        fn click(&mut self, pos: Pos2) {
            self.press(pos, true);
            self.press(pos, false);
            // Far enough apart not to be a double click.
            self.wait(0.5);
        }

        fn plan(&self) -> Plan {
            Plan::new(Rect::from_min_size(Pos2::ZERO, self.size))
        }

        fn png(&mut self, path: &std::path::Path) {
            let face = std::mem::take(&mut self.face);
            let mut e = sized(self.params.clone(), (self.size.x as u32, self.size.y as u32), face);
            e.set_scale_factor(2.0);
            let (px, w, h) = e.screenshot(self.params.clone()).expect("no GPU here, not even a software one");
            truce_test::save_png(path, &px, w, h);
        }
    }

    #[test]
    fn a_pad_is_chosen_and_struck_harder_in_the_middle() {
        for (w, h) in ROOMS {
            let mut b = Bench::new(w, h);
            let keys = b.plan().keys;
            for k in 0..PADS {
                b.click(cell(keys, k).center());
                assert_eq!(b.params.pad.load(), k as u32);
                assert_eq!(b.params.stage.knock.swap(0, Ordering::Relaxed), 1 << k, "{w}x{h}: pad {k}");
                assert_eq!(b.params.stage.force.load(Ordering::Relaxed), 127);
            }
            let c = cell(keys, 5);
            b.click(c.center() + vec2(0.38 * c.width(), 0.0));
            let soft = b.params.stage.force.load(Ordering::Relaxed);
            assert!((30..100).contains(&soft), "{soft}");
        }
    }

    /// Every pot turns its own parameter and no other, wherever it stands:
    /// up is more, and it goes home on a double click.
    #[test]
    fn every_pot_turns_what_is_written_under_it() {
        for (w, h) in ROOMS {
            let mut b = Bench::new(w, h);
            let plan = b.plan();
            b.params.pad.store(6);
            let mut seats: Vec<(Seat, P, f32, bool)> =
                plan.pots.iter().zip(RACK).map(|(s, (k, _, n))| (*s, IDS[6][k], n, false)).collect();
            seats.extend(plan.groove.iter().zip(ALL).map(|(s, (id, _, n))| (*s, id, n, plan.rail.is_none())));
            for (seat, id, neutral, second) in seats {
                b.face.second = second;
                b.wait(0.5);
                let all = |b: &Bench| b.params.collect_values().1;
                let before = all(&b);
                let get = |b: &Bench| b.params.get_normalized(id.into()).unwrap() as f32;
                assert!((get(&b) - neutral).abs() < 1e-3);
                // From the middle down by a quarter turn and a little more.
                let up = if neutral > 0.7 { 60.0 } else { -60.0 };
                b.press(seat.at, true);
                for k in 1..=6 {
                    b.frame(vec![egui::Event::PointerMoved(seat.at + vec2(0.0, up * k as f32 / 6.0))]);
                }
                b.press(seat.at + vec2(0.0, up), false);
                let moved = get(&b) - neutral;
                assert!((moved + up / TURN).abs() < 0.03, "{w}x{h} {id:?}: {moved}");
                assert_eq!(all(&b).iter().zip(&before).filter(|(a, b)| a != b).count(), 1, "{w}x{h} {id:?}");
                b.wait(0.5);
                for _ in 0..2 {
                    b.press(seat.at, true);
                    b.press(seat.at, false);
                }
                assert!((get(&b) - neutral).abs() < 1e-6, "{w}x{h} {id:?}");
                b.wait(0.5);
            }
        }
    }

    #[test]
    fn a_pot_holds_on_to_its_neutral_place_and_shift_is_fine() {
        let mut b = Bench::new(960.0, 640.0);
        let at = b.plan().pots[0].at;
        let tune = |b: &Bench| b.params.get_plain(IDS[0][TUNE].into()).unwrap();
        b.press(at, true);
        b.frame(vec![egui::Event::PointerMoved(at - vec2(0.0, 3.0))]);
        assert_eq!(tune(&b), 0.0);
        b.frame(vec![egui::Event::PointerMoved(at - vec2(0.0, 40.0))]);
        assert!(tune(&b) > 4.0, "{}", tune(&b));
        b.press(at - vec2(0.0, 40.0), false);
        b.wait(0.5);
        let before = tune(&b);
        b.press(at, true);
        b.held = egui::Modifiers { shift: true, ..Default::default() };
        b.frame(vec![egui::Event::PointerMoved(at - vec2(0.0, 40.0))]);
        let step = tune(&b) - before;
        assert!((0.2..0.8).contains(&step), "{step}");
    }

    #[test]
    fn reset_puts_the_pad_back_and_leaves_the_others() {
        for (w, h) in ROOMS {
            let mut b = Bench::new(w, h);
            let reset = b.plan().sheet.reset;
            if reset.width() < 1.0 {
                continue;
            }
            b.params.set_plain(IDS[0][LEVEL].into(), -7.0);
            b.params.set_plain(IDS[0][AIR].into(), 0.5);
            b.params.set_plain(IDS[1][PAN].into(), 0.5);
            b.wait(0.6);
            b.click(reset.center());
            assert!(!b.params.touched(0) && b.params.touched(1), "{w}x{h}");
        }
    }

    #[test]
    fn the_arrows_walk_through_every_kit() {
        for (w, h) in [ROOMS[0], (320.0, 480.0), (375.0, 812.0), (852.0, 393.0)] {
            let mut b = Bench::new(w, h);
            let [before, next] = b.plan().head.steps.map(|r| r.center());
            b.params.set_plain(P::Swing.into(), 0.6);
            let mut at = 0;
            for _ in 0..KITS.len() {
                // What was turned belongs to the kit and leaves with it.
                b.params.set_plain(IDS[3][DECAY].into(), 0.5);
                b.click(next);
                at = kits::walk(at, 1);
                assert_eq!(b.params.kit_index(), at);
                assert!((0..PADS).all(|p| !b.params.touched(p)));
            }
            assert_eq!(at, 0);
            b.click(before);
            assert_eq!(b.params.kit_index(), kits::walk(0, -1));
            // What belongs to the instrument stays.
            assert!((b.params.get_plain(P::Swing.into()).unwrap() - 0.6).abs() < 1e-3);
        }
    }

    #[test]
    fn the_directory_has_everybody_in_town() {
        for (w, h) in [ROOMS[0], (320.0, 480.0), (820.0, 1180.0)] {
            let mut b = Bench::new(w, h);
            let plan = b.plan();
            b.params.set_plain(P::Kit.into(), (KITS.len() - 1) as f64);
            b.click(plan.head.tape.center());
            assert!(b.params.stage.browsing.load(Ordering::Relaxed));
            b.wait(0.5);
            let sheet = plan.sheet.all;
            let roll = |b: &mut Bench, y: f32| {
                b.frame(vec![egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: vec2(0.0, y),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers: egui::Modifiers::default(),
                }]);
                b.wait(0.3);
            };
            // It opened where the current kit is, the last: roll through it
            // from the top and press everywhere.
            b.frame(vec![egui::Event::PointerMoved(sheet.center())]);
            roll(&mut b, 4000.0);
            let (mut kits, mut presets) = (std::collections::HashSet::new(), std::collections::HashSet::new());
            for _ in 0..(1100.0 / sheet.height()) as usize + 8 {
                for y in (sheet.top() as i32 + 12..sheet.bottom() as i32 - 12).step_by(16) {
                    for x in (sheet.left() as i32 + 20..sheet.right() as i32 - 20).step_by(48) {
                        b.press(pos2(x as f32, y as f32), true);
                        b.press(pos2(x as f32, y as f32), false);
                        match presets::current(&b.params) {
                            Some(p) => presets.insert(p.name),
                            None => kits.insert(KITS[b.params.kit_index()].name),
                        };
                    }
                }
                roll(&mut b, -0.45 * sheet.height());
            }
            assert_eq!((kits.len(), presets.len()), (KITS.len(), PRESETS.len()), "{w}x{h}");
            b.click(plan.head.tape.center());
            assert!(!b.params.stage.browsing.load(Ordering::Relaxed));
        }
    }

    #[test]
    fn the_lamp_and_the_switches() {
        for (w, h) in ROOMS {
            let mut b = Bench::new(w, h);
            let plan = b.plan();
            b.click(plan.head.lamp.center());
            assert!(b.params.dark.load());
            b.click(plan.head.lamp.center());
            assert!(!b.params.dark.load());
            b.face.second = plan.rail.is_none();
            b.wait(0.3);
            for (r, (id, _)) in plan.slides.iter().zip(SWITCHES) {
                let on = |b: &Bench| b.params.get_plain(id.into()).unwrap() > 0.5;
                // A word goes to its own side, however often it is pressed.
                for (share, to) in [(0.88, true), (0.88, true), (0.12, false), (0.12, false)] {
                    b.click(pos2(r.left() + share * r.width(), r.center().y));
                    assert_eq!(on(&b), to, "{w}x{h} {id:?}");
                }
            }
        }
    }

    /// Drawing costs nothing when nothing happens: everything comes to rest,
    /// and no other frame is asked for. A hit wakes the panel.
    #[test]
    fn the_panel_comes_to_rest_and_wakes_on_a_hit() {
        for (w, h) in ROOMS {
            let mut b = Bench::new(w, h);
            b.params.set_plain(P::Kit.into(), 20.0);
            for k in 0..PADS {
                b.params.stage.note(k, 127);
            }
            b.frame(vec![]);
            assert_eq!(b.next, Duration::ZERO);
            b.wait(2.5);
            // The thread that looks goes by the real clock, and on a busy
            // machine it may be late with its news of the last hit.
            let (t, mut quiet) = (std::time::Instant::now(), 0);
            while quiet < 5 {
                assert!(t.elapsed() < Duration::from_secs(3), "{w}x{h} finds no rest: {:?}", b.next);
                std::thread::sleep(Duration::from_millis(8));
                let news = b.egui.has_requested_repaint();
                b.frame(vec![]);
                quiet = if news || b.next != Duration::MAX { 0 } else { quiet + 1 };
            }
            // The board of the old kit is not kept.
            assert!(b.face.old.is_none() && b.face.pulses.is_empty());
            b.params.stage.note(3, 20);
            let t = std::time::Instant::now();
            while !b.egui.has_requested_repaint() {
                assert!(t.elapsed() < Duration::from_secs(3), "{w}x{h} sleeps through a hit");
                std::thread::sleep(Duration::from_millis(1));
            }
            b.frame(vec![]);
            assert_eq!(b.next, Duration::ZERO);
        }
    }

    /// How long a frame takes without the drawing of the GPU:
    /// `cargo test --release --lib frame_time -- --ignored --nocapture`.
    #[test]
    #[ignore = "a measurement"]
    fn frame_time() {
        let mut b = Bench::new(960.0, 640.0);
        let mut run = |name: &str, each: &dyn Fn(&TownParams, usize)| {
            let t = std::time::Instant::now();
            let mut triangles = 0;
            for n in 0..600 {
                each(&b.params, n);
                let shapes = b.frame(vec![]);
                triangles = b
                    .egui
                    .tessellate(shapes, 2.0)
                    .iter()
                    .map(|c| if let egui::epaint::Primitive::Mesh(m) = &c.primitive { m.indices.len() / 3 } else { 0 })
                    .sum::<usize>();
            }
            println!("{name}: {:.2} ms a frame, {triangles} triangles", t.elapsed().as_secs_f64() * 1000.0 / 600.0);
        };
        run("still", &|_, _| {});
        run("playing", &|p, n| {
            if n % 8 == 0 {
                p.stage.note(n / 8 % PADS, 110);
            }
        });
        run("a new kit every tenth of a second", &|p, n| {
            if n % 6 == 0 {
                p.set_plain(P::Kit.into(), (n / 6 % KITS.len()) as f64);
            }
        });
        run("the lamp on and off", &|p, n| {
            if n % 30 == 0 {
                p.dark.store(!p.dark.load());
            }
        });
    }

    /// Pictures to look at: `DTOWN_SHOTS=dir cargo test --lib pictures -- --ignored`.
    #[test]
    #[ignore = "writes pictures"]
    fn pictures() {
        let dir = std::path::PathBuf::from(std::env::var("DTOWN_SHOTS").unwrap_or_else(|_| "target/shots".into()));
        std::fs::create_dir_all(&dir).unwrap();
        let only = std::env::var("DTOWN_ONLY").unwrap_or_default();
        let shot = |name: &str, (w, h): (f32, f32), set: &dyn Fn(&mut Bench)| {
            if !only.is_empty() && !only.split(',').any(|o| name.starts_with(o)) {
                return;
            }
            let mut b = Bench::new(w, h);
            set(&mut b);
            b.wait(0.1);
            b.png(&dir.join(format!("{name}.png")));
        };
        // Mid-beat, a few things turned.
        let playing = |b: &mut Bench| {
            for (id, v) in [(IDS[0][TUNE], -2.5), (IDS[0][DECAY], 0.45), (IDS[0][TONE], 0.2), (P::Swing, 0.58)] {
                b.params.set_plain(id.into(), v);
            }
            b.wait(1.0);
            for (k, v, t) in [(6usize, 90u8, 0.22), (4, 70, 0.2), (1, 118, 0.15), (4, 80, 0.12), (0, 127, 0.03)] {
                b.params.stage.note(k, v);
                b.wait(t);
            }
        };
        shot("open", ROOMS[0], &|_| {});
        shot("panel", ROOMS[0], &playing);
        shot("dark", ROOMS[0], &|b| {
            b.params.dark.store(true);
            playing(b);
        });
        shot("list", ROOMS[0], &|b| {
            b.params.stage.browsing.store(true, Ordering::Relaxed);
            b.wait(1.0);
        });
        for (k, name) in [(6, "warehouse"), (10, "minneapolis"), (14, "memphis"), (18, "kingston"), (23, "newyork")] {
            shot(name, ROOMS[0], &|b| {
                b.params.set_plain(P::Kit.into(), k as f64);
                b.params.pad.store(8);
                b.wait(1.0);
                b.params.stage.note(8, 110);
                b.wait(0.25);
                b.params.stage.note(5, 110);
            });
        }
        for (w, h) in ROOMS {
            shot(&format!("size_{w}x{h}"), (w, h), &playing);
        }
        for (w, h) in [(320.0, 480.0), (375.0, 812.0)] {
            shot(&format!("groove_{w}x{h}"), (w, h), &|b| {
                b.face.second = true;
                b.wait(0.5);
            });
            shot(&format!("list_{w}x{h}"), (w, h), &|b| {
                b.params.stage.browsing.store(true, Ordering::Relaxed);
                b.wait(1.0);
            });
        }
    }
}
