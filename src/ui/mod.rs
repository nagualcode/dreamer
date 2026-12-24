//! The panel: sixteen shapes that move when they are struck, six sliders for
//! the one that is chosen, and one line for the whole instrument.
//!
//! It draws only while something moves; at rest `watch.rs` wakes it when a
//! drum is struck.

mod colour;
mod form;
mod spring;
mod watch;

use crate::dsp::PADS;
use crate::kits::{self, HOURS, KITS, Kind};
use crate::params::{AIR, DECAY, DreamerParams, IDS, KNOBS, LEVEL, P, PAN, TONE, TUNE};
use colour::{Look, Tones, mix};
use egui::{Align2, Color32, CornerRadius, FontId, Id, Painter, Pos2, Rect, Response, Sense, Stroke, Ui, UiBuilder, Vec2, pos2, vec2};
use form::{Forms, Place};
use spring::{CALM, LIVELY, QUICK, Spring};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use truce::prelude::*;
use truce_egui::{EditorUi, EguiEditor};
use watch::Watch;

type Ctx = PluginContext<DreamerParams>;

const SIZE: (u32, u32) = (840, 620);
const MIN: (u32, u32) = (320, 480);

pub fn editor(params: Arc<DreamerParams>) -> Box<dyn Editor> {
    Box::new(sized(params, SIZE, Face::default()))
}

fn sized(params: Arc<DreamerParams>, size: (u32, u32), face: Face) -> EguiEditor<DreamerParams> {
    EguiEditor::with_ui(params, size, face).resizable(true).maximizable(true).min_size(MIN)
}

/// The sliders of a pad, top to bottom: knob, name, where it is neutral.
const RACK: [(usize, &str, f32); KNOBS] = [(TUNE, "Tune", 0.5), (DECAY, "Decay", 0.5), (TONE, "Tone", 0.5), (AIR, "Air", 0.5), (LEVEL, "Level", 0.8), (PAN, "Pan", 0.5)];
/// The sliders of the whole instrument, after the pad's.
const ALL: [(P, &str, f32); 3] = [(P::Swing, "Swing", 0.0), (P::Drift, "Drift", 0.0), (P::Volume, "Volume", 0.8)];
const SLIDERS: usize = KNOBS + ALL.len();

/// Buttons, by the place of their springs.
const WALK: usize = 0;
const GRID: usize = 2;
const KEYS: usize = 4;
const TABS: usize = 6;
const DAY: usize = 8;
const RESET: usize = 9;
const NAME: usize = 10;
const CHIPS: usize = 11;
const BUTTONS: usize = CHIPS + KITS.len();

/// How a pad is moving.
#[derive(Clone, Copy, Default)]
struct Beat {
    /// Held, chosen or at rest: its size.
    size: Spring,
    /// How far it has melted into its struck shape.
    shape: Spring,
    turn: Spring,
    chosen: Spring,
    /// The light of the last hit, and the wave running out of it; 0 = gone.
    glow: f32,
    wave: f32,
}

impl Beat {
    fn strike(&mut self, force: f32) {
        self.shape.x = force.max(self.shape.x);
        self.size.push(2.6 * force);
        self.turn.push(5.0 * force);
        self.glow = force.max(self.glow);
        self.wave = force;
    }

    fn step(&mut self, dt: f32) -> bool {
        self.glow = if self.glow > 0.01 { self.glow * (-dt / 0.16).exp() } else { 0.0 };
        self.wave = if self.wave > 0.02 { self.wave * (-dt / 0.14).exp() } else { 0.0 };
        let springs = self.size.step(dt, &LIVELY) | self.shape.step(dt, &LIVELY) | self.turn.step(dt, &LIVELY) | self.chosen.step(dt, &QUICK);
        springs || self.glow > 0.0 || self.wave > 0.0
    }
}

#[derive(Clone, Copy, Default)]
struct Button {
    press: Spring,
    on: Spring,
}

/// What the panel remembers from one frame to the next.
pub struct Face {
    forms: Forms,
    pads: [Beat; PADS],
    /// Hits seen so far, pad by pad.
    seen: [u32; PADS],
    kit: Option<usize>,
    hue: Spring,
    day: Spring,
    /// The new name slides in: 1 to 0.
    name: Spring,
    list: Spring,
    shown: [Spring; SLIDERS],
    grip: [Spring; SLIDERS],
    held: Option<usize>,
    buttons: [Button; BUTTONS],
    /// The second page of a narrow sheet.
    second: bool,
    watch: Option<Watch>,
}

impl Default for Face {
    fn default() -> Self {
        Self {
            forms: Forms::default(),
            pads: Default::default(),
            seen: [0; PADS],
            kit: None,
            hue: Spring::default(),
            day: Spring::default(),
            name: Spring::default(),
            list: Spring::default(),
            shown: Default::default(),
            grip: Default::default(),
            held: None,
            buttons: [Button::default(); BUTTONS],
            second: false,
            watch: None,
        }
    }
}

/// One frame: what is drawn on, and with which colours.
struct Frame<'a> {
    ui: &'a mut Ui,
    ctx: &'a Ctx,
    look: Look,
    dt: f32,
    /// One pixel, in points.
    px: f32,
    moving: bool,
}

/// Where everything goes, from the room there is.
struct Plan {
    head: Rect,
    grid: Rect,
    sheet: Rect,
    /// None when the instrument's own controls share the sheet.
    bar: Option<Rect>,
}

/// Below this one line cannot hold the instrument's controls.
const ROOMY: f32 = 560.0;

