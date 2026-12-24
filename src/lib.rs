//! D-Town: a drum computer with no samples inside.
//!
//! Every hit is computed as it rings: a struck body with its own modes, a
//! skin that tightens and relaxes, a hand that stops it, and the rustle of
//! wires, beads or bronze around it. The README is the map of this code,
//! `docs/MODEL.md` the physics.

// Some of the numbers come close to famous ones.
#[allow(clippy::approx_constant)]
#[rustfmt::skip] // generated
mod bodies;
pub mod demo;
pub mod dsp;
pub mod kits;
pub mod params;
pub mod presets;
pub mod swing;
mod ui;

#[cfg(test)]
mod tests;

use dsp::voice::Strike;
use dsp::{Engine, PADS};
use params::TownParams;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use truce::prelude::*;
use truce_core::bus::{BusLayout, ChannelConfig};

/// The state of the audio thread.
#[derive(Default)]
pub struct Machine {
    engine: Option<Box<Engine>>,
    /// The kit of the last block.
    kit: usize,
    held: swing::Queue,
    /// Samples since the start, for the notes held back by swing.
    now: u64,
    dice: Dice,
}

/// The chance in two hits that differ: xorshift, always the same from the start.
struct Dice(u32);

impl Default for Dice {
    fn default() -> Self {
        Self(0x5EED_CAFE)
    }
}

impl Dice {
    /// Between −1 and 1.
    fn roll(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as i32 as f32 / 2_147_483_648.0
    }
}

/// Make one hit a little unlike the last.
fn drift(s: &mut Strike, amount: f32, alive: bool, dice: &mut Dice) {
    if alive || amount > 0.0 {
        s.grain = s.grain.wrapping_add((dice.roll() * 1e9) as i32 as u32);
    }
    if amount > 0.0 {
        // At full: a third of a semitone, 3 dB, a tenth of the length.
        s.rate *= (amount * dice.roll() * 0.33 / 12.0).exp2();
        s.gain *= params::db(amount * dice.roll() * 3.0);
        s.decay *= (amount * dice.roll() * 0.14).exp2();
        s.tone += amount * dice.roll() * 0.8;
    }
}

pub struct DTown;

impl PluginLogic for DTown {
    type Params = TownParams;
    type DspState = Machine;

    fn bus_layouts() -> Vec<BusLayout> {
        vec![BusLayout::new().with_output("Main", ChannelConfig::Stereo)]
    }

    fn reset(state: &mut Machine, params: &TownParams, config: &AudioConfig) {
        match &mut state.engine {
            Some(e) if (e.sample_rate() - config.sample_rate).abs() < 0.5 => e.silence(),
            e => *e = Some(Box::new(Engine::new(config.sample_rate))),
        }
        state.held.clear();
        state.dice = Dice::default();
        state.kit = params.kit_index();
        params.stage.knock.store(0, Ordering::Relaxed);
    }

    fn tail(state: &Machine) -> u32 {
        // The longest kick, with its decay and its tuning at the ends.
        state.engine.as_ref().map_or(0, |e| (e.sample_rate() * 12.0) as u32)
    }

    fn process(
        state: &mut Machine,
        params: &TownParams,
        buffer: &mut AudioBuffer,
        events: &EventList,
        context: &mut ProcessContext,
    ) -> ProcessStatus {
        let Machine { engine: Some(engine), kit: before, held, now, dice } = state else {
            return ProcessStatus::Normal;
        };
        let n = buffer.num_samples();
        let fs = engine.sample_rate();
        let kit = params.kit_index();
        if std::mem::replace(before, kit) != kit {
            // A new kit, a clean room: nothing of the old one rings on.
            engine.hush();
        }
        let (white, amount) = (params.white.value(), params.drift.value());
        let (share, eighths) = (f64::from(params.swing.value()), params.eighths.value());
        let tp = context.transport;
        let clock = swing::Clock { playing: tp.playing, tempo: tp.tempo, beat: tp.position_beats };
        let stage = &params.stage;

        let mut strike = |engine: &mut Engine, at: u32, pad: usize, velocity: u8| {
            let mut s = params.strike(pad, velocity);
            drift(&mut s, amount, kits::KITS[kit].alive, dice);
            engine.hit(at, pad, s);
            stage.note(pad, velocity);
        };
        for e in events.iter() {
            match e.body {
                EventBody::NoteOn { note, velocity, .. } if velocity > 0 => {
                    let Some(pad) = kits::pad_of(note, white, kit) else { continue };
                    let late = swing::delay(share, eighths, &clock, e.sample_offset as usize, fs);
                    if late == 0 || !held.hold(*now + u64::from(e.sample_offset) + late, note, velocity) {
                        strike(engine, e.sample_offset, pad, velocity);
                    }
                }
                EventBody::ControlChange { cc: 120 | 123, .. } => {
                    engine.silence();
                    held.clear();
                }
                _ => {}
            }
        }
        held.release(*now + n as u64, |due, note, velocity| {
            if let Some(pad) = kits::pad_of(note, white, kit) {
                strike(engine, due.saturating_sub(*now) as u32, pad, velocity);
            }
        });
        // The pads on the panel sound at once.
        let knock = stage.knock.swap(0, Ordering::Relaxed);
        if knock != 0 {
            let force = stage.force.load(Ordering::Relaxed).clamp(1, 127) as u8;
            for pad in (0..PADS).filter(|k| knock & (1 << k) != 0) {
                strike(engine, 0, pad, force);
            }
        }
        *now += n as u64;

        let mix = params.mix();
        let (mut l, mut r) = ([0.0f32; 256], [0.0f32; 256]);
        for at in (0..n).step_by(l.len()) {
            let m = (n - at).min(l.len());
            engine.process(&mix, kits::choke, &mut l[..m], &mut r[..m]);
            for (channel, side) in [&l, &r].into_iter().enumerate().take(buffer.num_output_channels()) {
                buffer.output(channel)[at..at + m].copy_from_slice(&side[..m]);
            }
        }
        ProcessStatus::Normal
    }

    fn editor(params: Arc<TownParams>) -> Box<dyn Editor> {
        ui::editor(params)
    }
}

truce::plugin! {
    logic: DTown,
    params: TownParams,
}

truce::enable_rt_paranoid!();
