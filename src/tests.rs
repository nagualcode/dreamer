use super::*;
use crate::demo::{self, Hit};
use crate::kits::{KITS, cast};
use crate::params::{AIR, DECAY, IDS, KNOBS, LEVEL, P, PAN, TONE, TUNE};
use crate::presets::PRESETS;
use std::time::Duration;
use truce_test::{InputSource, TransportSpec, assert_no_audio_alloc, assertions, driver};

const FS: f64 = 48_000.0;

fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0, |a, v| a.max(v.abs()))
}

fn power(x: &[f32]) -> f64 {
    x.iter().map(|v| f64::from(*v).powi(2)).sum::<f64>() / x.len() as f64
}

fn db(ratio: f64) -> f64 {
    10.0 * ratio.max(1e-30).log10()
}

fn with_kit(k: usize) -> TownParams {
    let p = TownParams::new();
    p.set_plain(P::Kit.into(), k as f64);
    p
}

fn one(p: &TownParams, pad: usize, seconds: f64, fs: f64) -> [Vec<f32>; 2] {
    demo::play(p, &[(0.0, pad, 127)], seconds, fs, 256)
}

/// Loudness of a stereo signal as broadcasters measure it (ITU-R BS.1770,
/// without the gate), for 48 kHz.
fn loudness(out: &[Vec<f32>; 2]) -> f64 {
    let filtered = |x: &[f32]| {
        let stages = [
            (
                [1.535_124_859_586_97, -2.691_696_189_406_38, 1.198_392_810_852_85],
                [-1.690_659_293_182_41, 0.732_480_774_215_85],
            ),
            ([1.0, -2.0, 1.0], [-1.990_047_454_833_98, 0.990_072_250_366_21]),
        ];
        let mut y: Vec<f64> = x.iter().map(|v| f64::from(*v)).collect();
        for (b, a) in stages {
            let (mut p, mut q) = (0.0, 0.0);
            for v in &mut y {
                let w = *v - a[0] * p - a[1] * q;
                *v = b[0] * w + b[1] * p + b[2] * q;
                (q, p) = (p, w);
            }
        }
        y.iter().map(|v| v * v).sum::<f64>() / y.len() as f64
    };
    db(filtered(&out[0]) + filtered(&out[1])) - 0.691
}

/// How loud every kit plays `demo::beat()`: as loud as leaves the hardest
/// stroke of the sharpest pad under full scale.
const LOUD: f64 = -23.0;

#[test]
fn info_and_buses_are_valid() {
    truce_test::assert_valid_info::<Plugin>();
    truce_test::assert_bus_config_instrument::<Plugin>();
    truce_test::assert_no_duplicate_param_ids::<Plugin>();
    truce_test::assert_param_defaults_match::<Plugin>();
    truce_test::assert_param_count_matches::<Plugin>();
    truce_test::assert_param_normalized_clamped::<Plugin>();
    truce_test::assert_param_normalized_roundtrip::<Plugin>();
    truce_test::assert_au_type_codes_ascii::<Plugin>();
    truce_test::assert_fourcc_roundtrip::<Plugin>();
    truce_test::assert_has_editor::<Plugin>();
}

#[test]
fn state_round_trips_and_survives_garbage() {
    truce_test::assert_state_round_trip::<Plugin>();
    truce_test::assert_corrupt_state_no_crash::<Plugin>();
    truce_test::assert_empty_state_no_crash::<Plugin>();
}

#[test]
fn the_parameter_calls_the_kits_by_their_names() {
    let p = TownParams::new();
    for (k, kit) in KITS.iter().enumerate() {
        assert_eq!(p.format_value(P::Kit.into(), k as f64).as_deref(), Some(kit.name));
        p.set_plain(P::Kit.into(), k as f64);
        assert_eq!(p.kit_index(), k);
    }
    let ids: Vec<u32> = IDS.iter().flatten().map(|&id| id.into()).collect();
    assert_eq!(ids.len(), PADS * KNOBS);
    assert!(ids.iter().enumerate().all(|(i, a)| !ids[..i].contains(a)));
}

