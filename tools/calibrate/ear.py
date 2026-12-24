"""How far apart two renders of one drum are, to something like an ear.

A gammatone filterbank, one band per ERB, looks at both. Four figures:

  fine   mean difference of the band levels every 4 ms, dB: everything, grain included
  shape  the same after smoothing over 25 ms and three bands: timbre and envelope
  grain  correlation of the fast part of the band envelopes (1 = the same waveform)
  lines  difference in how long the fine spectrum stays put: ringing bronze, or hiss?

Differences count by loudness, and nothing counts 65 dB under the loudest moment.
Two strokes of the same noisy drum are not at zero: see `docs/MODEL.md`.
"""
from functools import lru_cache

import numpy as np
from numba import njit
from scipy.io import wavfile
from scipy.ndimage import uniform_filter1d

FS = 48_000
FRAME = 48  # samples: 1 ms


def erb(hz):
    """Width of the ear's filter at `hz` (Glasberg & Moore 1990)."""
    return 24.7 * (4.37e-3 * hz + 1)


def erb_rate(hz):
    return 21.4 * np.log10(4.37e-3 * hz + 1)


def hz_at(rate):
    return (10 ** (rate / 21.4) - 1) / 4.37e-3


CENTRES = hz_at(np.arange(erb_rate(50), erb_rate(17_500), 1.0))


def read(path):
    rate, x = wavfile.read(path)
    assert rate == FS, f"{path}: {rate} Hz"
    return x.astype(np.float64)


@njit(cache=True, fastmath=True)
def _gammatone(x, centres, widths, hop):
    """Four one-pole low-passes on the signal turned down from each centre, all bands abreast."""
    frames, count = len(x) // hop, len(centres)
    out = np.zeros((count, frames))
    a = np.exp(-2 * np.pi * widths / FS)
    g = 1 - a
    c, s = np.cos(2 * np.pi * centres / FS), -np.sin(2 * np.pi * centres / FS)
    p, q = np.ones(count), np.zeros(count)
    p1, p2, p3, p4 = np.zeros(count), np.zeros(count), np.zeros(count), np.zeros(count)
    q1, q2, q3, q4 = np.zeros(count), np.zeros(count), np.zeros(count), np.zeros(count)
    total = np.zeros(count)
    for f in range(frames):
        total[:] = 0
        for n in range(f * hop, (f + 1) * hop):
            v = x[n] * 1.4142135623730951
            for k in range(count):
                t = p[k] * c[k] - q[k] * s[k]
                q[k] = p[k] * s[k] + q[k] * c[k]
                p[k] = t
                p1[k] = a[k] * p1[k] + g[k] * v * p[k]
                q1[k] = a[k] * q1[k] + g[k] * v * q[k]
                p2[k] = a[k] * p2[k] + g[k] * p1[k]
                q2[k] = a[k] * q2[k] + g[k] * q1[k]
                p3[k] = a[k] * p3[k] + g[k] * p2[k]
                q3[k] = a[k] * q3[k] + g[k] * q2[k]
                p4[k] = a[k] * p4[k] + g[k] * p3[k]
                q4[k] = a[k] * q4[k] + g[k] * q3[k]
                total[k] += p4[k] * p4[k] + q4[k] * q4[k]
        for k in range(count):
            out[k, f] = total[k] / hop
            r = 1 / np.sqrt(p[k] * p[k] + q[k] * q[k])
            p[k] *= r
            q[k] *= r
    return out


@lru_cache(maxsize=8)
def _bands(samples):
    x = np.frombuffer(samples)
    return _gammatone(np.concatenate([x, np.zeros(2400)]), CENTRES, 1.019 * erb(CENTRES), FRAME)


def bands(x):
    """Power in every band, every millisecond (bands, frames). A reference is only heard once."""
    return _bands(np.asarray(x, dtype=np.float64).tobytes())


def db(power):
    return 10 * np.log10(power + 1e-30)


def levels(power, floor, frames=4):
    return db(np.maximum(uniform_filter1d(power, frames, axis=1), 0) + floor)


def distance(ref, made):
    n = max(len(ref), len(made))
    X, Y = (bands(np.pad(x, (0, n - len(x)))) for x in (ref, made))
    fx, fy = (np.maximum(uniform_filter1d(p, 4, axis=1), 0) for p in (X, Y))
    floor = fx.max() * 10**-6.5
    w = np.clip(((fx + fy) / 2) ** 0.23 - floor**0.23, 0, None)
    w /= w.sum()
    lx, ly = db(fx + floor), db(fy + floor)

    def smooth(p):
        p = uniform_filter1d(p, 25, axis=1, mode="constant")
        return np.maximum(uniform_filter1d(p, 3, axis=0, mode="nearest"), 0)

    sx, sy = smooth(X), smooth(Y)
    low = sx.max() * 1e-6
    ws = np.clip(((sx + sy) / 2) ** 0.23 - low**0.23, 0, None)
    ws /= ws.sum()
    gx, gy = (lev - uniform_filter1d(lev, 25, axis=1) for lev in (lx, ly))
    return dict(
        fine=float((w * abs(lx - ly)).sum()),
        shape=float((ws * abs(db(sx + low) - db(sy + low))).sum()),
        grain=float((w * gx * gy).sum() / (np.sqrt((w * gx**2).sum() * (w * gy**2).sum()) + 1e-12)),
    )


def persistence(x, seconds):
    """Per region of the spectrum: how alike its fine structure is from one 85 ms look to the next."""
    size, x = 4096, x[int(0.02 * FS) : int(seconds * FS)]
    looks = (len(x) - size) // size + 1
    if looks < 2:
        return None
    window = np.hanning(size)
    S = np.array([abs(np.fft.rfft(x[i * size : (i + 1) * size] * window)) for i in range(looks)])
    f = np.fft.rfftfreq(size, 1 / FS)
    out = []
    for lo, hi in ((300, 1000), (1000, 2500), (2500, 5000), (5000, 9000), (9000, 14000)):
        M = S[:, (f >= lo) & (f < hi)]
        M = M / (uniform_filter1d(M, 41, axis=1, mode="nearest") + 1e-12)
        M -= M.mean(1, keepdims=True)
        size2 = (M**2).sum(1)
        out.append(np.mean([(M[i] * M[i + 1]).sum() / np.sqrt(size2[i] * size2[i + 1] + 1e-30) for i in range(looks - 1)]))
    return np.array(out)


def score(ref, made, ref_lines=None):
    """The four figures, and `J`, the one the fits make as small as they can."""
    d = distance(ref, made)
    d["lines"] = 0.0
    if ref_lines is not None:
        mine = persistence(made, min(len(ref) / FS, 1.25))
        if mine is not None:
            d["lines"] = float(np.mean(abs(ref_lines - mine)))
    d["J"] = d["fine"] + 2 * d["shape"] + 3 * d["lines"]
    return d
