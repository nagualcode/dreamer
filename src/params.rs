//! Parameters. Every knob is an offset from the kit's own setting, so zero is
//! always "as the kit has it" and a kit change keeps its meaning.

use crate::dsp::PADS;
use crate::dsp::voice::Strike;
use crate::kits::{KITS, cast};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use truce::prelude::*;

pub use TownParamsParamId as P;

/// Knobs of a pad, in the order of the parameters and of the panel.
pub const KNOBS: usize = 6;
pub const LEVEL: usize = 0;
pub const PAN: usize = 1;
pub const TUNE: usize = 2;
pub const DECAY: usize = 3;
pub const TONE: usize = 4;
pub const AIR: usize = 5;

#[derive(ParamEnum)]
pub enum KitName {
    #[name = "Gratiot Avenue"]
    GratiotAvenue,
    #[name = "1315 Broadway"]
    Broadway1315,
    #[name = "Belleville"]
    Belleville,
    #[name = "Channel 62"]
    Channel62,
    #[name = "Belle Isle"]
    BelleIsle,
    #[name = "Zug Island"]
    ZugIsland,
    #[name = "206 South Jefferson"]
    SouthJefferson206,
    #[name = "Loading Dock"]
    LoadingDock,
    #[name = "Freight Elevator"]
    FreightElevator,
    #[name = "Third Shift"]
    ThirdShift,
    #[name = "Kiowa Trail"]
    KiowaTrail,
    #[name = "Highway 7"]
    Highway7,
    #[name = "Flying Cloud Drive"]
    FlyingCloudDrive,
    #[name = "Nicollet Avenue"]
    NicolletAvenue,
    #[name = "Orange Mound"]
    OrangeMound,
    #[name = "McLemore Avenue"]
    McLemoreAvenue,
    #[name = "Beale Street"]
    BealeStreet,
    #[name = "Club No Name"]
    ClubNoName,
    #[name = "Half Way Tree"]
    HalfWayTree,
    #[name = "Waltham Park Road"]
    WalthamParkRoad,
    #[name = "Cargill Avenue"]
    CargillAvenue,
    #[name = "Orange Street"]
    OrangeStreet,
    #[name = "Rae Town"]
    RaeTown,
    #[name = "Hollis Avenue"]
    HollisAvenue,
    #[name = "Sedgwick Avenue"]
    SedgwickAvenue,
    #[name = "116th and Lenox"]
    Lenox116th,
    #[name = "Jerome Avenue"]
    JeromeAvenue,
    #[name = "149th Street"]
    Street149th,
}

/// Shared with the editor, outside what the host saves.
#[derive(Default)]
pub struct Stage {
    /// Per pad: how many hits so far (upper bits) and how hard the last was (lower seven).
    pub hits: [AtomicU32; PADS],
    /// Bit k: the editor asks pad k to sound.
    pub knock: AtomicU32,
    /// How hard the editor's pads are struck, 1 to 127.
    pub force: AtomicU32,
    /// The list of kits is open.
    pub browsing: AtomicBool,
}

impl Stage {
    pub fn note(&self, pad: usize, velocity: u8) {
        let n = self.hits[pad].load(Ordering::Relaxed) >> 7;
        self.hits[pad].store((n.wrapping_add(1) << 7) | u32::from(velocity.min(127)), Ordering::Relaxed);
    }
}

#[rustfmt::skip] // one line a parameter: it is a table
#[derive(Params)]
pub struct TownParams {
    #[param(name = "Kit", short_name = "KIT")]
    pub kit: EnumParam<KitName>,
    #[param(name = "Volume", short_name = "VOL", range = "linear(-48, 12)", default = 0, format = "fmt_level")]
    pub volume: FloatParam,
    /// Delays every second step of the host's grid.
    #[param(name = "Swing", short_name = "SWG", range = "linear(0.5, 0.75)", default = 0.5, format = "fmt_swing")]
    pub swing: FloatParam,
    /// The grid that swings: off = sixteenths, on = eighths.
    #[param(name = "Swing Eighths", short_name = "SW8", default = false)]
    pub eighths: BoolParam,
    /// How much two hits may differ.
    #[param(name = "Drift", short_name = "DRF", range = "linear(0, 1)", default = 0, format = "fmt_percent")]
    pub drift: FloatParam,
    /// The pads in order on the white keys, instead of the General MIDI map.
    #[param(name = "White Keys", short_name = "KEY", default = false)]
    pub white: BoolParam,