fn plan(all: Rect) -> Plan {
    let gap = (0.024 * all.width().min(all.height())).clamp(8.0, 18.0);
    let r = all.shrink(1.3 * gap);
    let wide = r.width() >= ROOMY && r.width() > 1.12 * r.height();
    // In a very wide window it all stays together in the middle.
    let r = Rect::from_center_size(r.center(), vec2(r.width().min(if wide { 1.5 } else { 1.0 } * r.height()), r.height()));
    let roomy = r.width() >= ROOMY;
    let head = r.with_max_y(r.top() + if roomy { (0.145 * r.height()).clamp(70.0, 104.0) } else if r.height() < 560.0 { 44.0 } else { 84.0 });
    let bar = roomy.then(|| r.with_min_y(r.bottom() - (0.1 * r.height()).clamp(50.0, 68.0)));
    let mid = Rect::from_min_max(pos2(r.left(), head.bottom() + gap), pos2(r.right(), bar.map_or(r.bottom(), |b| b.top() - gap)));
    if wide {
        let side = mid.height().min(0.56 * mid.width());
        let grid = Rect::from_min_size(mid.min, Vec2::splat(side));
        return Plan { head, grid, sheet: mid.with_min_x(grid.right() + gap), bar };
    }
    // Six sliders under each other, unless that leaves too little for the
    // pads or the window is wide enough for two columns.
    let (six, three) = (6.0 * 38.0 + 66.0, 3.0 * 42.0 + 66.0);
    let need = if !roomy && mid.height() - gap - six > 0.68 * mid.width() { six } else { f32::max(three, 0.3 * mid.height()) };
    let side = mid.width().min(mid.height() - gap - need);
    let grid = Rect::from_min_size(pos2(mid.center().x - 0.5 * side, mid.top()), Vec2::splat(side));
    let top = grid.bottom() + gap;
    let tall = (mid.bottom() - top).min(if need == six { 6.0 } else { 3.0 } * 58.0 + 76.0);
    Plan { head, grid, sheet: Rect::from_min_size(pos2(mid.left(), top), vec2(mid.width(), tall)), bar }
}

fn text(size: f32) -> FontId {
    FontId::proportional(size)
}
fn display(size: f32) -> FontId {
    FontId::monospace(size)
}

/// The largest size up to `font`'s at which `s` is at most `room` wide.
fn fit(p: &Painter, s: &str, font: &FontId, room: f32) -> f32 {
    let w = p.layout_no_wrap(s.to_owned(), font.clone(), Color32::WHITE).size().x;
    font.size * (room / w.max(1.0)).min(1.0)
}

fn round(r: f32) -> CornerRadius {
    CornerRadius::same(r.clamp(0.0, 255.0) as u8)
}

/// An open angle pointing along `along`, for "before", "next" and "more".
fn chevron(p: &Painter, at: Pos2, along: Vec2, size: f32, colour: Color32) {
    let tip = at + 0.5 * size * along;
    for side in [-1.0, 1.0] {
        let end = at - 0.5 * size * along + side * size * along.rot90();
        p.line_segment([tip, end], Stroke::new(2.4_f32, colour));
        p.circle_filled(end, 1.2, colour);
    }
    p.circle_filled(tip, 1.2, colour);
}

/// What is on a button.
enum Mark<'a> {
    Text(&'a str),
    Before,
    Next,
}