#[test]
fn untouched_it_is_silent() {
    let r = driver!(Plugin)
        .sample_rate(FS)
        .channels(2)
        .block_size(256)
        .duration(Duration::from_millis(300))
        .input(InputSource::Silence)
        .run();
    assert!(peak(&r.output[0]) == 0.0 && peak(&r.output[1]) == 0.0);
}

/// All 448 pads: each is heard, none clips, and each ends.
#[test]
fn every_drum_of_every_kit_sounds_and_ends() {
    for (k, kit) in KITS.iter().enumerate() {
        let p = with_kit(k);
        for pad in 0..PADS {
            let name = format!("{} / {}", kit.name, kit.pads[pad].0);
            let mut e = Engine::new(FS);
            e.hit(0, pad, p.strike(pad, 127));
            let (mix, mut top, mut n) = (p.mix(), 0.0f32, 0);
            let (mut l, mut r) = ([0.0f32; 480], [0.0f32; 480]);
            while !e.asleep() {
                e.process(&mix, kits::choke, &mut l, &mut r);
                assert!(l.iter().chain(&r).all(|v| v.is_finite()), "{name}");
                top = top.max(peak(&l)).max(peak(&r));
                n += 1;
                assert!(n < 600, "{name} still sounds after six seconds");
            }
            assert!((0.01..1.0).contains(&top), "{name}: peak {top}");
        }
    }
}

/// Kits can be changed in the middle of a song: none jumps out.
#[test]
fn every_kit_is_as_loud_as_the_others() {
    for (k, kit) in KITS.iter().enumerate() {
        let out = demo::play(&with_kit(k), &demo::beat(), 4.3, FS, 256);
        let (loud, top) = (loudness(&out), peak(&out[0]).max(peak(&out[1])));
        assert!((loud - LOUD).abs() < 0.6, "{}: {loud:.1} LUFS", kit.name);
        assert!(top < 1.0, "{}: peak {top}", kit.name);
    }
}

/// How loud the presets are: `cargo test --release --lib loud -- --ignored --nocapture`.
#[test]
#[ignore = "prints a table"]
fn how_loud_the_presets_are() {
    for q in &PRESETS {
        let out = demo::play(&presets::loaded(0, Some(q)), &demo::beat(), 4.3, FS, 256);
        println!(
            "{:22} {:+.1} LU, peak {:.1} dB",
            q.name,
            loudness(&out) - LOUD,
            2.0 * db(f64::from(peak(&out[0]).max(peak(&out[1]))))
        );
    }
}

/// What to write into `KITS`: `cargo test --release --lib trims -- --ignored --nocapture`.
#[test]
#[ignore = "prints a table"]
fn trims() {
    for (k, kit) in KITS.iter().enumerate() {
        let out = demo::play(&with_kit(k), &demo::beat(), 4.3, FS, 256);
        let (loud, top) = (loudness(&out), peak(&out[0]).max(peak(&out[1])));
        let trim = f64::from(kit.trim) + LOUD - loud;
        println!(
            "{k:2} {:19} trim {trim:+.1}  ({loud:.1} LUFS, peak {:.1} dB, then {:.1})",
            kit.name,
            2.0 * db(f64::from(top)),
            2.0 * db(f64::from(top)) + trim - f64::from(kit.trim)
        );
    }
}

/// A hit is the same wherever it falls and however the host cuts time.
#[test]
fn block_size_does_not_change_the_sound() {
    for k in [0, 14, 22] {
        let p = with_kit(k);
        let whole = demo::play(&p, &demo::beat(), 2.5, FS, 512);
        for block in [1, 37, 64, 480] {
            let cut = demo::play(&p, &demo::beat(), 2.5, FS, block);
            let off = whole[0]
                .iter()
                .zip(&cut[0])
                .chain(whole[1].iter().zip(&cut[1]))
                .fold(0.0f32, |a, (x, y)| a.max((x - y).abs()));
            assert!(off < 1e-6, "kit {k}, blocks of {block}: {off:e}");
        }
    }
}

