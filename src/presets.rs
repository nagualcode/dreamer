//! The factory presets: a kit, and what was turned on it.
//!
//! This table is where they are written; the panel lists them by district. The
//! hosts want files: `d-town-render --presets presets` writes one for every
//! preset and one for every kit as it comes, and a test compares them with
//! this table.

use crate::kits::{DISTRICTS, KITS};
use crate::params::{AIR, DECAY, IDS, LEVEL, P, PAN, TONE, TUNE, TownParams};
use std::fmt::Write;
use truce::prelude::*;

pub struct Preset {
    pub name: &'static str,
    pub note: &'static str,
    kit: &'static str,
    /// Where the second step falls, and whether the steps are eighths.
    pub swing: f32,
    pub eighths: bool,
    pub drift: f32,
    /// Pad, knob and value; everything else stays as the kit has it.
    turned: &'static [(&'static str, usize, f32)],
}

const fn on(
    kit: &'static str,
    name: &'static str,
    note: &'static str,
    (swing, eighths, drift): (f32, bool, f32),
    turned: &'static [(&'static str, usize, f32)],
) -> Preset {
    Preset { name, note, kit, swing, eighths, drift, turned }
}

const E: bool = true;
const S: bool = false;

#[rustfmt::skip]
pub static PRESETS: [Preset; 18] = [
    on("Gratiot Avenue", "Night Drive", "Wipers on, long kick, hats like wet tyres", (0.54, S, 0.25), &[
        ("Kick", DECAY, 0.30), ("Kick", TUNE, -1.0), ("Closed Hat", DECAY, -0.35), ("Closed Hat", TONE, 0.15), ("Open Hat", DECAY, -0.20), ("Clap", AIR, 0.25),
        ("High Tom", TUNE, -3.0), ("Mid Tom", TUNE, -3.0), ("Low Tom", TUNE, -3.0), ("High Tom", PAN, 0.4), ("Low Tom", PAN, -0.4),
    ]),
    on("1315 Broadway", "Breakfast on Broadway", "Daylight on the stairs: rounder, darker, still going", (0.56, S, 0.35), &[
        ("Kick", DECAY, 0.45), ("Kick", TUNE, -2.0), ("Kick", LEVEL, 1.0), ("Closed Hat", TONE, -0.30), ("Open Hat", TONE, -0.30), ("Open Hat", DECAY, 0.20), ("Snare", TONE, -0.20), ("Clap", TONE, -0.15),
    ]),
    on("Zug Island", "Assembly Line", "Nobody is late: short, hard, exactly the same every time", (0.50, S, 0.0), &[
        ("Kick", DECAY, -0.30), ("Kick", LEVEL, 3.0), ("Snare", DECAY, -0.45), ("Snare", TONE, 0.20), ("Snare", LEVEL, 3.0), ("Closed Hat", LEVEL, 3.0), ("Closed Hat", DECAY, -0.50), ("Open Hat", DECAY, -0.45), ("Crash", DECAY, -0.60), ("Crash", TUNE, -5.0), ("Crash", LEVEL, 3.0),
        ("Tom 1", TUNE, 5.0), ("Tom 3", TUNE, 5.0), ("Tom 5", TUNE, 5.0), ("Rim", TUNE, 3.0),
    ]),
    on("206 South Jefferson", "Red Bulb", "One light, low ceiling, long kick", (0.58, S, 0.20), &[
        ("Kick", DECAY, 0.40), ("Kick", TONE, -0.20), ("Kick", LEVEL, -1.5), ("Clap", AIR, 0.40), ("Clap", DECAY, 0.25), ("Closed Hat", TONE, -0.25), ("Open Hat", DECAY, 0.25), ("Snare", LEVEL, -3.0),
    ]),
    on("Loading Dock", "Fire Exit", "Everything against the door: bright, short, no manners", (0.50, S, 0.10), &[
        ("Kick", DECAY, -0.20), ("Kick", TONE, 0.35), ("Kick", LEVEL, 1.0), ("Snare", TUNE, 2.0), ("Snare", TONE, 0.30), ("Snare", DECAY, -0.25), ("Snare", LEVEL, 1.0), ("Closed Hat", TUNE, 2.0), ("Open Hat", DECAY, -0.35), ("Crash", DECAY, -0.30),
    ]),
    on("Third Shift", "6 AM Concrete", "The floor is empty and still shaking", (0.53, S, 0.15), &[
        ("Kick", TUNE, -3.0), ("Kick", DECAY, 0.50), ("Kick", LEVEL, -2.5), ("Snare", TUNE, -2.0), ("Snare", AIR, 0.30), ("Snare", DECAY, 0.35), ("Closed Hat", LEVEL, -2.0), ("Ride", LEVEL, 2.0),
    ]),
    on("Highway 7", "Bass Night Off", "The rim tuned all the way down, and nobody on bass", (0.50, S, 0.0), &[
        ("Rim", TUNE, -8.0), ("Rim", DECAY, 0.50), ("Rim", LEVEL, 3.0), ("Kick", TUNE, -1.0), ("Snare", TUNE, -2.0), ("Clap", LEVEL, 1.5), ("Clap", AIR, 0.20),
    ]),
    on("Kiowa Trail", "Lace Cuffs", "Tight, bright, a tambourine on every finger", (0.50, S, 0.0), &[
        ("Kick", DECAY, -0.25), ("Snare", TUNE, 2.0), ("Snare", TONE, 0.20), ("Clap", TUNE, 1.0), ("Tambourine", LEVEL, 3.0), ("Tambourine", PAN, 0.35), ("High Tom", TUNE, 3.0), ("Mid Tom", TUNE, 3.0), ("Low Tom", TUNE, 3.0),
    ]),
    on("Flying Cloud Drive", "Purple Overcast", "Big weather: long snare, low toms", (0.50, S, 0.10), &[
        ("Snare", DECAY, 0.45), ("Snare", AIR, 0.35), ("Snare", TUNE, -2.0), ("Crash", DECAY, 0.30), ("High Tom", TUNE, -4.0), ("Mid Tom", TUNE, -4.0), ("Low Tom", TUNE, -4.0),
        ("High Tom", DECAY, 0.30), ("Mid Tom", DECAY, 0.30), ("Low Tom", DECAY, 0.30), ("High Tom", PAN, 0.5), ("Low Tom", PAN, -0.5),
    ]),
    on("Orange Mound", "Trunk Rattle", "Three blocks away and already here", (0.50, S, 0.20), &[
        ("Kick", DECAY, 0.60), ("Kick", TUNE, -2.0), ("Kick", LEVEL, -1.5), ("Closed Hat", DECAY, -0.45), ("Cowbell", TUNE, -4.0), ("Cowbell", DECAY, 0.35), ("Snare", TONE, 0.15), ("Clap", LEVEL, 1.0),
    ]),
    on("Club No Name", "Rink Lights", "Eight wheels, a mirror ball, claps from the far side", (0.57, S, 0.25), &[
        ("Clap", LEVEL, 2.0), ("Clap", DECAY, 0.40), ("Clap", AIR, 0.30), ("Kick", DECAY, 0.35), ("Kick", TUNE, -1.0), ("Open Hat", DECAY, 0.20), ("Cowbell", PAN, -0.4), ("Claves", PAN, 0.5),
    ]),
    on("McLemore Avenue", "Tape Seven Side B", "A copy of a copy: dull, warm, a little unsteady", (0.55, S, 0.55), &[
        ("Kick", TONE, -0.40), ("Kick", DECAY, 0.20), ("Snare", TONE, -0.45), ("Clap", TONE, -0.45), ("Closed Hat", TONE, -0.60), ("Open Hat", TONE, -0.60), ("Cymbal", TONE, -0.60), ("Cowbell", TONE, -0.35),
    ]),
    on("Half Way Tree", "Fresh Dubplate", "Cut this afternoon, played tonight", (0.50, S, 0.0), &[
        ("Kick", DECAY, 0.30), ("Kick", TUNE, -2.0), ("Kick", LEVEL, -1.0), ("Rim", LEVEL, 3.0), ("Rim", TONE, 0.20), ("Snare", TUNE, 2.0), ("Closed Hat", DECAY, -0.40), ("Shaker", LEVEL, 2.0),
    ]),
    on("Waltham Park Road", "Lawn Dance", "Hands in front, boxes behind the fence", (0.62, E, 0.30), &[
        ("Kick", DECAY, 0.40), ("Kick", LEVEL, -1.5), ("High Conga", LEVEL, 2.0), ("Mid Conga", LEVEL, 2.0), ("Low Conga", LEVEL, 2.0), ("High Conga", PAN, 0.45), ("Low Conga", PAN, -0.45), ("High Timbale", PAN, -0.3), ("Low Timbale", PAN, 0.3), ("Snare", LEVEL, -1.5),
    ]),
    on("Cargill Avenue", "Pull Up", "So heavy they start the record again", (0.50, S, 0.0), &[
        ("Kick", TUNE, -4.0), ("Kick", DECAY, 0.55), ("Kick", LEVEL, -3.0), ("Snare", TUNE, 4.0), ("Snare", DECAY, -0.25), ("Claves", LEVEL, 2.0), ("Closed Hat", LEVEL, -2.0), ("Low Timbale", TUNE, -3.0),
    ]),
    on("Sedgwick Avenue", "Lamp Post Power", "Dusty, late, plugged into the street", (0.56, S, 0.45), &[
        ("Kick", TONE, -0.15), ("Kick", LEVEL, -1.0), ("Snare", TONE, -0.25), ("Snare", DECAY, 0.15), ("Closed Hat", TONE, -0.35), ("Open Hat", TONE, -0.35), ("Crash", TONE, -0.30), ("Kick", DECAY, 0.20),
    ]),
    on("116th and Lenox", "Cardboard Floor", "Flat boxes, white gloves, no sleeves", (0.50, S, 0.05), &[
        ("Kick", DECAY, -0.20), ("Kick", TUNE, 1.0), ("Snare", DECAY, -0.20), ("Snare", TONE, 0.20), ("Closed Hat", DECAY, -0.40), ("Tom 1", TUNE, 4.0), ("Tom 2", TUNE, 4.0), ("Tom 5", TUNE, -4.0), ("Tom 6", TUNE, -4.0),
    ]),
    on("Jerome Avenue", "Cross Bronx Echo", "From one side of the expressway to the other", (0.54, S, 0.20), &[
        ("Snare", DECAY, 0.50), ("Snare", AIR, 0.30), ("Snare", LEVEL, -1.0), ("Clap", DECAY, 0.45), ("Clap", AIR, 0.30), ("Tom 1", PAN, -0.8), ("Tom 2", PAN, 0.8), ("Tom 3", PAN, -0.6), ("Tom 4", PAN, 0.6), ("Tom 5", PAN, -0.4), ("Tom 6", PAN, 0.4),
        ("Tom 1", DECAY, 0.35), ("Tom 3", DECAY, 0.35), ("Tom 5", DECAY, 0.35),
    ]),
];

