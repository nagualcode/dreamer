# Dreamer: the manual

*For the person playing it. How it works inside is in [`MODEL.md`](MODEL.md).*

![The panel](panel.png)

## Installing

| System | What to do |
|---|---|
| macOS | Run `install.sh` next to the bundles, or copy `Dreamer.component`, `Dreamer.vst3` and `Dreamer.clap` into `~/Library/Audio/Plug-Ins/`. If macOS objects: `xattr -cr Dreamer.component`. |
| Windows | Copy `Dreamer.vst3` to `C:\Program Files\Common Files\VST3`, `Dreamer.clap` to `C:\Program Files\Common Files\CLAP`. |
| Linux | Copy `Dreamer.vst3` to `~/.vst3`, `Dreamer.clap` to `~/.clap`. |

It is an instrument: put it on a MIDI track. It answers on every MIDI channel.

## Five minutes

1. **Click a pad.** The middle is the hardest stroke, the rim the softest. The
   pad you clicked is now the chosen one, and the six sliders are its own.
2. **Press the arrows** beside the name of the kit, or the name itself for the
   whole list. Colours change with the kit, so you always know where you are.
3. **Turn something.** Every slider starts in its neutral place: the drum as it
   was dreamt. *Reset* appears once you have moved one, and takes you back.
4. **Play it**: note 36 is the kick, 38 the snare, 42 and 46 the hats, as in any
   drum map. Each pad shows its note.

## Kits

Twenty-eight, in three hours of the night.

| Dusk | *warm rooms* |
|---|---|
| Velvet Hour | Where it begins: a round kick, a paper snare, the lights just down |
| Low Tide | The same room an hour later: the snare lower, the hats far away |
| First Light | The oldest dream here, dry, every drum within reach |
| Paper Birds | Snare tuned down, claps up, nothing holding the floor |
| Tin Cathedral | Short kick, hard snare, metal under a high roof |
| Glass Harbour | Bright edges, long cymbals, cold water |
| Pocket Moon | Small enough to carry, and it knows it |
| Neon Koi | Quick fish in a lit pond: tight, clean, slippery |
| Satin Static | A polished kick, a snapped snare, shoulders moving |
| Half Asleep | Soft kick, snare down, hats late to everything |
| Attic Comet | Found in a box upstairs: odd toms, creatures, a long tail |
| Marble Cloud | Expensive air: wide, grainy, a little unreal |

| Midnight | *streets and neon* |
|---|---|
| Concrete Moon | A big kick, a bigger snare, toms that fall downstairs |
| Warm Rain | Snare tuned up, rim on the offbeat, no hurry |
| Neon Sheep | Count them: electric kick, zapping toms, an endless hat |
| Fever Dream | The same sheep, running: toms left, toms right |
| Deep Water | Congas, timbales and claves, heard through the hull |
| Slow Ferry | Heavy kick, light hats, everything leans |
| Falling | You know the one: the toms drop and never land |
| Still Falling | Slower, lower, from side to side |
| Fog House | Everything a little out of focus, four on the floor |
| Last Train | Short, dry, gone |

| Aurora | *pure electricity* |
|---|---|
| Zero Gravity | The floor goes; the kick stays |
| Submarine | The longest kick of all: tune it to the hull |
| Pillow Talk | Soft, short, very close |
| Glow Moth | Rounder, slower to fade, bells at the window |
| Silver Wasp | Thin, sharp, gone before you look |
| Paper Lantern | The smallest light that still makes a room |

At Dusk and Midnight a drum repeats itself exactly, as a chip would. At Aurora
no two hits are quite alike, as in a circuit.

Picking a kit on the panel puts every slider of every pad back to neutral. What
belongs to the whole instrument (swing, drift, volume, keys) stays. Automating
*Kit* from the host changes the kit alone and leaves the sliders as they are:
they are distances from the kit's own settings, so they keep their meaning.

## The six sliders

