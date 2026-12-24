"""The body of a drum: finding the modes it rings with, how its skin moves, and where it ends."""
import numpy as np
from numba import njit
from scipy import fft
from scipy.interpolate import make_interp_spline
from scipy.signal import decimate

from ear import FS, bands, erb_rate, hz_at


# ---- what modes are multiplied with -------------------------------------------


def bent_time(n, bend, fs=FS):
    """The clock of a skin that starts tighter by `bend[0]` and relaxes in `bend[1]` seconds, samples."""
    t = np.arange(n, dtype=np.float64)
    amount, relax = bend[0], bend[1] * fs
    return t if amount == 0 else t + amount * relax * (1 - np.exp(-t / relax))


def cut_off(n, at, fall=0.001):
    """1, until the sound is cut at `at` seconds (None: never)."""
    e = np.ones(n)
    if at is not None and (k := int(round(at * FS))) < n:
        e[k:] = np.exp(-np.arange(n - k) / (fall * FS))
    return e


def hand(n, damp, envelope, fs=FS):
    """The envelope of the body once a hand lands on it: `damp` = (when, how fast), seconds."""
    e = envelope.copy()
    if damp[0] is not None and (k := int(round(damp[0] * fs))) < n:
        e[k:] *= np.exp(-np.arange(n - k) / (damp[1] * fs))
    return e


def lift(n, touch):
    """The stick leaves the skin."""
    return np.ones(n) if touch <= 0 else 1 - np.exp(-np.arange(n) / (touch * FS))


# ---- one mode: angle per sample w, decay per sample d, cosine and sine a, b ----


# The instrument looks at the skin every sixteen samples and turns its modes
# evenly in between; so do these.
LOOK = 16


@njit(cache=True, fastmath=True)
def _wave(w, d, clock, n0, n1):
    """The mode's point at sample n0 and its turn per sample up to n1, both shrinking by d."""
    step = (clock[n1 - 1] - clock[n0]) / (n1 - 1 - n0) if n1 - 1 > n0 else 1.0
    return np.exp(-d * n0 + 1j * w * clock[n0]), np.exp(-d + 1j * w * step)


@njit(cache=True, fastmath=True)
def add_mode(out, env, clock, w, d, a, b, gain):
    for n0 in range(0, len(out), LOOK):
        n1 = min(n0 + LOOK, len(out))
        z, turn = _wave(w, d, clock, n0, n1)
        if d * n0 > 16:
            break
        for n in range(n0, n1):
            out[n] += gain * env[n] * (a * z.real + b * z.imag)
            z *= turn


@njit(cache=True, fastmath=True)
def _weigh(r, env, clock, w, d):
    """The best a and b for a mode, and the energy it takes out of `r`."""
    cc = ss = cs = rc = rs = 0.0
    for n0 in range(0, len(r), LOOK):
        n1 = min(n0 + LOOK, len(r))
        z, turn = _wave(w, d, clock, n0, n1)
        if d * n0 > 16:
            break
        for n in range(n0, n1):
            c, s = env[n] * z.real, env[n] * z.imag
            cc += c * c
            ss += s * s
            cs += c * s
            rc += r[n] * c
            rs += r[n] * s
            z *= turn
    det = cc * ss - cs * cs
    if det <= 1e-10 * cc * cc:
        return (rc / cc if cc > 0 else 0.0), 0.0, (rc * rc / cc if cc > 0 else 0.0)
    a, b = (rc * ss - rs * cs) / det, (rs * cc - rc * cs) / det
    return a, b, a * rc + b * rs


@njit(cache=True, fastmath=True)
def _slopes(r, env, clock, w, d, a, b):
    """Normal equations of one Gauss-Newton step in (a, b, w, d)."""
    M, v = np.zeros((4, 4)), np.zeros(4)
    for n0 in range(0, len(r), LOOK):
        n1 = min(n0 + LOOK, len(r))
        z, turn = _wave(w, d, clock, n0, n1)
        if d * n0 > 16:
            break
        for n in range(n0, n1):
            c, s = env[n] * z.real, env[n] * z.imag
            made = a * c + b * s
            j0, j1, j2, j3 = c, s, clock[n] * (b * c - a * s), -n * made
            left = r[n] - made
            v[0] += j0 * left
            v[1] += j1 * left
            v[2] += j2 * left
            v[3] += j3 * left
            M[0, 0] += j0 * j0
            M[0, 1] += j0 * j1
            M[0, 2] += j0 * j2
            M[0, 3] += j0 * j3
            M[1, 1] += j1 * j1
            M[1, 2] += j1 * j2
            M[1, 3] += j1 * j3
            M[2, 2] += j2 * j2
            M[2, 3] += j2 * j3
            M[3, 3] += j3 * j3
            z *= turn
    for p in range(4):
        for q in range(p):
            M[p, q] = M[q, p]
    return M, v


