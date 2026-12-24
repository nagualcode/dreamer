//! Colour: one hue per kit, and a whole scheme grown from it in Oklch, by
//! night and by day.

use egui::Color32;

/// Lightness, chroma and hue (degrees) as the screen can show them: what it
/// cannot, loses chroma and keeps its hue.
pub fn oklch(l: f32, c: f32, h: f32) -> Color32 {
    let (sin, cos) = h.to_radians().sin_cos();
    let mut c = c;
    let mut rgb = [0.0; 3];
    for _ in 0..24 {
        let (a, b) = (c * cos, c * sin);
        let p = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
        let q = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
        let r = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
        rgb = [4.076_741_7 * p - 3.307_711_6 * q + 0.230_969_94 * r, -1.268_438 * p + 2.609_757_4 * q - 0.341_319_4 * r, -0.004_196_086_3 * p - 0.703_418_6 * q + 1.707_614_7 * r];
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

/// A colour at rest and lit, and what is written on each.
#[derive(Clone, Copy)]
pub struct Tones {
    pub rest: Color32,
    pub lit: Color32,
    pub on_rest: Color32,
    pub on_lit: Color32,
}

impl Tones {
    /// Night is 0, day is 1.
    pub fn new(hue: f32, day: f32) -> Self {
        let at = |night: (f32, f32), noon: (f32, f32)| oklch(night.0 + (noon.0 - night.0) * day, night.1 + (noon.1 - night.1) * day, hue);
        // Yellow is only yellow when it is light: in the dark it turns to mud.
        let sun = 0.055 * (-((hue - 100.0 + 180.0).rem_euclid(360.0) - 180.0).powi(2) / 1800.0).exp();
        Self { rest: at((0.40 + sun, 0.108), (0.865, 0.088)), lit: at((0.84, 0.135), (0.53, 0.165)), on_rest: at((0.95, 0.03), (0.27, 0.08)), on_lit: at((0.22, 0.06), (0.985, 0.01)) }
    }
}

/// What can be read on `fill`, anywhere between rest and lit.
pub fn on(fill: Color32, t: &Tones) -> Color32 {
    // Light as the eye adds it up, near enough.
    let y = |c: Color32| [(c.r(), 0.21), (c.g(), 0.72), (c.b(), 0.07)].map(|(x, w)| w * (f32::from(x) / 255.0).powi(2)).iter().sum::<f32>() + 0.05;
    let apart = |c: Color32| (y(c) / y(fill)).max(y(fill) / y(c));
    if apart(t.on_rest) > apart(t.on_lit) { t.on_rest } else { t.on_lit }
}

/// Families of drums: skins, metal, toms and hand drums, small things.
pub const FAMILIES: usize = 4;
const TURN: [f32; FAMILIES] = [0.0, 58.0, -44.0, 128.0];

#[derive(Clone, Copy)]
pub struct Look {
    pub ground: Color32,
    pub panel: Color32,
    /// Something that can be pressed, on the panel.
    pub raised: Color32,
    pub ink: Color32,
    pub soft: Color32,
    pub main: Tones,
    pub family: [Tones; FAMILIES],
}

impl Look {
    pub fn new(hue: f32, day: f32) -> Self {
        let at = |night: (f32, f32), noon: (f32, f32)| oklch(night.0 + (noon.0 - night.0) * day, night.1 + (noon.1 - night.1) * day, hue);
        Self {
            ground: at((0.165, 0.024), (0.965, 0.014)),
            panel: at((0.215, 0.030), (0.928, 0.026)),
            raised: at((0.290, 0.042), (0.880, 0.040)),
            ink: at((0.945, 0.016), (0.215, 0.035)),
            soft: at((0.755, 0.035), (0.440, 0.050)),
            main: Tones::new(hue, day),
            family: TURN.map(|t| Tones::new(hue + t, day)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::KITS;

    /// WCAG contrast between two colours.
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

    #[test]
    fn everything_written_can_be_read() {
        for k in &KITS {
            for day in [0.0, 1.0] {
                let l = Look::new(k.hue, day);
                for t in l.family.iter().chain([&l.main]) {
                    assert!(contrast(t.rest, t.on_rest) > 5.5, "{} day {day}: rest {}", k.name, contrast(t.rest, t.on_rest));
                    assert!(contrast(t.lit, t.on_lit) > 4.5, "{} day {day}: lit {}", k.name, contrast(t.lit, t.on_lit));
                    // And on the way from one to the other.
                    for i in 0..=10 {
                        let fill = mix(t.rest, t.lit, i as f32 / 10.0);
                        assert!(contrast(fill, on(fill, t)) > 3.0, "{} day {day}: {}", k.name, contrast(fill, on(fill, t)));
                    }
                }
                for (ink, on, least) in [(l.ink, l.ground, 12.0), (l.ink, l.raised, 9.0), (l.soft, l.ground, 4.5), (l.soft, l.panel, 4.5)] {
                    assert!(contrast(ink, on) > least, "{} day {day}: {}", k.name, contrast(ink, on));
                }
            }
        }
    }
}
