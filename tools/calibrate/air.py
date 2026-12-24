"""The rustle of a drum: bands of noise, bands of a bronze plate, and the envelopes that drive them.

The sources are the instrument's own (`src/dsp/bands.rs`), grain for grain. The envelopes are straight
lines, in dB, between a few moments shared by all bands; they are found by maximum likelihood on the
powers of the ear's bands, knowing how those bands and the instrument's smear time.
"""
import numpy as np
from numba import njit
from scipy.ndimage import uniform_filter1d

from ear import CENTRES, FRAME, FS, bands, erb, erb_rate, hz_at

COUNT, LOW, HIGH = 24, 90.0, 18_000.0
PLACES = np.linspace(erb_rate(LOW), erb_rate(HIGH), COUNT)
SPACING = PLACES[1] - PLACES[0]
PARTIALS, PLATE_SEED = 16, 0x1D7EA3
MASK = 0xFFFFFFFF


@njit(cache=True)
def _noise(coefs, gains, seed, n):
    """Two band-passes in a row per band, on its own dice; `gains` once per frame, straight between."""
    out = np.zeros(n)
    for b in range(len(coefs)):
        s = np.uint32((seed * 2654435761 + b * 40503 + 12345) & 0xFFFFFFFF) | np.uint32(1)
        b0, a1, a2 = coefs[b]
        z = np.zeros((2, 2))
        for i in range(n):
            s ^= np.uint32((s << np.uint32(13)) & np.uint32(0xFFFFFFFF))
            s ^= s >> np.uint32(17)
            s ^= np.uint32((s << np.uint32(5)) & np.uint32(0xFFFFFFFF))
            v = float(np.int32(s)) * (1.7320508 / 2147483648.0)
            for q in range(2):
                y = b0 * v + z[q, 0]
                z[q, 0] = z[q, 1] - a1 * y
                z[q, 1] = -b0 * v - a2 * y
                v = y
            f = i // FRAME
            u = (i - f * FRAME) / FRAME
            if f + 1 < gains.shape[1]:
                out[i] += v * (gains[b, f] * (1 - u) + gains[b, f + 1] * u)
    return out


@njit(cache=True, fastmath=True)
def _partials(hz, size, phase, gains, n):
    out, band = np.zeros(n), np.zeros(n)
    for b in range(hz.shape[0]):
        band[:] = 0
        for k in range(hz.shape[1]):
            w = 2 * np.pi * hz[b, k] / FS
            if w > 3.0:
                continue
            c, y1, y2 = 2 * np.cos(w), size[b, k] * np.cos(phase[b, k] - w), size[b, k] * np.cos(phase[b, k] - 2 * w)
            for i in range(n):
                y = c * y1 - y2
                y2, y1 = y1, y
                band[i] += y
        for i in range(n):
            f = i // FRAME
            u = (i - f * FRAME) / FRAME
            if f + 1 < gains.shape[1]:
                out[i] += band[i] * (gains[b, f] * (1 - u) + gains[b, f + 1] * u)
    return out


def _band_passes():
    f = hz_at(PLACES)
    width = SPACING * erb(f) / np.sqrt(np.sqrt(2) - 1)
    w = 2 * np.pi * f / FS
    alpha = np.sin(w) / (2 * np.maximum(f / width, 0.3))
    return np.stack([alpha, -2 * np.cos(w), 1 - alpha], 1) / (1 + alpha)[:, None]


def _plate():
    """Pitch, size and phase of the plate's partials: one in each sixteenth of every band."""
    d = PLATE_SEED

    def roll():
        nonlocal d
        d ^= (d << 13) & MASK
        d ^= d >> 17
        d ^= (d << 5) & MASK
        return d / 4294967296.0

    hz, size, phase = np.zeros((3, COUNT, PARTIALS))
    for b in range(COUNT):
        for k in range(PARTIALS):
            hz[b, k] = hz_at(max(PLACES[b] + ((k + roll()) / PARTIALS - 0.5) * SPACING, 0.3))
            size[b, k] = np.sqrt(-np.log(1 - 0.98 * roll()))
            phase[b, k] = 2 * np.pi * roll()
        size[b] /= np.sqrt((size[b] ** 2).sum() / 2)
    return hz, size, phase