impl Preset {
    /// Its place in `KITS`.
    pub fn kit(&self) -> usize {
        KITS.iter().position(|k| k.name == self.kit).unwrap_or(0)
    }

    /// Where `knob` of `pad` stands, in the knob's own unit.
    pub fn knob(&self, pad: usize, knob: usize) -> f32 {
        let name = KITS[self.kit()].pads[pad].0;
        self.turned.iter().find(|t| t.0 == name && t.1 == knob).map_or(0.0, |t| t.2)
    }
}

/// The instrument as `kit` has it, or as `preset` has it.
pub fn loaded(kit: usize, preset: Option<&Preset>) -> TownParams {
    let params = TownParams::new();
    params.set_plain(P::Kit.into(), preset.map_or(kit, Preset::kit) as f64);
    if let Some(p) = preset {
        params.set_plain(P::Swing.into(), f64::from(p.swing));
        params.set_plain(P::Eighths.into(), f64::from(u8::from(p.eighths)));
        params.set_plain(P::Drift.into(), f64::from(p.drift));
        for (pad, ids) in IDS.iter().enumerate() {
            for (knob, &id) in ids.iter().enumerate() {
                params.set_plain(id.into(), f64::from(p.knob(pad, knob)));
            }
        }
    }
    params
}

/// The preset that is on the panel now: the kit is its kit, and every knob
/// stands where it left it.
pub fn current(params: &TownParams) -> Option<&'static Preset> {
    let kit = KITS[params.kit_index()].name;
    let at = |id: P, v: f32| params.get_plain(id.into()).is_some_and(|x| (x - f64::from(v)).abs() < 2e-3);
    PRESETS.iter().filter(|p| p.kit == kit).find(|p| {
        at(P::Swing, p.swing)
            && at(P::Drift, p.drift)
            && params.eighths.value() == p.eighths
            && IDS
                .iter()
                .enumerate()
                .all(|(pad, ids)| ids.iter().enumerate().all(|(knob, &id)| at(id, p.knob(pad, knob))))
    })
}

