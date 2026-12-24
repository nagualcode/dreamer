"""Puts the fitted drums on the pads and writes `src/bodies.rs`.

    python3 cast.py REFERENCE_DIR MODELS_DIR         write src/bodies.rs from the models there are
    python3 cast.py REFERENCE_DIR MODELS_DIR search  also turn the knobs of related drums for pads without one
    python3 cast.py REFERENCE_DIR MODELS_DIR check   play every pad with the instrument itself and score it

`search` and `check` play `target/release/dreamer-render`; build it first, and again after each write.

REFERENCE_DIR/pads.tsv says what each pad should sound like: `kit`, `pad` (from 0), `file`, `db` and
`pan` (-1 to 1) in the mix, `kin` (a file whose drum may stand in for this one, or empty) and `rate`
(how much faster this one runs than its kin).
"""
import csv
import hashlib
import json
import struct
import subprocess
import sys
from multiprocessing import Pool
from pathlib import Path

import numpy as np

import body
from ear import FS, persistence, read, score
from fit import kind, load

ROOT = Path(__file__).resolve().parents[2]
PADS = "KICK SNARE RIM CLAP CLOSED OPEN CRASH RIDE TOM1 TOM2 TOM3 PERC1 PERC2 BELL JINGLE SHAKER".split()
REF, MODELS = Path(sys.argv[1]), Path(sys.argv[2])
CASTS = MODELS / "casts.json"
# A stand-in may be this much farther from its sound than its own model is from its own, in J.
SLACK = 0.7


def pads():
    with open(REF / "pads.tsv") as f:
        return [r | dict(kit=int(r["kit"]), pad=int(r["pad"]), db=float(r["db"]), pan=float(r["pan"]), rate=float(r["rate"] or 1)) for r in csv.DictReader(f, delimiter="\t")]


def names():
    with open(REF / "index.tsv") as f:
        return {r["file"]: r["name"] for r in csv.DictReader(f, delimiter="\t")}


def reference(file):
    y = read(REF / file)
    y = y[body.onset(y) :]
    long = min(body.tail(y), body.end_of(y) or 9)
    ringing = long > 0.33 and kind(names()[file]) in ("metal", "bell")
    return y, persistence(y, min(len(y) / FS, 1.25)) if ringing else None


# ---- the instrument itself -----------------------------------------------------

_player = None