    #[param(name = "Kick Level", short_name = "BDL", group = "Kick", range = "linear(-48, 12)", default = 0, format = "fmt_level")]
    pub kick_level: FloatParam,
    #[param(name = "Kick Pan", short_name = "BDP", group = "Kick", range = "linear(-1, 1)", default = 0, format = "fmt_pan")]
    pub kick_pan: FloatParam,
    #[param(name = "Kick Tune", short_name = "BDT", group = "Kick", range = "linear(-12, 12)", default = 0, format = "fmt_tune")]
    pub kick_tune: FloatParam,
    #[param(name = "Kick Decay", short_name = "BDD", group = "Kick", range = "linear(-1, 1)", default = 0, format = "fmt_decay")]
    pub kick_decay: FloatParam,
    #[param(name = "Kick Tone", short_name = "BDC", group = "Kick", range = "linear(-1, 1)", default = 0, format = "fmt_tone")]
    pub kick_tone: FloatParam,
    #[param(name = "Kick Air", short_name = "BDA", group = "Kick", range = "linear(-1, 1)", default = 0, format = "fmt_air")]
    pub kick_air: FloatParam,
    #[param(name = "Snare Level", short_name = "SDL", group = "Snare", range = "linear(-48, 12)", default = 0, format = "fmt_level")]
    pub snare_level: FloatParam,
    #[param(name = "Snare Pan", short_name = "SDP", group = "Snare", range = "linear(-1, 1)", default = 0, format = "fmt_pan")]
    pub snare_pan: FloatParam,
    #[param(name = "Snare Tune", short_name = "SDT", group = "Snare", range = "linear(-12, 12)", default = 0, format = "fmt_tune")]
    pub snare_tune: FloatParam,
    #[param(name = "Snare Decay", short_name = "SDD", group = "Snare", range = "linear(-1, 1)", default = 0, format = "fmt_decay")]
    pub snare_decay: FloatParam,
    #[param(name = "Snare Tone", short_name = "SDC", group = "Snare", range = "linear(-1, 1)", default = 0, format = "fmt_tone")]
    pub snare_tone: FloatParam,
    #[param(name = "Snare Air", short_name = "SDA", group = "Snare", range = "linear(-1, 1)", default = 0, format = "fmt_air")]
    pub snare_air: FloatParam,
    #[param(name = "Rim Level", short_name = "RSL", group = "Rim", range = "linear(-48, 12)", default = 0, format = "fmt_level")]
    pub rim_level: FloatParam,
    #[param(name = "Rim Pan", short_name = "RSP", group = "Rim", range = "linear(-1, 1)", default = 0, format = "fmt_pan")]
    pub rim_pan: FloatParam,
    #[param(name = "Rim Tune", short_name = "RST", group = "Rim", range = "linear(-12, 12)", default = 0, format = "fmt_tune")]
    pub rim_tune: FloatParam,
    #[param(name = "Rim Decay", short_name = "RSD", group = "Rim", range = "linear(-1, 1)", default = 0, format = "fmt_decay")]
    pub rim_decay: FloatParam,
    #[param(name = "Rim Tone", short_name = "RSC", group = "Rim", range = "linear(-1, 1)", default = 0, format = "fmt_tone")]
    pub rim_tone: FloatParam,
    #[param(name = "Rim Air", short_name = "RSA", group = "Rim", range = "linear(-1, 1)", default = 0, format = "fmt_air")]
    pub rim_air: FloatParam,
    #[param(name = "Clap Level", short_name = "CPL", group = "Clap", range = "linear(-48, 12)", default = 0, format = "fmt_level")]
    pub clap_level: FloatParam,
    #[param(name = "Clap Pan", short_name = "CPP", group = "Clap", range = "linear(-1, 1)", default = 0, format = "fmt_pan")]
    pub clap_pan: FloatParam,
    #[param(name = "Clap Tune", short_name = "CPT", group = "Clap", range = "linear(-12, 12)", default = 0, format = "fmt_tune")]
    pub clap_tune: FloatParam,
    #[param(name = "Clap Decay", short_name = "CPD", group = "Clap", range = "linear(-1, 1)", default = 0, format = "fmt_decay")]
    pub clap_decay: FloatParam,
    #[param(name = "Clap Tone", short_name = "CPC", group = "Clap", range = "linear(-1, 1)", default = 0, format = "fmt_tone")]
    pub clap_tone: FloatParam,
    #[param(name = "Clap Air", short_name = "CPA", group = "Clap", range = "linear(-1, 1)", default = 0, format = "fmt_air")]
    pub clap_air: FloatParam,
    #[param(name = "Closed Hat Level", short_name = "CHL", group = "Closed Hat", range = "linear(-48, 12)", default = 0, format = "fmt_level")]
    pub closed_level: FloatParam,
    #[param(name = "Closed Hat Pan", short_name = "CHP", group = "Closed Hat", range = "linear(-1, 1)", default = 0, format = "fmt_pan")]
    pub closed_pan: FloatParam,
    #[param(name = "Closed Hat Tune", short_name = "CHT", group = "Closed Hat", range = "linear(-12, 12)", default = 0, format = "fmt_tune")]
    pub closed_tune: FloatParam,
    #[param(name = "Closed Hat Decay", short_name = "CHD", group = "Closed Hat", range = "linear(-1, 1)", default = 0, format = "fmt_decay")]
    pub closed_decay: FloatParam,
    #[param(name = "Closed Hat Tone", short_name = "CHC", group = "Closed Hat", range = "linear(-1, 1)", default = 0, format = "fmt_tone")]
    pub closed_tone: FloatParam,
    #[param(name = "Closed Hat Air", short_name = "CHA", group = "Closed Hat", range = "linear(-1, 1)", default = 0, format = "fmt_air")]
    pub closed_air: FloatParam,
    #[param(name = "Open Hat Level", short_name = "OHL", group = "Open Hat", range = "linear(-48, 12)", default = 0, format = "fmt_level")]
    pub open_level: FloatParam,
    #[param(name = "Open Hat Pan", short_name = "OHP", group = "Open Hat", range = "linear(-1, 1)", default = 0, format = "fmt_pan")]
    pub open_pan: FloatParam,
    #[param(name = "Open Hat Tune", short_name = "OHT", group = "Open Hat", range = "linear(-12, 12)", default = 0, format = "fmt_tune")]
    pub open_tune: FloatParam,
    #[param(name = "Open Hat Decay", short_name = "OHD", group = "Open Hat", range = "linear(-1, 1)", default = 0, format = "fmt_decay")]
    pub open_decay: FloatParam,
    #[param(name = "Open Hat Tone", short_name = "OHC", group = "Open Hat", range = "linear(-1, 1)", default = 0, format = "fmt_tone")]
    pub open_tone: FloatParam,
    #[param(name = "Open Hat Air", short_name = "OHA", group = "Open Hat", range = "linear(-1, 1)", default = 0, format = "fmt_air")]
    pub open_air: FloatParam,
    #[param(name = "Crash Level", short_name = "CRL", group = "Crash", range = "linear(-48, 12)", default = 0, format = "fmt_level")]
    pub crash_level: FloatParam,
    #[param(name = "Crash Pan", short_name = "CRP", group = "Crash", range = "linear(-1, 1)", default = 0, format = "fmt_pan")]
    pub crash_pan: FloatParam,
    #[param(name = "Crash Tune", short_name = "CRT", group = "Crash", range = "linear(-12, 12)", default = 0, format = "fmt_tune")]
    pub crash_tune: FloatParam,
    #[param(name = "Crash Decay", short_name = "CRD", group = "Crash", range = "linear(-1, 1)", default = 0, format = "fmt_decay")]
    pub crash_decay: FloatParam,
    #[param(name = "Crash Tone", short_name = "CRC", group = "Crash", range = "linear(-1, 1)", default = 0, format = "fmt_tone")]
    pub crash_tone: FloatParam,
    #[param(name = "Crash Air", short_name = "CRA", group = "Crash", range = "linear(-1, 1)", default = 0, format = "fmt_air")]
    pub crash_air: FloatParam,
    #[param(name = "Ride Level", short_name = "RDL", group = "Ride", range = "linear(-48, 12)", default = 0, format = "fmt_level")]
    pub ride_level: FloatParam,
    #[param(name = "Ride Pan", short_name = "RDP", group = "Ride", range = "linear(-1, 1)", default = 0, format = "fmt_pan")]
    pub ride_pan: FloatParam,
    #[param(name = "Ride Tune", short_name = "RDT", group = "Ride", range = "linear(-12, 12)", default = 0, format = "fmt_tune")]
    pub ride_tune: FloatParam,
    #[param(name = "Ride Decay", short_name = "RDD", group = "Ride", range = "linear(-1, 1)", default = 0, format = "fmt_decay")]
    pub ride_decay: FloatParam,
    #[param(name = "Ride Tone", short_name = "RDC", group = "Ride", range = "linear(-1, 1)", default = 0, format = "fmt_tone")]
    pub ride_tone: FloatParam,
    #[param(name = "Ride Air", short_name = "RDA", group = "Ride", range = "linear(-1, 1)", default = 0, format = "fmt_air")]
    pub ride_air: FloatParam,
    #[param(name = "High Tom Level", short_name = "T1L", group = "High Tom", range = "linear(-48, 12)", default = 0, format = "fmt_level")]
    pub tom1_level: FloatParam,
    #[param(name = "High Tom Pan", short_name = "T1P", group = "High Tom", range = "linear(-1, 1)", default = 0, format = "fmt_pan")]
    pub tom1_pan: FloatParam,
    #[param(name = "High Tom Tune", short_name = "T1T", group = "High Tom", range = "linear(-12, 12)", default = 0, format = "fmt_tune")]
    pub tom1_tune: FloatParam,
    #[param(name = "High Tom Decay", short_name = "T1D", group = "High Tom", range = "linear(-1, 1)", default = 0, format = "fmt_decay")]
    pub tom1_decay: FloatParam,
    #[param(name = "High Tom Tone", short_name = "T1C", group = "High Tom", range = "linear(-1, 1)", default = 0, format = "fmt_tone")]
    pub tom1_tone: FloatParam,
    #[param(name = "High Tom Air", short_name = "T1A", group = "High Tom", range = "linear(-1, 1)", default = 0, format = "fmt_air")]
    pub tom1_air: FloatParam,
    #[param(name = "Mid Tom Level", short_name = "T2L", group = "Mid Tom", range = "linear(-48, 12)", default = 0, format = "fmt_level")]
    pub tom2_level: FloatParam,
    #[param(name = "Mid Tom Pan", short_name = "T2P", group = "Mid Tom", range = "linear(-1, 1)", default = 0, format = "fmt_pan")]
    pub tom2_pan: FloatParam,
    #[param(name = "Mid Tom Tune", short_name = "T2T", group = "Mid Tom", range = "linear(-12, 12)", default = 0, format = "fmt_tune")]
    pub tom2_tune: FloatParam,
    #[param(name = "Mid Tom Decay", short_name = "T2D", group = "Mid Tom", range = "linear(-1, 1)", default = 0, format = "fmt_decay")]
    pub tom2_decay: FloatParam,
    #[param(name = "Mid Tom Tone", short_name = "T2C", group = "Mid Tom", range = "linear(-1, 1)", default = 0, format = "fmt_tone")]
    pub tom2_tone: FloatParam,
    #[param(name = "Mid Tom Air", short_name = "T2A", group = "Mid Tom", range = "linear(-1, 1)", default = 0, format = "fmt_air")]
    pub tom2_air: FloatParam,
    #[param(name = "Low Tom Level", short_name = "T3L", group = "Low Tom", range = "linear(-48, 12)", default = 0, format = "fmt_level")]
    pub tom3_level: FloatParam,
    #[param(name = "Low Tom Pan", short_name = "T3P", group = "Low Tom", range = "linear(-1, 1)", default = 0, format = "fmt_pan")]
    pub tom3_pan: FloatParam,
    #[param(name = "Low Tom Tune", short_name = "T3T", group = "Low Tom", range = "linear(-12, 12)", default = 0, format = "fmt_tune")]
    pub tom3_tune: FloatParam,
    #[param(name = "Low Tom Decay", short_name = "T3D", group = "Low Tom", range = "linear(-1, 1)", default = 0, format = "fmt_decay")]
    pub tom3_decay: FloatParam,
    #[param(name = "Low Tom Tone", short_name = "T3C", group = "Low Tom", range = "linear(-1, 1)", default = 0, format = "fmt_tone")]
    pub tom3_tone: FloatParam,
    #[param(name = "Low Tom Air", short_name = "T3A", group = "Low Tom", range = "linear(-1, 1)", default = 0, format = "fmt_air")]
    pub tom3_air: FloatParam,
    #[param(name = "High Conga Level", short_name = "C1L", group = "High Conga", range = "linear(-48, 12)", default = 0, format = "fmt_level")]
    pub perc1_level: FloatParam,
    #[param(name = "High Conga Pan", short_name = "C1P", group = "High Conga", range = "linear(-1, 1)", default = 0, format = "fmt_pan")]
    pub perc1_pan: FloatParam,
    #[param(name = "High Conga Tune", short_name = "C1T", group = "High Conga", range = "linear(-12, 12)", default = 0, format = "fmt_tune")]
    pub perc1_tune: FloatParam,
    #[param(name = "High Conga Decay", short_name = "C1D", group = "High Conga", range = "linear(-1, 1)", default = 0, format = "fmt_decay")]
    pub perc1_decay: FloatParam,
    #[param(name = "High Conga Tone", short_name = "C1C", group = "High Conga", range = "linear(-1, 1)", default = 0, format = "fmt_tone")]
    pub perc1_tone: FloatParam,
    #[param(name = "High Conga Air", short_name = "C1A", group = "High Conga", range = "linear(-1, 1)", default = 0, format = "fmt_air")]
    pub perc1_air: FloatParam,
    #[param(name = "Low Conga Level", short_name = "C2L", group = "Low Conga", range = "linear(-48, 12)", default = 0, format = "fmt_level")]
    pub perc2_level: FloatParam,
    #[param(name = "Low Conga Pan", short_name = "C2P", group = "Low Conga", range = "linear(-1, 1)", default = 0, format = "fmt_pan")]
    pub perc2_pan: FloatParam,
    #[param(name = "Low Conga Tune", short_name = "C2T", group = "Low Conga", range = "linear(-12, 12)", default = 0, format = "fmt_tune")]
    pub perc2_tune: FloatParam,
    #[param(name = "Low Conga Decay", short_name = "C2D", group = "Low Conga", range = "linear(-1, 1)", default = 0, format = "fmt_decay")]
    pub perc2_decay: FloatParam,
    #[param(name = "Low Conga Tone", short_name = "C2C", group = "Low Conga", range = "linear(-1, 1)", default = 0, format = "fmt_tone")]
    pub perc2_tone: FloatParam,
    #[param(name = "Low Conga Air", short_name = "C2A", group = "Low Conga", range = "linear(-1, 1)", default = 0, format = "fmt_air")]
    pub perc2_air: FloatParam,
    #[param(name = "Cowbell Level", short_name = "CBL", group = "Cowbell", range = "linear(-48, 12)", default = 0, format = "fmt_level")]
    pub bell_level: FloatParam,
    #[param(name = "Cowbell Pan", short_name = "CBP", group = "Cowbell", range = "linear(-1, 1)", default = 0, format = "fmt_pan")]
    pub bell_pan: FloatParam,
    #[param(name = "Cowbell Tune", short_name = "CBT", group = "Cowbell", range = "linear(-12, 12)", default = 0, format = "fmt_tune")]
    pub bell_tune: FloatParam,
    #[param(name = "Cowbell Decay", short_name = "CBD", group = "Cowbell", range = "linear(-1, 1)", default = 0, format = "fmt_decay")]
    pub bell_decay: FloatParam,
    #[param(name = "Cowbell Tone", short_name = "CBC", group = "Cowbell", range = "linear(-1, 1)", default = 0, format = "fmt_tone")]
    pub bell_tone: FloatParam,
    #[param(name = "Cowbell Air", short_name = "CBA", group = "Cowbell", range = "linear(-1, 1)", default = 0, format = "fmt_air")]
    pub bell_air: FloatParam,
    #[param(name = "Tambourine Level", short_name = "TBL", group = "Tambourine", range = "linear(-48, 12)", default = 0, format = "fmt_level")]
    pub jingle_level: FloatParam,
    #[param(name = "Tambourine Pan", short_name = "TBP", group = "Tambourine", range = "linear(-1, 1)", default = 0, format = "fmt_pan")]
    pub jingle_pan: FloatParam,
    #[param(name = "Tambourine Tune", short_name = "TBT", group = "Tambourine", range = "linear(-12, 12)", default = 0, format = "fmt_tune")]
    pub jingle_tune: FloatParam,
    #[param(name = "Tambourine Decay", short_name = "TBD", group = "Tambourine", range = "linear(-1, 1)", default = 0, format = "fmt_decay")]
    pub jingle_decay: FloatParam,
    #[param(name = "Tambourine Tone", short_name = "TBC", group = "Tambourine", range = "linear(-1, 1)", default = 0, format = "fmt_tone")]
    pub jingle_tone: FloatParam,
    #[param(name = "Tambourine Air", short_name = "TBA", group = "Tambourine", range = "linear(-1, 1)", default = 0, format = "fmt_air")]
    pub jingle_air: FloatParam,
    #[param(name = "Shaker Level", short_name = "SKL", group = "Shaker", range = "linear(-48, 12)", default = 0, format = "fmt_level")]
    pub shaker_level: FloatParam,
    #[param(name = "Shaker Pan", short_name = "SKP", group = "Shaker", range = "linear(-1, 1)", default = 0, format = "fmt_pan")]
    pub shaker_pan: FloatParam,
    #[param(name = "Shaker Tune", short_name = "SKT", group = "Shaker", range = "linear(-12, 12)", default = 0, format = "fmt_tune")]
    pub shaker_tune: FloatParam,
    #[param(name = "Shaker Decay", short_name = "SKD", group = "Shaker", range = "linear(-1, 1)", default = 0, format = "fmt_decay")]
    pub shaker_decay: FloatParam,
    #[param(name = "Shaker Tone", short_name = "SKC", group = "Shaker", range = "linear(-1, 1)", default = 0, format = "fmt_tone")]
    pub shaker_tone: FloatParam,
    #[param(name = "Shaker Air", short_name = "SKA", group = "Shaker", range = "linear(-1, 1)", default = 0, format = "fmt_air")]
    pub shaker_air: FloatParam,

