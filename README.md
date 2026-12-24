# Dreamer

*A drum computer with no samples inside. It dreams every hit.*

![Dreamer](docs/panel.png)

Twenty-eight kits, sixteen pads, and not one recording. When a note arrives, Dreamer works out what
that drum would do: a body that rings with its own modes, a skin that tightens and relaxes, a stick
that leaves it, a hand that stops it, and the air, wires, beads or bronze that rustle around. Then it
forgets it again. An instrument that is not sounding does nothing at all.

AU · VST3 · CLAP · standalone, in Rust.

| | |
|---|---|
| Kits | 28, in three hours: Dusk (warm rooms), Midnight (streets and neon), Aurora (pure electricity) |
| Per pad | Tune, Decay, Tone, Air, Level, Pan |
| For the night as a whole | Swing, Drift, Volume, drum map or white keys |
| Latency | none |
| CPU | 0.1 to 0.4 % of one core (Xeon, 2.1 GHz) while it plays, nothing while it does not |
| Memory | 79 KB an instance, 227 KB for all 309 drums together |
| Closeness | as near to the sounds it was measured on as two strokes of one drum are to each other: by figures, not yet by ear ([how](docs/MODEL.md#3-where-the-numbers-come-from)) |

The panel follows [Material 3 Expressive](https://m3.material.io/blog/building-with-m3-expressive):
every drum has a shape and melts into another when it is struck, every kit has a colour and the
whole panel turns to it. It fits any window from 320 × 480 points up, by night and by day.

| | |
|---|---|
| ![By day, on a beat](docs/day.png) | ![The kits](docs/kits.png) |

![Narrow windows](docs/narrow.png)

## Documents

| | |
|---|---|
| [`docs/MANUAL.md`](docs/MANUAL.md) | for the person playing it |
| [`docs/MODEL.md`](docs/MODEL.md) | how a hit is computed, where the numbers come from, what was measured |
| [`tools/calibrate`](tools/calibrate) | how a new drum is fitted |

## Building

Rust 1.92 or later, and `cargo truce` (`cargo install cargo-truce --version 6.3.0`).

```sh
cargo truce install            # build and install every format this system has
cargo truce build              # only build, into target/bundles
cargo run --release --no-default-features --features standalone --bin dreamer-standalone
cargo run --release --no-default-features --bin dreamer-render -- night.wav "Velvet Hour" beat
```

On Linux the build wants the headers of X11, XCB, Vulkan and ALSA (`libx11-dev libxcb1-dev
libx11-xcb-dev libxcb-icccm4-dev libxcb-dri2-0-dev libxcursor-dev libgl-dev libasound2-dev
libjack-jackd2-dev`).

## Checking

```sh
cargo test --release --features rt-paranoid     # everything, with the real-time checker on
cargo clippy --all-targets
DREAMER_SHOTS=shots cargo test --release --lib every_size -- --ignored   # the panel at every size
cargo test --release --lib cost -- --ignored --nocapture                 # what it costs, here
```

| Claim | Test |
|---|---|
| All 448 pads sound, end, and do not clip | `every_drum_of_every_kit_sounds_and_ends` |
| Kits are as loud as each other | `every_kit_is_as_loud_as_the_others` |
| Host blocks and sample rates do not change the sound | `block_size_does_not_change_the_sound`, `the_sample_rate_does_not_change_the_sound` |
| Nothing allocates on the audio thread | `process_is_allocation_free`, and its negative control |
| Silence costs nothing | `a_silent_machine_sleeps_and_wakes_on_a_hit` |
| Everything on the panel can be reached, read, and comes to rest | the tests in `src/ui` |

`src/bodies.rs` is generated; the rest is written by hand:

| | |
|---|---|
| `src/dsp` | the engine: `body.rs` what a drum is, `voice.rs` one hit, `bands.rs` noise and bronze, `mod.rs` voices and mix |
| `src/kits.rs` | names, pads, notes, colours |
| `src/params.rs`, `src/swing.rs`, `src/lib.rs` | the plug-in |
| `src/ui` | the panel |
| `src/demo.rs`, `src/bin/render.rs` | playing without a host |

Parameter ids come from the *field* names in `src/params.rs`: renaming a field breaks saved projects,
renaming its `name = "…"` does not. Kits are stored by their place in `KITS`: new ones go at the end.

## Licence

MIT, © 2026 Jardim Sonoro. The typefaces are cut from Google Sans Flex, SIL Open Font License 1.1
(`vendor/epaint_default_fonts/fonts/OFL.txt`). Built with [truce](https://github.com/truce-audio/truce)
(Truce License 1.0: MIT/Apache-2.0 for plug-ins) and [egui](https://github.com/emilk/egui) (MIT/Apache-2.0).
