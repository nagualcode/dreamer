"""Fits a drum to every reference sound: `python3 fit.py REFERENCE_DIR MODELS_DIR [SOUND ...]`.

REFERENCE_DIR holds mono 48 kHz WAV files and an `index.tsv` with the columns `file` and `name`
(see README.md). One model per sound is written to MODELS_DIR as JSON, and a line with how close it is.
Sounds that already have a model are skipped unless they are named.
"""
import csv
import json
import re
import sys
import time
from itertools import product
from multiprocessing import Pool
from pathlib import Path

import numpy as np

import air
import body
from ear import FRAME, FS, bands, levels, persistence, read, score

# What a mode and a moment must be worth, in J.
MODE, MOMENT = 0.009, 0.012


def kind(name):
    """What to expect of a sound, from what it is called."""
    n = name.upper()
    for what, words in dict(metal="HAT|RIDE|CRASH|CYM|^CY$|^OH$|^CH$", bell="TAMB|COWB|AGOGO|^CB$|BELL", noise="CLAP|SHAKE|CABASA|MARACAS|^CP$|^MA$").items():
        if re.search(words, n):
            return what
    return "body"


# A model is a plain dictionary: `modes` (angle, decay, cosine, sine), `bend`, `damp`, `touch`,
# `cut`, `n` (samples), `metal`, `seed`, `times` (ms) and `air` (bands, moments; dB).