    /// The pad on the panel, and whether its lamp is off: saved with the project.
    #[persist]
    pub pad: AtomicCell<u32>,
    #[persist]
    pub dark: AtomicCell<bool>,

    #[skip]
    pub stage: std::sync::Arc<Stage>,
}

/// The knobs' parameter ids, pad by pad.
#[rustfmt::skip]
pub const IDS: [[P; KNOBS]; PADS] = [
    [P::KickLevel, P::KickPan, P::KickTune, P::KickDecay, P::KickTone, P::KickAir],
    [P::SnareLevel, P::SnarePan, P::SnareTune, P::SnareDecay, P::SnareTone, P::SnareAir],
    [P::RimLevel, P::RimPan, P::RimTune, P::RimDecay, P::RimTone, P::RimAir],
    [P::ClapLevel, P::ClapPan, P::ClapTune, P::ClapDecay, P::ClapTone, P::ClapAir],
    [P::ClosedLevel, P::ClosedPan, P::ClosedTune, P::ClosedDecay, P::ClosedTone, P::ClosedAir],
    [P::OpenLevel, P::OpenPan, P::OpenTune, P::OpenDecay, P::OpenTone, P::OpenAir],
    [P::CrashLevel, P::CrashPan, P::CrashTune, P::CrashDecay, P::CrashTone, P::CrashAir],
    [P::RideLevel, P::RidePan, P::RideTune, P::RideDecay, P::RideTone, P::RideAir],
    [P::Tom1Level, P::Tom1Pan, P::Tom1Tune, P::Tom1Decay, P::Tom1Tone, P::Tom1Air],
    [P::Tom2Level, P::Tom2Pan, P::Tom2Tune, P::Tom2Decay, P::Tom2Tone, P::Tom2Air],
    [P::Tom3Level, P::Tom3Pan, P::Tom3Tune, P::Tom3Decay, P::Tom3Tone, P::Tom3Air],
    [P::Perc1Level, P::Perc1Pan, P::Perc1Tune, P::Perc1Decay, P::Perc1Tone, P::Perc1Air],
    [P::Perc2Level, P::Perc2Pan, P::Perc2Tune, P::Perc2Decay, P::Perc2Tone, P::Perc2Air],
    [P::BellLevel, P::BellPan, P::BellTune, P::BellDecay, P::BellTone, P::BellAir],
    [P::JingleLevel, P::JinglePan, P::JingleTune, P::JingleDecay, P::JingleTone, P::JingleAir],
    [P::ShakerLevel, P::ShakerPan, P::ShakerTune, P::ShakerDecay, P::ShakerTone, P::ShakerAir],
];

