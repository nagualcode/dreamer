# D-Town: the manual

*For the person playing it. If you have to look after the code, you want the README; if you want to know where the sound comes from, [`MODEL.md`](MODEL.md).*

![The panel](panel.png)

Somebody has taken the lid off a drum machine and left it switched on. You may touch everything.

## Installing

| System | What to do |
|---|---|
| macOS 11 or later, Apple Silicon | Unzip, open a terminal in the folder, `./install.sh`. By hand: `D-Town.component`, `D-Town.vst3` and `D-Town.clap` go into `Components`, `VST3` and `CLAP` in `~/Library/Audio/Plug-Ins/`. If macOS objects to a stranger without papers: `xattr -cr ~/Library/Audio/Plug-Ins/Components/D-Town.component` |
| Windows 10 or 11 | `D-Town.vst3` goes to `C:\Program Files\Common Files\VST3`; `D-Town.clap` and the folder `D-Town.presets` go to `C:\Program Files\Common Files\CLAP`. The contents of `VST3 Presets` go to `Documents\VST3 Presets\Jardim Sonoro\D-Town` |
| Linux on x86_64, glibc 2.35 or later (Ubuntu 22.04, Debian 12 and what came after) | Unpack, `./install.sh`. By hand: `D-Town.vst3` goes to `~/.vst3`, `D-Town.clap` and `D-Town.presets` to `~/.clap` |

It is an instrument: put it on a MIDI track. It answers on every MIDI channel.

## Five minutes

1. **Press a key.** The middle is the hardest stroke, the rim the softest. The key you pressed stays half down: it is the chosen one, its wire is lit, and the six pots at the other end of the cable are its own.
2. **Turn a pot.** Up is more. Every one starts in its neutral place, the drum as the kit has it; the track shows how far you have gone from there. *Reset* appears once you have gone anywhere, and takes the pad home.
3. **Press the arrows**, or the label with the name for the whole town at once. Every kit is an address; the board changes with it, so you always know where you are.
4. **Play it**: note 36 is the kick, 38 the snare, 42 and 46 the hats, as in any drum map. Each key says which note plays it. The keys go down by themselves when your track plays, and every hit runs up its wire.
5. **Turn off the lamp**, top right. It is a drum machine. It is supposed to be dark.

## The town

Six districts, twenty-eight addresses. The names are of places, and the places were there.

| Detroit | *machines after midnight* |
|---|---|
| Gratiot Avenue | Neighbours through the wall: round kick, dry clap |
| 1315 Broadway | No bar, one strobe, open until breakfast: thin and fast |
| Belleville | Half an hour out, radio under the pillow: slow to fade |
| Channel 62 | Six o'clock, straight home from school: low snare, far hats |
| Belle Isle | Sunday, windows down: soft kick, hats late to everything |
| Zug Island | Furnaces across the river: smoke, four on the floor |

| Warehouse | *one red bulb, no neighbours* |
|---|---|
| 206 South Jefferson | Midnight to noon in an old factory: hard snare, high roof |
| Loading Dock | The roller door half up: bright edges, long cymbals |
| Freight Elevator | The toms go down and never arrive |
| Third Shift | Everybody else is asleep: tight, clean, quick |

| Minneapolis | *purple, and very tight* |
|---|---|
| Kiowa Trail | A purple house by a lake, studio downstairs: dry, close |
| Highway 7 | The whole band in a rented warehouse: snare down, claps up |
| Flying Cloud Drive | The next warehouse along: round kick, paper snare |
| Nicollet Avenue | Every needle in the red: polished kick, snapped snare |

| Memphis | *low end, long nights* |
|---|---|
| Orange Mound | The longest kick in town; the trunk does the rest |
| McLemore Avenue | The studio stands empty, the room still sounds: soft, short |
| Beale Street | The neon just back on: short, dry, gone by closing time |
| Club No Name | First in town to play rap: a very small box, turned up |

| Kingston | *sound against sound* |
|---|---|
| Half Way Tree | Radios hung along the wall: high snare, rim on the offbeat |
| Waltham Park Road | A lawn, two sounds, one winner: congas, timbales, claves |
| Cargill Avenue | Everybody leaning on a wall: heavy kick, light hats |
| Orange Street | Record shops, door after door: small, dry, well informed |
| Rae Town | Old hits by the sea on Sunday: slow toms, side to side |