COEFS = _band_passes()
PLATE = _plate()


def _seen_by_the_ear():
    """Power each of the ear's bands gets from each source band at unit gain: noise, plate."""
    n = 16_384
    w = np.arange(n // 2 + 1) * 2 * np.pi / n
    z, f = np.exp(-1j * w), w * FS / (2 * np.pi)
    H = np.array([abs((b0 * (1 - z * z) / (1 + a1 * z + a2 * z * z)) ** 2) ** 2 for b0, a1, a2 in COEFS])

    def ear(c, hz):
        a = np.exp(-2 * np.pi * 1.019 * erb(c) / FS)
        return ((1 - a) ** 2 / abs(1 - a * np.exp(-2j * np.pi * (hz - c) / FS)) ** 2) ** 4

    noise = np.array([ear(c, f) for c in CENTRES]) @ H.T * 2 / n
    plate = np.array([(ear(c, PLATE[0]) * PLATE[1] ** 2 / 2).sum(1) for c in CENTRES])
    return noise, plate


SEEN = _seen_by_the_ear()


def seen(metal):
    return (1 - metal) * SEEN[0] + metal * SEEN[1]


def rustle(gains, metal, seed, n):
    """What the bands sound like with these gains (bands, frames)."""
    out = np.zeros(n)
    if metal > 0:
        out += np.sqrt(metal) * _partials(*PLATE, gains, n)
    if metal < 1:
        out += np.sqrt(1 - metal) * _noise(COEFS, gains, seed, n)
    return out


# ---- envelopes -----------------------------------------------------------------


def hats(times, n):
    """How much each of `n` frames belongs to each moment."""
    h, t = np.zeros((len(times), n)), np.arange(n)
    for i, (a, b) in enumerate(zip(times[:-1], times[1:])):
        k = (t >= a) & (t < b)
        u = (t[k] - a) / (b - a)
        h[i, k] = 1 - u
        h[i + 1, k] += u
    h[-1, t >= times[-1]] = 1
    return h


def gains(times, level, n):
    return 10 ** ((level @ hats(times, n)) / 20)


def _moments_to_try(last):
    """Close together at the strike, far apart later, close again before the end."""
    t = [0]
    while t[-1] < last:
        t.append(t[-1] + next(d for until, d in ((16, 1), (48, 2), (120, 4), (300, 10), (900, 30), (1e9, 80)) if t[-1] < until))
    t[-1] = last
    if len(t) > 2 and t[-1] - t[-2] < 1:
        t.pop(-2)
    return np.array(sorted(set(t) | {last - d for d in (6, 12, 25, 50, 100, 170) if last - d > 60}))


@njit(cache=True)
def _best_moments(L, W, tries, most, price):
    """The moments between which straight lines follow the levels `L` best, `price` for each."""
    n = len(tries)
    cost = np.full((n, n), 1e18)
    for i in range(n):
        for j in range(i + 1, min(n, i + 60)):
            a, b, e = tries[i], tries[j], 0.0
            for k in range(L.shape[0]):
                for t in range(a + 1, b):
                    u = (t - a) / (b - a)
                    e += W[k, t] * (L[k, t] - (L[k, a] * (1 - u) + L[k, b] * u)) ** 2
            cost[i, j] = e
    total, back = np.full((most, n), 1e18), np.zeros((most, n), np.int64)
    total[0, 0] = 0
    for m in range(1, most):
        for j in range(1, n):
            for i in range(j):
                v = total[m - 1, i] + cost[i, j]
                if v < total[m, j]:
                    total[m, j], back[m, j] = v, i
    m = 1
    for k in range(1, most):
        if total[k, n - 1] + price * k < total[m, n - 1] + price * m:
            m = k
    path = [n - 1]
    while m > 0:
        path.append(back[m, path[-1]])
        m -= 1
    return np.array(path[::-1])


def _smear(pole, stages, frames):
    """How a cascade of one-pole envelopes spreads power over the next frames."""
    n = np.arange(frames * FRAME)
    p = ((n + 1.0) ** (stages - 1) * np.exp(-pole * n)) ** 2
    return (p / p.sum()).reshape(frames, FRAME).sum(1)


REACH = 90
EAR_SMEAR = np.array([_smear(2 * np.pi * 1.019 * erb(c) / FS, 4, REACH) for c in CENTRES])
WARM_UP = np.array([np.cumsum(_smear(-0.5 * np.log(max(a2, 1e-9)), 2, 2000)) for _, _, a2 in COEFS])


@njit(cache=True, fastmath=True)
def _spread(X, K, forward):
    out = np.zeros_like(X)
    frames = X.shape[1]
    for c in range(X.shape[0]):
        for lag in range(K.shape[1]):
            k = K[c, lag]
            if k < 1e-6:
                continue
            for t in range(frames - lag):
                if forward:
                    out[c, t + lag] += k * X[c, t]
                else:
                    out[c, t] += k * X[c, t + lag]
    return out


def envelopes(wanted, body, gate, metal, most=12, price=0.25, rounds=80):
    """Moments (ms) and levels (bands, moments; dB) with which the rustle fills what the body leaves of
    `wanted`. All powers are per band of the ear and frame; `gate` is the end of the sound, squared."""
    frames = wanted.shape[1]
    P, B = (np.maximum(uniform_filter1d(p, 3, axis=1), 0) for p in (wanted, body))
    floor = P.max() * 10**-6.5
    w = np.clip(P**0.23 - floor**0.23, 0, None) + 1e-4 * P.max() ** 0.23
    w /= w.max()
    A = seen(metal)
    warm = np.ones((COUNT, frames)) if metal >= 1 else np.pad(WARM_UP[:, :frames], ((0, 0), (0, max(0, frames - WARM_UP.shape[1]))), mode="edge")
    warm = (warm if metal == 0 else np.ones_like(warm)) * gate
    # Begin with what the nearest band of the ear misses, heard back to when it happened.
    near = [int(abs(CENTRES - f).argmin()) for f in hz_at(PLACES)]
    missing = np.maximum(P - B, 0.02 * P)[near]
    L = np.empty_like(missing)
    for b, c in enumerate(near):
        late = int(round((EAR_SMEAR[c] * np.arange(REACH)).sum()))
        m = np.concatenate([missing[b, late:], np.repeat(missing[b, -1:], late)])
        L[b] = 10 * np.log10(m / A[c, b] + floor * 0.1)
    tries = _moments_to_try(frames - 1)
    weight = w[near]
    times = tries[_best_moments(uniform_filter1d(L, 3, axis=1), weight / weight.sum() * len(tries) * 4, tries, most, price)]
    h, level = hats(times, frames), L[:, times].copy()
    lo, hi = 10 * np.log10(floor) - 12, 10 * np.log10(P.max()) + 12
    for _ in range(rounds):
        G = 10 ** ((level @ h) / 10) * warm
        made = _spread(A @ G, EAR_SMEAR, True) + B + floor * 0.3
        up = (A.T @ _spread(w / made * (P + floor * 0.3) / made, EAR_SMEAR, False)) * G
        down = (A.T @ _spread(w / made, EAR_SMEAR, False)) * G
        level += 9 * np.log10(np.clip((up @ h.T) / (down @ h.T + 1e-30), 1e-3, 1e3))
        level = np.clip(level, lo, hi)
    return times, level
