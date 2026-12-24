//! The twenty-eight kits: what they are called, what is on each pad, and
//! which note plays it. The drums behind them are in `bodies.rs`.

use crate::bodies::CASTS;
use crate::dsp::PADS;
use crate::dsp::body::Body;

/// A drum on a pad, and how it is played there.
#[derive(Clone, Copy, Debug)]
pub struct Cast {
    pub body: &'static Body,
    /// Faster or slower than measured: pitch and length together.
    pub rate: f32,
    /// Longer or shorter, pitch untouched.
    pub decay: f32,
    /// dB per octave.
    pub tone: f32,
    pub blend: f32,
    pub db: f32,
    /// −1 left, 1 right.
    pub pan: f32,
}

pub const fn on(body: &'static Body, rate: f32, decay: f32, tone: f32, blend: f32, db: f32, pan: f32) -> Cast {
    Cast { body, rate, decay, tone, blend, db, pan }
}

/// What a pad sounds like, for its shape and colour.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Kick,
    Snare,
    Rim,
    Clap,
    Closed,
    Open,
    Crash,
    Ride,
    Tom,
    Conga,
    Bell,
    Jingle,
    Shaker,
    Clave,
}

use Kind::*;

/// The three hours of the night the kits belong to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hour {
    Dusk,
    Midnight,
    Aurora,
}

pub const HOURS: [(Hour, &str, &str); 3] = [(Hour::Dusk, "Dusk", "warm rooms"), (Hour::Midnight, "Midnight", "streets and neon"), (Hour::Aurora, "Aurora", "pure electricity")];