/// One file for a host's own browser: folder, file name, text. Every
/// parameter a preset is about is there, because a host leaves what is not
/// mentioned as it was. Volume and the keyboard layout are yours, not the
/// preset's, and are not mentioned.
fn file(kit: usize, preset: Option<&Preset>) -> (String, String, String) {
    let k = &KITS[kit];
    let folder = DISTRICTS[k.district as usize].1;
    let (name, note) = preset.map_or((k.name, k.note), |p| (p.name, p.note));
    // The same name keeps the same identity for ever (FNV-1a, 128 bits).
    let hash = format!("{folder}/{name}").bytes().fold(0x6c62_272e_07bb_0142_62b8_2175_6295_c58d_u128, |h, b| {
        (h ^ u128::from(b)).wrapping_mul(0x0100_0000_0000_0000_0000_013B)
    });
    let id = (hash & !(0xF << 76) & !(0x3 << 62)) | (0x8 << 76) | (0x2 << 62);
    let h = format!("{id:032x}");
    let uuid = [&h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..]].join("-");
    let mut t = format!(
        "uuid = \"{uuid}\"\nname = \"{name}\"\ncategory = \"{folder}\"\nauthor = \"Jardim Sonoro\"\ncomment = \"{note}\"\n\n[params]\nkit = {kit}\n"
    );
    let (swing, eighths, drift) = preset.map_or((0.5, false, 0.0), |p| (p.swing, p.eighths, p.drift));
    let _ = write!(t, "swing = {swing:?}\neighths = {}\ndrift = {drift:?}\n", u8::from(eighths));
    for (pad, fields) in FIELDS.iter().enumerate() {
        for (knob, unit) in ["level", "pan", "tune", "decay", "tone", "air"].iter().enumerate() {
            let _ = writeln!(t, "{fields}_{unit} = {:?}", preset.map_or(0.0, |p| p.knob(pad, knob)));
        }
    }
    (folder.into(), format!("{name}.preset"), t)
}

