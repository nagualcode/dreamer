//! Where everything goes, from the room there is. Nothing here asks what it
//! runs on: two arrangements are worked out, keys beside the pots and keys
//! above them, and the one that draws larger is used.

use super::parts::{bundle, logo_width};
use crate::params::KNOBS;
use egui::{Pos2, Rect, Vec2, pos2, vec2};

/// From this width on the instrument's own controls have a rail of their own.
const ROOMY: f32 = 560.0;

pub struct Plan {
    pub all: Rect,
    /// The scale of small things: 1 in the window the panel opens in.
    pub u: f32,
    pub head: Head,
    /// The board under the keys.
    pub keys: Rect,
    pub ribbon: Option<Ribbon>,
    pub sheet: Sheet,
    /// The pots of the chosen pad.
    pub pots: [Seat; KNOBS],
    /// Room for a few more parts below them.
    pub spare: Option<Rect>,
    /// Swing, drift and volume, and the two slide switches: on the rail, or
    /// on the second page of the sheet.
    pub groove: [Seat; 3],
    pub slides: [Rect; 2],
    pub rail: Option<Rect>,
}

pub struct Head {
    pub logo: Option<Rect>,
    /// Where the name of the district is printed, when it is not on the street.
    pub city: Option<Rect>,
    /// Room for the label with the kit's name, and whether it starts at the
    /// left of it or sits in the middle.
    pub tape: Rect,
    pub left: bool,
    pub steps: [Rect; 2],
    pub lamp: Rect,
    /// The street with the kit's note on it.
    pub street: Option<Rect>,
}

pub struct Sheet {
    pub all: Rect,
    /// The name of the pad, or the two pages.
    pub title: Rect,
    pub reset: Rect,
    pub body: Rect,
}

/// The cable from the keys to the pots, a wire for each pad.
pub struct Ribbon {
    pub wires: Vec<Vec<Pos2>>,
    pub pitch: f32,
    /// The connectors at its ends.
    pub plugs: [Rect; 2],
}

/// The place of a pot: what is sensitive around it, its middle and radius.
#[derive(Clone, Copy)]
pub struct Seat {
    pub hit: Rect,
    pub at: Pos2,
    pub r: f32,
    pub label: Label,
}

/// Where a pot has its name and value.
#[derive(Clone, Copy, PartialEq)]
pub enum Label {
    /// Under it, in one line or two.
    Below(usize),
    Beside,
}

/// Letters that belong to something of radius `r`.
pub fn letters(r: f32) -> f32 {
    (4.6 + 0.22 * r).clamp(11.0, 19.0)
}

/// `N` pots in `body`, as large as they get.
fn seats<const N: usize>(body: Rect) -> [Seat; N] {
    let (mut best, mut cols, mut lines) = (0.0, 1, 1);
    for c in (1..=N).filter(|&c| N.is_multiple_of(c)) {
        let cell = vec2(body.width() / c as f32, body.height() / (N / c) as f32);
        for l in [2, 1] {
            // Names need some width too.
            let mut r = f32::min(0.385 * cell.x, 84.0);
            for _ in 0..4 {
                r = r.min((cell.y - 1.2 * letters(r) * l as f32 - 7.0) / 2.42);
            }
            // A second line is worth a little of the size.
            if r * if l == 2 { 1.12 } else { 1.0 } > best && cell.x > 46.0 {
                (best, cols, lines) = (r * if l == 2 { 1.12 } else { 1.0 }, c, l);
            }
        }
    }
    let r = best / if lines == 2 { 1.12 } else { 1.0 };
    let cell = vec2(body.width() / cols as f32, body.height() / (N / cols) as f32);
    let tall = 2.42 * r + 5.0 + 1.2 * letters(r) * lines as f32;
    std::array::from_fn(|k| {
        let hit = Rect::from_min_size(body.min + vec2((k % cols) as f32 * cell.x, (k / cols) as f32 * cell.y), cell);
        let top = hit.center().y - 0.5 * tall;
        Seat { hit, at: pos2(hit.center().x, top + 1.26 * r), r, label: Label::Below(lines) }
    })
}

/// Where a few chips go below the pots, if there is room for both.
fn spare(body: Rect, u: f32) -> (Rect, Option<Rect>) {
    let less = body.with_max_y(body.bottom() - 45.0 * u);
    let (all, some) = (seats::<KNOBS>(body), seats::<KNOBS>(less));
    if body.width() > 250.0 && some[0].r > (0.76 * all[0].r).max(35.0) {
        (less, Some(body.with_min_y(less.bottom())))
    } else {
        (body, None)
    }
}

