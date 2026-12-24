//! Colour: every district has its circuit board. Lacquer, print, wiring and
//! keycaps are given in Oklch, under the lamp; without it everything keeps its
//! hue and loses its light.

use crate::kits::KITS;
use egui::Color32;

/// Lightness, chroma and hue in degrees.
type Lch = (f32, f32, f32);

/// The colour as the screen can show it: what it cannot, loses chroma and
/// keeps its hue.
pub fn oklch((l, mut c, h): Lch) -> Color32 {
    let (sin, cos) = h.to_radians().sin_cos();
    let mut rgb = [0.0; 3];
    for _ in 0..24 {
        let (a, b) = (c * cos, c * sin);
        let p = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
        let q = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
        let r = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
        rgb = [
            4.076_741_7 * p - 3.307_711_6 * q + 0.230_969_94 * r,
            -1.268_438 * p + 2.609_757_4 * q - 0.341_319_4 * r,
            -0.004_196_086_3 * p - 0.703_418_6 * q + 1.707_614_7 * r,
        ];
        if rgb.iter().all(|x| (-0.002..=1.002).contains(x)) {
            break;
        }
        c *= 0.92;
    }
    let [r, g, b] = rgb.map(|x| {
        let x = x.clamp(0.0, 1.0);
        let x = if x <= 0.003_130_8 { 12.92 * x } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 };
        (x * 255.0 + 0.5) as u8
    });
    Color32::from_rgb(r, g, b)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t + 0.5) as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