/// What the parameters of a pad are called in `TownParams`.
const FIELDS: [&str; 16] = [
    "kick", "snare", "rim", "clap", "closed", "open", "crash", "ride", "tom1", "tom2", "tom3", "perc1", "perc2",
    "bell", "jingle", "shaker",
];

/// Every file for the hosts, kit by kit: the kit as it comes, then its presets.
pub fn files() -> Vec<(String, String, String)> {
    (0..KITS.len())
        .flat_map(|k| {
            std::iter::once(file(k, None))
                .chain(PRESETS.iter().filter(move |p| p.kit() == k).map(move |p| file(k, Some(p))))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn presets_turn_knobs_that_are_there() {
        for (i, p) in PRESETS.iter().enumerate() {
            assert!(KITS.iter().any(|k| k.name == p.kit), "{}: no kit {}", p.name, p.kit);
            assert!(
                KITS.iter().map(|k| k.name).chain(PRESETS[..i].iter().map(|q| q.name)).all(|n| n != p.name),
                "{} is taken",
                p.name
            );
            assert!(p.name.len() <= 21 && p.note.len() <= 60, "{}", p.name);
            let pads = &KITS[p.kit()].pads;
            for (n, &(pad, knob, v)) in p.turned.iter().enumerate() {
                let at = pads.iter().position(|q| q.0 == pad).unwrap_or_else(|| panic!("{}: no {pad}", p.name));
                assert!(p.turned[..n].iter().all(|t| (t.0, t.1) != (pad, knob)), "{}: {pad} turned twice", p.name);
                let params = TownParams::new();
                params.set_plain(IDS[at][knob].into(), f64::from(v));
                let got = params.get_plain(IDS[at][knob].into()).unwrap();
                assert!((got - f64::from(v)).abs() < 1e-5 && v != 0.0, "{}: {pad} {v} is out of reach", p.name);
            }
        }
        assert!(DISTRICTS.iter().all(|d| PRESETS.iter().any(|p| KITS[p.kit()].district == d.0)));
    }

    /// `presets/` is what this table says: no file missing, changed or left over.
    #[test]
    fn the_files_for_the_hosts_are_up_to_date() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("presets");
        let files = files();
        for (folder, name, text) in &files {
            assert!(name.is_ascii());
            let there = std::fs::read_to_string(root.join(folder).join(name)).unwrap_or_default().replace("\r\n", "\n");
            assert!(
                there == *text,
                "presets/{folder}/{name} is old: cargo run --release --bin d-town-render -- --presets presets"
            );
        }
        let on_disk =
            std::fs::read_dir(&root).unwrap().flat_map(|d| std::fs::read_dir(d.unwrap().path()).unwrap()).count();
        assert_eq!(on_disk, files.len());
    }
}
