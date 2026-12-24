//! Renders D-Town to a WAV file, without a host.
//!
//! d-town-render OUT.wav KIT WHAT [RATE]
//!
//! KIT is a number (0..27), or the name of a kit or a preset in quotes. WHAT is
//! `pads` (the sixteen, one by one), `beat` (two bars), or a pad number (1..16)
//! with an optional velocity, as `2:90`.
//!
//! `d-town-render --presets DIR` writes the presets as files for the hosts.
//!
//! `d-town-render -` is for `tools/calibrate`: for every line `kit pad rate
//! decay tone blend` it reads, it answers with that drum alone, as a count
//! and raw 32-bit samples at 48 kHz.

use d_town::demo;
use d_town::dsp::voice::Strike;
use d_town::dsp::{Engine, PADS};
use d_town::kits::{KITS, cast};
use d_town::presets::{self, PRESETS};
use std::io::Write;
use std::path::Path;

fn wav(path: &str, l: &[f32], r: &[f32], rate: u32) -> std::io::Result<()> {
    let mut f = std::io::BufWriter::new(std::fs::File::create(path)?);
    let bytes = (l.len() * 8) as u32;
    f.write_all(b"RIFF")?;
    f.write_all(&(bytes + 36).to_le_bytes())?;
    f.write_all(b"WAVEfmt ")?;
    f.write_all(&16u32.to_le_bytes())?;
    // 32-bit float, two channels.
    f.write_all(&3u16.to_le_bytes())?;
    f.write_all(&2u16.to_le_bytes())?;
    f.write_all(&rate.to_le_bytes())?;
    f.write_all(&(rate * 8).to_le_bytes())?;
    f.write_all(&8u16.to_le_bytes())?;
    f.write_all(&32u16.to_le_bytes())?;
    f.write_all(b"data")?;
    f.write_all(&bytes.to_le_bytes())?;
    for (a, b) in l.iter().zip(r) {
        f.write_all(&a.to_le_bytes())?;
        f.write_all(&b.to_le_bytes())?;
    }
    f.flush()
}

fn answer() -> std::io::Result<()> {
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lines() {
        let line = line?;
        let v: Vec<f32> = line.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        let [kit, pad, rate, decay, tone, blend] = v[..] else { return Err(std::io::Error::other(line)) };
        let body = cast(kit as usize, pad as usize).body;
        let mut e = Engine::new(48_000.0);
        e.hit(0, 0, Strike { body, rate, decay, tone, blend, gain: 1.0, grain: body.seed });
        let mut y: Vec<u8> = Vec::new();
        while !e.asleep() {
            let (mut l, mut r) = ([0.0f32; 256], [0.0f32; 256]);
            e.process(&[(1.0, 1.0); PADS], |_| None, &mut l, &mut r);
            y.extend(l.iter().flat_map(|x| x.to_le_bytes()));
        }
        out.write_all(&(y.len() as u32 / 4).to_le_bytes())?;
        out.write_all(&y)?;
        out.flush()?;
    }
    Ok(())
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a == ["-"] {
        return answer().expect("lines of six numbers");
    }
    if let [flag, dir] = &a[..]
        && flag == "--presets"
    {
        for (folder, name, text) in presets::files() {
            let folder = Path::new(dir).join(folder);
            std::fs::create_dir_all(&folder)
                .and_then(|()| std::fs::write(folder.join(name), text))
                .expect("a folder to write to");
        }
        return;
    }
    let [out, kit, what, rest @ ..] = &a[..] else {
        eprintln!(
            "usage: d-town-render OUT.wav KIT|PRESET pads|beat|PAD[:VELOCITY] [RATE]\n       d-town-render --presets DIR"
        );
        for (k, kit) in KITS.iter().enumerate() {
            eprintln!("  {k:2}  {:21} {}", kit.name, kit.note);
        }
        for p in &PRESETS {
            eprintln!("      {:21} {}", p.name, p.note);
        }
        std::process::exit(2);
    };
    let preset = PRESETS.iter().find(|p| p.name.eq_ignore_ascii_case(kit));
    let kit = preset
        .map(presets::Preset::kit)
        .or_else(|| kit.parse().ok())
        .or_else(|| KITS.iter().position(|k| k.name.eq_ignore_ascii_case(kit)))
        .filter(|&k| k < KITS.len())
        .expect("a kit or a preset");
    let fs: f64 = rest.first().map_or(48_000.0, |r| r.parse().expect("a sample rate"));

    let hits = match what.as_str() {
        "pads" => demo::pads(),
        "beat" => demo::beat(),
        p => {
            let (p, v) = p.split_once(':').unwrap_or((p, "127"));
            let p: usize = p.parse().ok().filter(|p| (1..=16).contains(p)).expect("a pad from 1 to 16");
            vec![(0.0, p - 1, v.parse().expect("a velocity"))]
        }
    };
    let params = presets::loaded(kit, preset);
    let last = hits.last().map_or(0.0, |h| h.0);
    let [l, r] = demo::play(&params, &hits, last + 3.0, fs, 256);
    wav(out, &l, &r, fs as u32).expect("a file to write to");
}
