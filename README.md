# D-Town

*A drum computer with its lid off, written in Rust. This page is for the engineer who has to keep it running.*

<a class="bmc" href="https://buymeacoffee.com/jardimsonoro" rel="noopener">
    <img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me a Coffee" width="217" height="60" loading="lazy">
</a>

[![release](../../actions/workflows/release.yml/badge.svg)](../../actions/workflows/release.yml)

AU · VST3 · CLAP · standalone. macOS 11 and later (Apple Silicon), Windows and Linux (x86_64, glibc 2.35).

![The panel](docs/panel.png)

Sixteen pads, twenty-eight kits, eighteen presets and not one recording: every hit is worked out while it rings, from a few hundred numbers. No latency, 79 KB of memory per instance, about a fifth of a percent of one core for hats, kick and snare.

| You want to | Read |
|---|---|
| play it | the [latest release](../../releases/latest) and [`docs/MANUAL.md`](docs/MANUAL.md) |
| know where the sound comes from | [`docs/MODEL.md`](docs/MODEL.md) |
| measure and fit new drums | [`tools/calibrate`](tools/calibrate/README.md) |
| change the code | on |

**Contents:** [Ten minutes to a running panel](#ten-minutes-to-a-running-panel) · [The system in one picture](#the-system-in-one-picture) · [A note, from the cable to the loudspeaker](#a-note-from-the-cable-to-the-loudspeaker) · [Which file, for what](#which-file-for-what) · [Contracts](#contracts) · [Threads](#threads) · [The panel](#the-panel) · [Tests](#tests) · [Releasing](#releasing) · [How do I…](#how-do-i) · [Things that have already bitten us](#things-that-have-already-bitten-us) · [What nobody has tested](#what-nobody-has-tested) · [House rules](#house-rules)

## Ten minutes to a running panel

A stable Rust toolchain is enough on macOS and Windows. Linux also wants the packages listed under *Linux libraries* in [`release.yml`](.github/workflows/release.yml).

```sh
# the instrument on its own; the computer's keys play it
cargo run --release --no-default-features --features standalone --bin d-town-standalone -- --qwerty-keys

# the tests, with the allocation checker on (without the feature some of them refuse to run)
cargo test --release --lib --no-default-features --features rt-paranoid

# a kit or a preset into a WAV file, without a host
cargo run --release --bin d-town-render -- night.wav "Night Drive" beat
```

As a plug-in, through the build tool of the framework ([truce](https://crates.io/crates/truce), which wraps one `PluginLogic` as CLAP, VST3 and AU):

```sh
cargo install cargo-truce --version 7.0.2 --locked   # the version of the truce crates in Cargo.lock
cargo truce install --au2 --user                     # or --clap, --vst3: build and put where hosts look
cargo truce build --clap --vst3                      # build only, into target/bundles
```

If other projects on your machine are still on truce 6, give the newer tool a home of its own (`--root ~/.truce7`, and its `bin` first in the `PATH`): neither can finish the other's work.

## The system in one picture

```mermaid
%%{init: {"flowchart": {"nodeSpacing": 30, "rankSpacing": 36, "wrappingWidth": 420, "subGraphTitleMargin": {"top": 4, "bottom": 14}}}}%%
flowchart TB
  midi([notes, transport]) --> process
  auto([automation, saved state]) <--> params
  subgraph audio["Audio thread: no memory, no locks, no files"]
    process["<b>lib.rs</b> process(): which pad?<br/><b>swing.rs</b> and when?"]
    strike["<b>params.rs</b> strike(), mix(): how hard, how loud?<br/><b>kits.rs</b>, <b>bodies.rs</b> which of the 309 drums?"]
    engine["<b>dsp/mod.rs</b> Engine: queue, voices, mix<br/><b>dsp/voice.rs</b> one drum that rings<br/><b>dsp/bands.rs</b> its rustle, and the plate"]
    process --> strike --> engine
  end
  engine --> out([stereo out])
  params[("<b>TownParams</b><br/>atomics: all that<br/>is shared")]
  process <-- "hits, knocks" --> params
  params -- knobs --> strike
  params <-- "knobs, knocks" --> face
  params -- hits --> watch
  subgraph window["Window: paints when something moves"]
    watch["<b>ui/watch.rs</b><br/>a thread that looks"] -- "paint, please" --> face["<b>ui/mod.rs</b> Face: what happens<br/><b>ui/plan.rs</b> where things are<br/><b>ui/board.rs</b>, <b>parts.rs</b> how they look"]
  end
```

Three ideas carry most of the design:

1. **A drum is data.** `Body` ([`src/dsp/body.rs`](src/dsp/body.rs)) is up to 64 damped modes, a bend, a hand that stops them, and 24 noise bands with their envelopes. The engine knows nothing about kicks or hats, and nothing is loaded at run time: the table is part of the program and shared by all instances.
2. **A knob is a distance.** Every pad knob is an offset from what the kit says, and zero means "as the kit has it". That is why kits can change under turned knobs, why *Reset* is trivial, and why a preset is a short list.
3. **The parameters are the only shared state.** Host, audio thread and window meet in `TownParams`, which is atomics. There are no channels, locks or messages to reason about.

## A note, from the cable to the loudspeaker

1. **`process()`** in [`src/lib.rs`](src/lib.rs) compares the kit with the last block's. If it changed, `Engine::hush` lets go of everything within ten milliseconds.
2. **`kits::pad_of`** turns the note into a pad: the General MIDI drum map or the white keys, for one of three layouts (`Map`).
3. **`swing::delay`** says how many samples the note has to wait. Notes are only ever delayed, so there is no latency to report. Those that wait sit in a fixed queue of 64.
4. **`TownParams::strike`** joins the kit's `Cast` (which body, how fast, how long, how bright), the pad's knobs and the velocity into a `Strike`. `drift()` adds chance, and a new grain of noise for the kits that are circuits.
5. **`Engine::hit`** keeps the strike until its sample. `Engine::process` cuts the block at every hit and at every 64 samples, picks a voice (a pad has one skin: a new hit takes over from the old one in 3 ms) and runs those that sound.
6. **`Voice::run`** works in ticks of 16 samples *counted from the strike*, which is why the sound does not depend on the host's block size. Slow things (bend, hand, envelopes) are looked at once a tick and glide in between. Modes and bands are computed eight abreast in plain arrays that the compiler turns into SIMD; there is no `unsafe` anywhere in `src`.
7. **`TownParams::mix`** gives left and right gains per pad: volume, the kit's trim, the pad's level and pan. They glide for about 5 ms.

What has faded below −96 dB is not computed, and when nothing sounds `process` returns after filling zeros.

## Which file, for what

| File | It knows | Touch it to |
|---|---|---|
| [`src/lib.rs`](src/lib.rs) | the plug-in: state of the audio thread, `process`, drift | change what a note or a CC does |
| [`src/params.rs`](src/params.rs) | the 102 parameters, `Stage` (what window and audio tell each other), knobs to `Strike` and gains | add a parameter, change a curve |
| [`src/kits.rs`](src/kits.rs) | districts, kits, layouts, notes | add or rename a kit, change a mapping |
| [`src/presets.rs`](src/presets.rs) | the factory presets, and the files made from them | add a preset |
| [`src/bodies.rs`](src/bodies.rs) | the drums. **Generated**: never edit by hand | run `tools/calibrate` |
| [`src/swing.rs`](src/swing.rs) | the grid and the waiting notes | |
| [`src/dsp/body.rs`](src/dsp/body.rs) | what a drum is made of, eight bytes a mode | |
| [`src/dsp/voice.rs`](src/dsp/voice.rs) | one hit, from the stick to the last trace | change the physics |
| [`src/dsp/bands.rs`](src/dsp/bands.rs) | 24 bands of noise, and the plate all cymbals share | |
| [`src/dsp/mod.rs`](src/dsp/mod.rs) | queue, voice stealing, choke, mix | |
| [`src/ui/`](src/ui) | the panel, see [below](#the-panel) | |
| [`src/demo.rs`](src/demo.rs), [`src/bin/render.rs`](src/bin/render.rs) | playing without a host, for tests, calibration and WAV files | |
| [`presets/`](presets) | 46 files for the hosts' own browsers. **Generated** from `presets.rs` | |

## Contracts

Users have projects that must open next year. These are promises:

| Do not change | Because |
|---|---|
| the **field names** in `TownParams` | a parameter's id is a hash of its field name. Labels (`name = "…"`) are free, fields are not; the order of the fields does not matter |
| the **order** of `KITS`, `KitName` and `CASTS` | the *Kit* parameter stores a place in the list. New kits go at the end, whatever their district: directory and arrows sort by district themselves |
| `bundle_id`, `[vendor] id` and `fourcc` in `truce.toml` | they are the plug-in's identity, and every saved state carries a hash of them |
| **zero is neutral** for every pad knob | presets, *Reset* and automation rely on it |
| a preset's **name and district** | its uuid is made from them; a new name is a new preset to the hosts |

And one the tests enforce: nothing that `process` calls may allocate, lock, wait or touch a file.

## Threads

| Thread | Owner | Runs | May |
|---|---|---|---|
| audio | the host | `process` | read parameters, count hits. Nothing that can block |
| window | the host, through truce-egui | `Face::ui` | read and automate parameters, set `knock`, draw |
| `d-town-watch` | `Face` | `ui/watch.rs` | read `hits`, ask for a frame. Joined when the panel closes |

`Stage`, inside `TownParams` but not saved, is the whole conversation between audio and window:

| Field | Written by | Meaning |
|---|---|---|
| `hits[pad]` | audio | upper bits: how many hits so far; lower seven: how hard the last one was |
| `knock`, `force` | window | pads pressed with the mouse, one bit each, and how hard. Audio swaps the bits for zero |
| `browsing` | window | the directory is open |

Everything is `Relaxed`: each value stands alone, and a frame or a block of delay hurts nobody.

## The panel

The panel is drawn with egui. The board is a map: every district has its lacquer, every kit its own streets, laid by a small seeded generator.

| Module | |
|---|---|
| `plan.rs` | where everything goes, from the room there is. Two arrangements (keys beside the pots, keys above them) are tried in a few proportions, and the one that draws larger wins. Nothing asks what device it is on |
| `board.rs` | everything that stands still, turned into triangles once and kept until kit, size, light or page changes |
| `parts.rs` | what things look like: keycap, open pot, slide switch, tape, chip, resistor, cable. Pure functions that put shapes on a list |
| `colour.rs` | six boards in Oklch, under the lamp and in the dark |
| `spring.rs` | motion, solved exactly, so that it does not depend on the frame rate |
| `typeface.rs` | the two typefaces, 15 KB each, cut by `tools/fonts.py` |
| `watch.rs` | what wakes a sleeping panel, and what lets it sleep |
| `mod.rs` | what happens: `Face` and its frame |

```mermaid
%%{init: {"flowchart": {"nodeSpacing": 30, "rankSpacing": 34, "wrappingWidth": 420}}}%%
flowchart TB
  struck([a drum is struck]) --> hits[("Stage.hits")] -- "looks every 16 ms" --> look["<b>watch.rs</b>"]
  hand([mouse, resize]) --> frame
  look -- request_repaint --> frame["<b>Face::ui</b><br/>listen(): what changed outside?<br/>the springs take a step"]
  frame --> draw["the kept board, then cable, label,<br/>keys, pots and rail on top"]
  draw --> still{"does anything<br/>still move?"}
  still -- "yes: the next frame" --> frame
  still -- no --> sleep([nothing is painted])
```

A frame costs the processor 0.17 ms and 33 000 triangles, playing or not (`frame_time`); a panel at rest paints two frames every two seconds, as a sign of life. Pots and keys are hit by their whole cell, legend included. The panel wants no key of the computer's, so all of them go to the host: the space bar still starts the song.

## Tests

All of them take half a minute:

```sh
cargo test --release --lib --no-default-features --features rt-paranoid
```

| They make sure that | In |
|---|---|
| all 448 pads sound, end, and stay under full scale; kits are equally loud, presets nearly | `tests.rs` |
| block size and sample rate (44.1 to 192 kHz) do not change the sound; extremes stay finite | `tests.rs` |
| `process` never allocates, and the checker that says so is itself awake | `tests.rs` |
| state survives a round trip and garbage; panic silences; a new kit leaves no ghosts | `tests.rs` |
| every note has its pad, every pad its note; walking through town visits everybody | `kits.rs` |
| preset files are up to date with the table | `presets.rs` |
| at 24 window sizes everything has its place, every key, pot and switch does what is written on it, and the panel comes to rest | `ui/` |
| every ink can be read on its ground: 28 boards, lamp on and off | `ui/colour.rs` |

The window tests drive the real `Face` with a synthetic mouse and clock (`Bench` in `ui/mod.rs`).

Five more only measure or draw. They are left out unless asked for by name, after `-- --ignored --nocapture`:

| Name | Prints or makes |
|---|---|
| `cost` | processor time of a beat, of sixteen drums at once and of a single stroke; memory |
| `frame_time` | milliseconds and triangles of a frame |
| `trims` | the loudness of every kit, and the trim to write into it |
| `how_loud_the_presets_are` | how far every preset is from its kit |
| `pictures` | the panel, 37 times, into the folder `DTOWN_SHOTS`. `tools/pictures.py` makes `docs/*.png` from them. Needs a GPU driver; a software one will do |

## Releasing

```mermaid
%%{init: {"flowchart": {"nodeSpacing": 30, "rankSpacing": 34, "wrappingWidth": 420}}}%%
flowchart TB
  push([push or pull request]) --> v["<b>version</b><br/>does the tag repeat it? is the code formatted?"]
  v --> mac["<b>macOS</b> arm64<br/>AU, VST3, CLAP"] & win["<b>Windows</b> x86_64<br/>VST3, CLAP"] & lin["<b>Linux</b> x86_64<br/>VST3, CLAP"]
  mac & win & lin --> packs[("three packages,<br/>kept with the run")]
  packs -- "a tag or a ticked box, and all green" --> gh([GitHub release])
```

Each machine runs the tests, builds the plug-ins and the standalone, puts them through `clap-validator`, `pluginval` at strictness 10 with the window open and, on the Mac, `auval -strict`, packs what a user gets, and (not on Windows) installs and removes it once from the package. A release cannot come out of a red run.

To make one:

1. Bring `docs/MANUAL.md` and `docs/RELEASE.md` up to date: the package and the release page are made from the tagged commit.
2. Raise `version` in `Cargo.toml`, run `cargo check` so that `Cargo.lock` follows, commit, push, wait for green.
3. Press *Run workflow* on [its page](../../actions/workflows/release.yml), on `main` and with the box ticked: the run makes the tag itself. Or do it by hand, `git tag v0.2.0 && git push origin v0.2.0`. A version that is out already is refused, and so is a tag that does not repeat the one in `Cargo.toml`.
4. Look at the release: published, latest, three files. Never move a tag; a mistake gets the next patch number.

The x86 builds are made for any processor (`--target-cpu baseline`); `cargo truce build` by itself aims at AVX2 and needs a third less of the processor. The Mac bundles are signed ad hoc, not notarised, which is why there is an `install.sh`. No secret is needed anywhere.

## How do I…

**…add a preset?** Add an entry to `PRESETS` in `src/presets.rs`: the kit's name, and what is turned on it by the names on the keys. Then `cargo run --release --bin d-town-render -- --presets presets` writes the files for the hosts. The tests tell if a pad does not exist, a value is out of reach, or it is louder than its neighbours.

**…add a kit?** At the end of `KITS`, of `KitName` in `params.rs`, and of `CASTS` in `bodies.rs`, all three. With the reference recordings, add its sixteen pads to `pads.tsv` and let `tools/calibrate` write the table; without them, point a `CASTS` row at drums that exist, and say so in the commit, because the next run of the tool will not know. `trims` prints the loudness trim to write into the kit.

**…add a parameter?** A field in `TownParams` with a new name. If it is a pad knob it also goes into `IDS`, `knobs()`, `RACK` (the pots) and `file()` in `presets.rs`; if it belongs to the instrument, into `ALL` or `SWITCHES` in `ui/mod.rs`. `every_pot_turns_what_is_written_under_it` finds what you forgot.

**…change a colour, or open a district?** `BOARDS` in `ui/colour.rs`; a district also needs its line in `DISTRICTS`. Run `everything_printed_can_be_read` before you fall in love with it.

**…move something on the panel?** `plan.rs`, and only there: the drawing and the tests both ask it. Then take the pictures and look at all of them.

**…update the framework?** All `truce*` crates, the `egui` that `truce-egui` asks for, `TRUCE_VERSION` in the workflow, and the version of `cargo-truce` named above. Then open the standalone and watch the processor: a panel at rest must be at rest (the first two items below).

## Things that have already bitten us

- **`request_repaint_after` paints all the time.** truce-egui takes any pending wish for a frame as one for now: a panel that only wanted to look again in 16 ms painted 55 times a second at rest. Hence `watch.rs`, which looks from outside.
- **With truce-egui 7 no panel comes to rest by itself.** It tells egui at every frame which modifier keys are down, and egui wants another frame after any event. `NoNews` in `watch.rs` stops what is not news; `the_panel_comes_to_rest_and_wakes_on_a_hit` tells when it is no longer needed, or no longer enough.
- **Looks are not time.** That thread once counted its looks to know how long nobody had painted; on a busy Mac they take twice as long. It goes by the clock now. A test that has the thread in it has two clocks, its own and the real one: let it wait for the real one, or it fails on Windows once a week.
- **Presets leave alone what they do not mention.** A host that loads one keeps every parameter that is not in the file as it was. So the files list all of them, except volume and the choice of notes, which belong to the player.
- **`assert_no_audio_alloc` passes without checking anything** unless the `rt-paranoid` feature is on. The tests refuse to run without it, and one of them allocates on purpose to see the checker catch it.
- **egui's `Vec2::rot90` turns the other way** from what its documentation says. `parts::bundle` brings its own.
- **truce 6 is not good enough.** Its egui window keeps every key for itself, so the space bar no longer starts the song once somebody has clicked on the panel, and it does not tell a CLAP host that a preset has changed the values. If you are tempted to go back for the sake of other projects: these are the two reasons not to.
- **Subnormal numbers.** Everything that rings ends in them, and an x86 processor takes a hundred times longer over each. The framework has the processor flush them while `process` runs, in every format; whoever calls the engine directly has to see to it.
- **The CLAP validator does not know Windows paths.** It takes `D:\…` for a relative one, so its three checks of preset discovery always fail there. The workflow leaves them out on Windows and runs them on the other two.

## What nobody has tested

Written down so that nobody assumes otherwise:

- No human has played it in Logic, Live, Bitwig, Reaper or any other host yet; validators have. Start there when a report comes in.
- How close the drums are to what they were fitted to is measured ([`docs/MODEL.md`](docs/MODEL.md)), not judged by ear.
- Intel Macs, ARM Linux and ARM Windows are not built. The engine gives the same samples, bit for bit, on an emulated ARM64.
- There is no AUv3 and no iOS app, though the panel is laid out down to 320 points, and no accessibility tree for screen readers.

## House rules

- Kits and presets are named after places and moments: no hardware, no brands, no people. The documents do not say what the drums were measured from.
- Reference recordings, renders and fitted models stay out of git. `.gitignore` knows them; so should you.
- `cargo fmt` before a commit; a run stops without it. Lines may be 120 wide (`rustfmt.toml`), and tables that are easier to read as tables say `#[rustfmt::skip]`.
- Comments say why. What the code does is in the code.
- Nothing "sounds better" here. Measure it and give the number, or say that it needs ears.

## Licence

[MIT](LICENSE) © 2026 Jardim Sonoro. The typefaces are cut from National Park, under the [SIL Open Font License](src/ui/fonts/OFL.txt).

D-Town is not affiliated with, endorsed by or connected to any maker of drum machines, nor to any person, venue, label or broadcaster that ever had an address on one of these streets. Some of them made the music that made us want to build this. Thank you.