def _refine(r, env, clock, w, d, steps, slowest, fastest, lowest):
    a, b, e = _weigh(r, env, clock, w, d)
    for _ in range(steps):
        M, v = _slopes(r, env, clock, w, d, a, b)
        size = np.sqrt(np.maximum(np.diag(M), 1e-30))
        try:
            step = np.linalg.solve(M / np.outer(size, size) + 1e-8 * np.eye(4), v / size) / size
        except np.linalg.LinAlgError:
            break
        for k in range(5):
            w2, d2 = w + 0.4**k * step[2], min(max(d + 0.4**k * step[3], slowest), fastest)
            if lowest < w2 < 3.0:
                a2, b2, e2 = _weigh(r, env, clock, w2, d2)
                if e2 > e:
                    break
        else:
            break
        settled = e2 - e < 1e-5 * abs(e)
        w, d, a, b, e = w2, d2, a2, b2, e2
        if settled:
            break
    return w, d, a, b


def _whitening(x, power, fs):
    """Weights that make quiet regions of the spectrum count, as they do for the ear."""
    n = fft.next_fast_len(max(len(x), 8192), real=True)
    total = np.concatenate([[0], np.cumsum(abs(fft.rfft(x, n)) ** 2)])
    e = np.arange(erb_rate(20), erb_rate(0.48 * fs) + 0.5, 0.5)
    lo = np.clip((hz_at(e - 0.75) / fs * n).astype(int), 0, len(total) - 2)
    hi = np.clip((hz_at(e + 0.75) / fs * n).astype(int) + 1, 1, len(total) - 1)
    s = total[hi] - total[lo]
    s = np.maximum(s, s.max() * 10**-5.5)
    return lambda hz: np.interp(erb_rate(np.maximum(hz, 20)), e, s**-power)