/// The same drum at every rate a host may ask for: within a decibel of
/// itself at 48 kHz, up to 16 kHz.
#[test]
fn the_sample_rate_does_not_change_the_sound() {
    // Power below 16 kHz: a gentle low-pass, the same in every world.
    let low = |x: &[f32], fs: f64| {
        let a = 1.0 - (-std::f64::consts::TAU * 6_000.0 / fs).exp();
        let mut z = [0.0f64; 3];
        let sum: f64 = x
            .iter()
            .map(|v| {
                let mut y = f64::from(*v);
                for s in &mut z {
                    *s += a * (y - *s);
                    y = *s;
                }
                y * y
            })
            .sum();
        sum / fs
    };
    let all = |k: usize| {
        let p = with_kit(k);
        for pad in 0..PADS {
            let at = |fs: f64| low(&one(&p, pad, 2.0, fs)[0], fs);
            let home = at(FS);
            for fs in [44_100.0, 88_200.0, 96_000.0, 192_000.0] {
                let off = db(at(fs) / home);
                assert!(off.abs() < 1.2, "{} / {} at {fs}: {off:+.2} dB", KITS[k].name, KITS[k].pads[pad].0);
            }
        }
    };
    std::thread::scope(|s| (0..KITS.len()).for_each(|k| drop(s.spawn(move || all(k)))));
}

#[test]
fn closing_the_hat_silences_it() {
    for (k, kit) in KITS.iter().enumerate() {
        let p = with_kit(k);
        let long = one(&p, 5, 0.5, FS);
        let both = demo::play(&p, &[(0.0, 5, 127), (0.02, 4, 1)], 0.5, FS, 256);
        let tail = |x: &[Vec<f32>; 2]| power(&x[0][2400..9600]) + power(&x[1][2400..9600]);
        assert!(tail(&both) < 0.05 * tail(&long) + 1e-9, "{}", kit.name);
    }
}

#[test]
fn a_silent_machine_sleeps_and_wakes_on_a_hit() {
    let p = with_kit(22);
    let mut e = Engine::new(FS);
    let (mix, mut l, mut r) = (p.mix(), [0.0f32; 512], [0.0f32; 512]);
    assert!(e.asleep());
    e.hit(100, 1, p.strike(1, 127));
    e.process(&mix, kits::choke, &mut l, &mut r);
    assert!(!e.asleep() && e.sounding() == 1);
    // Nothing before the hit.
    assert!(peak(&l[..100]) == 0.0 && peak(&l[100..]) > 0.0);
    for _ in 0..200 {
        e.process(&mix, kits::choke, &mut l, &mut r);
    }
    assert!(e.asleep() && peak(&l) == 0.0);
    e.hit(0, 0, p.strike(0, 127));
    e.process(&mix, kits::choke, &mut l, &mut r);
    assert!(!e.asleep());
    e.silence();
    e.process(&mix, kits::choke, &mut l, &mut r);
    assert!(e.asleep() && peak(&l) == 0.0);
}

/// Every knob of every pad at either end, sixteen pads at once, at the
/// slowest and the fastest rates.
#[test]
fn extreme_settings_stay_finite_and_bounded() {
    let hits: Vec<Hit> = (0..64).map(|n| (0.01 + 0.004 * n as f64, n % PADS, 127)).collect();
    for k in [0, 7, 14, 23] {
        for (round, fs) in [(0u32, 22_050.0), (1, 44_100.0), (2, 96_000.0), (3, 192_000.0), (4, 48_000.0)] {
            let p = with_kit(k);
            p.set_normalized(P::Volume.into(), 1.0);
            for (pad, ids) in IDS.iter().enumerate() {
                for (knob, &id) in ids.iter().enumerate() {
                    let up = (pad as u32 * 7 + knob as u32 * 3 + round * 5) % 11 < 5;
                    p.set_normalized(id.into(), f64::from(u8::from(up || knob == LEVEL)));
                }
            }
            let out = demo::play(&p, &hits, 0.6, fs, 256);
            assert!(out.iter().flatten().all(|v| v.is_finite()), "kit {k} at {fs}");
            // Volume and level add 24 dB to sixteen drums.
            assert!(peak(&out[0]).max(peak(&out[1])) < 400.0, "kit {k} at {fs}: {}", peak(&out[0]));
        }
    }
}