| New York | *power from the lamp post* |
|---|---|
| Hollis Avenue | A big kick, a bigger snare, and hardly anything else |
| Sedgwick Avenue | The recreation room where it began: odd toms, a long tail |
| 116th and Lenox | Harlem on a Friday: electric kick, zapping toms |
| Jerome Avenue | Under the elevated train: the same machine, running |
| 149th Street | The writers' bench, trains going by: wide, grainy, unreal |

Six of them (Gratiot Avenue, 1315 Broadway, Belleville, Orange Mound, McLemore Avenue and Club No Name) are circuits: no two hits are quite alike. The others are chips, and repeat themselves exactly. *Drift* unsettles both.

![Six districts](boards.png)

## The presets

A preset is a kit with things turned on it. In the directory the kits are chips and the presets are strips of label tape.

| | On | |
|---|---|---|
| Night Drive | Gratiot Avenue | Wipers on, long kick, hats like wet tyres |
| Breakfast on Broadway | 1315 Broadway | Daylight on the stairs: rounder, darker, still going |
| Assembly Line | Zug Island | Nobody is late: short, hard, exactly the same every time |
| Red Bulb | 206 South Jefferson | One light, low ceiling, long kick |
| Fire Exit | Loading Dock | Everything against the door: bright, short, no manners |
| 6 AM Concrete | Third Shift | The floor is empty and still shaking |
| Bass Night Off | Highway 7 | The rim tuned all the way down, and nobody on bass |
| Lace Cuffs | Kiowa Trail | Tight, bright, a tambourine on every finger |
| Purple Overcast | Flying Cloud Drive | Big weather: long snare, low toms |
| Trunk Rattle | Orange Mound | Three blocks away and already here |
| Rink Lights | Club No Name | Eight wheels, a mirror ball, claps from the far side |
| Tape Seven Side B | McLemore Avenue | A copy of a copy: dull, warm, a little unsteady |
| Fresh Dubplate | Half Way Tree | Cut this afternoon, played tonight |
| Lawn Dance | Waltham Park Road | Hands in front, boxes behind the fence |
| Pull Up | Cargill Avenue | So heavy they start the record again |
| Lamp Post Power | Sedgwick Avenue | Dusty, late, plugged into the street |
| Cardboard Floor | 116th and Lenox | Flat boxes, white gloves, no sleeves |
| Cross Bronx Echo | Jerome Avenue | From one side of the expressway to the other |

![The directory](directory.png)

Your host's own preset browser has all forty-six: the eighteen presets, and every kit as it comes.

**What a change does.** Choosing a kit puts every pot of every pad back to neutral and leaves alone what belongs to the whole instrument. Choosing a preset sets the pots, the swing and the drift; your volume and your choice of notes are yours. Automating *Kit* from the host changes the kit alone and leaves the pots as they are: they are distances from the kit's own settings, so they keep their meaning. Whatever still rings is stopped within ten milliseconds, without a click.

## The six pots

| Pot | Neutral | What it does |
|---|---|---|
| Tune | 0 st | An octave down to an octave up. Pitch and length change together, as on a tape: a drum tuned down is also longer |
| Decay | 100 % | A quarter to four times as long, at the same pitch. The first hundredth of a second, the stick, stays as it is |
| Tone | Natural | Tilts the drum around its own middle, up to 3 dB per octave, dark or bright |
| Air | Natural | Left, only the body that rings. Right, only the air, wires and beads that rustle |
| Level | 0 dB | Off to +12 dB |
| Pan | Centre | From where the kit puts the drum |

Drag up and down, or sideways if you prefer. The neutral place holds on a little. **Shift** turns ten times finer, the **wheel** in small steps, a **double click** goes home.

A softer note is quieter and a little duller. The closed hat silences the open one; every other drum rings freely, and a pad struck again starts anew.

## The rail

- **Swing** delays every second step of the host's grid, sixteenths or eighths: 50 % is straight, 67 % a triplet. It needs a running transport, leaves notes off the grid alone, and adds no latency.
- **Drift** lets hits differ: a little pitch, level, length and brightness, and another grain of noise each time.
- **Volume** is the last thing before the host. Kits and presets are balanced to the same loudness on the same beat.
- **Drum map / White keys** chooses the notes: the General MIDI drum map, or the sixteen pads in order on the white keys from C1 (36).