fn head(r: Rect, u: f32, roomy: bool) -> Head {
    if roomy {
        // A street only where there is room for more than one line.
        let band = if r.height() > 66.0 { (21.0 * u).clamp(18.0, 27.0) } else { 0.0 };
        let row = r.with_max_y(r.bottom() - if band > 0.0 { band + 0.14 * r.height() } else { 0.0 });
        let h = row.height();
        let k = (0.88 * h).max(39.0);
        let square = |x: f32| Rect::from_min_size(pos2(x, row.center().y - 0.5 * k), Vec2::splat(k));
        let lamp = square(row.right() - k);
        let next = square(lamp.left() - 1.3 * k);
        let before = square(next.left() - 1.1 * k);
        let high = 0.56 * h;
        let logo = Rect::from_min_size(pos2(row.left(), row.center().y - 0.5 * high), vec2(logo_width(high), high));
        let tape =
            Rect::from_min_max(pos2(logo.right() + 0.36 * h, row.top()), pos2(before.left() - 0.3 * h, row.bottom()));
        return Head {
            logo: Some(logo),
            city: None,
            tape,
            left: true,
            steps: [before, next],
            lamp,
            street: (band > 0.0).then(|| r.with_min_y(r.bottom() - band)),
        };
    }
    let single = r.height() < 66.0;
    let row = if single { r } else { r.with_min_y(r.bottom() - 44.0) };
    let h = row.height();
    let small = if single { h } else { 32.0 };
    let lamp = Rect::from_min_size(pos2(r.right() - small, r.top()), Vec2::splat(small));
    let row = if single { row.with_max_x(lamp.left() - 6.0) } else { row };
    let steps = [row.with_max_x(row.left() + h), row.with_min_x(row.right() - h)];
    let logo = Rect::from_min_size(r.min + vec2(0.0, 5.0), vec2(logo_width(21.0), 21.0));
    Head {
        logo: (!single).then_some(logo),
        city: (!single)
            .then(|| Rect::from_min_max(pos2(logo.right() + 10.0, r.top()), pos2(lamp.left() - 8.0, r.top() + small))),
        tape: row.shrink2(vec2(h + 7.0, 0.0)),
        left: false,
        steps,
        lamp,
        street: None,
    }
}

/// The sheet beside or below the cable's end.
fn sheet(all: Rect, title: f32, name: f32) -> Sheet {
    let title = Rect::from_min_max(pos2(all.left() + name, all.top()), pos2(all.right(), all.top() + title));
    // A very narrow sheet has no room for it: a double click does the same.
    let key = vec2(if title.width() < 190.0 { 0.0 } else { 58.0 }, title.height().min(32.0));
    let reset = Rect::from_min_size(pos2(title.right() - key.x, title.center().y - 0.5 * key.y), key);
    Sheet { all, title, reset, body: all.with_min_y(title.bottom() + 4.0) }
}

impl Plan {
    pub fn new(all: Rect) -> Self {
        let ways =
            [(true, 0.50), (true, 0.46), (true, 0.42), (false, 0.56), (false, 0.52), (false, 0.60), (false, 0.64)];
        let mut best = Self::try_out(all, ways[0].0, ways[0].1);
        for (wide, share) in ways.into_iter().skip(1) {
            let other = Self::try_out(all, wide, share);
            if other.worth() > 1.04 * best.worth() {
                best = other;
            }
        }
        best
    }

    /// How large it draws: keys and pots count alike.
    fn worth(&self) -> f32 {
        self.keys.width().min(self.keys.height()) * seats::<KNOBS>(self.sheet.body)[0].r
    }