/// Where the energy is: the mean frequency, by counting how often a signal
/// turns around compared with how large it is.
fn brightness(x: &[f32], fs: f64) -> f64 {
    let d: f64 = x.windows(2).map(|w| f64::from(w[1] - w[0]).powi(2)).sum();
    let e: f64 = x.iter().map(|v| f64::from(*v).powi(2)).sum();
    (d / e).sqrt() * fs / std::f64::consts::TAU
}

#[test]
fn the_knobs_do_what_they_say() {
    let turn = |k: usize, pad: usize, knob: usize, v: f64| {
        let p = with_kit(k);
        p.set_plain(IDS[pad][knob].into(), v);
        one(&p, pad, 3.0, FS)
    };
    // How long: the last 5 ms within 20 dB of the loudest.
    let long = |x: &[f32]| {
        let e: Vec<f64> = x.chunks(240).map(power).collect();
        let top = e.iter().fold(0.0, |a: f64, &b| a.max(b));
        e.iter().rposition(|&p| p > 0.01 * top).unwrap() as f64
    };
    for (k, pad) in [(12, 1), (12, 8), (23, 0), (0, 10), (0, 5)] {
        let name = format!("{} / {}", KITS[k].name, KITS[k].pads[pad].0);
        let plain = &one(&with_kit(k), pad, 3.0, FS)[0];
        let up = turn(k, pad, TUNE, 12.0);
        let ratio = brightness(&up[0], FS) / brightness(plain, FS);
        assert!((1.35..2.3).contains(&ratio), "{name}: an octave up is {ratio:.2} times brighter");
        assert!(long(&turn(k, pad, DECAY, 0.6)[0]) > 1.4 * long(plain), "{name}: longer");
        assert!(long(&turn(k, pad, DECAY, -0.6)[0]) < 0.75 * long(plain), "{name}: shorter");
        assert!(brightness(&turn(k, pad, TONE, 1.0)[0], FS) > 1.04 * brightness(plain, FS), "{name}: brighter");
        assert!(brightness(&turn(k, pad, TONE, -1.0)[0], FS) < 0.97 * brightness(plain, FS), "{name}: darker");
        let level = db(power(&turn(k, pad, LEVEL, -20.0)[0]) / power(plain));
        assert!((level + 20.0).abs() < 0.1, "{name}: {level}");
        let [l, r] = turn(k, pad, PAN, 1.0);
        assert!(power(&r) > 100.0 * power(&l), "{name}: pan");
        // Body alone and air alone are both less than the whole.
        for blend in [-1.0, 1.0] {
            assert!(power(&turn(k, pad, AIR, blend)[0]) < 9.0 * power(plain), "{name}: blend");
        }
    }
    assert!(peak(&turn(0, 0, LEVEL, -48.0)[0]) == 0.0, "the bottom of a fader is silence");
}

/// A softer stroke is quieter and duller.
#[test]
fn velocity_shapes_the_sound() {
    let p = with_kit(12);
    let hit = |v: u8| demo::play(&p, &[(0.0, 1, v)], 1.0, FS, 256)[0].clone();
    let levels: Vec<f64> = [30, 64, 100, 127].map(|v| db(power(&hit(v)))).to_vec();
    assert!(levels.windows(2).all(|w| w[1] > w[0] + 2.0), "{levels:?}");
    assert!(brightness(&hit(40), FS) < 0.95 * brightness(&hit(127), FS));
}

/// On a chip every hit is the same; in a circuit, and with drift, no two are.
#[test]
fn hits_repeat_or_differ_as_the_kit_wants() {
    let two = |kit: f64, drift: f64| {
        let r = driver!(Plugin)
            .sample_rate(FS)
            .channels(2)
            .block_size(256)
            .duration(Duration::from_millis(1000))
            .set_param(P::Kit, kit / 27.0)
            .set_param(P::Drift, drift)
            .script(|s| {
                s.note_on(38, 1.0);
                s.wait_samples(24_000);
                s.note_on(38, 1.0);
            })
            .run();
        let x = &r.output[0];
        let (a, b) = (&x[..12_000], &x[24_000..36_000]);
        let d: Vec<f32> = a.iter().zip(b).map(|(p, q)| p - q).collect();
        db(power(&d) / power(a))
    };
    let chip = KITS.iter().position(|k| !k.alive).unwrap() as f64;
    let circuit = KITS.iter().position(|k| k.alive).unwrap() as f64;
    assert!(two(chip, 0.0) < -80.0, "a chip repeats itself: {}", two(chip, 0.0));
    assert!(two(circuit, 0.0) > -30.0, "a circuit does not: {}", two(circuit, 0.0));
    assert!(two(chip, 1.0) > -20.0, "nor does drift: {}", two(chip, 1.0));
}