def play(kit, pad, rate=1.0, decay=1.0, tone=0.0, blend=0.0):
    """What the drum of a pad sounds like, struck at full force, out of the mix."""
    global _player
    if _player is None:
        _player = subprocess.Popen([ROOT / "target/release/dreamer-render", "-"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    _player.stdin.write(f"{kit} {pad} {rate:.6f} {decay:.5f} {tone:.4f} {blend:.4f}\n".encode())
    _player.stdin.flush()
    n = struct.unpack("<I", _player.stdout.read(4))[0]
    return np.frombuffer(_player.stdout.read(4 * n), "<f4").astype(float)


def match(y, z):
    """`z` as loud as `y`, and the gain it took, dB."""
    g = np.sqrt((y * y).sum() / max((z * z).sum(), 1e-20))
    return z[: len(y) + 2400] * g, 20 * np.log10(g)


def search(job):
    """Turn decay, tone and blend of a related drum until it is as close to `file` as it gets."""
    file, kit, pad, rate, start = job
    y, lines = reference(file)

    def look(knobs):
        z, db = match(y, play(kit, pad, rate, *knobs))
        return score(y, z, lines)["J"], db

    j, best = min((look(knobs), knobs) for knobs in {(1.0, 0.0, 0.0), start})
    rounds = (
        ((0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.12, 1.25, 1.5, 1.8, 2.2, 2.8, 3.6), (-5, -4, -3, -2, -1.5, -1, -0.5, 0.5, 1, 1.5, 2, 3, 4, 5), (-0.8, -0.6, -0.4, -0.2, 0.2, 0.4, 0.6, 0.8)),
        ((0.85, 0.93, 1.07, 1.15), (-0.6, -0.3, 0.3, 0.6), (-0.15, -0.07, 0.07, 0.15)),
        ((0.96, 1.04), (-0.15, 0.15), ()),
    )
    for steps in rounds:
        for knob in range(3):
            here = best
            for s in steps[knob]:
                turned = list(here)
                turned[knob] = here[knob] * s if knob == 0 else here[knob] + s
                if abs(turned[2]) <= 0.98 and (k := look(turned))[0] < j[0] - 0.01:
                    j, best = k, tuple(turned)
    return file, dict(rate=rate, decay=best[0], tone=best[1], blend=best[2], J=j[0])


def cast(rows, seek):
    """For every file: whose model plays it, and how."""
    own = {p.stem for p in MODELS.glob("*.json")} - {"casts"}
    md5 = {r["file"]: hashlib.md5((REF / r["file"]).read_bytes()).hexdigest() for r in rows}
    first, casts, jobs = {}, {}, {}
    for r in rows:
        if Path(r["file"]).stem in own:
            casts[r["file"]] = dict(model=Path(r["file"]).stem)
            first.setdefault(md5[r["file"]], casts[r["file"]])
    known = json.loads(CASTS.read_text()) if CASTS.exists() else {}
    for r in rows:
        f = r["file"]
        if f in casts:
            continue
        if md5[f] in first:
            casts[f] = first[md5[f]]
        elif r["kin"] in casts and (f in known or seek):
            casts[f] = known.get(f) if f in known and known[f]["model"] == casts[r["kin"]]["model"] and not seek else dict(casts[r["kin"]])
            jobs[f] = r
    if seek:
        at = {r["file"]: (r["kit"], r["pad"]) for r in reversed(rows)}
        with Pool() as pool:
            start = lambda f: tuple(known.get(f, {}).get(k, v) for k, v in (("decay", 1.0), ("tone", 0.0), ("blend", 0.0)))
            for f, how in pool.imap(search, [(f, *at[r["kin"]], r["rate"], start(f)) for f, r in jobs.items()]):
                casts[f] = dict(model=casts[jobs[f]["kin"]]["model"]) | how
                far = how["J"] - load(MODELS / (casts[f]["model"] + ".json"))["score"]["J"]
                print(f"{f} from {casts[f]['model']}: rate {how['rate']:.3f} decay {how['decay']:.2f} tone {how['tone']:+.2f} blend {how['blend']:+.2f}, J {how['J']:.2f}{'  NEEDS ITS OWN' if far > SLACK else ''}", flush=True)
        CASTS.write_text(json.dumps({f: c for f, c in casts.items() if "J" in c}, indent=1))
    return casts


# ---- src/bodies.rs -------------------------------------------------------------


def number(x, digits):
    s = f"{x:.{digits}f}".rstrip("0") if digits else f"{x:.0f}."
    return s + "0" if s.endswith(".") else s


def seconds(x):
    return "NEVER" if x is None else number(x, 4)


def drum(name, m, y, doc):
    modes = []
    for w, d, a, b in m["modes"]:
        size, ms = np.hypot(a, b), 1000 / (d * FS)
        if size > 1e-6:
            modes.append((max(w * FS / (2 * np.pi), 0.05), min(ms, 6500.0), 20 * np.log10(size), round(np.arctan2(-b, a) / (2 * np.pi) * 4096) % 4096))
    modes.sort(key=lambda m: -m[1])
    assert max([db for _, _, db, _ in modes], default=0) < 39, name
    spectrum, f = abs(np.fft.rfft(y)) ** 2, np.fft.rfftfreq(len(y), 1 / FS)
    k = (f > 30) & (f < 18_000)
    pivot = np.exp((spectrum[k] * np.log(f[k])).sum() / spectrum[k].sum())
    loud = float(np.ceil(m["air"].max() * 2) / 2) if len(m["times"]) else 0.0
    out = [f"/// {doc}", f"pub static {name}: Body = Body {{", "    modes: &["]
    for i in range(0, len(modes), 4):
        out.append("        " + " ".join(f"m({number(hz, 1 if hz < 1000 else 0)}, {number(ms, 3 if ms < 60 else 1)}, {number(db, 2)}, {ph})," for hz, ms, db, ph in modes[i : i + 4]))
    amount, relax = m["bend"]
    out += [
        "    ],",
        f"    touch: {number(m['touch'], 5)},",
        f"    bend: ({number(amount, 3)}, {number(relax if amount else 1, 4)}),",
        f"    damp: ({seconds(m['damp'][0])}, {number(m['damp'][1], 4)}),",
        f"    cut: {seconds(m['cut'])},",
        f"    len: {number(m['n'] / FS, 4)},",
        f"    metal: {number(m['metal'], 2)},",
        f"    seed: {m['seed']},",
        f"    pivot: {number(pivot, 0)},",
        f"    loud: {number(loud, 1)},",
        f"    times: &[{', '.join(str(t) for t in m['times'])}],",
        "    air: &[",
    ]
    for row in np.clip(np.round((loud - m["air"].T) * 2), 0, 255).astype(int):
        out.append(f"        [{', '.join(map(str, row))}],")
    return "\n".join(out + ["    ],", "};", ""]), 4 * len(modes) + 25 * len(m["times"]) + 11


def write(rows, casts):
    head = """//! The drums themselves. Generated by `tools/calibrate/cast.py` from measurements;
//! every number is a frequency, a time, a level or a phase. Nothing here was
//! recorded, and there is nothing to play back.
//!
//! `m(hertz, milliseconds to fall by 8.7 dB, decibels, phase / 4096)`; `air` has
//! a row per moment of `times` and a column per band.

use crate::dsp::body::{Body, NEVER, m};
use crate::kits::{Cast, on};
"""
    called, drums, table, numbers = {}, [], [], 0
    for r in rows:
        c = casts.get(r["file"])
        if c is None:
            sys.exit(f"no drum for {r['file']} (kit {r['kit']}, pad {r['pad'] + 1}): fit it, or search")
        if c["model"] not in called:
            called[c["model"]] = f"K{r['kit']:02}_{PADS[r['pad']]}"
            text, n = drum(called[c["model"]], load(MODELS / (c["model"] + ".json")), reference(c["model"] + ".wav")[0], f"Kit {r['kit']}, pad {r['pad'] + 1}.")
            drums.append(text)
            numbers += n
        how = [c.get("rate", 1), c.get("decay", 1), c.get("tone", 0), c.get("blend", 0), r["db"] + c.get("db", 0), r["pan"]]
        table.append(f"        on(&{called[c['model']]}, {', '.join(number(x + 0.0, d) for x, d in zip(how, (4, 3, 2, 2, 2, 2)))}),")
    kits = len(rows) // 16
    table = "\n".join("    [\n" + "\n".join(table[16 * k : 16 * k + 16]) + "\n    ]," for k in range(kits))
    text = f"{head}\n" + "\n".join(drums) + f"\n/// Which drum each kit puts on each pad, and how it is played.\npub static CASTS: [[Cast; 16]; {kits}] = [\n{table}\n];\n"
    (ROOT / "src/bodies.rs").write_text(text)
    print(f"{len(drums)} drums, {numbers} numbers, {len(text) // 1024} KB of source")


# ---- how close it all is --------------------------------------------------------


def judge(job):
    r, c = job
    y, lines = reference(r["file"])
    z, db = match(y, play(r["kit"], r["pad"], c.get("rate", 1), c.get("decay", 1), c.get("tone", 0), c.get("blend", 0)))
    return score(y, z, lines) | dict(db=db, kit=r["kit"], pad=r["pad"], file=r["file"])


def check(rows, casts):
    with Pool() as pool:
        all_ = pool.map(judge, [(r, casts[r["file"]]) for r in rows])
    mean = lambda q, what: np.mean([s[what] for s in q])
    for k in sorted({s["kit"] for s in all_}):
        q = [s for s in all_ if s["kit"] == k]
        worst = max(q, key=lambda s: s["J"])
        print(f"kit {k:2}: fine {mean(q, 'fine'):.2f} shape {mean(q, 'shape'):.2f} grain {mean(q, 'grain'):.2f} lines {mean(q, 'lines'):.2f}, farthest pad {worst['pad'] + 1} at {worst['fine']:.2f} / {worst['shape']:.2f}")
    print(f"all {len(all_)}: fine {mean(all_, 'fine'):.2f} shape {mean(all_, 'shape'):.2f} grain {mean(all_, 'grain'):.2f}")
    # What is left between a drum's level and its sound's goes into the table.
    known = {s["file"]: s["db"] for s in all_}
    casts = {f: c | dict(db=round(known[f], 2)) if f in known else c for f, c in casts.items()}
    write(rows, casts)


if __name__ == "__main__":
    what = sys.argv[3] if len(sys.argv) > 3 else ""
    rows = sorted(pads(), key=lambda r: (r["kit"], r["pad"]))
    casts = cast(rows, what == "search")
    if what == "check":
        check(rows, casts)
    else:
        write(rows, casts)
