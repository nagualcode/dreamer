# Calibration

These scripts found the numbers in `src/bodies.rs`. They are only needed to fit new drums, never to
build the plug-in. Python 3.12+ with numpy, scipy and numba.

They work on a folder of reference sounds that is **not** in this repository, and must not get there
(`.gitignore` keeps `reference/`, `*.wav` and the models out):

| File | Contents |
|---|---|
| `*.wav` | mono, 48 kHz, one hit each |
| `index.tsv` | `file`, `name`: the name says what to expect (hat, clap, cowbell…) |
| `pads.tsv` | `kit`, `pad` (from 0), `file`, `db`, `pan`, `kin`, `rate`: what sits on each pad, and which related sound's drum may stand in for it |

```sh
python3 tools/calibrate/fit.py  reference models          # a drum for every sound (10 s to a minute each)
python3 tools/calibrate/cast.py reference models          # writes src/bodies.rs
cargo build --release --bin dreamer-render
python3 tools/calibrate/cast.py reference models search   # turns related drums' knobs for the pads left
cargo build --release --bin dreamer-render
python3 tools/calibrate/cast.py reference models check    # plays all 448 pads with the instrument, scores them
```

`ear.py` is the measure of distance, `body.py` finds modes, bend, hand and cut, `air.py` the envelopes of
the bands. What the figures mean is in [`docs/MODEL.md`](../../docs/MODEL.md).