/// Swing through the whole plugin: the second 1/16 at 120 BPM (sample 6000)
/// moves by a third of a step at two thirds, the beat does not move, and the
/// host's block size changes nothing.
#[test]
fn swing_delays_the_second_sixteenth() {
    let run = |share: f64, block: usize, at: usize| {
        let r = driver!(Plugin)
            .sample_rate(FS)
            .channels(2)
            .block_size(block)
            .duration(Duration::from_millis(400))
            .transport(TransportSpec { bpm: 120.0, playing: true, position_beats: 0.0, time_signature: (4, 4) })
            .set_param(P::Swing, (share - 0.5) / 0.25)
            .script(move |s| {
                s.wait_samples(at);
                s.note_on(37, 1.0);
            })
            .run();
        r.output[0].iter().position(|v| *v != 0.0).expect("no sound")
    };
    let straight = run(0.5, 256, 6000);
    assert_eq!(straight, 6000, "no latency");
    let swung = run(2.0 / 3.0, 256, 6000);
    assert!((swung as i64 - 8000).abs() <= 1, "{swung}");
    for block in [100, 1024] {
        assert_eq!(run(2.0 / 3.0, block, 6000), swung);
    }
    assert_eq!(run(2.0 / 3.0, 256, 12_000), 12_000);
}

/// Presets are as loud as the kits they are made of, near enough, and every
/// pad of theirs can be played as hard as it goes.
#[test]
fn every_preset_sounds_and_stays_bounded() {
    for q in &PRESETS {
        let p = presets::loaded(0, Some(q));
        assert_eq!(p.kit_index(), q.kit(), "{}", q.name);
        assert_eq!(presets::current(&p).map(|c| c.name), Some(q.name));
        let out = demo::play(&p, &demo::beat(), 4.3, FS, 256);
        let (loud, top) = (loudness(&out), peak(&out[0]).max(peak(&out[1])));
        assert!((loud - LOUD).abs() < 1.2, "{}: {loud:.1} LUFS", q.name);
        assert!(top < 1.0, "{}: peak {top}", q.name);
        for pad in 0..PADS {
            let [l, r] = one(&p, pad, 1.5, FS);
            let top = peak(&l).max(peak(&r));
            assert!(
                (0.01..1.0).contains(&top) && l.iter().chain(&r).all(|v| v.is_finite()),
                "{}, pad {pad}: peak {top}",
                q.name
            );
        }
    }
    // A kit as it comes is not a preset.
    assert!((0..KITS.len()).all(|k| presets::current(&with_kit(k)).is_none()));
}

/// A kit changed in the middle of a crash: ten milliseconds later nothing of
/// it is left, it went without a click, and the new kit plays.
#[test]
fn a_new_kit_leaves_no_ghosts() {
    let r = driver!(Plugin)
        .sample_rate(FS)
        .channels(2)
        .block_size(128)
        .duration(Duration::from_millis(500))
        .set_param(P::Kit, 3.0 / 27.0)
        .script(|s| {
            s.note_on(49, 1.0);
            s.wait_samples(9_600);
            s.set_param(P::Kit, 12.0 / 27.0);
            s.wait_samples(9_600);
            s.note_on(36, 1.0);
        })
        .run();
    let x = &r.output[0];
    let step = |x: &[f32]| x.windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    assert!(peak(&x[9_000..9_600]) > 0.005, "the crash is gone by itself");
    assert!(peak(&x[10_208..19_200]) == 0.0, "{}", peak(&x[10_208..19_200]));
    assert!(step(&x[9_600..10_208]) <= 1.05 * step(&x[9_000..9_600]));
    assert!(peak(&x[19_200..]) > 0.05);
}