| Slider | Neutral | What it does |
|---|---|---|
| Tune | 0 st | An octave down to an octave up. Pitch and length change together, as on a tape: a drum tuned down is also longer. |
| Decay | 100 % | A quarter to four times as long, at the same pitch. The first hundredth of a second, the stick, stays as it is. |
| Tone | Natural | Tilts the drum around its own middle, up to 3 dB per octave, dark or bright. |
| Air | Natural | Left, only the body that rings. Right, only the air, wires and beads that rustle. |
| Level | 0 dB | Off to +12 dB. |
| Pan | Centre | From where the kit puts the drum. |

Drag anywhere on a slider; it holds on a little at neutral. **Shift** moves it
ten times finer, the **wheel** in small steps, a **double click** puts it back.

A softer note is quieter and a little duller. The closed hat silences the open
one; every other drum rings freely, and a pad struck again starts anew.

## The whole instrument

- **Swing** delays every second step of the host's grid, sixteenths or eighths:
  50 % is straight, 67 % a triplet. It needs a running transport, leaves notes
  off the grid alone, and adds no latency.
- **Drift** lets hits differ: a little pitch, level, length and brightness, and
  another grain of noise each time. At zero nothing is left to chance (Aurora
  aside).
- **Volume** is the last thing before the host. All kits are balanced to the same
  loudness on the same beat.
- **Drum map / White keys** chooses the notes: the General MIDI drum map, or the
  sixteen pads in order on the white keys from C1 (36).
- The **moon** turns the lights on.

In a narrow window the instrument's controls move to a second page, *Groove*,
beside the pad's.

## Notes

| Pad | Dusk | Midnight | Aurora | Drum map | White keys |
|---:|---|---|---|---|---:|
| 1 | Kick | Kick | Kick | 36, 35 | 36 |
| 2 | Snare | Snare | Snare | 38, 40 | 38 |
| 3 | Rim | Rim | Rim | 37 (Dusk, Midnight: also 75-77) | 40 |
| 4 | Clap | Clap | Clap | 39 | 41 |
| 5 | Closed Hat | Closed Hat | Closed Hat | 42, 44 | 43 |
| 6 | Open Hat | Open Hat | Open Hat | 46 | 45 |
| 7 | Crash | Crash | Cymbal | 49, 52, 55, 57 (Aurora: also 51, 53, 59) | 47 |
| 8 | Ride | Ride | Claves | 51, 53, 59 (Aurora: 75-77) | 48 |
| 9 | High Tom | Tom 1 | High Tom | 48, 50 (Midnight: 50) | 50 |
| 10 | Mid Tom | Tom 2 | Mid Tom | 45, 47 (Midnight: 48) | 52 |
| 11 | Low Tom | Tom 3 | Low Tom | 41, 43 (Midnight: 47) | 53 |
| 12 | High Conga | Tom 4 | High Conga | 62 (Dusk: also 63; Midnight: 45) | 55 |
| 13 | Low Conga | Tom 5 | Mid Conga | 64 (Midnight: 43; Aurora: 63) | 57 |
| 14 | Cowbell | Tom 6 | Low Conga | 56 (Midnight: 41; Aurora: 64) | 59 |
| 15 | Tambourine | Tambourine | Cowbell | 54 (Aurora: also 56) | 60 |
| 16 | Shaker | Shaker | Maracas | 70, 69, 82 | 62 |

A few kits have other drums on some pads (slaps, timbales, claves, a second
snare): the pad's own label tells. CC 120 and 123 silence everything.

## For automation

`Kit`, `Volume`, `Swing`, `Swing Eighths`, `Drift`, `White Keys`, and for each pad
`Level`, `Pan`, `Tune`, `Decay`, `Tone`, `Air`. The pads carry the names of the
Dusk kits (`Kick Tune`, `High Conga Air`…): what is on a pad may change with the
kit, its parameters do not.

## Without a host

`dreamer-standalone` opens the panel and plays any MIDI keyboard
(`--qwerty-keys` lets the computer's keys play). `dreamer-render` writes a WAV
file: `dreamer-render night.wav "Velvet Hour" beat`.
