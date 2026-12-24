# D-Town: the model

*For whoever changes the code, or wants to know why there is nothing to play back.
Every figure here was measured; what was not is listed at the end.*

## 1. One hit

```
hit(t) = end(t) · [ ring(t) · lift(t) · Σ modes(t)  +  Σ bands  g_b(t) · rustle_b(t) ]
```

A drum is a body that rings and air, wires or beads that rustle with it. The whole
description of one (`Body` in `src/dsp/body.rs`) is a few hundred numbers: pitches,
times, levels, phases. `src/bodies.rs` holds them all; it is generated.

**The body** is a set of at most 64 damped modes, `A·e^(−t/T)·cos(2πf·u(t) + φ)`. Three
things act on all of them together:

- *tension*: a struck skin is tighter than one at rest. Every mode starts `1 + G` times
  sharper and relaxes with one time constant, `u(t) = t + G·τ·(1 − e^(−t/τ))`. This is
  the fall of a tom and the thump of a kick.
- *the stick*: `lift(t) = 1 − e^(−t/τ)`, a contact of 0 to 4 ms.
- *a hand*: from some moment on `ring(t)` falls faster than the modes would by themselves,
  in 3 to 440 ms. A palm on a conga, a pedal under a hat, an envelope that closes.

Modes that live less than two milliseconds are clicks. They matter: they are the stick.

**The rustle** is twenty-four bands, spaced and shaped as the ear's own filters are (1.6 ERB
apart, 90 Hz to 18 kHz), each on independent noise through two equal band-passes. For bronze
a share of each band is taken from *the plate* instead: 384 steady partials, sixteen to a
band, that every cymbal in the instrument listens to. Noise alone hisses; what makes a cymbal
a cymbal is that its fine spectrum stays put for a second. Each band follows its own envelope,
straight lines in dB between at most sixteen moments shared by all bands.

**The end**: some of these sounds are cut short on purpose, in one millisecond.

## 2. What the knobs and the velocity do to it

| | |
|---|---|
| Tune | multiplies time: modes, bands, bend and envelopes together |
| Decay | stretches `T` and the envelopes after the first 10 ms; modes under 2 ms, the stick, are left alone, so the attack does not turn into a thump |
| Tone | a tilt in dB per octave around the drum's own centre of energy. A mode shorter than its period is treated as high as it is short, for the same reason |
| Air | fades body against rustle |
| Velocity | gain `v^1.7`, and a tilt of up to −1.5 dB per octave for the softest |
| Drift | up to a third of a semitone, 3 dB, a tenth of the length, 0.8 dB per octave, and another grain |