#[test]
fn panic_silences_everything_at_once() {
    let r = driver!(Plugin)
        .sample_rate(FS)
        .channels(2)
        .block_size(128)
        .duration(Duration::from_millis(500))
        .script(|s| {
            s.note_on(49, 1.0);
            s.wait_samples(9_600);
            s.cc(120, 1.0);
        })
        .run();
    assertions::assert_no_nans(&r);
    assert!(peak(&r.output[0][..9_600]) > 0.01 && peak(&r.output[0][9_728..]) == 0.0);
}

fn require_rt_checker() {
    assert!(truce_core::rt::is_active(), "run the tests with `--features rt-paranoid`");
}

#[test]
fn process_is_allocation_free() {
    require_rt_checker();
    assert_no_audio_alloc(|| {
        driver!(Plugin)
            .duration(Duration::from_millis(600))
            .transport(TransportSpec { bpm: 133.0, playing: true, position_beats: 0.0, time_signature: (4, 4) })
            .set_param(P::Swing, 0.6)
            .set_param(P::Drift, 0.5)
            .script(|s| {
                for n in 35..60 {
                    s.note_on(n, 1.0);
                }
                for (i, ids) in IDS.iter().enumerate() {
                    s.set_param(ids[i % KNOBS], 0.9);
                    s.note_on(36 + i as u8, 0.6);
                    s.wait_ms(9);
                }
                for k in 0..28 {
                    s.set_param(P::Kit, f64::from(k) / 27.0);
                    s.note_on(36, 1.0);
                    s.note_on(46, 1.0);
                    s.note_on(42, 0.3);
                    s.wait_ms(9);
                }
                s.set_param(P::White, 1.0);
                s.note_on(41, 1.0);
                s.cc(120, 1.0);
                s.wait_ms(20);
            })
            .run()
    });
}

#[test]
fn the_rt_checker_catches_an_allocation() {
    require_rt_checker();
    let (v, n) = truce_core::rt::audit(|| {
        let _rt = truce_core::rt::RtSection::enter();
        std::hint::black_box(vec![1u8; 64])
    });
    assert_eq!(v.len(), 64);
    assert!(n > 0, "an allocation inside a real-time section went unnoticed");
}

/// A host's audio thread may have a small stack.
#[test]
fn it_runs_on_a_small_stack() {
    let play = || {
        let p = with_kit(8);
        let mut e = Box::new(Engine::new(FS));
        let (mut l, mut r) = ([0.0f32; 256], [0.0f32; 256]);
        for pad in 0..PADS {
            e.hit(3, pad, p.strike(pad, 127));
        }
        e.process(&p.mix(), kits::choke, &mut l, &mut r);
        peak(&l)
    };
    let size = if cfg!(debug_assertions) { 512 << 10 } else { 160 << 10 };
    assert!(std::thread::Builder::new().stack_size(size).spawn(play).unwrap().join().unwrap() > 0.1);
}