pub fn db(x: f32) -> f32 {
    10f32.powf(x * 0.05)
}

/// A fader: silent at the bottom.
fn fader(x: f32) -> f32 {
    if x <= -47.95 { 0.0 } else { db(x) }
}

/// Left and right gain of a pan position; the sides are a little louder than
/// the middle would be, as on a mixer built of resistors.
pub fn pan_law(x: f32) -> (f32, f32) {
    let a = std::f32::consts::FRAC_PI_4 * (1.0 + x.clamp(-1.0, 1.0));
    ((std::f32::consts::SQRT_2 * a.cos()).max(0.0).powf(0.6), (std::f32::consts::SQRT_2 * a.sin()).max(0.0).powf(0.6))
}

/// Strongest tilt of the tone knob, dB per octave.
const TILT: f32 = 3.0;

impl TownParams {
    #[rustfmt::skip]
    fn knobs(&self) -> [[&FloatParam; KNOBS]; PADS] {
        [
            [&self.kick_level, &self.kick_pan, &self.kick_tune, &self.kick_decay, &self.kick_tone, &self.kick_air],
            [&self.snare_level, &self.snare_pan, &self.snare_tune, &self.snare_decay, &self.snare_tone, &self.snare_air],
            [&self.rim_level, &self.rim_pan, &self.rim_tune, &self.rim_decay, &self.rim_tone, &self.rim_air],
            [&self.clap_level, &self.clap_pan, &self.clap_tune, &self.clap_decay, &self.clap_tone, &self.clap_air],
            [&self.closed_level, &self.closed_pan, &self.closed_tune, &self.closed_decay, &self.closed_tone, &self.closed_air],
            [&self.open_level, &self.open_pan, &self.open_tune, &self.open_decay, &self.open_tone, &self.open_air],
            [&self.crash_level, &self.crash_pan, &self.crash_tune, &self.crash_decay, &self.crash_tone, &self.crash_air],
            [&self.ride_level, &self.ride_pan, &self.ride_tune, &self.ride_decay, &self.ride_tone, &self.ride_air],
            [&self.tom1_level, &self.tom1_pan, &self.tom1_tune, &self.tom1_decay, &self.tom1_tone, &self.tom1_air],
            [&self.tom2_level, &self.tom2_pan, &self.tom2_tune, &self.tom2_decay, &self.tom2_tone, &self.tom2_air],
            [&self.tom3_level, &self.tom3_pan, &self.tom3_tune, &self.tom3_decay, &self.tom3_tone, &self.tom3_air],
            [&self.perc1_level, &self.perc1_pan, &self.perc1_tune, &self.perc1_decay, &self.perc1_tone, &self.perc1_air],
            [&self.perc2_level, &self.perc2_pan, &self.perc2_tune, &self.perc2_decay, &self.perc2_tone, &self.perc2_air],
            [&self.bell_level, &self.bell_pan, &self.bell_tune, &self.bell_decay, &self.bell_tone, &self.bell_air],
            [&self.jingle_level, &self.jingle_pan, &self.jingle_tune, &self.jingle_decay, &self.jingle_tone, &self.jingle_air],
            [&self.shaker_level, &self.shaker_pan, &self.shaker_tune, &self.shaker_decay, &self.shaker_tone, &self.shaker_air],
        ]
    }