def play(m, seed=None, only_body=False):
    n, end = m["n"], body.cut_off(m["n"], m["cut"])
    env = body.hand(n, m["damp"], end) * body.lift(n, m["touch"])
    out, clock = np.zeros(n), body.bent_time(n, m["bend"])
    for mode in m["modes"]:
        body.add_mode(out, env, clock, *mode, 1.0)
    if not only_body and len(m["times"]):
        g = air.gains(m["times"], m["air"], n // FRAME + 2)
        out += air.rustle(g, m["metal"], m["seed"] if seed is None else seed, n) * end
    return out


def breathe(y, m, **how):
    """`m` with the envelopes that make up for what its body leaves."""
    frames = min(len(y) // FRAME + 50, m["n"] // FRAME + 30)
    gate = np.full(frames, 1e-6)
    end = body.cut_off(m["n"], m["cut"])[::FRAME][:frames] ** 2
    gate[: len(end)] = np.maximum(end, 1e-6)
    wanted, made = bands(y)[:, :frames], bands(play(m, only_body=True))[:, :frames]
    times, level = air.envelopes(wanted, made, gate[: wanted.shape[1]], m["metal"], **how)
    return m | dict(times=times, air=level)


def nudge(y, m, seeds, rate):
    """Move the envelopes until the bands' decibels, not only their energies, agree on average."""
    size, x = len(y), bands(y)
    fit = lambda z: np.pad(z, (0, max(0, size - len(z))))
    floor = levels(x, 0).max()
    floor = 10 ** (floor / 10) * 10**-6.5
    lx, mine, ly = levels(x, floor), 0, 0
    for s in seeds:
        b = bands(fit(play(m, s)))
        mine, ly = mine + b / len(seeds), ly + levels(b, floor) / len(seeds)
    still = bands(fit(play(m, only_body=True)))
    n = min(x.shape[1], mine.shape[1])
    share = np.clip(1 - np.maximum(still[:, :n], 0) / (mine[:, :n] + 1e-14), 0, 1)
    w = np.clip(np.maximum((x[:, :n] + mine[:, :n]) / 2, 0) ** 0.23 - floor**0.23, 0, None) * share
    A, h = air.seen(m["metal"]), air.hats(m["times"], n)
    A = A / (A.sum(0, keepdims=True) + 1e-12)
    up, down = A.T @ (w * (lx[:, :n] - ly[:, :n])) @ h.T, A.T @ w @ h.T
    step = np.where(down > 1e-4 * down.max(), up / (down + 1e-12), 0)
    return m | dict(air=m["air"] + rate * np.clip(step, -5, 5))


def fit(path, name):
    y = read(path)
    y = y[body.onset(y) :]
    what, long, cut = kind(name), body.tail(y), body.end_of(y)
    lines = persistence(y, min(len(y) / FS, 1.25)) if min(long, cut or long) > 0.33 and what in ("metal", "bell") else None
    found = {}

    def length(end):
        return min(max(int(FS * (long if end is None else min(long, end + 0.012))), 480), len(y))

    def J(m):
        return float(np.mean([score(y, play(m, s), lines)["J"] for s in (3, 4)]))

    def trial(end, skin, count, metal=0, whiten=0.5):
        n, (bend, damp, touch) = length(end), skin
        yy, env = y[:n], body.hand(n, damp, body.cut_off(n, end)) * body.lift(n, touch)
        key = (end, skin, count, whiten)
        if key not in found:
            found[key] = body.settle(yy, body.modes(yy, count, env, bend, whiten=whiten, sweeps=6)[0], env, bend) if count else np.zeros((0, 4))
        m = breathe(yy, dict(n=n, cut=end, damp=damp, touch=touch, bend=bend, modes=found[key], metal=metal, seed=3, times=[], air=None))
        return J(m) + MODE * count + MOMENT * len(m["times"]), m

    # Is it really cut off, and how does the skin move? Judged with a middling number of modes; the
    # three best answers go on.
    still, ways = ((0.0, 0.01), (None, 0.01), 0.0), []
    for end in dict.fromkeys([cut, None]):
        skins, n = [still], length(end)
        go = body.letting_go(y, end)
        if what in ("body", "bell"):
            bend, damp = body.skin(y[:n], end)
            for b, d in product(dict.fromkeys([still[0], bend]), dict.fromkeys([still[1], damp, go])):
                t = body.touch(y[:n], body.hand(n, d, body.cut_off(n, end)), b)
                skins += [(b, d, t) for t in (0.0, t)]
        else:
            skins.append((still[0], go, still[2]))
        ways += [(end, s) for s in dict.fromkeys(skins)]
    if len(ways) > 1:
        ways.sort(key=lambda w: trial(*w, 24)[0])
    # Then how many modes, found with an ear for the quiet or for the loud, and how much bronze.
    counts = dict(metal=(16, 48), bell=(8, 24, 48), noise=(0, 8, 24), body=(8, 24, 48))[what]
    bronze = dict(metal=(0, 0.02, 0.05, 0.1, 0.2, 0.4), bell=(0, 0.05, 0.3)).get(what, (0,))
    ears = (0.7,) if what == "metal" else (0.5, 0.7)
    first = min((trial(*w, c, m, e) for w, c, m, e in product(ways[: 1 if what in ("metal", "noise") else 3], counts, bronze, ears)), key=lambda t: t[0])[1]
    # A last pass over the envelopes, with more moments where the sound is long.
    best, n = None, first["n"]
    for most, price in ((None, None), (12, 0.25), (16, 0.12)):
        if most == 16 and what != "metal" and n <= 0.5 * FS:
            continue
        m = first if most is None else breathe(y[:n], first, most=most, price=price)
        for i in range(8):
            j = J(m) + MOMENT * len(m["times"])
            if best is None or j < best[0]:
                best = (j, m)
            m = nudge(y, m, (3, 4), 0.7 if i < 4 else 0.4)
    # And the grain that happens to fall best: a chip repeats it at every hit.
    m = best[1]
    far = {s: score(y, play(m, s), lines) for s in range(100, 172 if n < 0.3 * FS else 132)}
    m["seed"] = min(far, key=lambda s: far[s]["J"])
    return m | dict(name=name, score=far[m["seed"]])


def job(args):
    path, name, out = args
    t = time.time()
    m = fit(path, name)
    save(out, m)
    s, d, b = m["score"], m["damp"], m["bend"]
    return (
        f"{path.stem:12} {name:12} {len(m['modes']):2} modes {len(m['times']):2} moments bronze {m['metal']:.2f} "
        f"touch {m['touch'] * 1e3:.2f} bend {b[0]:+.2f}/{b[1] * 1e3:.0f} ms hand {'-' if d[0] is None else f'{d[0] * 1e3:.0f} ms'} cut {'-' if m['cut'] is None else f'{m['cut'] * 1e3:.0f} ms'} | "
        f"fine {s['fine']:.2f} shape {s['shape']:.2f} grain {s['grain']:.2f} lines {s['lines']:.2f} J {s['J']:.2f} ({time.time() - t:.0f} s)"
    )


def save(path, m):
    path.write_text(json.dumps({k: np.asarray(v).tolist() if isinstance(v, np.ndarray) else v for k, v in m.items()}, default=lambda x: x.item()))


def load(path):
    m = json.loads(Path(path).read_text())
    return m | dict(modes=np.array(m["modes"]).reshape(-1, 4), times=np.array(m["times"], int), air=np.array(m["air"]).reshape(air.COUNT, -1))


def index(ref):
    with open(Path(ref) / "index.tsv") as f:
        return list(csv.DictReader(f, delimiter="\t"))


if __name__ == "__main__":
    ref, out, named = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3:]
    out.mkdir(parents=True, exist_ok=True)
    jobs = []
    for row in index(ref):
        path = ref / row["file"]
        model = out / (path.stem + ".json")
        if path.stem in named or (not named and not model.exists()):
            jobs.append((path, row["name"], model))
    with Pool() as pool:
        for line in pool.imap(job, jobs):
            print(line, flush=True)