The grain (the noise's seed) is part of the drum: in twenty-two kits every hit repeats it, as a chip
would; in the six that are circuits (`Kit::alive`) every hit has a new one.

## 3. Where the numbers come from

They were fitted, sound by sound, to a private set of 437 reference renders that is not in this
repository (`tools/calibrate`). No sample of them is in the instrument: a drum keeps 311 to 667
numbers of 5 000 to 144 000 samples, and none of the numbers is a sample. The 309 drums together
are 149 603 numbers in 227 KB.

The fit makes one figure small, built on a gammatone filterbank (`ear.py`): `fine`, the mean
difference of the band levels every 4 ms; `shape`, the same after smoothing over 25 ms and three
bands; `lines`, how long the fine spectrum stays put; `grain`, reported but not fitted, is the
correlation of the envelopes' fast part.

How to read them, from resyntheses made on purpose and judged by ear in earlier experiments:

| | fine | shape | grain | verdict by ear |
|---|---:|---:|---:|---|
| resynthesis, 96 bins | 0.82 | 0.28 | 0.89 | the same sound |
| resynthesis, 32 bins | 1.64 | 0.54 | 0.72 | cymbals lose their grain |
| hand-made physical models | 8.41 | 6.64 | 0.37 | another instrument |

**Two strokes of one drum are not at zero either.** Wires, beads and bronze never fall the same way
twice, and a model has no reason to keep how they fell in one stroke. So the last three columns are
the yardstick: the same drum of D-Town against itself, with another grain of noise and another
plate. All 448 pads, played by the instrument itself at full force:

| | pads | fine | shape | grain | itself: fine | shape | grain |
|---|---:|---:|---:|---:|---:|---:|---:|
| Detroit | 96 | 1.77 | 0.61 | 0.68 | 1.73 | 0.62 | 0.67 |
| Warehouse | 64 | 2.18 | 0.73 | 0.64 | 2.14 | 0.78 | 0.63 |
| Minneapolis | 64 | 2.23 | 0.74 | 0.60 | 2.23 | 0.81 | 0.59 |
| Memphis | 64 | 1.35 | 0.48 | 0.75 | 1.38 | 0.49 | 0.73 |
| Kingston | 80 | 2.09 | 0.73 | 0.65 | 2.00 | 0.74 | 0.65 |
| New York | 80 | 2.19 | 0.72 | 0.60 | 2.19 | 0.77 | 0.58 |
| Kicks | 28 | 1.10 | 0.37 | 0.93 | 1.03 | 0.41 | 0.93 |
| Snares | 32 | 2.21 | 0.66 | 0.63 | 2.28 | 0.78 | 0.61 |
| Rims, claves | 37 | 1.59 | 0.55 | 0.86 | 1.58 | 0.63 | 0.87 |
| Claps | 28 | 3.19 | 1.02 | 0.47 | 3.25 | 1.18 | 0.46 |
| Hats | 56 | 2.30 | 0.70 | 0.50 | 2.40 | 0.87 | 0.47 |
| Crashes, rides | 50 | 2.82 | 0.98 | 0.21 | 2.66 | 0.87 | 0.21 |
| Toms | 108 | 1.84 | 0.65 | 0.67 | 1.80 | 0.63 | 0.66 |
| Congas | 48 | 0.77 | 0.32 | 0.93 | 0.69 | 0.25 | 0.93 |
| Bells | 22 | 1.11 | 0.48 | 0.91 | 0.97 | 0.35 | 0.89 |
| Tambourines | 15 | 2.52 | 0.75 | 0.67 | 2.28 | 0.87 | 0.68 |
| Shakers | 24 | 2.60 | 0.90 | 0.67 | 2.82 | 1.18 | 0.65 |
| **All** | 448 | **1.97** | **0.67** | **0.65** | **1.94** | **0.70** | **0.64** |

By this measure a drum is as far from its reference as from its own next stroke. Crashes, rides and
bells have the most left to gain. The farthest pad is at 3.76 / 1.18.

Size of the model, sixteen sounds, first version of the fit (J = fine + 2·shape + 3·lines):

| modes | 0 | 8 | 16 | 24 | 32 | 48 | 64 | 96 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| J | 15.15 | 5.81 | 5.37 | 5.09 | 4.93 | 4.70 | 4.56 | 4.49 |

| moments of the envelopes | 4 | 6 | 8 | 12 | 16 | 24 |
|---|---:|---:|---:|---:|---:|---:|
| J | 5.94 | 5.34 | 5.22 | 5.09 | 4.96 | 4.93 |

| bands | 12 | 16 | 20 | 24 | 32 |
|---|---:|---:|---:|---:|---:|
| J | 5.63 | 5.23 | 5.12 | 5.09 | 4.93 |

Hence at most 48 modes for a drum, 64 for a cymbal, 12 or 16 moments, 24 bands. Kits that are
relatives share drums: a pad may play its cousin's, faster, longer or brighter (`CASTS`). It gets a
drum of its own when that would leave it more than 0.7 farther in J.

## 4. How it is computed

- Modes turn as complex numbers, eight abreast (`voice.rs`). Tension, hand and envelopes are looked
  at every 16 samples *counted from the strike* and glide in between, so a hit is the same wherever it
  falls in the host's block (`block_size_does_not_change_the_sound`: < 1e-6 between blocks of 1 and 512).
- Between two moments a band's envelope is an exponential: one multiplication per look.
- The plate's sixteen partials per band are close together, so one wheel per band turns at audio rate
  and the partials are followed around it every 4 or 16 samples: a quarter of the time of 384 oscillators,
  no measurable difference in the four figures.
- What has faded below −96 dB is not computed: groups of eight modes, groups of eight bands, voices,
  the plate. A silent instrument costs nothing.
- Twenty voices: one per pad, four for drums being let go. A new stroke takes over its pad in 3 ms, the
  closed hat closes the open one in 8, and another kit empties the room within ten.
- No latency, no allocation after `reset`, no locks, no files, no `unsafe`. Subnormal numbers
  are flushed by the framework while `process` runs.
- At 44.1 to 192 kHz all 448 pads stay within 1.2 dB of themselves at 48 kHz, below 16 kHz
  (`the_sample_rate_does_not_change_the_sound`).

What it costs at 48 kHz on one core of a Xeon at 2.3 GHz (`cost`), as a share of that core: the range
over three kits and three runs. The releases are compiled for any x86-64; `cargo truce build` by itself
compiles for x86-64-v3. CI prints the same table for Apple Silicon and Windows with every run.

| | any x86-64 | x86-64-v3 |
|---|---:|---:|
| Closed and open hats on every 1/16 at 120 BPM, kick and snare on the beat | 0.17 to 0.21 % | 0.11 to 0.14 % |
| Another pad on every 1/16, a kick on every beat | 0.36 to 0.41 % | 0.24 to 0.27 % |
| Sixteen drums struck at once, mean of the next 1.2 s | 0.85 to 0.92 % | 0.56 to 0.61 % |
| The same, worst 64 samples | 4.0 to 4.7 % | 3.0 to 3.6 % |

A third of the worst block is the strokes themselves, 1.3 µs each: exponentials and sines, for which
every system brings its own library. The one on Windows takes five times as long (the first runs of
the CI: 5 to 6 µs a stroke, worst block 9 to 10 %; Apple Silicon 1 µs and 4 to 5 %). What a stroke
needs of the bands is written out in `bands.rs` for the same reason.

An instance keeps 79 KB; the drums are in the program, once for all instances.

## 5. Not measured, not modelled

- Nobody has compared the drums with their references by ear yet. The figures say how far they are, not
  how good they sound.
- One velocity was measured per drum. What a softer stroke does is a rule (section 2), not a measurement.
- The presets were balanced for loudness by measurement and written from their descriptions; nobody has
  judged them by ear either.
- The noise of a real circuit between hits, and anything the drums do to each other in a shared circuit,
  is left out on purpose.