In a narrow window the rail moves to a second page, *Groove*, beside the pad's.

## Notes

The pads are laid out in three ways. *Room*: Channel 62, Belle Isle, all of the Warehouse but Freight Elevator, all of Minneapolis, Orange Street, Sedgwick Avenue, 149th Street. *Circuit*: the six circuits named above. *Street*: the rest.

| Pad | Room | Street | Circuit | Drum map | White keys |
|---:|---|---|---|---|---:|
| 1 | Kick | Kick | Kick | 36, 35 | 36 |
| 2 | Snare | Snare | Snare | 38, 40 | 38 |
| 3 | Rim | Rim | Rim | 37 (Room, Street: also 75 to 77) | 40 |
| 4 | Clap | Clap | Clap | 39 | 41 |
| 5 | Closed Hat | Closed Hat | Closed Hat | 42, 44 | 43 |
| 6 | Open Hat | Open Hat | Open Hat | 46 | 45 |
| 7 | Crash | Crash | Cymbal | 49, 52, 55, 57 (Circuit: also 51, 53, 59) | 47 |
| 8 | Ride | Ride | Claves | 51, 53, 59 (Circuit: 75 to 77) | 48 |
| 9 | High Tom | Tom 1 | High Tom | 48, 50 (Street: 50) | 50 |
| 10 | Mid Tom | Tom 2 | Mid Tom | 45, 47 (Street: 48) | 52 |
| 11 | Low Tom | Tom 3 | Low Tom | 41, 43 (Street: 47) | 53 |
| 12 | High Conga | Tom 4 | High Conga | 62 (Room: also 63; Street: 45) | 55 |
| 13 | Low Conga | Tom 5 | Mid Conga | 64 (Street: 43; Circuit: 63) | 57 |
| 14 | Cowbell | Tom 6 | Low Conga | 56 (Street: 41; Circuit: 64) | 59 |
| 15 | Tambourine | Tambourine | Cowbell | 54 (Circuit: also 56) | 60 |
| 16 | Shaker | Shaker | Maracas | 70, 69, 82 | 62 |

A few kits have other drums on some pads (slaps, timbales, claves, a second snare): the key's own label tells. CC 120 and 123 silence everything.

## For automation

`Kit`, `Volume`, `Swing`, `Swing Eighths`, `Drift`, `White Keys`, and for each pad `Level`, `Pan`, `Tune`, `Decay`, `Tone`, `Air`. The pads carry the names of the *Room* layout (`Kick Tune`, `High Conga Air`…): what is on a pad may change with the kit, its parameters do not.

## Recipes

- **A bassline out of a kick.** Orange Mound, *White keys* off, Kick *Decay* at 250 %, *Tune* automated in whole semitones. Leave the bass player the night off.
- **A snare from the next room.** Any chip kit: *Air* 40 right, *Decay* 180 %, *Tone* 30 dark, *Level* down 4 dB. Keep the dry one on another track.
- **Machines that breathe.** *Drift* at 20 to 30 % on a chip kit. Above 60 % they have been drinking.
- **One drum out of the way of another.** *Tone* before *Level*: 20 bright on the hats makes room for the kick without anybody getting quieter.

## Questions occasionally asked

**Where are the samples?** There are none. A drum here is a few hundred numbers and some arithmetic.

**What does R313 mean?** It is a resistor. Read its bands with an old telephone directory in the other hand.

**Can I load my own sounds?** No. You can turn six pots on each of sixteen drums in twenty-eight kits, which should last until the weekend.

**It runs, but I hear nothing.** Is the track armed, is the note one of those written on the keys, is *Volume* up? If all three: tell us which host, and we will look ashamed and then look into it.

## Without a host

`d-town-standalone` opens the panel and plays any MIDI keyboard. With `--qwerty-keys` the computer's keys play too: `A` is a C, `W` a C sharp, and so on; `Z` and `X` move them an octave down and up. The kick is one octave down. `d-town-render`, in the source, writes a WAV file: `d-town-render night.wav "Night Drive" beat`.