type Layout = [(&'static str, Kind); PADS];

pub struct Kit {
    pub name: &'static str,
    pub note: &'static str,
    pub hour: Hour,
    /// The colour of this dream, degrees around the wheel.
    pub hue: f32,
    pub pads: Layout,
    /// Brings every kit to the same loudness, dB (see `tests::trims`).
    pub trim: f32,
    /// Two hits are never quite the same, as in a circuit; otherwise the
    /// grain repeats, as in a chip.
    pub alive: bool,
}

#[rustfmt::skip]
const ROOM: Layout = [
    ("Kick", Kick), ("Snare", Snare), ("Rim", Rim), ("Clap", Clap), ("Closed Hat", Closed), ("Open Hat", Open), ("Crash", Crash), ("Ride", Ride),
    ("High Tom", Tom), ("Mid Tom", Tom), ("Low Tom", Tom), ("High Conga", Conga), ("Low Conga", Conga), ("Cowbell", Bell), ("Tambourine", Jingle), ("Shaker", Shaker),
];
#[rustfmt::skip]
const STREET: Layout = [
    ("Kick", Kick), ("Snare", Snare), ("Rim", Rim), ("Clap", Clap), ("Closed Hat", Closed), ("Open Hat", Open), ("Crash", Crash), ("Ride", Ride),
    ("Tom 1", Tom), ("Tom 2", Tom), ("Tom 3", Tom), ("Tom 4", Tom), ("Tom 5", Tom), ("Tom 6", Tom), ("Tambourine", Jingle), ("Shaker", Shaker),
];
#[rustfmt::skip]
const CIRCUIT: Layout = [
    ("Kick", Kick), ("Snare", Snare), ("Rim", Rim), ("Clap", Clap), ("Closed Hat", Closed), ("Open Hat", Open), ("Cymbal", Crash), ("Claves", Clave),
    ("High Tom", Tom), ("Mid Tom", Tom), ("Low Tom", Tom), ("High Conga", Conga), ("Mid Conga", Conga), ("Low Conga", Conga), ("Cowbell", Bell), ("Maracas", Shaker),
];

/// A layout with some pads replaced.
const fn but<const N: usize>(mut base: Layout, with: [(usize, &'static str, Kind); N]) -> Layout {
    let mut i = 0;
    while i < N {
        base[with[i].0] = (with[i].1, with[i].2);
        i += 1;
    }
    base
}

const TIN: Layout = but(ROOM, [(6, "Cymbal", Crash), (7, "Cymbal 2", Ride), (14, "Clave", Clave)]);
const HARBOUR: Layout = but(ROOM, [(11, "High Slap", Conga), (12, "Low Slap", Conga)]);
const ATTIC: Layout = but(ROOM, [(8, "High Rim Tom", Tom), (9, "Mid Rim Tom", Tom), (10, "Low Rim Tom", Tom), (11, "High Creature", Conga), (12, "Low Creature", Conga)]);
const SHEEP: Layout = but(STREET, [(2, "Electric Snare", Snare), (14, "Snare 2", Snare), (15, "Click", Clave)]);
const WATER: Layout = but(
    STREET,
    [
        (2, "Claves", Clave), (3, "Clave", Clave), (8, "High Conga", Conga), (9, "Mid Conga", Conga), (10, "Low Conga", Conga), (11, "High Timbale", Tom), (12, "Mid Timbale", Tom),
        (13, "Low Timbale", Tom), (14, "Cowbell", Bell), (15, "Agogo", Bell),
    ],
);
const FALL: Layout = but(STREET, [(6, "Cymbal", Crash), (7, "Cymbal 2", Ride), (14, "Clap 2", Clap)]);

const fn kit(name: &'static str, note: &'static str, hour: Hour, hue: f32, pads: Layout, trim: f32) -> Kit {
    Kit { name, note, hour, hue, pads, trim, alive: matches!(hour, Hour::Aurora) }
}

/// In the order of the `Kit` parameter: projects store the place in this
/// list, so new kits go at the end.
#[rustfmt::skip]
pub static KITS: [Kit; 28] = [
    kit("Velvet Hour", "Where it begins: a round kick, a paper snare, the lights just down", Hour::Dusk, 340.0, ROOM, -4.1),
    kit("Low Tide", "The same room an hour later: the snare lower, the hats far away", Hour::Dusk, 225.0, ROOM, -2.6),
    kit("First Light", "The oldest dream here, dry, every drum within reach", Hour::Dusk, 75.0, ROOM, -2.5),
    kit("Paper Birds", "Snare tuned down, claps up, nothing holding the floor", Hour::Dusk, 25.0, ROOM, -3.3),
    kit("Tin Cathedral", "Short kick, hard snare, metal under a high roof", Hour::Dusk, 255.0, TIN, -2.2),
    kit("Glass Harbour", "Bright edges, long cymbals, cold water", Hour::Dusk, 195.0, HARBOUR, -2.7),
    kit("Pocket Moon", "Small enough to carry, and it knows it", Hour::Dusk, 285.0, ROOM, -1.2),
    kit("Neon Koi", "Quick fish in a lit pond: tight, clean, slippery", Hour::Dusk, 42.0, ROOM, -1.6),
    kit("Satin Static", "A polished kick, a snapped snare, shoulders moving", Hour::Dusk, 320.0, ROOM, -3.4),
    kit("Half Asleep", "Soft kick, snare down, hats late to everything", Hour::Dusk, 300.0, ROOM, -4.5),
    kit("Attic Comet", "Found in a box upstairs: odd toms, creatures, a long tail", Hour::Dusk, 105.0, ATTIC, -3.1),
    kit("Marble Cloud", "Expensive air: wide, grainy, a little unreal", Hour::Dusk, 265.0, ROOM, -0.1),

    kit("Concrete Moon", "A big kick, a bigger snare, toms that fall downstairs", Hour::Midnight, 55.0, STREET, -1.9),
    kit("Warm Rain", "Snare tuned up, rim on the offbeat, no hurry", Hour::Midnight, 145.0, STREET, -3.1),
    kit("Neon Sheep", "Count them: electric kick, zapping toms, an endless hat", Hour::Midnight, 325.0, SHEEP, -3.9),
    kit("Fever Dream", "The same sheep, running: toms left, toms right", Hour::Midnight, 10.0, SHEEP, -2.2),
    kit("Deep Water", "Congas, timbales and claves, heard through the hull", Hour::Midnight, 210.0, WATER, -1.3),
    kit("Slow Ferry", "Heavy kick, light hats, everything leans", Hour::Midnight, 170.0, WATER, -3.1),
    kit("Falling", "You know the one: the toms drop and never land", Hour::Midnight, 280.0, FALL, -4.1),
    kit("Still Falling", "Slower, lower, from side to side", Hour::Midnight, 250.0, FALL, -1.9),
    kit("Fog House", "Everything a little out of focus, four on the floor", Hour::Midnight, 130.0, STREET, -4.4),
    kit("Last Train", "Short, dry, gone", Hour::Midnight, 35.0, STREET, -3.4),

    kit("Zero Gravity", "The floor goes; the kick stays", Hour::Aurora, 290.0, CIRCUIT, -2.6),
    kit("Submarine", "The longest kick of all: tune it to the hull", Hour::Aurora, 235.0, CIRCUIT, -1.0),
    kit("Pillow Talk", "Soft, short, very close", Hour::Aurora, 355.0, CIRCUIT, 2.8),
    kit("Glow Moth", "Rounder, slower to fade, bells at the window", Hour::Aurora, 90.0, CIRCUIT, -2.1),
    kit("Silver Wasp", "Thin, sharp, gone before you look", Hour::Aurora, 115.0, CIRCUIT, 0.5),
    kit("Paper Lantern", "The smallest light that still makes a room", Hour::Aurora, 62.0, CIRCUIT, -1.6),
];

/// What kit `k` plays on `pad`.
pub fn cast(k: usize, pad: usize) -> &'static Cast {
    &CASTS[k.min(KITS.len() - 1)][pad.min(PADS - 1)]
}

/// Two pads of one instrument: closing the hat silences it.
pub fn choke(pad: u8) -> Option<u8> {
    (pad == 4).then_some(5)
}

/// The white keys from C1, in the order of the pads.
pub const WHITE: [u8; PADS] = [36, 38, 40, 41, 43, 45, 47, 48, 50, 52, 53, 55, 57, 59, 60, 62];

/// The pad a note plays in kit `k`: the pads in order on the white keys, or
/// the General MIDI drum map. A note that plays in one kit plays in all.
pub fn pad_of(note: u8, white: bool, k: usize) -> Option<usize> {
    if white {
        return WHITE.iter().position(|&n| n == note);
    }
    let hour = KITS[k.min(KITS.len() - 1)].hour;
    // Six toms where there are six, otherwise two notes to each of three.
    if hour == Hour::Midnight
        && let Some(p) = [50, 48, 47, 45, 43, 41].iter().position(|&n| n == note)
    {
        return Some(8 + p);
    }
    let circuit = hour == Hour::Aurora;
    Some(match note {
        35 | 36 => 0,
        38 | 40 => 1,
        37 => 2,
        39 => 3,
        42 | 44 => 4,
        46 => 5,
        49 | 52 | 55 | 57 => 6,
        51 | 53 | 59 => if circuit { 6 } else { 7 },
        75..=77 => if circuit { 7 } else { 2 },
        48 | 50 => 8,
        45 | 47 => 9,
        41 | 43 => 10,
        62 => 11,
        63 => if circuit { 12 } else { 11 },
        64 => if circuit { 13 } else { 12 },
        56 => if circuit { 14 } else { 13 },
        54 => 14,
        69 | 70 | 82 => 15,
        _ => return None,
    })
}

/// The note written under a pad: the first that plays it.
pub fn note_of(pad: usize, white: bool, k: usize) -> Option<u8> {
    if white {
        return WHITE.get(pad).copied();
    }
    (36..90).find(|&n| pad_of(n, false, k) == Some(pad))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pad_has_a_note_in_both_layouts() {
        for k in 0..KITS.len() {
            for pad in 0..PADS {
                for white in [false, true] {
                    let n = note_of(pad, white, k);
                    assert!(n.is_some_and(|n| pad_of(n, white, k) == Some(pad)), "kit {k} pad {pad} white {white}: {n:?}");
                }
            }
        }
    }

    #[test]
    fn a_note_that_plays_in_one_kit_plays_in_all() {
        for n in 0..128 {
            let first = pad_of(n, false, 0).is_some();
            assert!((0..KITS.len()).all(|k| pad_of(n, false, k).is_some() == first), "note {n}");
        }
    }

    #[test]
    fn names_are_unique_and_short_enough() {
        for (i, a) in KITS.iter().enumerate() {
            assert!(a.name.len() <= 16 && a.note.len() <= 70, "{}", a.name);
            assert!(KITS[..i].iter().all(|b| b.name != a.name));
            for (j, p) in a.pads.iter().enumerate() {
                assert!(a.pads[..j].iter().all(|q| q.0 != p.0), "{}: {} twice", a.name, p.0);
            }
        }
        // Kits are listed hour by hour.
        assert!(KITS.windows(2).all(|w| w[0].hour as u8 <= w[1].hour as u8));
    }
}