def modes(x, count, env, bend, whiten=0.7, lowest=25, highest=20_000, sweeps=2, every=16, falls=7, fs=FS):
    """`count` modes of `x`, the largest first, each refined as it is found and all of them now and then."""
    n, rest, clock = len(x), x.copy(), bent_time(len(x), bend, fs)
    weigh = _whitening(x, whiten, fs)
    taus = np.geomspace(0.0012, min(2.0, 2 * n / fs), falls)
    # On the skin's own clock a bending mode stands still.
    if bend[0] == 0:
        straight = lambda r: r
        own = np.ones(n)
        t, e0 = np.arange(n), env
    else:
        size = int(np.ceil(clock[-1])) + 1
        t = np.interp(np.arange(size), clock, np.arange(n))
        own = np.interp(t, np.arange(n), 1 / np.sqrt(np.gradient(clock)))
        e0 = np.interp(t, np.arange(n), env)
        straight = lambda r: make_interp_spline(np.arange(n), r, k=3)(np.minimum(t, n - 1))
    fall = 1 / (taus * fs)
    shapes = [e0 * own * np.exp(-d * t) for d in fall]
    energy = [(s * s).sum() + 1e-30 for s in shapes]
    size = fft.next_fast_len(int(1.5 * len(t)), real=True)
    hz = np.arange(size // 2 + 1) * fs / size
    w = weigh(hz) * (hz > lowest) * (hz < min(highest, 0.46 * fs))
    limits = (1 / (4.0 * fs), 1 / (0.00015 * fs), 2 * np.pi * 20 / fs)
    found = []
    for k in range(count):
        r, best = straight(rest) * own, (-1, 0, 0)
        for d, s, e in zip(fall, shapes, energy):
            p = abs(fft.rfft(r * s, size)) ** 2 * w * (2 / e)
            i = int(p.argmax())
            if p[i] > best[0]:
                best = (p[i], 2 * np.pi * hz[i] / fs, d)
        if best[1] == 0:
            break
        m = _refine(rest, env, clock, best[1], best[2], 6, *limits)
        add_mode(rest, env, clock, *m, -1.0)
        found.append(m)
        last = k == count - 1
        if (k + 1) % every == 0 or last:
            for _ in range(sweeps if last else 1):
                for q, m in enumerate(found):
                    add_mode(rest, env, clock, *m, 1.0)
                    found[q] = _refine(rest, env, clock, m[0], m[1], 2, *limits)
                    add_mode(rest, env, clock, *found[q], -1.0)
    return np.array(found).reshape(-1, 4), x - rest


# ---- as the instrument stores them ---------------------------------------------


def fall_code(ms):
    return int(ms * 500 + 0.5) if ms < 60 else int(30_000 + (ms - 60) * 5 + 0.5)


def fall_ms(code):
    return code / 500 if code < 30_000 else 60 + (code - 30_000) / 5


def settle(x, found, env, bend, ridge=2e-3):
    """Round pitches and falls to what the instrument can hold, then find all levels and phases again
    together. The ridge keeps modes from growing large only to cancel each other."""
    if not len(found):
        return found
    n, clock = len(x), bent_time(len(x), bend)
    hz = found[:, 0] * FS / (2 * np.pi)
    hz = np.where(hz < 1000, np.round(hz, 1), np.round(hz))
    w = 2 * np.pi * hz / FS
    d = np.array([1000 / (fall_ms(fall_code(1000 / (d * FS))) * FS) for d in found[:, 1]])
    M = np.zeros((n, 2 * len(w)))
    for k in range(len(w)):
        m = min(n, int(18 / d[k]) + 1)
        e = env[:m] * np.exp(-d[k] * np.arange(m))
        M[:m, 2 * k], M[:m, 2 * k + 1] = e * np.cos(w[k] * clock[:m]), e * np.sin(w[k] * clock[:m])
    A = M.T @ M
    size = np.sqrt(np.diag(A)) + 1e-12
    c = np.linalg.solve(A / np.outer(size, size) + ridge * np.eye(len(A)), (M.T @ x) / size) / size
    return np.stack([w, d, c[0::2], c[1::2]], 1)


# ---- how the skin moves --------------------------------------------------------


def skin(y, end):
    """The bend and the hand with which six low modes hold the most of `y`."""
    x = decimate(decimate(y, 4, ftype="fir", zero_phase=True), 2, ftype="fir", zero_phase=True)
    fs, n, total = FS // 8, len(x), (x * x).sum()
    gate = np.ones(n)
    if end is not None and (k := int(end * fs)) < n:
        gate[k:] = np.exp(-np.arange(n - k) / (0.002 * fs))

    def left(bend, damp):
        env = hand(n, damp, gate, fs)
        _, made = modes(x, 6, env, bend, whiten=0.2, lowest=20, highest=1800, sweeps=1, every=99, falls=6, fs=fs)
        return ((x - made) ** 2).sum() / total

    bend, damp = (0.0, 0.01), (None, 0.01)
    best = left(bend, damp)
    for again in (False, True):
        if again and bend[0] != 0:
            tries = [(bend[0] * a, bend[1] * b) for a in (0.8, 0.9, 1, 1.12, 1.25) for b in (0.75, 0.87, 1, 1.15, 1.35)]
        else:
            tries = [(a, t) for a in (-0.1, -0.04, 0.03, 0.07, 0.13, 0.22, 0.35, 0.55, 0.9, 1.4, 2.2) for t in (0.003, 0.006, 0.012, 0.025, 0.05, 0.1, 0.2)]
        for c in tries:
            if (e := left(c, damp)) < 0.985 * best:
                best, bend = e, c
        if again and damp[0] is not None:
            tries = [(damp[0] + a, damp[1] * b) for a in (-0.003, -0.0015, 0, 0.0015, 0.003) for b in (0.7, 0.85, 1, 1.2, 1.5)]
        else:
            long = n / fs
            tries = [(t, d) for t in np.arange(0.012, 0.95 * long, max(0.004, long / 40)) for d in (0.003, 0.008, 0.02)]
        for c in tries:
            if c[0] >= 0.004 and (e := left(bend, c)) < 0.97 * best:
                best, damp = e, c
    return bend, damp


def letting_go(y, end):
    """The moment from which the whole sound falls faster than before, and the time constant of what is
    added: the hand that skin() cannot feel, because little of the sound is low. (None, 0.01) if none."""
    p = np.maximum(bands(y), 1e-30)
    top = p.max(1)
    w = top**0.23 / (top**0.23).sum()
    level = w @ np.maximum(10 * np.log10(p / top[:, None]), -70)
    first = int(level.argmax())
    last = min(len(level), int((end or 9) * 1000))
    gone = np.flatnonzero(level[first:last] < level[first] - 42)
    last = first + int(gone[0]) if len(gone) else last
    t, x, best = np.arange(first, last, dtype=float), level[first:last], (np.inf, 0, 0)
    for bent in range(first + 4, last - 6, 1 + (last - first) // 200):
        line = np.stack([np.ones_like(t), t, np.maximum(0, t - bent)], 1)
        c = np.linalg.lstsq(line, x, rcond=None)[0]
        if (e := ((x - line @ c) ** 2).sum()) < best[0]:
            best = (e, bent, c[2])
    _, when, more = best
    return (when / 1000, -8.686e-3 / more) if more < -0.015 else (None, 0.01)


def touch(y, env, bend):
    """How long the stick stays on the skin, seconds."""
    n, best = min(len(y), 4096), (None, 0.0)
    f = np.fft.rfftfreq(8192, 1 / FS)
    weigh = _whitening(y[:n], 0.5, FS)(f)
    for t in (0.0, 0.00006, 0.00012, 0.00025, 0.0005, 0.001, 0.002, 0.004):
        _, made = modes(y[:n], 10, env[:n] * lift(n, t), bend, whiten=0.5, sweeps=1, every=99, falls=8)
        e = (abs(np.fft.rfft(y[:n] - made, 8192)) ** 2 * weigh).sum()
        if best[0] is None or e < 0.93 * best[0]:
            best = (e, t)
    return best[1]


# ---- where a sound begins and ends ---------------------------------------------


def onset(x):
    return int(np.flatnonzero(abs(x) > abs(x).max() * 2e-3)[0])


def tail(x, db=62):
    """Seconds until the sound stays `db` under its peak."""
    k = len(x) // 48
    e = (x[: k * 48].reshape(k, 48) ** 2).mean(1)
    return (np.flatnonzero(e > e.max() * 10 ** (-db / 10))[-1] + 1) * 48 / FS


@njit(cache=True)
def _no_dc(x, a):
    y, before, last = np.zeros_like(x), 0.0, 0.0
    for n in range(len(x)):
        last = x[n] - before + a * last
        before = x[n]
        y[n] = last
    return y


def end_of(x):
    """The moment a sound is cut off, seconds: after it nothing is as loud, though it was not dying
    that fast. None if it dies by itself."""
    h = 24
    y = _no_dc(x, 0.993)
    k = len(y) // h
    e = (y[: k * h].reshape(k, h) ** 2).mean(1) + 1e-13
    total = np.concatenate([[0], np.cumsum(e)])
    mean = lambda a, b: 10 * np.log10((total[b] - total[a]) / (b - a))
    around = np.array([mean(i, min(i + 10, k)) for i in range(k)])
    later = np.maximum.accumulate(around[::-1])[::-1]
    best, at = 0, None
    for t in range(16, k - 12):
        now = mean(t - 8, t)
        if now >= around.max() - 58:
            sharp = now - later[t + 7] - 1.3 * max(0, mean(t - 16, t - 8) - now)
            if sharp > best:
                best, at = sharp, t
    if at is None or best < 13:
        return None
    # Pin it where it can be heard best: the hiss that stops, or the click it leaves.
    y = np.diff(np.diff(x, prepend=0), prepend=0)
    lo = max(0, at * h - 600)
    seg = y[lo : at * h + 600]
    m = len(seg) // h
    level = 10 * np.log10((seg[: m * h].reshape(m, h) ** 2).mean(1) + 1e-16)
    drop, i = max((level[max(0, i - 10) : i].mean() - level[i + 2 : i + 12].mean(), i) for i in range(4, m - 6))
    if drop > 16:
        return (lo + i * h) / FS
    i = int(level.argmax())
    if level[i] > np.median(level[:12]) + 10:
        return (lo + i * h) / FS
    return at * h / FS
