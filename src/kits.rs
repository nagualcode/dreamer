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

/// Where a kit lives. Each district is a scene of the eighties, and has a
/// circuit board of its own colour (`ui::colour`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum District {
    Detroit,
    Warehouse,
    Minneapolis,
    Memphis,
    Kingston,
    NewYork,
}

/// Name, what went on there, and the telephone area code of the time.
pub const DISTRICTS: [(District, &str, &str, &str); 6] = [
    (District::Detroit, "Detroit", "machines after midnight", "313"),
    (District::Warehouse, "Warehouse", "one red bulb, no neighbours", "312"),
    (District::Minneapolis, "Minneapolis", "purple, and very tight", "612"),
    (District::Memphis, "Memphis", "low end, long nights", "901"),
    (District::Kingston, "Kingston", "sound against sound", "809"),
    (District::NewYork, "New York", "power from the lamp post", "212"),
];

/// The three ways the pads are laid out, and with them the notes of the drum
/// map: three toms and two congas, six toms, or three of each.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Map {
    Room,
    Street,
    Circuit,
}

#[derive(Clone, Copy)]
struct Layout {
    map: Map,
    pads: [(&'static str, Kind); PADS],
}

pub struct Kit {
    pub name: &'static str,
    pub note: &'static str,
    pub district: District,
    /// Its shade of the district's board, −1 to 1.
    pub shade: f32,
    pub map: Map,
    pub pads: [(&'static str, Kind); PADS],
    /// Brings every kit to the same loudness, dB (see `tests::trims`).
    pub trim: f32,
    /// Two hits are never quite the same, as in a circuit; otherwise the
    /// grain repeats, as in a chip.
    pub alive: bool,
}

#[rustfmt::skip]
const ROOM: Layout = Layout {
    map: Map::Room,
    pads: [
        ("Kick", Kick), ("Snare", Snare), ("Rim", Rim), ("Clap", Clap), ("Closed Hat", Closed), ("Open Hat", Open), ("Crash", Crash), ("Ride", Ride),
        ("High Tom", Tom), ("Mid Tom", Tom), ("Low Tom", Tom), ("High Conga", Conga), ("Low Conga", Conga), ("Cowbell", Bell), ("Tambourine", Jingle), ("Shaker", Shaker),
    ],
};
#[rustfmt::skip]
const STREET: Layout = Layout {
    map: Map::Street,
    pads: [
        ("Kick", Kick), ("Snare", Snare), ("Rim", Rim), ("Clap", Clap), ("Closed Hat", Closed), ("Open Hat", Open), ("Crash", Crash), ("Ride", Ride),
        ("Tom 1", Tom), ("Tom 2", Tom), ("Tom 3", Tom), ("Tom 4", Tom), ("Tom 5", Tom), ("Tom 6", Tom), ("Tambourine", Jingle), ("Shaker", Shaker),
    ],
};
#[rustfmt::skip]
const CIRCUIT: Layout = Layout {
    map: Map::Circuit,
    pads: [
        ("Kick", Kick), ("Snare", Snare), ("Rim", Rim), ("Clap", Clap), ("Closed Hat", Closed), ("Open Hat", Open), ("Cymbal", Crash), ("Claves", Clave),
        ("High Tom", Tom), ("Mid Tom", Tom), ("Low Tom", Tom), ("High Conga", Conga), ("Mid Conga", Conga), ("Low Conga", Conga), ("Cowbell", Bell), ("Maracas", Shaker),
    ],
};

/// A layout with some pads replaced.
const fn but<const N: usize>(mut base: Layout, with: [(usize, &'static str, Kind); N]) -> Layout {
    let mut i = 0;
    while i < N {
        base.pads[with[i].0] = (with[i].1, with[i].2);
        i += 1;
    }
    base
}

const SHORT: Layout = but(ROOM, [(6, "Cymbal", Crash), (7, "Cymbal 2", Ride), (14, "Clave", Clave)]);
const SLAP: Layout = but(ROOM, [(11, "High Slap", Conga), (12, "Low Slap", Conga)]);
const VOICES: Layout = but(
    ROOM,
    [
        (8, "High Rim Tom", Tom),
        (9, "Mid Rim Tom", Tom),
        (10, "Low Rim Tom", Tom),
        (11, "High Creature", Conga),
        (12, "Low Creature", Conga),
    ],
);
const ELECTRIC: Layout = but(STREET, [(2, "Electric Snare", Snare), (14, "Snare 2", Snare), (15, "Click", Clave)]);
const LAWN: Layout = but(
    STREET,
    [
        (2, "Claves", Clave),
        (3, "Clave", Clave),
        (8, "High Conga", Conga),
        (9, "Mid Conga", Conga),
        (10, "Low Conga", Conga),
        (11, "High Timbale", Tom),
        (12, "Mid Timbale", Tom),
        (13, "Low Timbale", Tom),
        (14, "Cowbell", Bell),
        (15, "Agogo", Bell),
    ],
);
const FALLING: Layout = but(STREET, [(6, "Cymbal", Crash), (7, "Cymbal 2", Ride), (14, "Clap 2", Clap)]);

const fn kit(
    name: &'static str,
    note: &'static str,
    district: District,
    shade: f32,
    Layout { map, pads }: Layout,
    trim: f32,
) -> Kit {
    Kit { name, note, district, shade, map, pads, trim, alive: matches!(map, Map::Circuit) }
}

use District::*;

/// In the order of the `Kit` parameter: projects store the place in this
/// list, so new kits go at the end, whatever their district.
#[rustfmt::skip]
pub static KITS: [Kit; 28] = [
    kit("Gratiot Avenue", "Neighbours through the wall: round kick, dry clap", Detroit, 0.0, CIRCUIT, -2.6),
    kit("1315 Broadway", "No bar, one strobe, open until breakfast: thin and fast", Detroit, 0.55, CIRCUIT, 0.5),
    kit("Belleville", "Half an hour out, radio under the pillow: slow to fade", Detroit, -0.5, CIRCUIT, -2.1),
    kit("Channel 62", "Six o'clock, straight home from school: low snare, far hats", Detroit, 0.9, ROOM, -2.6),
    kit("Belle Isle", "Sunday, windows down: soft kick, hats late to everything", Detroit, -1.0, ROOM, -4.5),
    kit("Zug Island", "Furnaces across the river: smoke, four on the floor", Detroit, 0.25, STREET, -4.4),

    kit("206 South Jefferson", "Midnight to noon in an old factory: hard snare, high roof", Warehouse, 0.0, SHORT, -2.2),
    kit("Loading Dock", "The roller door half up: bright edges, long cymbals", Warehouse, 0.6, SLAP, -2.7),
    kit("Freight Elevator", "The toms go down and never arrive", Warehouse, -0.6, FALLING, -4.1),
    kit("Third Shift", "Everybody else is asleep: tight, clean, quick", Warehouse, 1.0, ROOM, -1.6),

    kit("Kiowa Trail", "A purple house by a lake, studio downstairs: dry, close", Minneapolis, 0.0, ROOM, -2.5),
    kit("Highway 7", "The whole band in a rented warehouse: snare down, claps up", Minneapolis, 0.6, ROOM, -3.3),
    kit("Flying Cloud Drive", "The next warehouse along: round kick, paper snare", Minneapolis, -0.6, ROOM, -4.1),
    kit("Nicollet Avenue", "Every needle in the red: polished kick, snapped snare", Minneapolis, 1.0, ROOM, -3.4),

    kit("Orange Mound", "The longest kick in town; the trunk does the rest", Memphis, 0.0, CIRCUIT, -1.0),
    kit("McLemore Avenue", "The studio stands empty, the room still sounds: soft, short", Memphis, -0.7, CIRCUIT, 2.8),
    kit("Beale Street", "The neon just back on: short, dry, gone by closing time", Memphis, 0.6, STREET, -3.4),
    kit("Club No Name", "First in town to play rap: a very small box, turned up", Memphis, 1.0, CIRCUIT, -1.6),

    kit("Half Way Tree", "Radios hung along the wall: high snare, rim on the offbeat", Kingston, 0.0, STREET, -3.1),
    kit("Waltham Park Road", "A lawn, two sounds, one winner: congas, timbales, claves", Kingston, 0.6, LAWN, -1.3),
    kit("Cargill Avenue", "Everybody leaning on a wall: heavy kick, light hats", Kingston, -0.6, LAWN, -3.1),
    kit("Orange Street", "Record shops, door after door: small, dry, well informed", Kingston, 1.0, ROOM, -1.2),
    kit("Rae Town", "Old hits by the sea on Sunday: slow toms, side to side", Kingston, -1.0, FALLING, -1.9),

    kit("Hollis Avenue", "A big kick, a bigger snare, and hardly anything else", NewYork, 0.0, STREET, -1.9),
    kit("Sedgwick Avenue", "The recreation room where it began: odd toms, a long tail", NewYork, -0.6, VOICES, -3.1),
    kit("116th and Lenox", "Harlem on a Friday: electric kick, zapping toms", NewYork, 0.6, ELECTRIC, -3.9),
    kit("Jerome Avenue", "Under the elevated train: the same machine, running", NewYork, 1.0, ELECTRIC, -2.2),
    kit("149th Street", "The writers' bench, trains going by: wide, grainy, unreal", NewYork, -1.0, ROOM, -0.1),
];

/// The kit `steps` further through town, district by district and round again.
pub fn walk(k: usize, steps: isize) -> usize {
    let mut town: Vec<usize> = (0..KITS.len()).collect();
    town.sort_by_key(|&k| KITS[k].district as u8);
    let here = town.iter().position(|&t| t == k).unwrap_or(0) as isize;
    town[(here + steps).rem_euclid(town.len() as isize) as usize]
}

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
    let map = KITS[k.min(KITS.len() - 1)].map;
    // Six toms where there are six, otherwise two notes to each of three.
    if map == Map::Street
        && let Some(p) = [50, 48, 47, 45, 43, 41].iter().position(|&n| n == note)
    {
        return Some(8 + p);
    }
    let or = |circuit: usize, others: usize| if map == Map::Circuit { circuit } else { others };
    Some(match note {
        35 | 36 => 0,
        38 | 40 => 1,
        37 => 2,
        39 => 3,
        42 | 44 => 4,
        46 => 5,
        49 | 52 | 55 | 57 => 6,
        51 | 53 | 59 => or(6, 7),
        75..=77 => or(7, 2),
        48 | 50 => 8,
        45 | 47 => 9,
        41 | 43 => 10,
        62 => 11,
        63 => or(12, 11),
        64 => or(13, 12),
        56 => or(14, 13),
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
                    assert!(
                        n.is_some_and(|n| pad_of(n, white, k) == Some(pad)),
                        "kit {k} pad {pad} white {white}: {n:?}"
                    );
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
            assert!(a.name.len() <= 19 && a.note.len() <= 60, "{}", a.name);
            assert!(KITS[..i].iter().all(|b| b.name != a.name));
            for (j, p) in a.pads.iter().enumerate() {
                assert!(a.pads[..j].iter().all(|q| q.0 != p.0), "{}: {} twice", a.name, p.0);
            }
        }
        for (i, d) in DISTRICTS.iter().enumerate() {
            assert!(d.0 as usize == i && KITS.iter().any(|k| k.district == d.0), "{}", d.1);
        }
    }

    #[test]
    fn a_walk_through_town_visits_every_kit_and_comes_home() {
        let mut seen = vec![0];
        while seen.len() < KITS.len() {
            seen.push(walk(seen[seen.len() - 1], 1));
        }
        assert_eq!((walk(seen[KITS.len() - 1], 1), walk(0, -1)), (0, seen[KITS.len() - 1]));
        assert!(seen.windows(2).all(|w| KITS[w[0]].district as u8 <= KITS[w[1]].district as u8));
        seen.sort_unstable();
        assert!(seen.iter().enumerate().all(|(i, &k)| i == k));
    }
}