/// WCAG contrast between two colours, 1 to 21.
fn contrast(a: Color32, b: Color32) -> f32 {
    let y = |c: Color32| {
        let f = |x: u8| {
            let x = f32::from(x) / 255.0;
            if x <= 0.040_45 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
    };
    let (p, q) = (y(a), y(b));
    (p.max(q) + 0.05) / (p.min(q) + 0.05)
}

/// The darker or the lighter of two inks, whichever can be read on `fill`.
fn ink(fill: Color32, dark: Lch, light: Lch) -> Color32 {
    let (d, l) = (oklch(dark), oklch(light));
    if contrast(d, fill) > contrast(l, fill) { d } else { l }
}

/// What a district's board is made of.
struct Board {
    lacquer: Lch,
    /// Two inks for the print: the first that can be read is used.
    print: [Lch; 2],
    /// Bare metal: the name of the town, lugs and holes.
    metal: Lch,
    /// The wide track that runs around the board.
    street: Lch,
    /// The label with the name of the kit.
    tape: Lch,
    /// The hue of the lamps in the keys: one that no key has.
    lamp: f32,
    /// Keycaps: skins, metal, toms and hand drums, small things.
    keys: [Lch; FAMILIES],
}

pub const FAMILIES: usize = 4;

const GOLD: Lch = (0.80, 0.105, 86.0);
const PAPER: Lch = (0.975, 0.012, 120.0);
const INK: Lch = (0.20, 0.02, 60.0);

const BOARDS: [Board; 6] = [
    // Detroit: factory green, and the paint shop.
    Board {
        lacquer: (0.465, 0.125, 151.0),
        print: [PAPER, INK],
        metal: GOLD,
        street: (0.81, 0.195, 140.0),
        tape: (0.40, 0.125, 262.0),
        lamp: 27.0,
        keys: [(0.925, 0.035, 95.0), (0.765, 0.05, 235.0), (0.715, 0.165, 50.0), (0.50, 0.09, 215.0)],
    },
    // Warehouse: black lacquer, hazard yellow.
    Board {
        lacquer: (0.235, 0.008, 100.0),
        print: [(0.88, 0.165, 98.0), (0.88, 0.165, 98.0)],
        metal: GOLD,
        street: (0.86, 0.17, 97.0),
        tape: (0.46, 0.17, 27.0),
        lamp: 145.0,
        keys: [(0.83, 0.012, 90.0), (0.86, 0.165, 95.0), (0.585, 0.20, 28.0), (0.955, 0.004, 90.0)],
    },
    // Minneapolis: no need to say why.
    Board {
        lacquer: (0.39, 0.16, 301.0),
        print: [(0.975, 0.012, 310.0), INK],
        metal: GOLD,
        street: (0.79, 0.13, 312.0),
        tape: (0.25, 0.03, 300.0),
        lamp: 145.0,
        keys: [(0.955, 0.012, 330.0), (0.82, 0.135, 86.0), (0.565, 0.195, 8.0), (0.78, 0.10, 300.0)],
    },
    // Memphis: river blue, rink colours.
    Board {
        lacquer: (0.415, 0.14, 258.0),
        print: [(0.975, 0.01, 250.0), INK],
        metal: GOLD,
        street: (0.82, 0.115, 215.0),
        tape: (0.49, 0.19, 5.0),
        lamp: 27.0,
        keys: [(0.94, 0.025, 95.0), (0.77, 0.14, 355.0), (0.87, 0.155, 93.0), (0.77, 0.11, 190.0)],
    },
    // Kingston: bare amber board, as in the cheapest radios, and painted boxes.
    Board {
        lacquer: (0.70, 0.12, 74.0),
        print: [(0.21, 0.045, 50.0), (0.95, 0.04, 85.0)],
        metal: (0.47, 0.115, 42.0),
        street: (0.90, 0.11, 90.0),
        tape: (0.41, 0.10, 152.0),
        lamp: 100.0,
        keys: [(0.945, 0.035, 90.0), (0.77, 0.115, 188.0), (0.585, 0.195, 15.0), (0.70, 0.16, 140.0)],
    },
    // New York: brick, and the colours of the trains.
    Board {
        lacquer: (0.44, 0.165, 26.0),
        print: [(0.975, 0.01, 40.0), INK],
        metal: GOLD,
        street: (0.79, 0.145, 55.0),
        tape: (0.29, 0.05, 262.0),
        lamp: 27.0,
        keys: [(0.96, 0.006, 200.0), (0.855, 0.165, 90.0), (0.70, 0.145, 150.0), (0.50, 0.15, 258.0)],
    },
];

macro_rules! colours {
    ($(#[$doc:meta])* $name:ident { $($(#[$about:meta])* $c:ident),+ $(,)? } $(with $($more:ident: $t:ty),+)?) => {
        $(#[$doc])*
        #[derive(Clone, Copy)]
        pub struct $name { $($(#[$about])* pub $c: Color32,)+ $($(pub $more: $t),+)? }

        impl $name {
            /// On the way from this to another.
            pub fn toward(&self, to: &Self, t: f32) -> Self {
                Self { $($c: mix(self.$c, to.$c, t),)+ $($($more: self.$more.between(&to.$more, t)),+)? }
            }
        }
    };
}

trait Between {
    fn between(&self, to: &Self, t: f32) -> Self;
}
impl Between for f32 {
    fn between(&self, to: &Self, t: f32) -> Self {
        self + (to - self) * t
    }
}
impl Between for Key {
    fn between(&self, to: &Self, t: f32) -> Self {
        self.toward(to, t)
    }
}
impl<T: Between, const N: usize> Between for [T; N] {
    fn between(&self, to: &Self, t: f32) -> Self {
        std::array::from_fn(|k| self[k].between(&to[k], t))
    }
}

colours! {
    /// A keycap, and what belongs to it: its wire, and the track of the pots
    /// while its pad is chosen.
    Key {
        face,
        side,
        ink,
        /// Its colour where it gives light.
        lit,
        /// Its colour as the insulation of a wire.
        wire,
    }
}

colours! {
    /// Every colour on the panel.
    Look {
        lacquer,
        /// Where copper lies under the lacquer: areas, and lines.
        plane,
        trace,
        street,
        on_street,
        /// The street where it gives light.
        neon,
        print,
        soft,
        gold,
        hole,
        /// The brown board the keys are on.
        base,
        /// Tin, in its shadow and in its light.
        dull,
        tin,
        cream,
        groove,
        carbon,
        rail,
        on_rail,
        tape,
        epoxy,
        lamp,
    }
    with
    keys: [Key; FAMILIES],
    // The small keys of the panel itself.
    grey: Key,
    // 1 under the lamp, 0 in the dark.
    light: f32
}

/// Letters pressed into tape are white, and those on a chip nearly.
pub const PRESSED: Color32 = Color32::from_rgb(252, 252, 248);
pub const ON_EPOXY: Color32 = Color32::from_rgb(214, 210, 200);

impl Look {
    /// The board of `kit`, `light` between 0 (dark) and 1 (under the lamp).
    pub fn new(kit: usize, light: f32) -> Self {
        let k = &KITS[kit.min(KITS.len() - 1)];
        let b = &BOARDS[k.district as usize];
        // In the dark a thing keeps `rest` of its lightness.
        let at = |(l, c, h): Lch, rest: f32| oklch((l * (rest + (1.0 - rest) * light), c * (0.85 + 0.15 * light), h));
        let turned = |(l, c, h): Lch, up: f32, more: f32| (l + up, c * more, h + 6.0 * k.shade);
        let lacquer = at(turned(b.lacquer, 0.018 * k.shade, 1.0), 0.54);
        let print = {
            let [a, z] = b.print.map(|p| at(p, 0.93));
            if contrast(a, lacquer) >= 4.5 { a } else { z }
        };
        let key = |c: Lch, rest: f32| {
            let face = at(c, rest);
            let bright = |l: f32, more: f32| oklch((l, (c.1 * more).min(0.19), c.2));
            Key {
                face,
                side: mix(face, Color32::BLACK, 0.42),
                ink: ink(face, INK, PAPER),
                lit: bright(c.0.max(0.80), 1.15),
                wire: at((c.0 * 0.86, c.1, c.2), 0.52),
            }
        };
        let street = at(turned(b.street, 0.0, 1.0), 0.88);
        let rail = at((0.835, 0.007, 245.0), 0.42);
        let tape = at(b.tape, 0.85);
        let epoxy = at((0.235, 0.004, 90.0), 0.72);
        Self {
            lacquer,
            plane: at(turned(b.lacquer, 0.018 * k.shade + 0.022, 1.02), 0.54),
            trace: at(turned(b.lacquer, 0.018 * k.shade + 0.062, 1.08), 0.56),
            street,
            on_street: ink(street, INK, PAPER),
            neon: oklch(b.street),
            print,
            soft: mix(print, lacquer, 0.17),
            gold: if b.metal.0 > b.lacquer.0 { at(b.metal, 0.72) } else { at(b.metal, 1.25) },
            hole: at((0.16, 0.01, 90.0), 0.6),
            base: at((0.285, 0.045, 33.0), 0.62),
            // In the dark none stops halfway, where neither ink can be read.
            keys: b.keys.map(|c| key(c, if (0.70..0.88).contains(&c.0) { 0.49 / c.0 } else { 0.70 })),
            grey: key((0.80, 0.008, 90.0), 0.60),
            dull: at((0.60, 0.008, 250.0), 0.55),
            tin: at((0.90, 0.006, 250.0), 0.60),
            cream: at((0.935, 0.03, 92.0), 0.78),
            groove: at((0.52, 0.04, 80.0), 0.60),
            carbon: at((0.215, 0.006, 60.0), 0.72),
            rail,
            on_rail: ink(rail, (0.20, 0.01, 250.0), PAPER),
            tape,
            epoxy,
            lamp: oklch((if b.lamp < 60.0 { 0.68 } else { 0.84 }, 0.225, b.lamp)),
            light,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_printed_can_be_read() {
        for (k, kit) in KITS.iter().enumerate() {
            for light in [0.0, 1.0] {
                let l = Look::new(k, light);
                let mut pairs = vec![
                    ("print", l.print, l.lacquer, 5.0),
                    ("print over copper", l.print, l.trace, 4.0),
                    ("print on a plane", l.print, l.plane, 4.5),
                    ("soft print", l.soft, l.lacquer, 3.6),
                    ("street", l.on_street, l.street, 6.0),
                    ("rail", l.on_rail, l.rail, 5.5),
                    ("tape", PRESSED, l.tape, 6.0),
                    ("chip", ON_EPOXY, l.epoxy, 8.0),
                    ("small key", l.grey.ink, l.grey.face, 5.0),
                    ("rail pots", l.neon, l.carbon, 6.0),
                    ("logo", l.gold, l.lacquer, 2.2),
                    ("street on the board", l.street, l.lacquer, 1.7),
                ];
                for key in &l.keys {
                    pairs.push(("key", key.ink, key.face, 4.2));
                    pairs.push(("track", key.lit, l.carbon, 5.0));
                }
                for (what, a, b, least) in pairs {
                    assert!(contrast(a, b) >= least, "{}, light {light}: {what} {:.2}", kit.name, contrast(a, b));
                }
            }
        }
    }

    #[test]
    fn boards_of_two_districts_are_not_mistaken_for_each_other() {
        for (i, a) in BOARDS.iter().enumerate() {
            for b in &BOARDS[..i] {
                let (p, q) = (oklch(a.lacquer), oklch(b.lacquer));
                let apart = [(p.r(), q.r()), (p.g(), q.g()), (p.b(), q.b())]
                    .iter()
                    .map(|&(x, y)| (f32::from(x) - f32::from(y)).powi(2))
                    .sum::<f32>()
                    .sqrt();
                assert!(apart > 60.0, "{apart}");
            }
        }
    }
}