    pub fn kit_index(&self) -> usize {
        self.kit.value().to_index().min(KITS.len() - 1)
    }

    /// Gains of every pad for this block.
    pub fn mix(&self) -> crate::dsp::Mix {
        let k = self.kit_index();
        let all = fader(self.volume.value()) * db(KITS[k].trim);
        let knobs = self.knobs();
        std::array::from_fn(|pad| {
            let c = cast(k, pad);
            let g = all * db(c.db) * fader(knobs[pad][LEVEL].value());
            let (l, r) = pan_law(c.pan + knobs[pad][PAN].value());
            (g * l, g * r)
        })
    }

    /// How `pad` answers a strike of `velocity` with the knobs as they are.
    pub fn strike(&self, pad: usize, velocity: u8) -> Strike {
        let c = cast(self.kit_index(), pad);
        let k = &self.knobs()[pad];
        let v = f32::from(velocity.min(127)) / 127.0;
        Strike {
            body: c.body,
            rate: c.rate * (k[TUNE].value() / 12.0).exp2(),
            decay: c.decay * (2.0 * k[DECAY].value()).exp2(),
            // A softer stroke is also a duller one.
            tone: c.tone + TILT * k[TONE].value() - 1.5 * (1.0 - v),
            blend: (c.blend + k[AIR].value()).clamp(-1.0, 1.0),
            gain: v.powf(1.7),
            grain: c.body.seed,
        }
    }