    /// Keys beside the pots or above them, with their `share` of the room.
    fn try_out(all: Rect, wide: bool, share: f32) -> Self {
        let (w, h) = (all.width(), all.height());
        let u = f32::min(w / 960.0, h / 640.0).clamp(0.72, 1.5);
        let gap = (0.018 * w.min(h)).clamp(6.0, 15.0);
        let roomy = w >= ROOMY;
        let rail = roomy.then(|| all.with_min_y(all.bottom() - (0.122 * h).min(0.092 * w).clamp(52.0, 88.0)));
        let r = Rect::from_min_max(
            all.min + Vec2::splat(gap),
            pos2(all.right() - gap, rail.map_or(all.bottom(), |b| b.top()) - gap),
        );
        let top = if h < 430.0 || (!roomy && h < 600.0) {
            42.0
        } else if roomy {
            (0.142 * h).min(0.118 * w).clamp(72.0, 116.0)
        } else {
            84.0
        };
        let top = r.with_max_y(r.top() + top);
        let mid = r.with_min_y(top.bottom() + gap);

        let pitch = (2.9 * u).clamp(1.7, 3.8);
        let cable = 16.0 * pitch;
        let title = if cable + 8.0 > 38.0 { cable + 8.0 } else { 36.0 };
        let (keys, ribbon, sheet) = if wide {
            let lane = if w > 520.0 { cable + 14.0 } else { 0.0 };
            let free = mid.width() - lane - 2.0 * gap;
            // Keys may be oblong, but not much.
            let side = (share * free).min(mid.height() / 0.72).max(mid.height() / 1.5).min(0.62 * free);
            let keys = mid.with_max_x(mid.left() + side);
            let left = keys.right() + lane + if lane > 0.0 { 1.5 * gap } else { gap };
            let area = mid.with_min_x(left);
            if lane > 0.0 {
                let (x, y) = (0.5 * (keys.right() + left) - 0.1 * gap, area.top() + 0.5 * title);
                let start = pos2(keys.right() - 2.0, keys.bottom() - 0.5 * cable - 12.0 * u);
                let way = [start, pos2(x, start.y), pos2(x, y), pos2(left + 5.0, y)];
                let plug = |x: f32, y: f32| Rect::from_center_size(pos2(x, y), vec2(9.0, cable + 5.0));
                (
                    keys,
                    Some(Ribbon {
                        wires: bundle(&way, 16, pitch, 0.5 * cable + 1.0),
                        pitch,
                        plugs: [plug(start.x - 2.0, start.y), plug(left + 6.0, y)],
                    }),
                    sheet(area, title, 24.0),
                )
            } else {
                (keys, None, sheet(area, 34.0, 0.0))
            }
        } else {
            let lane = if h > 560.0 { cable + 10.0 } else { 0.0 };
            let free = mid.height() - lane - 2.0 * gap;
            let tall = (share * free).min(1.12 * mid.width()).max(0.52 * mid.width()).min(free - 118.0);
            let keys = mid.with_max_y(mid.top() + tall);
            let area = mid.with_min_y(keys.bottom() + lane + if lane > 0.0 { 1.2 * gap } else { gap });
            if lane > 0.0 {
                let y = 0.5 * (keys.bottom() + area.top());
                let (x0, x1) = (keys.right() - 0.5 * cable - 12.0, area.left() + 0.5 * cable + 3.0);
                let way = [pos2(x0, keys.bottom() - 2.0), pos2(x0, y), pos2(x1, y), pos2(x1, area.top() + 5.0)];
                let plug = |x: f32, y: f32| Rect::from_center_size(pos2(x, y), vec2(cable + 5.0, 9.0));
                (
                    keys,
                    Some(Ribbon {
                        wires: bundle(&way, 16, pitch, 0.5 * cable + 1.0),
                        pitch,
                        plugs: [plug(x0, keys.bottom() - 4.0), plug(x1, area.top() + 6.0)],
                    }),
                    sheet(area, 38.0, cable + 14.0),
                )
            } else {
                (keys, None, sheet(area, 34.0, 0.0))
            }
        };
        let (body, spare) = spare(sheet.body, u);
        let (groove, slides) = rail.map_or_else(|| page(sheet.body), |r| shelf(r, gap));
        Self { all, u, head: head(top, u, roomy), keys, ribbon, pots: seats(body), spare, sheet, groove, slides, rail }
    }
}

/// The instrument's own controls on the rail, side by side.
fn shelf(rail: Rect, gap: f32) -> ([Seat; 3], [Rect; 2]) {
    let r = rail.shrink2(vec2(gap + 0.030 * rail.width(), 0.0));
    let h = r.height();
    let radius = 0.33 * h;
    // Shares of the width: three pots, a short switch and a long one.
    let (pot, short, long) = (1.0, 1.02, 1.95);
    let one = r.width() / (3.0 * pot + short + long);
    let mut x = r.left();
    let mut next = |share: f32| {
        let place = Rect::from_min_size(pos2(x, r.top()), vec2(share * one, h));
        x += share * one;
        place
    };
    let seat =
        |hit: Rect| Seat { hit, at: pos2(hit.left() + 1.25 * radius, hit.center().y), r: radius, label: Label::Beside };
    let swing = seat(next(pot));
    let steps = next(short);
    let (drift, volume) = (seat(next(pot)), seat(next(pot)));
    let keys = next(long);
    ([swing, drift, volume], [steps, keys].map(|s| s.shrink2(vec2(0.0, 0.5 * (h - (0.62 * h).clamp(34.0, 46.0))))))
}