/// What it costs on this machine:
/// `cargo test --release --lib cost -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement"]
fn cost() {
    use std::hint::black_box;
    use std::time::Instant;
    let step = (FS * 0.125) as usize;
    // Six seconds on the sixteenths at 120 BPM and five of tail; best of seven.
    let run = |k: usize, hits: &dyn Fn(usize) -> Vec<(usize, u8)>| {
        let p = with_kit(k);
        let mix = p.mix();
        let took = (0..7).map(|_| {
            let mut e = Engine::new(FS);
            let t = Instant::now();
            for b in 0..(11.0 * FS / 256.0) as usize {
                let at = b * 256;
                let i = at.div_ceil(step);
                if at < (6.0 * FS) as usize && i * step < at + 256 {
                    for (pad, v) in hits(i) {
                        e.hit((i * step - at) as u32, pad, p.strike(pad, v));
                    }
                }
                let (mut l, mut r) = ([0.0f32; 256], [0.0f32; 256]);
                e.process(&mix, kits::choke, &mut l, &mut r);
                black_box((&l, &r));
            }
            t.elapsed().as_secs_f64()
        });
        11.0 / took.fold(f64::MAX, f64::min)
    };
    let turn = |i: usize| {
        let mut v = vec![(i % 16, [127u8, 90, 40][i % 3])];
        v.extend(i.is_multiple_of(4).then_some((0, 127)));
        v
    };
    let beat = |i: usize| {
        let mut v = vec![(if i % 4 == 2 { 5 } else { 4 }, 127u8)];
        v.extend(i.is_multiple_of(4).then_some((if i.is_multiple_of(8) { 0 } else { 1 }, 127)));
        v
    };
    // The one with the most modes, a middling one and a circuit.
    let three = [12, 23, 0];
    for k in three {
        let (a, b) = (run(k, &turn), run(k, &beat));
        println!(
            "{:18} every pad in turn {a:5.0} x real time ({:.3} %), hats, kick and snare {b:5.0} x ({:.3} %)",
            KITS[k].name,
            100.0 / a,
            100.0 / b
        );
    }
    // All sixteen at once: the mean over 1.2 s and the worst 64 samples, each the best of nine.
    for k in three {
        let p = with_kit(k);
        let mix = p.mix();
        let mut best = vec![f64::MAX; (1.2 * FS / 64.0) as usize];
        for _ in 0..9 {
            let mut e = Engine::new(FS);
            (0..PADS).for_each(|pad| e.hit(0, pad, p.strike(pad, 127)));
            for t in &mut best {
                let (mut l, mut r) = ([0.0f32; 64], [0.0f32; 64]);
                let now = Instant::now();
                e.process(&mix, |_| None, &mut l, &mut r);
                black_box((&l, &r));
                *t = t.min(now.elapsed().as_secs_f64());
            }
        }
        // The strokes by themselves: sixteen of them, and one sample.
        let stroke = (0..99).map(|_| {
            let mut e = Engine::new(FS);
            (0..PADS).for_each(|pad| e.hit(0, pad, p.strike(pad, 127)));
            let now = Instant::now();
            e.process(&mix, |_| None, &mut [0.0], &mut [0.0]);
            black_box(&e);
            now.elapsed().as_secs_f64()
        });
        let share = 100.0 * FS / 64.0;
        println!(
            "{:18} all sixteen at once: mean {:.2} %, worst block {:.2} %, a stroke {:.1} us",
            KITS[k].name,
            best.iter().sum::<f64>() / best.len() as f64 * share,
            best.iter().fold(0.0f64, |a, b| a.max(*b)) * share,
            stroke.fold(f64::MAX, f64::min) / PADS as f64 * 1e6
        );
    }
    println!("an instance keeps {} bytes", Engine::new(FS).memory());
}

/// Nothing recorded: a drum is at most a thousand numbers.
#[test]
fn drums_are_numbers_and_few() {
    let mut drums: Vec<&dsp::body::Body> =
        (0..KITS.len()).flat_map(|k| (0..PADS).map(move |p| cast(k, p).body)).collect();
    drums.sort_by_key(|b| std::ptr::from_ref(*b) as usize);
    drums.dedup_by_key(|b| std::ptr::from_ref(*b) as usize);
    let numbers: Vec<usize> = drums.iter().map(|b| b.numbers()).collect();
    let bytes: usize =
        drums.iter().map(|b| size_of_val(*b) + size_of_val(b.modes) + size_of_val(b.times) + size_of_val(b.air)).sum();
    println!(
        "{} drums, {} numbers in {bytes} bytes; {} to {} numbers a drum",
        drums.len(),
        numbers.iter().sum::<usize>(),
        numbers.iter().min().unwrap(),
        numbers.iter().max().unwrap()
    );
    assert!(numbers.iter().all(|&n| n < 1000));
    for b in &drums {
        assert!(b.modes.len() <= 64 && b.times.len() == b.air.len() && b.times.windows(2).all(|w| w[0] < w[1]));
        assert!(b.len > 0.0 && b.len < 6.0 && b.pivot > 20.0 && (0.0..=1.0).contains(&b.metal));
    }
}