    /// Any knob of `pad` away from zero.
    pub fn touched(&self, pad: usize) -> bool {
        self.knobs()[pad].iter().any(|k| k.value().abs() > 1e-3)
    }

    fn fmt_level(&self, v: f64) -> String {
        match v {
            v if v <= -47.95 => "Off".into(),
            v if v.abs() < 0.05 => "0 dB".into(),
            v => format!("{v:+.1} dB"),
        }
    }
    fn fmt_pan(&self, v: f64) -> String {
        let n = (v * 100.0).round() as i64;
        match n {
            0 => "Centre".into(),
            n if n < 0 => format!("{} L", -n),
            n => format!("{n} R"),
        }
    }
    fn fmt_tune(&self, v: f64) -> String {
        if v.abs() < 0.05 { "0 st".into() } else { format!("{v:+.1} st") }
    }
    fn fmt_decay(&self, v: f64) -> String {
        format!("{:.0} %", (2.0 * v).exp2() * 100.0)
    }
    fn fmt_tone(&self, v: f64) -> String {
        let n = (v * 100.0).round() as i64;
        match n {
            0 => "Natural".into(),
            n if n < 0 => format!("{} dark", -n),
            n => format!("{n} bright"),
        }
    }
    fn fmt_air(&self, v: f64) -> String {
        let n = (v * 100.0).round() as i64;
        match n {
            0 => "Natural".into(),
            n if n < 0 => format!("{} body", -n),
            n => format!("{n} air"),
        }
    }
    fn fmt_swing(&self, v: f64) -> String {
        if v < 0.5025 { "Off".into() } else { format!("{:.0} %", v * 100.0) }
    }
    fn fmt_percent(&self, v: f64) -> String {
        format!("{:.0} %", v * 100.0)
    }
}