/// The instrument's own controls on a page of the sheet.
fn page(body: Rect) -> ([Seat; 3], [Rect; 2]) {
    // The switches side by side, or one below the other.
    let one = body.width() > 270.0;
    let high = if one { 44.0 } else { 34.0 };
    let low = body.with_min_y(body.bottom() - if one { high } else { 2.0 * high });
    let slides = if one {
        let split = low.left() + 0.36 * low.width();
        [low.with_max_x(split - 4.0), low.with_min_x(split + 4.0)]
    } else {
        [low.with_max_y(low.top() + high), low.with_min_y(low.top() + high)]
    };
    (seats(body.with_max_y(low.top() - 4.0)), slides)
}

/// The place of pad `k`: four rows of four, the first at the bottom left.
pub fn cell(keys: Rect, k: usize) -> Rect {
    let r = keys.shrink((0.014 * keys.width().min(keys.height())).clamp(3.0, 9.0));
    let size = vec2(r.width() / 4.0, r.height() / 4.0);
    Rect::from_min_size(pos2(r.left() + (k % 4) as f32 * size.x, r.bottom() - (k / 4 + 1) as f32 * size.y), size)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// The window it opens in; hosts' panels and small, tall and wide windows;
    /// tablets and telephones both ways round.
    pub const ROOMS: [(f32, f32); 24] = [
        (960.0, 640.0),
        (320.0, 380.0),
        (320.0, 480.0),
        (480.0, 380.0),
        (560.0, 420.0),
        (600.0, 480.0),
        (600.0, 1000.0),
        (720.0, 480.0),
        (900.0, 900.0),
        (1280.0, 800.0),
        (1400.0, 420.0),
        (1920.0, 992.0),
        (2400.0, 700.0),
        (1180.0, 820.0),
        (820.0, 1180.0),
        (320.0, 1180.0),
        (375.0, 1180.0),
        (393.0, 852.0),
        (852.0, 393.0),
        (375.0, 812.0),
        (812.0, 380.0),
        (375.0, 667.0),
        (667.0, 380.0),
        (430.0, 860.0),
    ];

    #[test]
    fn everything_has_its_place_at_every_size() {
        for (w, h) in ROOMS {
            let all = Rect::from_min_size(Pos2::ZERO, vec2(w, h));
            let p = Plan::new(all);
            let mut parts = vec![
                ("tape", p.head.tape),
                ("before", p.head.steps[0]),
                ("next", p.head.steps[1]),
                ("lamp", p.head.lamp),
                ("keys", p.keys),
                ("sheet", p.sheet.all),
            ];
            parts.extend(p.rail.map(|r| ("rail", r)));
            parts.extend(p.head.street.map(|r| ("street", r)));
            for (i, (name, a)) in parts.iter().enumerate() {
                assert!(
                    all.expand(0.1).contains_rect(*a) && a.width() > 0.0 && a.height() > 0.0,
                    "{w}x{h}: {name} is {a:?}"
                );
                for (other, b) in &parts[..i] {
                    assert!(!a.shrink(0.6).intersects(b.shrink(0.6)), "{w}x{h}: {name} lies on {other}");
                }
            }
            let inside = |a: Rect, b: Rect| a.expand(0.6).contains_rect(b);
            assert!(
                p.pots.iter().all(|s| inside(p.sheet.body, s.hit)
                    && inside(s.hit, Rect::from_center_size(s.at, Vec2::splat(2.0 * s.r)))),
                "{w}x{h}"
            );
            let home = p.rail.unwrap_or(p.sheet.body);
            assert!(p.groove.iter().map(|s| s.hit).chain(p.slides).all(|r| inside(home, r)), "{w}x{h}");
            // Keys for a finger, pots that can be read.
            let key = cell(p.keys, 0);
            assert!(
                key.width().min(key.height()) >= if h < 480.0 && w < 480.0 { 38.0 } else { 46.0 },
                "{w}x{h}: keys of {:?}",
                key.size()
            );
            assert!(p.pots[0].r >= if w.min(h) < 480.0 { 19.0 } else { 26.0 }, "{w}x{h}: pots of {}", p.pots[0].r);
            assert!(
                p.groove[0].r >= 16.0 && p.head.steps[0].width() >= 38.0 && p.head.tape.width() >= 150.0,
                "{w}x{h}"
            );
            if let Some(c) = &p.ribbon {
                assert!(c.wires.iter().flatten().all(|q| all.contains(*q)), "{w}x{h}");
            }
        }
    }
}