impl EditorUi<DreamerParams> for Face {
    fn ui(&mut self, ui: &mut Ui, ctx: &Ctx) {
        let dt = ui.input(|i| i.stable_dt).min(0.05);
        let mut moving = self.listen(ctx);
        moving |= self.hue.step(dt, &CALM) | self.day.step(dt, &CALM) | self.name.step(dt, &CALM) | self.list.step(dt, &QUICK);
        for b in &mut self.pads {
            moving |= b.step(dt);
        }
        let look = Look::new(self.hue.x, self.day.x);
        let all = ui.max_rect();
        ui.painter().rect_filled(all, 0, look.ground);
        let px = 1.0 / ui.ctx().pixels_per_point();
        let mut f = Frame { ui, ctx, look, dt, px, moving };
        let plan = plan(all);
        self.head(&mut f, plan.head);
        self.grid(&mut f, plan.grid);
        self.sheet(&mut f, plan.sheet, plan.bar.is_none());
        if let Some(bar) = plan.bar {
            self.bar(&mut f, bar);
        }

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
                    self.pads[k].strike(0.35 + 0.65 * (n & 127) as f32 / 127.0);
                    news = true;
                }
            }
        }
        let kit = p.kit_index();
        if self.kit != Some(kit) {
            self.kit = Some(kit);
            news = true;
            if first {
                self.hue = Spring::at(KITS[kit].hue);
            } else {
                // Round the wheel the short way, and a wave through the pads.
                self.hue.to = self.hue.x + (KITS[kit].hue - self.hue.x + 180.0).rem_euclid(360.0) - 180.0;
                self.name.x = 1.0;
                for (k, b) in self.pads.iter_mut().enumerate() {
                    b.turn.push(if (k + k / 4).is_multiple_of(2) { 6.0 } else { -6.0 });
                    b.size.push(-1.6);
                }
            }
        }
        self.day.to = f32::from(u8::from(p.day.load()));
        self.list.to = f32::from(u8::from(p.stage.browsing.load(Ordering::Relaxed)));
        let pad = p.pad.load() as usize % PADS;
        for (k, b) in self.pads.iter_mut().enumerate() {
            b.chosen.to = f32::from(u8::from(k == pad));
        }
        if first {
            self.day.x = self.day.to;
            self.list.x = self.list.to;
            for b in &mut self.pads {
                b.chosen.x = b.chosen.to;
            }
        }
        news
    }

    /// Put `kit` on the pads, every knob as the kit has it.
    fn pick(ctx: &Ctx, kit: usize) {
        ctx.automate(P::Kit, kit as f64 / (KITS.len() - 1) as f64);
        for pad in 0..PADS {
            Self::clear(ctx, pad);
        }
    }

    fn clear(ctx: &Ctx, pad: usize) {
        for (knob, _, neutral) in RACK {
            let id = IDS[pad][knob];
            if (ctx.get_param(id) - neutral).abs() > 1e-4 {
                ctx.automate(id, f64::from(neutral));
            }
        }
    }

    /// The name of the kit, and what leads to the others.
    fn head(&mut self, f: &mut Frame, r: Rect) {
        let kit = self.kit.unwrap_or(0);
        let (k, look, n) = (&KITS[kit], f.look, KITS.len());
        let p = f.ui.painter().clone();
        let slide = self.name.x;
        let ink = mix(look.ink, look.ground, slide);

        // Three ways to stand: everything on one line with a note below it,
        // two lines, or the name alone between its buttons.
        let roomy = r.width() >= ROOMY;
        let single = !roomy && r.height() < 60.0;
        let small = if roomy { 44.0 } else if single { r.height() } else { 34.0 };
        let day = Rect::from_min_size(pos2(r.right() - small, r.top() + if roomy { 0.5 * (r.height() - small) } else { 0.0 }), Vec2::splat(small));
        if !single {
            let mark = p.text(r.left_top(), Align2::LEFT_TOP, "Dreamer", text(14.0), look.main.lit);
            p.text(mark.right_top() + vec2(9.0, 0.0), Align2::LEFT_TOP, HOURS[k.hour as usize].1, text(14.0), look.soft);
        }
        let (walk, room, size) = if roomy {
            let walk = Rect::from_min_size(pos2(day.left() - 112.0, day.top()), vec2(100.0, small));
            let room = Rect::from_min_max(pos2(r.left(), r.top() + 15.0), pos2(walk.left() - 16.0, r.bottom() - 19.0));
            (walk, room.translate(vec2(0.0, -1.0)), 0.90 * room.height())
        } else {
            let row = if single { r.with_max_x(day.left() - 6.0) } else { r.with_min_y(r.bottom() - 46.0) };
            (row, row.shrink2(vec2(54.0, 0.0)), 34.0)
        };
        let size = fit(&p, k.name, &display(size), room.width() - if roomy { 44.0 } else { 30.0 });
        let galley = p.layout_no_wrap(k.name.to_owned(), display(size), ink);
        let w = galley.size().x;
        let left = if roomy { room.left() } else { room.center().x - 0.5 * w - 9.0 };

        // The name is a button: it opens the list.
        let hit = Rect::from_min_max(pos2(left, room.top()), pos2(left + w + 34.0, room.bottom()));
        let resp = f.ui.interact(hit, Id::new("name"), Sense::click());
        let b = &mut self.buttons[NAME];
        b.press.to = f32::from(u8::from(resp.is_pointer_button_down_on()));
        b.on.to = f32::from(u8::from(resp.hovered()));
        f.moving |= b.press.step(f.dt, &QUICK) | b.on.step(f.dt, &QUICK);
        if resp.clicked() {
            f.ctx.params().stage.browsing.fetch_xor(true, Ordering::Relaxed);
            f.moving = true;
        }
        let colour = mix(ink, look.main.lit, 0.6 * b.on.x);
        let shift = vec2(26.0 * slide + 3.0 * b.press.x, 0.0);
        p.galley_with_override_text_color(pos2(left, room.center().y - 0.5 * galley.size().y) + shift, galley, colour);
        let along = Vec2::angled((0.5 - self.list.x) * std::f32::consts::PI);
        chevron(&p, pos2(left + w + 18.0, room.center().y + 0.06 * size) + shift, along, 5.0, mix(look.soft, look.main.lit, b.on.x.max(self.list.x)));
        if roomy {
            let size = fit(&p, k.note, &text(14.0), walk.left() - 16.0 - r.left());
            p.text(r.left_bottom(), Align2::LEFT_BOTTOM, k.note, text(size), mix(look.soft, look.ground, slide));
        }

        let step = if roomy {
            self.pair(f, walk, WALK, None, [Mark::Before, Mark::Next])
        } else {
            let end = |x: f32| Rect::from_min_size(pos2(x, walk.top()), vec2(46.0, walk.height()));
            let before = self.button(f, end(walk.left()), WALK, false, &Mark::Before).clicked();
            let next = self.button(f, end(walk.right() - 46.0), WALK + 1, false, &Mark::Next).clicked();
            if before { Some(0) } else { next.then_some(1) }
        };
        match step {
            Some(0) => Self::pick(f.ctx, (kit + n - 1) % n),
            Some(_) => Self::pick(f.ctx, (kit + 1) % n),
            None => {}
        }

        // Night and day: the moon's shadow leaves, and rays come out.
        if self.button(f, day, DAY, false, &Mark::Text("")).clicked() {
            let d = &f.ctx.params().day;
            d.store(!d.load());
            f.moving = true;
        }
        let (c, u, d) = (day.center(), 0.021 * small, self.day.x);
        p.circle_filled(c, (11.0 - 3.6 * d) * u, look.ink);
        p.circle_filled(c + vec2(5.0 + 14.0 * d, -3.8 - 11.0 * d) * u, 9.2 * u * (1.0 - d), look.raised);
        for k in 0..8 {
            let way = Vec2::angled(k as f32 * std::f32::consts::FRAC_PI_4 + 0.8 * d);
            p.circle_filled(c + 12.0 * u * d * way, 1.7 * u * d, look.ink);
        }
    }

    /// Four rows of four, the first at the bottom left.
    fn grid(&mut self, f: &mut Frame, r: Rect) {
        let params = f.ctx.params().clone();
        let kit = &KITS[self.kit.unwrap_or(0)];
        let white = params.white.value();
        let cell = r.width() / 4.0;
        let p = f.ui.painter().clone();
        for k in 0..PADS {
            let (name, kind) = kit.pads[k];
            let at = pos2(r.left() + (0.5 + (k % 4) as f32) * cell, r.bottom() - (0.5 + (k / 4) as f32) * cell);
            let full = 0.5 * cell;
            let resp = f.ui.interact(Rect::from_center_size(at, Vec2::splat(cell - 2.0)), Id::new(("pad", k)), Sense::click_and_drag());
            let down = resp.is_pointer_button_down_on();
            if let Some(to) = resp.interact_pointer_pos().filter(|_| down && f.ui.input(|i| i.pointer.primary_pressed())) {
                // Loud in the middle, soft at the rim.
                let far = ((to - at).length() / full).clamp(0.0, 1.0);
                params.stage.force.store((127.0 - 92.0 * far * far) as u32, Ordering::Relaxed);
                params.stage.knock.fetch_or(1 << k, Ordering::Relaxed);
                params.pad.store(k as u32);
                f.moving = true;
            }
            let b = &mut self.pads[k];
            b.size.to = if down { 0.86 } else { 0.90 + 0.07 * b.chosen.to };
            if b.size.x == 0.0 {
                b.size.x = b.size.to;
            }
            f.moving |= b.size.x != b.size.to;

            let t = &f.look.family[family(kind)];
            let light = b.chosen.x.max(b.glow);
            let mut fill = mix(t.rest, t.lit, light);
            if resp.hovered() {
                fill = mix(fill, t.on_rest, 0.06);
            }
            let place = Place { at, radius: full * b.size.x, turn: 0.35 * b.turn.x };
            let struck = b.shape.x.clamp(-0.3, 1.2);
            if b.wave > 0.0 {
                let out = Place { radius: full * (b.size.x + 0.30 * (1.0 - b.wave)), ..place };
                p.add(self.forms.line(kind, struck, out, f.px, 1.5 + 2.0 * b.wave, t.lit.gamma_multiply(0.8 * b.wave)));
            }
            p.add(self.forms.fill(kind, struck, place, f.px, fill));

            let ink = colour::on(fill, t);
            let room = self.forms.room(kind) * full * 0.9;
            let size = (0.24 * full).clamp(10.5, 17.0);
            let lines: Vec<&str> = if fit(&p, name, &text(size), room) < size { name.split(' ').collect() } else { vec![name] };
            let size = lines.iter().map(|l| fit(&p, l, &text(size), room)).fold(size, f32::min);
            let tall = 1.12 * size;
            let top = at.y - 0.5 * tall * (lines.len() as f32 + 0.85);
            for (i, line) in lines.iter().enumerate() {
                p.text(pos2(at.x, top + (i as f32 + 0.5) * tall), Align2::CENTER_CENTER, line, text(size), ink);
            }
            if let Some(n) = kits::note_of(k, white, self.kit.unwrap_or(0)) {
                p.text(pos2(at.x, top + (lines.len() as f32 + 0.42) * tall), Align2::CENTER_CENTER, note_name(n), text(0.80 * size), mix(fill, ink, 0.62));
            }
        }
    }

    /// The chosen pad's sliders, or the list of kits; in a narrow window the
    /// instrument's own sliders too, on a second page.
    fn sheet(&mut self, f: &mut Frame, r: Rect, shared: bool) {
        let p = f.ui.painter().clone();
        p.rect_filled(r, round((0.075 * r.height()).clamp(18.0, 28.0)), f.look.panel);
        let r = r.shrink((0.04 * r.width()).clamp(10.0, 18.0));
        if self.list.x > 0.5 {
            return self.kits(f, r);
        }
        let params = f.ctx.params().clone();
        let pad = params.pad.load() as usize % PADS;
        let (name, kind) = KITS[self.kit.unwrap_or(0)].pads[pad];
        let tones = f.look.family[family(kind)];
        let title = r.with_max_y(r.top() + 34.0);
        let second = shared && self.second;

        // Put back what was turned.
        let touched = !second && params.touched(pad);
        let b = &mut self.buttons[RESET];
        b.on.to = f32::from(u8::from(touched));
        let there = b.on.x.clamp(0.0, 1.0);
        if there > 0.02 || touched {
            let w = 64.0 * there.max(0.3);
            let place = Rect::from_min_max(pos2(title.right() - w, title.top() + 1.0), title.right_bottom() - vec2(0.0, 1.0));
            if self.button(f, place, RESET, touched, &Mark::Text(if there > 0.7 { "Reset" } else { "" })).clicked() {
                Self::clear(f.ctx, pad);
            }
        }
        if shared {
            let place = title.with_max_x(title.right() - 72.0 * there);
            if let Some(k) = self.pair(f, place, TABS, Some(usize::from(second)), [Mark::Text(name), Mark::Text("Groove")]) {
                self.second = k == 1;
                f.moving = true;
            }
        } else {
            let dot = pos2(title.left() + 15.0, title.center().y);
            let turn = 0.35 * self.pads[pad].turn.x;
            p.add(self.forms.fill(kind, self.pads[pad].shape.x.clamp(-0.3, 1.2), Place { at: dot, radius: 14.0, turn }, f.px, tones.lit));
            let size = fit(&p, name, &display(24.0), title.width() - 40.0 - 76.0 * there);
            p.text(pos2(title.left() + 40.0, title.center().y), Align2::LEFT_CENTER, name, display(size), f.look.ink);
        }

        // Six rows, or three of two where they would be too low.
        let body = r.with_min_y(title.bottom() + 8.0);
        let rows = if body.height() < 6.0 * 34.0 { 3 } else { 6 };
        let tall = (body.height() / if second && rows == 6 { 5.0 } else { rows as f32 }).min(80.0);
        let wide = if rows == 3 { 0.5 * (body.width() - 10.0) } else { body.width() };
        let cell = |k: usize| {
            let (col, row) = if rows == 3 { (k % 2, k / 2) } else { (0, k) };
            Rect::from_min_size(body.min + vec2(col as f32 * (wide + 10.0), row as f32 * tall), vec2(wide, 0.84 * tall))
        };
        if second {
            self.slider(f, cell(0), KNOBS);
            self.eighths(f, cell(1));
            self.slider(f, cell(2), KNOBS + 1);
            self.slider(f, cell(3), KNOBS + 2);
            self.keys(f, cell(4).with_max_x(body.right()));
        } else {
            for k in 0..KNOBS {
                self.slider(f, cell(k), k);
            }
        }
    }

    /// Every kit, by the hour, each in its own colour.
    fn kits(&mut self, f: &mut Frame, r: Rect) {
        let day = self.day.x;
        let (current, dt, look) = (self.kit.unwrap_or(0), f.dt, f.look);
        let mut picked = None;
        let mut moving = false;
        let buttons = &mut self.buttons;
        // It opens where the current kit is.
        let opening = self.list.x < 1.0;
        f.ui.scope_builder(UiBuilder::new().max_rect(r), |ui| {
            egui::ScrollArea::vertical().scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| {
                ui.set_width(r.width());
                let p = ui.painter().clone();
                let start = ui.max_rect().min;
                let mut y = start.y;
                for (hour, title, note) in HOURS {
                    let t = p.text(pos2(start.x, y), Align2::LEFT_TOP, title, display(18.0), look.ink);
                    p.text(t.right_bottom() + vec2(8.0, -1.5), Align2::LEFT_BOTTOM, note, text(12.5), look.soft);
                    y = t.bottom() + 6.0;
                    let mut x = start.x;
                    for (k, kit) in KITS.iter().enumerate().filter(|(_, kit)| kit.hour == hour) {
                        let w = p.layout_no_wrap(kit.name.to_owned(), text(13.5), look.ink).size().x + 24.0;
                        if x + w > start.x + r.width() + 1.0 {
                            (x, y) = (start.x, y + 35.0);
                        }
                        let chip = Rect::from_min_size(pos2(x, y), vec2(w, 30.0));
                        if opening && k == current {
                            ui.scroll_to_rect(chip.expand(24.0), None);
                        }
                        x += w + 6.0;
                        let resp = ui.interact(chip, Id::new(("kit", k)), Sense::click());
                        let b = &mut buttons[CHIPS + k];
                        b.press.to = f32::from(u8::from(resp.is_pointer_button_down_on()));
                        b.on.to = f32::from(u8::from(k == current));
                        moving |= b.press.step(dt, &QUICK) | b.on.step(dt, &LIVELY);
                        let t = Tones::new(kit.hue, day);
                        let on = b.on.x.clamp(0.0, 1.0);
                        let fill = mix(t.rest, t.lit, on);
                        let ink = colour::on(fill, &t);
                        let fill = mix(fill, ink, if resp.hovered() { 0.10 } else { 0.0 });
                        p.rect_filled(chip.expand2(vec2(2.0 * b.press.x, 0.0)), round(9.0 + 7.0 * on - 4.0 * b.press.x), fill);
                        p.text(chip.center(), Align2::CENTER_CENTER, kit.name, text(13.5), ink);
                        if resp.clicked() {
                            picked = Some(k);
                        }
                    }
                    y += 30.0 + 9.0;
                }
                ui.allocate_space(vec2(r.width(), y - 9.0 - start.y));
            });
        });
        f.moving |= moving;
        if let Some(k) = picked {
            Self::pick(f.ctx, k);
            f.moving = true;
        }
    }

    /// What belongs to the whole instrument, on one line.
    fn bar(&mut self, f: &mut Frame, r: Rect) {
        f.ui.painter().rect_filled(r, round(0.5 * r.height()), f.look.panel);
        let r = r.shrink2(vec2(0.2 * r.height(), 0.14 * r.height()));
        let (grid, keys, gap) = (76.0, (0.23 * r.width()).clamp(150.0, 200.0), 8.0);
        let slider = (r.width() - grid - keys - 4.0 * gap) / 3.0;
        let mut x = r.left();
        let mut next = |w: f32| {
            let place = Rect::from_min_size(pos2(x, r.top()), vec2(w, r.height()));
            x += w + gap;
            place
        };
        self.slider(f, next(slider), KNOBS);
        self.eighths(f, next(grid));
        self.slider(f, next(slider), KNOBS + 1);
        self.slider(f, next(slider), KNOBS + 2);
        self.keys(f, next(keys));
    }

    /// Which steps the swing moves.
    fn eighths(&mut self, f: &mut Frame, r: Rect) {
        self.choice(f, r, GRID, P::Eighths, ["1/16", "1/8"]);
    }

    /// Which notes play the pads.
    fn keys(&mut self, f: &mut Frame, r: Rect) {
        self.choice(f, r, KEYS, P::White, ["Drum map", "White keys"]);
    }

    fn choice(&mut self, f: &mut Frame, r: Rect, slot: usize, id: P, names: [&str; 2]) {
        let on = usize::from(f.ctx.get_param(id) > 0.5);
        if let Some(k) = self.pair(f, r, slot, Some(on), names.map(Mark::Text)).filter(|&k| k != on) {
            f.ctx.automate(id, k as f64);
        }
    }

    /// Two buttons side by side; the one under the finger takes room from the other.
    fn pair(&mut self, f: &mut Frame, r: Rect, slot: usize, on: Option<usize>, marks: [Mark; 2]) -> Option<usize> {
        let lean = 6.0 * (self.buttons[slot].press.x - self.buttons[slot + 1].press.x);
        // Words get the room they need.
        let p = f.ui.painter();
        let [a, b] = [&marks[0], &marks[1]].map(|m| if let Mark::Text(s) = m { p.layout_no_wrap((*s).to_owned(), text(13.5), Color32::WHITE).size().x } else { 20.0 });
        let spare = (r.width() - 4.0 - a - b) * 0.5;
        let split = r.left() + a + spare + lean;
        let places = [r.with_max_x(split), r.with_min_x(split + 4.0)];
        let mut hit = None;
        for (k, m) in marks.iter().enumerate() {
            if self.button(f, places[k], slot + k, on == Some(k), m).clicked() {
                hit = Some(k);
            }
        }
        hit
    }

    /// A button: squarish at rest, round when on, sharper under a finger.
    fn button(&mut self, f: &mut Frame, r: Rect, slot: usize, on: bool, mark: &Mark) -> Response {
        let resp = f.ui.interact(r, Id::new(("button", slot)), Sense::click());
        let b = &mut self.buttons[slot];
        b.press.to = f32::from(u8::from(resp.is_pointer_button_down_on()));
        b.on.to = f32::from(u8::from(on));
        f.moving |= b.press.step(f.dt, &QUICK) | b.on.step(f.dt, &LIVELY);
        let t = &f.look.main;
        let lit = b.on.x.clamp(0.0, 1.0);
        let ink = mix(f.look.ink, t.on_lit, lit);
        let fill = mix(mix(f.look.raised, t.lit, lit), ink, if resp.hovered() { 0.08 } else { 0.0 });
        let h = 0.5 * r.height();
        let p = f.ui.painter();
        p.rect_filled(r, round((0.34 + 0.66 * lit) * h * (1.0 - 0.55 * b.press.x)), fill);
        match mark {
            Mark::Text(s) => {
                let size = fit(p, s, &text(13.5), r.width() - 10.0);
                p.text(r.center(), Align2::CENTER_CENTER, s, text(size), ink);
            }
            Mark::Before => chevron(p, r.center(), -Vec2::X, 6.0, ink),
            Mark::Next => chevron(p, r.center(), Vec2::X, 6.0, ink),
        }
        resp
    }

    /// A slider with its name and value inside. Slots 0..6 are the chosen
    /// pad's, then the instrument's.
    fn slider(&mut self, f: &mut Frame, r: Rect, slot: usize) {
        let ctx = f.ctx;
        let params = ctx.params();
        let pad = params.pad.load() as usize % PADS;
        let (id, name, neutral) = if slot < KNOBS {
            let (knob, name, neutral) = RACK[slot];
            (IDS[pad][knob], name, neutral)
        } else {
            ALL[slot - KNOBS]
        };
        let tones = if slot < KNOBS { f.look.family[family(KITS[self.kit.unwrap_or(0)].pads[pad].1)] } else { f.look.main };
        let resp = f.ui.interact(r.expand2(vec2(3.0, 3.0)), Id::new(("slider", slot)), Sense::click_and_drag());
        let now = ctx.get_param(id);
        // The handle moves between these.
        let (x0, x1) = (r.left() + 5.0, r.right() - 5.0);
        let down = resp.is_pointer_button_down_on();
        if down && self.held != Some(slot) {
            self.held = Some(slot);
            ctx.begin_edit(id);
        }
        let mut set = now;
        if let Some(to) = resp.interact_pointer_pos().filter(|_| down) {
            if f.ui.input(|i| i.modifiers.shift) {
                set = (now + 0.1 * f.ui.input(|i| i.pointer.delta().x) / (x1 - x0)).clamp(0.0, 1.0);
            } else {
                set = ((to.x - x0) / (x1 - x0)).clamp(0.0, 1.0);
                // The neutral place holds on a little.
                if (set - neutral).abs() * (x1 - x0) < 5.0 {
                    set = neutral;
                }
            }
            if (set - now).abs() > 1e-6 {
                ctx.set_param(id, f64::from(set));
            }
        }
        if !down && self.held == Some(slot) {
            self.held = None;
            ctx.end_edit(id);
        }
        if resp.double_clicked() {
            set = neutral;
            ctx.automate(id, f64::from(neutral));
        }
        if resp.hovered() {
            let roll = f.ui.input(|i| i.smooth_scroll_delta.y);
            if roll != 0.0 {
                set = (now + roll * 0.0008).clamp(0.0, 1.0);
                ctx.automate(id, f64::from(set));
            }
        }

        // Pads and kits change under the sliders: the handles glide there.
        let s = &mut self.shown[slot];
        s.to = set;
        if down || s.x == 0.0 {
            *s = Spring::at(set);
        }
        self.grip[slot].to = f32::from(u8::from(down));
        f.moving |= s.step(f.dt, &QUICK) | self.grip[slot].step(f.dt, &QUICK);
        let (at, grip) = (x0 + s.x.clamp(0.0, 1.0) * (x1 - x0), self.grip[slot].x.clamp(0.0, 1.0));

        let base = f.look.raised;
        let quiet = if resp.hovered() { mix(base, f.look.ink, 0.05) } else { base };
        let track = r.shrink2(vec2(0.0, 0.06 * r.height()));
        let (outer, inner) = (round((0.40 * track.height()).min(16.0)), 3u8);
        let gap = 6.5 - 1.5 * grip;
        let from = x0 + neutral * (x1 - x0);
        let centred = neutral > 0.0 && neutral < 1.0 && (neutral - 0.5).abs() < 1e-3;
        // Left of the handle, right of it; on a centred slider the lit part
        // runs from the middle to the handle.
        let left = track.with_max_x((at - gap).max(track.left()));
        let right = track.with_min_x((at + gap).min(track.right()));
        let lit = if centred { Rect::from_x_y_ranges(from.min(at + gap)..=from.max(at - gap), track.y_range()) } else { left };
        let p = f.ui.painter().clone();
        let part = |r: Rect, colour: Color32| {
            if r.width() > 1.0 {
                let c = CornerRadius { nw: if r.left() <= track.left() + 0.5 { outer.nw } else { inner }, ne: if r.right() >= track.right() - 0.5 { outer.ne } else { inner }, ..CornerRadius::ZERO };
                p.rect_filled(r, CornerRadius { sw: c.nw, se: c.ne, ..c }, colour);
            }
        };
        part(left, if centred { quiet } else { tones.lit });
        part(right, quiet);
        if centred && lit.width() > 1.0 {
            part(lit, tones.lit);
        }
        p.rect_filled(Rect::from_center_size(pos2(at, r.center().y), vec2(4.0 - 1.4 * grip, r.height())), 2, tones.lit);

        // Name and value, dark on the lit part and light beside it. Each has
        // its own end, moves to the other side of the handle when that comes
        // too close, and shrinks if it must. Where only one of them fits, the
        // name gives way to a value that is not the neutral one.
        let (value, size, pad) = (ctx.format_param(id), (0.36 * r.height()).clamp(12.0, 17.0), 12.0);
        let seat = |s: &str, first: bool| {
            let w = p.layout_no_wrap(s.to_owned(), text(size), Color32::WHITE).size().x + 1.25 * pad;
            let (own, other) = if first { (left, right) } else { (right, left) };
            let there = if own.width() >= w || own.width() >= other.width() { own } else { other };
            let edge = if there == own { pad } else { 0.75 * pad };
            let (x, align) = if first { (there.left() + edge, Align2::LEFT_CENTER) } else { (there.right() - edge, Align2::RIGHT_CENTER) };
            (pos2(x, r.center().y), align, size * (there.width() / w).min(1.0), there == left, w)
        };
        let (a, b) = (seat(name, true), seat(&value, false));
        let both = a.2 == size && b.2 == size && (a.3 != b.3 || a.4 + b.4 < if a.3 { left.width() } else { right.width() });
        let busy = down || (set - neutral).abs() > 1e-3;
        for (s, seat, shown) in [(name, a, both || !busy), (&value, b, both || busy)] {
            if shown {
                let font = text(seat.2);
                let place = p.text(seat.0, seat.1, s, font.clone(), f.look.ink);
                if place.intersects(lit) {
                    p.with_clip_rect(lit).text(seat.0, seat.1, s, font, tones.on_lit);
                }
            }
        }
    }
}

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
    use super::*;
    use std::time::Duration;
    use truce_core::editor::{ClosureBridge, PluginContext as Context};

    /// The panel with a mouse and a clock, and nobody in front of it.
    struct Bench {
        params: Arc<DreamerParams>,
        ctx: Ctx,
        egui: egui::Context,
        face: Face,
        size: Vec2,
        time: f64,
        /// When the last frame asked for the next one.
        next: Duration,
    }

    impl Bench {
        fn new(w: f32, h: f32) -> Self {
            let params = Arc::new(DreamerParams::new());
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
            let mut b = Self { params, ctx, egui: egui::Context::default(), face: Face::default(), size: vec2(w, h), time: 0.0, next: Duration::ZERO };
            b.wait(1.0);
            b
        }

        fn frame(&mut self, events: Vec<egui::Event>) {
            self.time += 1.0 / 60.0;
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)), time: Some(self.time), focused: true, events, ..Default::default() };
            let out = self.egui.run_ui(input, |ui| self.face.ui(ui, &self.ctx));
            self.next = out.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        }

        fn wait(&mut self, seconds: f64) {
            for _ in 0..(seconds * 60.0) as usize {
                self.frame(vec![]);
            }
        }

        fn press(&mut self, pos: Pos2, pressed: bool) {
            self.frame(vec![egui::Event::PointerMoved(pos)]);
            self.frame(vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::default() }]);
        }

        fn click(&mut self, pos: Pos2) {
            self.press(pos, true);
            self.press(pos, false);
            // Far enough apart not to be a double click.
            self.wait(0.5);
        }

        fn plan(&self) -> Plan {
            plan(Rect::from_min_size(Pos2::ZERO, self.size))
        }

        fn png(&mut self, path: &std::path::Path) {
            let face = std::mem::take(&mut self.face);
            let mut e = sized(self.params.clone(), (self.size.x as u32, self.size.y as u32), face);
            e.set_scale_factor(2.0);
            let (px, w, h) = e.screenshot(self.params.clone()).expect("no GPU here, not even a software one");
            truce_test::save_png(path, &px, w, h);
        }
    }

    /// Where pad `k` is.
    fn pad(p: &Plan, k: usize) -> Pos2 {
        let cell = p.grid.width() / 4.0;
        pos2(p.grid.left() + (0.5 + (k % 4) as f32) * cell, p.grid.bottom() - (0.5 + (k / 4) as f32) * cell)
    }

    const ROOMS: [(f32, f32); 9] = [(840.0, 620.0), (320.0, 480.0), (320.0, 640.0), (390.0, 760.0), (430.0, 860.0), (600.0, 480.0), (768.0, 1024.0), (1280.0, 800.0), (2400.0, 700.0)];

    #[test]
    fn everything_has_its_place_at_every_size() {
        for (w, h) in ROOMS {
            let all = Rect::from_min_size(Pos2::ZERO, vec2(w, h));
            let p = plan(all);
            let parts: Vec<Rect> = [p.head, p.grid, p.sheet].into_iter().chain(p.bar).collect();
            for (i, a) in parts.iter().enumerate() {
                assert!(all.contains_rect(*a) && a.width() > 0.0 && a.height() > 0.0, "{w}x{h}: part {i} is {a:?}");
                assert!(parts[..i].iter().all(|b| !a.shrink(1.0).intersects(*b)), "{w}x{h}: part {i} lies on another");
            }
            // A pad can be hit with a finger, and there is room for the sliders.
            assert!(p.grid.width() / 4.0 >= 48.0, "{w}x{h}: pads of {}", p.grid.width() / 4.0);
            assert!(p.sheet.height() >= 150.0, "{w}x{h}: sheet of {}", p.sheet.height());
        }
    }

    #[test]
    fn a_pad_is_chosen_and_struck_harder_in_the_middle() {
        for (w, h) in ROOMS {
            let mut b = Bench::new(w, h);
            let plan = b.plan();
            for k in 0..PADS {
                b.click(pad(&plan, k));
                assert_eq!(b.params.pad.load(), k as u32);
                assert_eq!(b.params.stage.knock.swap(0, Ordering::Relaxed), 1 << k, "{w}x{h}: pad {k}");
                assert_eq!(b.params.stage.force.load(Ordering::Relaxed), 127);
            }
            b.click(pad(&plan, 5) + vec2(0.4 * plan.grid.width() / 4.0, 0.0));
            let soft = b.params.stage.force.load(Ordering::Relaxed);
            assert!((30..100).contains(&soft), "{soft}");
        }
    }

    /// The sliders set what they show, glide between pads, stop at neutral
    /// and go back to it on a double click; "Reset" takes the pad's with it.
    #[test]
    fn the_sliders_move_the_knobs() {
        let mut b = Bench::new(840.0, 620.0);
        let sheet = b.plan().sheet;
        // The first row of the sheet is TUNE.
        let y = (sheet.top() as i32..sheet.bottom() as i32).step_by(4).map(|y| y as f32).find(|&y| {
            b.click(pos2(sheet.center().x + 60.0, y));
            b.params.touched(0)
        });
        let y = y.expect("no slider in the sheet") + 8.0;
        let tune = |b: &Bench| b.params.get_plain(IDS[0][TUNE].into()).unwrap();
        assert!(tune(&b) > 1.0);
        b.press(pos2(sheet.center().x, y), true);
        b.frame(vec![egui::Event::PointerMoved(pos2(sheet.center().x - 100.0, y))]);
        b.press(pos2(sheet.center().x - 100.0, y), false);
        assert!(tune(&b) < -3.0, "{}", tune(&b));
        b.wait(0.5);
        for _ in 0..2 {
            b.press(pos2(sheet.center().x + 80.0, y), true);
            b.press(pos2(sheet.center().x + 80.0, y), false);
        }
        assert_eq!(tune(&b), 0.0);
        b.params.set_plain(IDS[0][LEVEL].into(), -7.0);
        b.wait(0.6);
        b.click(pos2(sheet.right() - 50.0, sheet.top() + 32.0));
        assert!(!b.params.touched(0));
    }

    #[test]
    fn the_arrows_and_the_list_reach_every_kit() {
        let mut b = Bench::new(840.0, 620.0);
        let head = b.plan().head;
        let (before, next) = (pos2(head.right() - 130.0, head.center().y), pos2(head.right() - 85.0, head.center().y));
        b.params.set_plain(P::Swing.into(), 0.6);
        for k in 1..=KITS.len() {
            // What was turned belongs to the kit and leaves with it.
            b.params.set_plain(IDS[3][DECAY].into(), 0.5);
            b.click(next);
            assert_eq!(b.params.kit_index(), k % KITS.len());
            assert!((0..PADS).all(|p| !b.params.touched(p)));
        }
        b.click(before);
        assert_eq!(b.params.kit_index(), KITS.len() - 1);
        // What belongs to the instrument stays.
        assert!((b.params.get_plain(P::Swing.into()).unwrap() - 0.6).abs() < 1e-3);

        b.click(pos2(head.left() + 40.0, head.center().y));
        assert!(b.params.stage.browsing.load(Ordering::Relaxed));
        b.wait(0.5);
        // It opens where the current kit is, the last. Every button of the
        // list is somewhere: roll through it from the top and press.
        let sheet = b.plan().sheet;
        let roll = |b: &mut Bench, y: f32| {
            b.frame(vec![egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, y), phase: egui::TouchPhase::Move, modifiers: egui::Modifiers::default() }]);
            b.wait(0.3);
        };
        b.frame(vec![egui::Event::PointerMoved(sheet.center())]);
        roll(&mut b, 2000.0);
        let mut seen = std::collections::HashSet::new();
        for _ in 0..12 {
            for y in (sheet.top() as i32 + 20..sheet.bottom() as i32 - 20).step_by(17) {
                for x in (sheet.left() as i32 + 30..sheet.right() as i32 - 30).step_by(45) {
                    b.press(pos2(x as f32, y as f32), true);
                    b.press(pos2(x as f32, y as f32), false);
                    seen.insert(b.params.kit_index());
                }
            }
            roll(&mut b, -60.0);
        }
        assert_eq!(seen.len(), KITS.len(), "{seen:?}");
        b.click(pos2(head.left() + 40.0, head.center().y));
        assert!(!b.params.stage.browsing.load(Ordering::Relaxed));
    }

    #[test]
    fn day_and_night_and_the_instruments_own_buttons() {
        let mut b = Bench::new(840.0, 620.0);
        let Plan { head, bar, .. } = b.plan();
        b.click(pos2(head.right() - 20.0, head.center().y));
        assert!(b.params.day.load());
        let bar = bar.unwrap();
        b.click(pos2(bar.right() - 40.0, bar.center().y));
        assert!(b.params.white.value());
        b.click(pos2(bar.right() - 150.0, bar.center().y));
        assert!(!b.params.white.value());
    }

    /// Drawing costs nothing when nothing happens: every spring comes to
    /// rest, and no other frame is asked for. A hit wakes the panel.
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
            assert_eq!(b.next, Duration::MAX, "{w}x{h}");
            assert!(!b.egui.has_requested_repaint(), "{w}x{h}");
            b.params.stage.note(3, 20);
            let t = std::time::Instant::now();
            while !b.egui.has_requested_repaint() {
                assert!(t.elapsed() < Duration::from_secs(2), "{w}x{h}");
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
        let mut b = Bench::new(840.0, 620.0);
        let mut run = |name: &str, busy: bool| {
            let t = std::time::Instant::now();
            let (mut n, mut triangles) = (0, 0);
            while n < 600 {
                if busy && n % 8 == 0 {
                    b.params.stage.note(n / 8 % PADS, 110);
                }
                b.time += 1.0 / 60.0;
                let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size)), time: Some(b.time), focused: true, ..Default::default() };
                let out = b.egui.run_ui(input, |ui| b.face.ui(ui, &b.ctx));
                triangles = b.egui.tessellate(out.shapes, 2.0).iter().map(|c| if let egui::epaint::Primitive::Mesh(m) = &c.primitive { m.indices.len() / 3 } else { 0 }).sum::<usize>();
                n += 1;
            }
            println!("{name}: {:.0} microseconds a frame, {triangles} triangles", t.elapsed().as_secs_f64() / n as f64 * 1e6);
        };
        run("at rest", false);
        run("on a beat", true);
    }

    /// `DREAMER_SHOTS=dir cargo test --release --lib every_size -- --ignored`
    #[test]
    #[ignore]
    fn every_size() {
        let dir = std::path::PathBuf::from(std::env::var("DREAMER_SHOTS").unwrap_or_else(|_| "target/shots".into()));
        std::fs::create_dir_all(&dir).unwrap();
        for (w, h) in [(840, 620), (320, 480), (390, 760), (430, 860), (600, 480), (768, 1024), (1280, 800), (1600, 700)] {
            let mut b = Bench::new(w as f32, h as f32);
            b.png(&dir.join(format!("{w}x{h}.png")));
        }
        // In the middle of a beat, another kit, by day.
        let mut b = Bench::new(840.0, 620.0);
        b.params.set_plain(P::Kit.into(), 18.0);
        b.params.day.store(true);
        b.params.pad.store(9);
        b.params.set_plain(IDS[9][TUNE].into(), 3.5);
        b.params.set_plain(IDS[9][DECAY].into(), -0.4);
        b.params.set_plain(IDS[9][LEVEL].into(), 9.0);
        b.wait(1.5);
        for (pad, v) in [(0, 127), (4, 70), (9, 120), (15, 90)] {
            b.params.stage.note(pad, v);
            b.wait(0.034);
        }
        b.png(&dir.join("beat.png"));
        for (w, h) in [(840, 620), (390, 760), (320, 480)] {
            let mut b = Bench::new(w as f32, h as f32);
            b.params.set_plain(P::Kit.into(), 16.0);
            b.params.stage.browsing.store(true, Ordering::Relaxed);
            b.wait(1.5);
            b.png(&dir.join(format!("kits_{w}x{h}.png")));
            b.params.stage.browsing.store(false, Ordering::Relaxed);
            b.face.second = true;
            b.wait(1.0);
            b.png(&dir.join(format!("groove_{w}x{h}.png")));
        }
    }
}
