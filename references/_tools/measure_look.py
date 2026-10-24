#!/usr/bin/env python3
"""Measure how a reference film looks: tone, highlights, grain, neutrals, blur, banding.

Usage:
    python3 references/_tools/measure_look.py references/<format>/<id>-<slug> \
        [--source PATH] [--check]

Writes look-measurements.json next to meta.json. With --check it recomputes
everything and fails if the file on disk differs, so the numbers are
reproducible, not just recorded.

Determinism: frames are picked by index, H.264 decoding is bit-exact by
specification, and every statistic is plain Python float arithmetic in a fixed
order. The ffmpeg build is the only other input (area downscale for the
overview, libx264 for the codec calibration); its version is recorded.

Standard library only, on purpose: the catalog tools have no dependencies and
this one should not either.

Colour pipeline: limited-range Y'CbCr with the BT.709 matrix to R'G'B', then
the BT.1886 EOTF (gamma 2.4, Lw = 1, Lb = 0) to display-linear light. That is
the inverse of the engine's default output transform (render-mimarisi §3), so
linear values here are the values the engine would have to produce.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import operator
import random
import subprocess
import sys
import tempfile
from collections import Counter
from pathlib import Path

SCHEMA_VERSION = "1.0"
ROOT = Path(__file__).resolve().parent.parent

KR, KB = 0.2126, 0.0722
KG = 1.0 - KR - KB
GAMMA = 2.4
# Rec.709 primaries, D65 white: linear RGB to CIE XYZ.
RGB_TO_XYZ = (
    (0.4123908, 0.3575843, 0.1804808),
    (0.2126390, 0.7151687, 0.0721923),
    (0.0193308, 0.1191948, 0.9505322),
)

OV_H = 270  # overview height; one overview pixel is 1/270 of picture height
PATCH = 64  # grain patch side in native pixels, aligned to the 16 px macroblock grid
MAX_PATCHES = 12  # per sampled frame
ACF_LAGS = 4
CLIP = 0.998  # R'G'B' at or above this is treated as clipped (half a code below full scale)
EDGE_AMP = 24  # minimum step height in luma codes for an edge profile
EDGE_HALF = 24  # half window of an edge profile, in 1080p pixels
EDGE_NEAR = 16  # overview luma step that marks a strong edge near a grain patch
NEAR_WHITE = 230.0  # luma code; 5 below legal white
# 10-90 % over 25-75 % width ratios of known edge spreads.
SHAPE_GAUSS = 1.900
SHAPE_DISC = 1.701
SHAPE_BOX = 1.600
DISC_W1090_PER_RADIUS = 1.374
GAUSS_W1090_PER_SIGMA = 2.563
CAL_W, CAL_H = 384, 216
CAL_SIGMAS = (0.0, 0.5, 1.0, 2.0, 4.0, 8.0)
CAL_SEED = 20261024


# --- small numeric helpers -------------------------------------------------


def sig(x, digits=4):
    """Round to significant digits so the JSON does not carry float noise."""
    if x is None:
        return None
    if isinstance(x, int):
        return x
    if x == 0 or not math.isfinite(x):
        return 0.0 if x == 0 else None
    return round(x, digits - 1 - int(math.floor(math.log10(abs(x)))))


def quantile(sorted_vals, q):
    if not sorted_vals:
        return None
    pos = q * (len(sorted_vals) - 1)
    lo = int(math.floor(pos))
    hi = min(lo + 1, len(sorted_vals) - 1)
    return sorted_vals[lo] + (sorted_vals[hi] - sorted_vals[lo]) * (pos - lo)


def spread(vals):
    """Median and 10/90 percentiles of a list, rounded."""
    s = sorted(vals)
    if not s:
        return {"n": 0}
    return {
        "n": len(s),
        "median": sig(quantile(s, 0.5)),
        "p10": sig(quantile(s, 0.1)),
        "p90": sig(quantile(s, 0.9)),
    }


def weighted_quantiles(pairs, qs):
    """pairs: sorted (value, weight). Returns the value at each cumulative share."""
    total = sum(w for _, w in pairs)
    out, acc, i = [], 0, 0
    for q in qs:
        target = q * total
        while i < len(pairs) - 1 and acc + pairs[i][1] < target:
            acc += pairs[i][1]
            i += 1
        out.append(pairs[i][0])
    return out


def bitrev_order(m):
    """Indices 0..m-1 in van der Corput order: evenly spread picks first."""
    bits = max(1, (m - 1).bit_length())
    return sorted(range(m), key=lambda i: (int(format(i, "0%db" % bits)[::-1], 2), i))


# --- colour ----------------------------------------------------------------


def to_rgb_prime(y, cb, cr):
    """Limited-range BT.709 Y'CbCr codes to unclamped R'G'B' in [0, 1]."""
    yy = (y - 16.0) / 219.0
    pb = (cb - 128.0) / 224.0
    pr = (cr - 128.0) / 224.0
    r = yy + 2.0 * (1.0 - KR) * pr
    b = yy + 2.0 * (1.0 - KB) * pb
    g = (yy - KR * r - KB * b) / KG
    return r, g, b


def eotf(v):
    if v <= 0.0:
        return 0.0
    if v >= 1.0:
        return 1.0
    return v**GAMMA


def luminance(r, g, b):
    return KR * r + KG * g + KB * b


def luma_linear(y):
    """Linear light of a neutral pixel with luma code y."""
    return eotf((y - 16.0) / 219.0)


def describe(key):
    """(L, max R'G'B', linear saturation, r, g, b) for a packed Y'CbCr triple."""
    y, cb, cr = key >> 16, (key >> 8) & 255, key & 255
    rp, gp, bp = to_rgb_prime(y, cb, cr)
    r, g, b = eotf(rp), eotf(gp), eotf(bp)
    mx = max(r, g, b)
    sat = 0.0 if mx <= 0.0 else 1.0 - min(r, g, b) / mx
    return (luminance(r, g, b), max(rp, gp, bp), sat, r, g, b)


def planck_uv(t):
    """Krystek (1985) rational approximation of the Planckian locus, CIE 1960 uv."""
    u = (0.860117757 + 1.54118254e-4 * t + 1.28641212e-7 * t * t) / (
        1.0 + 8.42420235e-4 * t + 7.08145163e-7 * t * t
    )
    v = (0.317398726 + 4.22806245e-5 * t + 4.20481691e-8 * t * t) / (
        1.0 - 2.89741816e-5 * t + 1.61456053e-7 * t * t
    )
    return u, v


def cct_duv(r, g, b):
    """Correlated colour temperature (K) and Duv of a linear Rec.709 colour."""
    x_, y_, z_ = (row[0] * r + row[1] * g + row[2] * b for row in RGB_TO_XYZ)
    d = x_ + 15.0 * y_ + 3.0 * z_
    if d <= 0.0:
        return None, None
    u, v = 4.0 * x_ / d, 6.0 * y_ / d
    # Ternary search over mireds keeps the step even across the locus.
    lo, hi = 1e6 / 15000.0, 1e6 / 1667.0
    for _ in range(80):
        m1, m2 = lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0
        u1, v1 = planck_uv(1e6 / m1)
        u2, v2 = planck_uv(1e6 / m2)
        if (u - u1) ** 2 + (v - v1) ** 2 < (u - u2) ** 2 + (v - v2) ** 2:
            hi = m2
        else:
            lo = m1
    t = 1e6 / ((lo + hi) / 2.0)
    up, vp = planck_uv(t)
    up2, vp2 = planck_uv(t + 1.0)
    # Positive Duv lies above the locus (towards green), negative below (magenta).
    cross = (up2 - up) * (v - vp) - (vp2 - vp) * (u - up)
    duv = math.copysign(math.hypot(u - up, v - vp), -cross)
    return t, duv


def hex_of(r_p, g_p, b_p):
    return "#" + "".join("%02X" % int(round(min(max(c, 0.0), 1.0) * 255.0)) for c in (r_p, g_p, b_p))


# --- polynomial fits on a square grid ---------------------------------------


class QuadBasis:
    """Orthogonal 1, u, v, u^2-c, v^2-c, uv basis on an n x n grid."""

    def __init__(self, n, order=2):
        h = (n - 1) / 2.0
        us = [i - h for i in range(n)]
        c = sum(u * u for u in us) / n
        cols = []
        cols.append([1.0] * (n * n))
        cols.append([u for _ in range(n) for u in us])
        cols.append([v for v in us for _ in range(n)])
        if order == 2:
            cols.append([u * u - c for _ in range(n) for u in us])
            cols.append([v * v - c for v in us for _ in range(n)])
            cols.append([u * v for v in us for u in us])
        self.n = n
        self.cols = cols
        self.norms = [sum(x * x for x in col) for col in cols]

    def fit(self, vals):
        coefs = [sum(map(operator.mul, col, vals)) / nrm for col, nrm in zip(self.cols, self.norms)]
        trend = [0.0] * len(vals)
        for co, col in zip(coefs, self.cols):
            trend = list(map(operator.add, trend, [co * x for x in col]))
        resid = list(map(operator.sub, vals, trend))
        return coefs, trend, resid


# --- ffmpeg I/O ---------------------------------------------------------------


def run(cmd):
    return subprocess.run(cmd, check=True, capture_output=True, text=True).stdout


def ffmpeg_version():
    return run(["ffmpeg", "-version"]).splitlines()[0]


def probe(src):
    info = json.loads(
        run(
            [
                "ffprobe", "-v", "error", "-select_streams", "v:0", "-show_entries",
                "stream=codec_name,profile,width,height,pix_fmt,color_range,color_space,"
                "color_transfer,color_primaries,r_frame_rate,bit_rate,nb_frames:format=duration",
                "-of", "json", str(src),
            ]
        )
    )
    types = []
    keys = []
    for i, line in enumerate(
        run(["ffprobe", "-v", "error", "-select_streams", "v:0", "-show_entries",
             "frame=key_frame,pict_type", "-of", "csv=p=0", str(src)]).split()
    ):
        k, t = line.split(",")[:2]
        types.append(t)
        if k == "1":
            keys.append(i)
    return info["streams"][0], float(info["format"]["duration"]), types, keys


def decode(src, wanted, w, h, scale=None):
    """Yield (n, Y, U, V) as raw byte planes for the wanted frame indices, in order.

    Every frame is decoded and piped; unwanted ones are dropped here. That costs
    a little pipe bandwidth and keeps frame indices exact for any frame set.
    """
    cmd = ["ffmpeg", "-v", "error", "-nostdin", "-i", str(src)]
    if scale:
        w, h = scale
        cmd += ["-vf", "scale=%d:%d:flags=area" % (w, h)]
        pix, cw, ch = "yuv444p", w, h
    else:
        pix, cw, ch = "yuv420p", w // 2, h // 2
    cmd += ["-fps_mode", "passthrough", "-f", "rawvideo", "-pix_fmt", pix, "pipe:1"]
    ysz, csz = w * h, cw * ch
    size = ysz + 2 * csz
    last = max(wanted)
    proc = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    try:
        n = 0
        while n <= last:
            buf = proc.stdout.read(size)
            if len(buf) != size:
                raise RuntimeError("ffmpeg ended before frame %d" % n)
            if n in wanted:
                yield n, buf[:ysz], buf[ysz : ysz + csz], buf[ysz + csz :]
            n += 1
    finally:
        proc.stdout.close()
        proc.kill()
        proc.wait()


def block(plane, stride, x0, y0, n):
    return list(b"".join(plane[(y0 + j) * stride + x0 : (y0 + j) * stride + x0 + n] for j in range(n)))


# --- patch analysis -------------------------------------------------------------


def acf(resid, n, var):
    """Normalised autocorrelation of a residual at lags 1..ACF_LAGS, x and y."""
    rows = [resid[j * n : (j + 1) * n] for j in range(n)]
    h, v = [], []
    for d in range(1, ACF_LAGS + 1):
        s = sum(sum(map(operator.mul, row[:-d], row[d:])) for row in rows)
        h.append(s / (n * (n - d)) / var)
        s = sum(map(operator.mul, resid[: -d * n], resid[d * n :]))
        v.append(s / (n * (n - d)) / var)
    return h, v


def block_grid_ratio(resid, n, period, phase):
    """Mean |step| across a block boundary over the mean |step| elsewhere.

    1.0 means the residual does not know where the codec's transform blocks
    are; values well above 1 mean the residual is (partly) block structure.
    """
    on = off = 0.0
    n_on = n_off = 0
    rows = [resid[j * n : (j + 1) * n] for j in range(n)]
    for row in rows:
        steps = list(map(abs, map(operator.sub, row[1:], row[:-1])))
        for i, s in enumerate(steps):
            if (i + 1) % period == phase:
                on += s
                n_on += 1
            else:
                off += s
                n_off += 1
    for j in range(n - 1):
        steps = list(map(abs, map(operator.sub, rows[j + 1], rows[j])))
        if (j + 1) % period == phase:
            on += sum(steps)
            n_on += n
        else:
            off += sum(steps)
            n_off += n
    if off == 0.0:
        return None
    return (on / n_on) / (off / n_off)


def structure(resid, n):
    """Std of 8x8 block means of a residual: content left after the fit."""
    means = []
    for by in range(0, n, 8):
        for bx in range(0, n, 8):
            s = sum(sum(resid[(by + j) * n + bx : (by + j) * n + bx + 8]) for j in range(8))
            means.append(s / 64.0)
    m = sum(means) / len(means)
    return math.sqrt(sum((x - m) ** 2 for x in means) / len(means))


def run_length(vals, n, along_x):
    """Mean length of runs of identical codes along the gradient direction."""
    lines = (
        [vals[j * n : (j + 1) * n] for j in range(n)]
        if along_x
        else [vals[i::n] for i in range(n)]
    )
    changes = 0
    for line in lines:
        changes += (n - 1) - list(map(operator.sub, line[1:], line[:-1])).count(0)
    return n * n / (n + changes)


def analyse_patch(vals, basis):
    n = basis.n
    coefs, trend, resid = basis.fit(vals)
    dof = n * n - len(coefs)
    var = sum(map(operator.mul, resid, resid)) / dof
    out = {
        "mean": coefs[0],
        "gx": coefs[1],
        "gy": coefs[2],
        "range": max(trend) - min(trend),
        "peak": max(trend),
        "sigma": math.sqrt(var),
        "trend": trend,
        "resid": resid,
        "struct": structure(resid, n),
    }
    if var > 1e-6:
        out["acf_h"], out["acf_v"] = acf(resid, n, var)
        out["grid8"] = block_grid_ratio(resid, n, 8, 0)
        out["grid4"] = block_grid_ratio(resid, n, 8, 4)
    slope = math.hypot(coefs[1], coefs[2])
    if slope > 1e-3:
        out["slope"] = slope
        out["runs"] = run_length(vals, n, abs(coefs[1]) >= abs(coefs[2]))
    return out


def half_width(acf_vals):
    """Lag where the autocorrelation falls to 0.5, linearly interpolated."""
    prev_lag, prev = 0, 1.0
    for lag, r in enumerate(acf_vals, start=1):
        if r <= 0.5:
            return prev_lag + (prev - 0.5) / (prev - r) * (lag - prev_lag)
        prev_lag, prev = lag, r
    return None


# --- edges ------------------------------------------------------------------------


LIN_LUT = [luma_linear(y) for y in range(256)]


def edge_widths(line, scale):
    """10-90 % and 25-75 % widths (native px) of clean step edges along a line."""
    half = int(round(EDGE_HALF * scale))
    n = len(line)
    d = list(map(operator.sub, line[4:], line[:-4]))
    out = []
    x = half
    while x < n - half - 1:
        i = x - 2
        if abs(d[i]) >= EDGE_AMP and all(abs(d[i]) >= abs(d[j]) for j in range(max(0, i - 3), min(len(d), i + 4))):
            prof = line[x - half : x + half + 1]
            left, right = prof[:4], prof[-4:]
            if max(left) - min(left) <= 4 and max(right) - min(right) <= 4:
                lo, hi = sum(left) / 4.0, sum(right) / 4.0
                amp = hi - lo
                tol = 0.1 * abs(amp) + 4.0
                if abs(amp) >= EDGE_AMP and min(prof) >= min(lo, hi) - tol and max(prof) <= max(lo, hi) + tol:
                    lin = [LIN_LUT[v] for v in prof]
                    a, b = sum(lin[:4]) / 4.0, sum(lin[-4:]) / 4.0
                    if abs(b - a) > 1e-4:
                        norm = [(v - a) / (b - a) for v in lin]
                        cross = {}
                        for t in (0.1, 0.25, 0.75, 0.9):
                            for k in range(1, len(norm)):
                                if norm[k - 1] < t <= norm[k]:
                                    cross[t] = k - 1 + (t - norm[k - 1]) / (norm[k] - norm[k - 1])
                                    break
                        if len(cross) == 4 and cross[0.75] > cross[0.25]:
                            out.append((cross[0.9] - cross[0.1], cross[0.75] - cross[0.25]))
                x += half
                continue
        x += 1
    return out


# --- the measurement ----------------------------------------------------------------


def sample_frames(fps_round, nb_frames, duration):
    """One frame per second, at mid-second, leaving room for its successor."""
    count = int(math.floor(duration))
    return [
        k * fps_round + fps_round // 2
        for k in range(count)
        if k * fps_round + fps_round // 2 + 1 < nb_frames
    ]


def box_blur(vals, w, h, r):
    """Separable box mean of radius r, edges clamped."""
    def line_blur(line):
        n = len(line)
        pad = [line[0]] * r + line + [line[-1]] * r
        acc = sum(pad[: 2 * r + 1])
        out = [acc]
        for i in range(1, n):
            acc += pad[i + 2 * r] - pad[i - 1]
            out.append(acc)
        k = 2 * r + 1
        return [a / k for a in out]

    rows = []
    for j in range(h):
        rows.extend(line_blur(vals[j * w : (j + 1) * w]))
    cols = [line_blur(rows[i::w]) for i in range(w)]
    return [cols[i][j] for j in range(h) for i in range(w)]


RAMP_LEVELS = (0.35, 0.6, 0.85, 0.97)  # linear max channel
# Largest linear rise per overview pixel inside a ramp. A hard edge after the
# 5-tap box still rises ~0.2 per pixel; light falling across a surface does not.
RAMP_MAX_STEP = 0.05


def highlight_ramps(line):
    """Smooth rises from below 0.35 to above 0.85 linear along one line.

    Returns (reaches_clip, peak_linear, shoulder_ratio, span_px) per ramp.
    shoulder_ratio is the linear slope between 0.85 and 0.97 over the slope
    between 0.35 and 0.60; it is None for ramps that stop below 0.97.
    Ramps shorter than 8 overview pixels, or with any step steeper than
    RAMP_MAX_STEP, are edges (a card over a shadow, say), not light.
    """
    lin = [eotf(v) for v in line]
    n = len(lin)
    out = []
    i = 0
    while i < n - 1:
        j, top = i, lin[i]
        while j < n - 1 and lin[j + 1] >= top - 0.002:
            j += 1
            top = max(top, lin[j])
        if lin[i] <= RAMP_LEVELS[0] and top >= RAMP_LEVELS[2]:
            cross = {}
            for t in RAMP_LEVELS:
                for k in range(i + 1, j + 1):
                    if lin[k - 1] < t <= lin[k]:
                        cross[t] = k - 1 + (t - lin[k - 1]) / (lin[k] - lin[k - 1])
                        break
            hi = cross.get(RAMP_LEVELS[3], cross.get(RAMP_LEVELS[2]))
            steep = max(lin[k + 1] - lin[k] for k in range(i, j))
            if RAMP_LEVELS[0] in cross and hi is not None and hi - cross[RAMP_LEVELS[0]] >= 8.0 and steep <= RAMP_MAX_STEP:
                clip = max(line[i : j + 1]) >= CLIP
                ratio = None
                if len(cross) == 4 and cross[0.97] > cross[0.85] and cross[0.6] > cross[0.35]:
                    ratio = ((0.97 - 0.85) / (cross[0.97] - cross[0.85])) / ((0.6 - 0.35) / (cross[0.6] - cross[0.35]))
                out.append((clip, top, ratio, hi - cross[RAMP_LEVELS[0]]))
        i = max(j, i + 1)
    return out


def overview_frame(n, yp, up, vp, ov_w, memo, total, ramps):
    """Tone statistics of one overview frame; collects its highlight ramps."""
    keys_ = [(a << 16) | (b << 8) | c for a, b, c in zip(yp, up, vp)]
    cnt = Counter(keys_)
    total.update(cnt)
    for k in cnt:
        if k not in memo:
            memo[k] = describe(k)
    lums = sorted(memo[k][0] for k in keys_)
    mean = sum(lums) / len(lums)
    std = math.sqrt(sum((x - mean) ** 2 for x in lums) / len(lums))
    p1, p50, p99 = quantile(lums, 0.01), quantile(lums, 0.5), quantile(lums, 0.99)
    stats = {
        "median": p50,
        "range_stops": math.log2(max(p99, 2**-14) / max(p1, 2**-14)),
        "rms_contrast": std / mean if mean > 0 else 0.0,
    }
    vprime = [min(memo[k][1], 1.0) for k in keys_]
    smooth = box_blur(vprime, ov_w, OV_H, 2)
    lines = [smooth[j * ov_w : (j + 1) * ov_w] for j in range(0, OV_H, 2)]
    lines += [smooth[i::ov_w] for i in range(0, ov_w, 2)]
    for line in lines:
        for r in highlight_ramps(line) + highlight_ramps(line[::-1]):
            ramps.append(r + (n,))
    return stats


def select_patches(yp, ov_w, w, h, ovb, ov_basis):
    """Grain patches a quadratic fit explains in the overview, spread by level.

    Each pick carries whether a strong edge lies within one patch of it:
    codec ringing (mosquito noise) lives next to edges and looks like grain.
    """
    strong = bytearray(len(yp))
    for i in range(len(yp) - ov_w - 1):
        if abs(yp[i + 1] - yp[i]) >= EDGE_NEAR or abs(yp[i + ov_w] - yp[i]) >= EDGE_NEAR:
            strong[i] = 1
    cands = []
    for py in range(0, h - PATCH + 1, PATCH):
        for px in range(0, w - PATCH + 1, PATCH):
            ox, oy = int(round(px * OV_H / h)), int(round(py * OV_H / h))
            if ox + ovb > ov_w or oy + ovb > OV_H:
                continue
            coefs, trend, resid = ov_basis.fit(block(yp, ov_w, ox, oy, ovb))
            rms = math.sqrt(sum(r * r for r in resid) / len(resid))
            if rms <= 0.75 and max(map(abs, resid)) <= 3.0:
                graded = 0 if max(trend) - min(trend) >= 2.0 else 1
                lvl = 8 if coefs[0] >= 234.5 else min(7, max(0, int((coefs[0] - 16.0) / 27.4)))
                x0, x1 = max(0, ox - ovb), min(ov_w, ox + 2 * ovb)
                near = any(
                    any(strong[r * ov_w + x0 : r * ov_w + x1])
                    for r in range(max(0, oy - ovb), min(OV_H, oy + 2 * ovb))
                )
                cands.append(((graded, lvl), (px, py, near)))
    groups = {}
    for key, pos in cands:
        groups.setdefault(key, []).append(pos)
    order = {k: [v[i] for i in bitrev_order(len(v))] for k, v in groups.items()}
    picked, depth = [], 0
    while len(picked) < MAX_PATCHES and any(len(v) > depth for v in order.values()):
        for k in sorted(order):
            if len(order[k]) > depth and len(picked) < MAX_PATCHES:
                picked.append(order[k][depth])
        depth += 1
    return sorted(picked, key=lambda p: (p[1], p[0]))


def classify(st):
    """clean: no texture left; structured: residual still holds steps or
    texture wider than 4 px (quantisation staircase, UI hairlines, soft
    detail); near_white: fine texture within 5 codes of legal white, where
    faint UI ghosts and codec residue around moving text cannot be told from
    grain (and grain would clip half its swing); near_edge: fine texture
    within one patch of a strong edge, where codec ringing cannot be told from
    grain; grain: fine texture that decorrelates within 4 px, away from both."""
    if st["sigma"] < 0.15:
        return "clean"
    if max(st["acf_h"][-1], st["acf_v"][-1]) >= 0.5:
        return "structured"
    if st["mean"] >= NEAR_WHITE:
        return "near_white"
    if st.get("near_edge"):
        return "near_edge"
    return "grain"


def full_res_patches(yp, up, vp, w, picks, basis, cbasis):
    out, rejected = [], 0
    for px, py, near in picks:
        st = analyse_patch(block(yp, w, px, py, PATCH), basis)
        st["near_edge"] = near
        if st["struct"] > 0.5 + 0.4 * st["sigma"]:
            rejected += 1
            continue
        ub = block(up, w // 2, px // 2, py // 2, PATCH // 2)
        vb = block(vp, w // 2, px // 2, py // 2, PATCH // 2)
        cdof = len(ub) - 3
        st["sigma_cb"] = math.sqrt(sum(r * r for r in cbasis.fit(ub)[2]) / cdof)
        st["sigma_cr"] = math.sqrt(sum(r * r for r in cbasis.fit(vb)[2]) / cdof)
        st["cb"], st["cr"] = sum(ub) / len(ub), sum(vb) / len(vb)
        st["x"], st["y"] = px, py
        st["class"] = classify(st)
        out.append(st)
    return out, rejected


def temporal(st, yp, w, basis):
    """Correlation of a patch's residual with the same patch one frame later,
    and the residual's strength in that later frame."""
    _, trend, resid = basis.fit(block(yp, w, st["x"], st["y"], PATCH))
    if max(map(abs, map(operator.sub, trend, st["trend"]))) > 1.0:
        return None  # content moved or changed; the residuals are not comparable
    a = st["resid"]
    bb = sum(map(operator.mul, resid, resid))
    den = math.sqrt(sum(map(operator.mul, a, a)) * bb)
    if den <= 1e-9:
        return None
    return sum(map(operator.mul, a, resid)) / den, math.sqrt(bb / (len(resid) - len(basis.cols)))


def measure(src):
    stream, duration, types, keys = probe(src)
    w, h = int(stream["width"]), int(stream["height"])
    num, den = (int(x) for x in stream["r_frame_rate"].split("/"))
    fps = num / den
    fps_round = int(round(fps))
    nb = len(types)
    frames = sample_frames(fps_round, nb, duration)
    # Frames just before each later I frame: the codec re-codes the picture
    # from the source there, so residual correlation across the boundary tells
    # source grain from grain the codec carried over by prediction.
    probes = [i - 1 for i, t in enumerate(types) if t == "I" and i > 0]
    bases = sorted(set(frames) | set(probes))
    scale = h / 1080.0
    ov_w = int(round(OV_H * w / h / 2.0)) * 2
    ovb = int(round(PATCH * OV_H / h))
    ov_basis, basis, cbasis = QuadBasis(ovb), QuadBasis(PATCH), QuadBasis(PATCH // 2, order=1)

    memo, total, ramps = {}, Counter(), []
    per_frame, picks = [], {}
    sample_set = set(frames)
    for n, yp, up, vp in decode(src, set(bases), w, h, scale=(ov_w, OV_H)):
        if n in sample_set:
            per_frame.append(overview_frame(n, yp, up, vp, ov_w, memo, total, ramps))
        picks[n] = select_patches(yp, ov_w, w, h, ovb, ov_basis)

    wanted = set(bases) | {n + 1 for n in bases}
    patches, probe_patches, edges = [], [], []
    rejected = 0
    pending = []
    for n, yp, up, vp in decode(src, wanted, w, h):
        for st in pending:
            t = temporal(st, yp, w, basis)
            if t is not None:
                st["rho_t"], st["sigma_next"] = t
                st["pair"] = types[n - 1] + types[n]
        pending = []
        if n not in picks:
            continue
        found, rej = full_res_patches(yp, up, vp, w, picks[n], basis, cbasis)
        for st in found:
            st["n"], st["type"] = n, types[n]
        pending = found
        if n in sample_set:
            patches.extend(found)
            rejected += rej
            step = max(1, int(round(8 * scale)))
            for yy in range(step // 2, h, step):
                edges.extend(edge_widths(list(yp[yy * w : (yy + 1) * w]), scale))
            for xx in range(step // 2, w, step):
                edges.extend(edge_widths(list(yp[xx::w]), scale))
        if n in probes:
            probe_patches.extend(found)
    for st in patches + probe_patches:
        st.pop("trend", None)
        st.pop("resid", None)

    return {
        "stream": stream,
        "duration": duration,
        "types": types,
        "keys": keys,
        "w": w,
        "h": h,
        "fps": fps,
        "fps_round": fps_round,
        "nb": nb,
        "frames": frames,
        "probes": probes,
        "ov_w": ov_w,
        "scale": scale,
        "memo": memo,
        "total": total,
        "per_frame": per_frame,
        "ramps": ramps,
        "patches": patches,
        "probe_patches": probe_patches,
        "rejected": rejected,
        "edges": edges,
    }


# --- codec calibration ----------------------------------------------------------------


def gop_shape(types, keys):
    runs, b = [0], 0
    for t in types:
        b = b + 1 if t == "B" else 0
        runs.append(b)
    gaps = sorted(b - a for a, b in zip(keys, keys[1:]))
    return max(runs), (gaps[len(gaps) // 2] if gaps else len(types))


def calibrate(m, level, slope):
    """Encode synthetic grain at the film's bits per pixel and measure what survives.

    A full-frame graded ramp carries white Gaussian grain of known strength,
    new every frame. libx264 encodes it at the film's frame rate, GOP shape and
    bits per pixel; the same patch analysis then reads the decoded result.
    """
    fps = m["fps_round"]
    bpp = int(m["stream"]["bit_rate"]) / (m["w"] * m["h"] * m["fps"])
    bframes, keyint = gop_shape(m["types"], m["keys"])
    bitrate = int(round(bpp * CAL_W * CAL_H * m["fps"]))
    rng = random.Random(CAL_SEED)
    bank = [rng.gauss(0.0, 1.0) for _ in range(1 << 19)]
    base = [level + slope * (64 - abs((x % 256) - 128)) for x in range(CAL_W)]
    npx = CAL_W * CAL_H
    chroma = bytes([128]) * (npx // 2)
    basis = QuadBasis(PATCH)
    starts = [fps + fps // 4, fps + fps // 2, fps + (3 * fps) // 4]
    wanted = set(starts) | {s + 1 for s in starts}
    rows = []
    with tempfile.TemporaryDirectory() as tmp:
        for sigma in CAL_SIGMAS:
            out = Path(tmp) / ("cal-%s.mp4" % sigma)
            enc = subprocess.Popen(
                ["ffmpeg", "-v", "error", "-nostdin", "-y", "-f", "rawvideo", "-pix_fmt", "yuv420p",
                 "-s", "%dx%d" % (CAL_W, CAL_H), "-r", str(fps), "-i", "pipe:0",
                 "-c:v", "libx264", "-preset", "medium", "-b:v", str(bitrate), "-threads", "1",
                 "-x264-params", "threads=1:bframes=%d:keyint=%d:min-keyint=%d:scenecut=0"
                 % (bframes, keyint, keyint),
                 "-color_range", "tv", "-colorspace", "bt709", "-color_trc", "bt709",
                 "-color_primaries", "bt709", str(out)],
                stdin=subprocess.PIPE,
            )
            frng = random.Random(CAL_SEED + int(sigma * 1000))
            for _ in range(2 * fps):
                o = frng.randrange(len(bank) - npx)
                noise = bank[o : o + npx]
                ys = bytearray(npx)
                for j in range(CAL_H):
                    row = j * CAL_W
                    ys[row : row + CAL_W] = bytes(
                        min(235, max(16, int(math.floor(b + sigma * z + 0.5))))
                        for b, z in zip(base, noise[row : row + CAL_W])
                    )
                enc.stdin.write(bytes(ys) + chroma)
            enc.stdin.close()
            if enc.wait() != 0:
                raise RuntimeError("libx264 calibration encode failed")
            sig_out, acf1, rho, runs, classes = [], [], [], [], []
            prev = []
            for n, yp, _, _ in decode(out, wanted, CAL_W, CAL_H):
                for st in prev:
                    t = temporal(st, yp, CAL_W, basis)
                    if t is not None:
                        rho.append(t[0])
                prev = []
                if n not in starts:
                    continue
                for py in range(0, CAL_H - PATCH + 1, PATCH):
                    for px in range(0, CAL_W - PATCH + 1, PATCH):
                        st = analyse_patch(block(yp, CAL_W, px, py, PATCH), basis)
                        st["x"], st["y"] = px, py
                        sig_out.append(st["sigma"])
                        classes.append(classify(st))
                        if "acf_h" in st:
                            acf1.append((st["acf_h"][0] + st["acf_v"][0]) / 2.0)
                        if "runs" in st:
                            runs.append(st["runs"] / min(1.0 / st["slope"], PATCH))
                        prev.append(st)
            so = sorted(sig_out)
            rows.append(
                {
                    "sigma_in_code": sigma,
                    "sigma_out_code": sig(quantile(so, 0.5)),
                    "survival": sig(quantile(so, 0.5) / sigma) if sigma > 0 else None,
                    "acf1_out": sig(quantile(sorted(acf1), 0.5)) if acf1 else None,
                    "rho_t_out": sig(quantile(sorted(rho), 0.5)) if rho else None,
                    "run_index_out": sig(quantile(sorted(runs), 0.5)) if runs else None,
                    "grain_class_share_out": sig(classes.count("grain") / len(classes)),
                }
            )
    return {
        "bits_per_pixel": sig(bpp),
        "bitrate": bitrate,
        "bframes": bframes,
        "keyint": keyint,
        "level_code": sig(level),
        "slope_code_per_px": sig(slope),
        "rows": rows,
    }


def invert(rows, measured):
    """Source grain that would come out of the codec as `measured`, by interpolation.

    Below the codec floor (the output of grain-free input) the answer is the
    first grain level the calibration tried: anything stronger would have
    come out above the measurement.
    """
    pts = [(r["sigma_out_code"], r["sigma_in_code"]) for r in rows]
    if measured < pts[0][0]:
        return pts[1][1]
    for (o1, i1), (o2, i2) in zip(pts, pts[1:]):
        if o1 <= measured <= o2 and o2 > o1:
            return i1 + (measured - o1) / (o2 - o1) * (i2 - i1)
    return None


# --- report ---------------------------------------------------------------------------


def lum_at(y, cb, cr):
    r, g, b = to_rgb_prime(y, cb, cr)
    return luminance(eotf(r), eotf(g), eotf(b))


def lstar(lum):
    f = lum ** (1.0 / 3.0) if lum > (6.0 / 29.0) ** 3 else lum / (3 * (6.0 / 29.0) ** 2) + 4.0 / 29.0
    return 116.0 * f - 16.0


def frames_text(m):
    f = m["frames"]
    return "n = %d + %dk, k = 0..%d (%d kare, her saniyenin ortası; %.3f fps)" % (
        f[0], m["fps_round"], len(f) - 1, len(f), m["fps"])


def tone_report(m):
    memo, total = m["memo"], m["total"]
    pairs = sorted((memo[k][0], c) for k, c in total.items())
    qs = (0.01, 0.05, 0.25, 0.5, 0.75, 0.95, 0.99)
    vals = weighted_quantiles(pairs, qs)
    npx = sum(total.values())
    mean = sum(memo[k][0] * c for k, c in total.items()) / npx
    cdf = []
    for s in range(0, 13):
        lim = 2.0 ** -s
        cdf.append({"stops": -s, "L": sig(lim), "share_at_or_below": sig(sum(c for v, c in pairs if v <= lim) / npx)})
    pf = m["per_frame"]
    medians = [f["median"] for f in pf]
    return {
        "method": "Genel bakış karelerinin (480×270, area) her pikselinde doğrusal ışıkta göreli parlaklık L (Rec.709 katsayıları). Yüzdelikler ve kümülatif dağılım tüm örnek karelerin piksellerinden.",
        "frames": frames_text(m),
        "evidence": "ölçüm",
        "n_pixels": npx,
        "percentiles_linear": {("p%02d" % int(round(q * 100))): sig(v) for q, v in zip(qs, vals)},
        "mean_linear": sig(mean),
        "contrast_curve": cdf,
        "contrast_curve_note": "Pikseller beyazın kaç durak altında: L ≤ 2^durak olan piksel payı. Ton eğrisinin kendisi değil, filmin parlaklık dağılımı; sahne ışığını bilmeden ton eğrisi geri çıkarılamaz.",
        "share_at_black": sig(sum(c for k, c in total.items() if memo[k][1] <= 0.002) / npx),
        "share_at_white": sig(sum(c for k, c in total.items() if memo[k][1] >= CLIP) / npx),
        "per_frame": {
            "median_L": spread(medians),
            "range_stops_p1_p99": spread([f["range_stops"] for f in pf]),
            "rms_contrast": spread([f["rms_contrast"] for f in pf]),
            "dark_frames_share": sig(sum(1 for v in medians if v < 0.05) / len(medians)),
            "light_frames_share": sig(sum(1 for v in medians if v > 0.5) / len(medians)),
        },
    }


def highlight_report(m):
    memo, total = m["memo"], m["total"]
    npx = sum(total.values())
    clipped = [(k, c) for k, c in total.items() if memo[k][1] >= CLIP]
    n_clip = sum(c for _, c in clipped)
    hue_clip = sum(c for k, c in clipped if memo[k][2] >= 0.25)
    levels = []
    edges_ = (0.80, 0.85, 0.90, 0.95, CLIP, 9.0)
    for lo, hi in zip(edges_, edges_[1:]):
        sel = [(memo[k][2], c) for k, c in total.items() if lo <= memo[k][1] < hi and memo[k][2] >= 0.05]
        n = sum(c for _, c in sel)
        levels.append({
            "vmax_prime": [lo, hi if hi < 9 else None],
            "colored_share": sig(n / npx),
            "mean_saturation": sig(sum(s * c for s, c in sel) / n) if n else None,
        })
    graded = [p for p in m["patches"] if p["range"] >= 2.0]
    peaks = [lum_at(p["peak"], p["cb"], p["cr"]) for p in graded]
    ramps = m["ramps"]
    to_clip = [r for r in ramps if r[0]]
    below = [r for r in ramps if not r[0]]
    return {
        "method": "Genel bakış karelerinde en büyük R'G'B' kanalı (V'). V' ≥ 0,998 kırpılmış sayılır. Renkli pikseller (doğrusal doygunluk ≥ 0,05) V' seviyesine göre: filmik yuvarlanmada doygunluk beyaza yaklaşırken düşer, kanal kırpmasında kırpılmış piksellerde yüksek kalır. Rampalar: beyaza tırmanan yumuşak geçişlerin biçimi.",
        "frames": frames_text(m),
        "evidence": "ölçüm (paylar, rampa sayıları ve oranları); çıkarım (yuvarlanma yorumu)",
        "share_clipped": sig(n_clip / npx),
        "share_superwhite": sig(sum(c for k, c in total.items() if memo[k][1] > 1.004) / npx),
        "clipped_saturated_share_of_clipped": sig(hue_clip / n_clip) if n_clip else None,
        "colored_by_level": levels,
        "graded_patches": {
            "n": len(graded),
            "peak_linear": spread(peaks),
            "touching_clip": sum(1 for p in graded if p["peak"] >= 234.5),
            "note": "Gren analizindeki gradyanlı yamaların (64×64, yüzey aralığı ≥ 2 kod) en parlak yüzey noktası, doğrusal. Beyaza değen: yüzey tepesi luma 234,5 kodun üstünde. Yamalar seviyeye göre dengeli seçildiği için dağılım filmin değil yamaların dağılımıdır; değen sayısı ise doğrudan sayımdır.",
        },
        "ramps": {
            "n": len(ramps),
            "reach_clip": len(to_clip),
            "stop_below_clip": len(below),
            "peak_linear_below_clip": spread([r[1] for r in below]),
            "shoulder_ratio_reaching_097": spread([r[2] for r in ramps if r[2] is not None]),
            "shoulder_ratio_reaching_clip": spread([r[2] for r in to_clip if r[2] is not None]),
            "span_px": spread([r[3] for r in ramps]),
            "clip_ramp_times_s": sorted({sig(r[4] / m["fps"]) for r in to_clip}),
            "ramp_times_s": sorted({sig(r[4] / m["fps"]) for r in ramps}),
            "note": "Rampa: 5×5 kutu ortalamalı genel bakışta, satır ve sütun boyunca doğrusal en büyük kanalın 0,35'in altından 0,85'in üstüne kesintisiz yükseldiği yer; en az 8 genel bakış pikseli (yükseklikte %3) uzun ve hiçbir adımı piksel başına 0,05'ten dik değil, yani kenar değil ışık geçişi. Omuz oranı = eğim(0,85→0,97) / eğim(0,35→0,60). Doğrusal rampa ve sert kırpma ≈ 1, filmik yuvarlanma < 1. Gradyanın tasarım biçimi de oranı etkiler (ör. Gauss ışık lekesi tepeye yaklaşırken doğal olarak yavaşlar).",
        },
    }


def neutral_report(m):
    memo, total = m["memo"], m["total"]
    npx = sum(total.values())
    groups = (("beyaz", 0.90, 9.0), ("açık", 0.50, 0.90), ("orta", 0.20, 0.50), ("koyu", 0.04, 0.20))
    out = []
    for name, lo, hi in groups:
        sel = [(memo[k], c) for k, c in total.items() if lo <= memo[k][1] < hi and memo[k][2] < 0.06]
        n = sum(c for _, c in sel)
        if not n:
            out.append({"name": name, "vmax_prime": [lo, hi if hi < 9 else None], "share": 0.0})
            continue
        r = sum(d[3] * c for d, c in sel) / n
        g = sum(d[4] * c for d, c in sel) / n
        b = sum(d[5] * c for d, c in sel) / n
        t, duv = cct_duv(r, g, b)
        out.append({
            "name": name,
            "vmax_prime": [lo, hi if hi < 9 else None],
            "share": sig(n / npx),
            "mean_hex": hex_of(*(c ** (1 / GAMMA) for c in (r, g, b))),
            "cct_k": int(round(t)),
            "duv": sig(duv, 3),
        })
    dom = []
    for k, c in total.most_common():
        if c / npx < 0.005:
            break
        d = memo[k]
        if d[2] >= 0.06 or d[1] < 0.04:
            continue
        t, duv = cct_duv(d[3], d[4], d[5])
        y, cb, cr = k >> 16, (k >> 8) & 255, k & 255
        dom.append({
            "hex": hex_of(*to_rgb_prime(y, cb, cr)),
            "ycbcr": [y, cb, cr],
            "share": sig(c / npx),
            "cct_k": int(round(t)),
            "duv": sig(duv, 3),
        })
        if len(dom) == 5:
            break
    d65_t, d65_duv = cct_duv(1.0, 1.0, 1.0)
    return {
        "method": "Nötr: doğrusal doygunluk 1 − min/max < 0,06. Grup ortalaması doğrusal RGB → XYZ (Rec.709, D65) → CIE 1960 uv; ilişkili renk sıcaklığı Planck eğrisine en yakın nokta (Krystek 1985 yaklaşımı), Duv işaretli uzaklık (+ yeşile, − macentaya). Baskın nötrler, piksellerin en az %0,5'ini tutan tek Y'CbCr değerleri (düz zeminler).",
        "frames": frames_text(m),
        "evidence": "ölçüm",
        "reference_d65": {"cct_k": int(round(d65_t)), "duv": sig(d65_duv, 3)},
        "groups": out,
        "dominant": dom,
    }


def grain_report(m, cal):
    ps = m["patches"]
    cls = Counter(p["class"] for p in ps)
    grain = [p for p in ps if p["class"] == "grain"]
    scale = m["scale"]

    def stats(sel):
        if not sel:
            return {"n": 0}
        rel, chroma = [], []
        for p in sel:
            lum = lum_at(p["mean"], p["cb"], p["cr"])
            dl = lum_at(p["mean"] + 0.5, p["cb"], p["cr"]) - lum_at(p["mean"] - 0.5, p["cb"], p["cr"])
            if lum > 1e-4:
                rel.append(p["sigma"] * dl / lum)
            chroma.append((p["sigma_cb"] + p["sigma_cr"]) / 2.0 / p["sigma"])
        hw = [x for x in (half_width([(a + b) / 2.0 for a, b in zip(p["acf_h"], p["acf_v"])]) for p in sel) if x]
        acf_h = [sig(quantile(sorted(p["acf_h"][i] for p in sel), 0.5)) for i in range(ACF_LAGS)]
        acf_v = [sig(quantile(sorted(p["acf_v"][i] for p in sel), 0.5)) for i in range(ACF_LAGS)]
        hw_med = quantile(sorted(hw), 0.5) if hw else None
        return {
            "n": len(sel),
            "sigma_code": spread([p["sigma"] for p in sel]),
            "sigma_relative_linear": spread(rel),
            "chroma_to_luma": spread(chroma),
            "acf_h": acf_h,
            "acf_v": acf_v,
            "half_width_px": sig(hw_med),
            "half_width_px_1080p": sig(hw_med / scale) if hw_med else None,
            "half_width_per_height": sig(hw_med / m["h"]) if hw_med else None,
        }

    by_level = []
    for lo in range(-8, 0):
        sel = []
        for p in grain:
            lum = lum_at(p["mean"], p["cb"], p["cr"])
            if lum > 0 and lo <= math.log2(lum) < lo + 1:
                sel.append(p)
        if sel:
            by_level.append({"stops": [lo, lo + 1], "n": len(sel), "sigma_code": sig(quantile(sorted(p["sigma"] for p in sel), 0.5))})
    xs, ys = [], []
    for p in grain:
        lum = lum_at(p["mean"], p["cb"], p["cr"])
        dl = lum_at(p["mean"] + 0.5, p["cb"], p["cr"]) - lum_at(p["mean"] - 0.5, p["cb"], p["cr"])
        if lum > 1e-4 and dl > 0:
            xs.append(math.log(lum))
            ys.append(math.log(p["sigma"] * dl))
    k = None
    if len(xs) >= 8:
        mx, my = sum(xs) / len(xs), sum(ys) / len(ys)
        sxx = sum((x - mx) ** 2 for x in xs)
        k = sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / sxx if sxx > 0 else None

    by_pair = {}
    for p in grain:
        if "rho_t" in p:
            by_pair.setdefault(p["pair"], []).append(p["rho_t"])
    probes_i = [p for p in m["probe_patches"] if p["class"] == "grain" and "rho_t" in p and p["pair"].endswith("I")]
    into_i = [p["rho_t"] for p in probes_i]
    flat_white = [p["sigma"] for p in ps if p["mean"] >= 234.5 and p["range"] < 2.0]
    graded = [p for p in grain if p["range"] >= 2.0]
    flat = [p for p in grain if p["range"] < 2.0]
    measured = quantile(sorted(p["sigma"] for p in graded), 0.5) if graded else None
    src_max = invert(cal["rows"], measured) if measured is not None else None
    return {
        "method": "Örnek karelerde 64×64 yerli piksellik, 16'ya hizalı yamalar. Aday: genel bakışta ikinci derece yüzeyin açıkladığı bloklar (artık rms ≤ 0,75, en büyük ≤ 3 kod); seviyeye ve gradyanlı/düz ayrımına göre kare başına en çok 12 yama. Tam çözünürlükte ikinci derece yüzey çıkarılır; artık 8×8 blok ortalamalarında yapı taşıyorsa yama atılır. Sınıflar: temiz (σ < 0,15 kod), yapılı (ACF 4 pikselde ≥ 0,5: kuantalama merdiveni, ince çizgi, yumuşak doku), beyaz yakını (ince doku, ama ortalama luma ≥ 230, yasal beyazın 5 kod altı: soluk arayüz izleri ve hareketli metnin codec kalıntısı grenden ayrılamaz), kenar yakını (ince doku, ama bir yama uzaklığında güçlü kenar var: genel bakışta komşu pikseller arasında ≥ 16 kod; codec halkalanması gren gibi görünür, ayrılamaz), gren (geri kalan). σ 8 bit sınırlı aralık luma kodu; göreli doğrusal σ = σ·dL/dY / L. Boy: x ve y ACF ortalamasının 0,5'e düştüğü gecikme (yarı genişlik). Zamansal: aynı yamanın bir sonraki karedeki artığıyla ilintisi, yalnızca içerik durağansa (yüzey farkı ≤ 1 kod).",
        "frames": frames_text(m) + "; zamansal çiftler n, n+1; I kare sondaları: her I karenin bir öncesi ve kendisi (%d çift)" % len(m["probes"]),
        "evidence": "ölçüm, alt sınır (σ: codec gren ekleyemez, yalnızca siler); ölçüm, üst sınır (boy: codec alçak geçiren gibi davranır, greni iri gösterir)",
        "patches": {"selected": len(ps) + m["rejected"], "structure_rejected": m["rejected"], "clean": cls["clean"], "structured": cls["structured"], "near_white": cls["near_white"], "near_edge": cls["near_edge"], "grain": cls["grain"]},
        "near_edge": stats([p for p in ps if p["class"] == "near_edge"]),
        "grain_by_time": [
            {"t_s": sig(n / m["fps"]), "n": len(sel), "sigma_code_median": sig(quantile(sorted(p["sigma"] for p in sel), 0.5))}
            for n in sorted({p["n"] for p in grain})
            for sel in [[p for p in grain if p["n"] == n]]
        ],
        "all": stats(grain),
        "graded": stats(graded),
        "flat": stats(flat),
        "luminance_dependence": {
            "by_level": by_level,
            "power_law_exponent": sig(k),
            "note": "Doğrusal ışıkta σ_lin ∝ L^k uydurması (gren sınıfı yamalar). k ≈ 0: doğrusal ışıkta sabit katkı; k ≈ 0,5: foton gürültüsü gibi; k ≈ 1: parlaklıkla orantılı (gama uzayında sabit gren buna yakın davranır, BT.1886'da dL/dV' ∝ L^0,58).",
        },
        "temporal": {
            "by_frame_pair": {pk: spread(v) for pk, v in sorted(by_pair.items())},
            "into_i_frame": spread(into_i),
            "sigma_before_i_code": spread([p["sigma"] for p in probes_i]),
            "sigma_on_i_code": spread([p["sigma_next"] for p in probes_i]),
            "i_frame_times_s": sorted({sig((p["n"] + 1) / m["fps"]) for p in probes_i}),
            "note": "P ve B kareler öncekinden öngörülür; düşük bit hızında grenin bir kısmı kopyalanır, bu yüzden P/B çiftlerinde ilinti codec kaynaklıdır. I kare kaynaktan yeniden kodlanır: I kareye geçişte ilinti düşükse kaynakta gren her karede yenileniyordur; yüksekse kaynakta gren durağandır. I karedeki σ ile hemen önceki karedeki σ yan yana: kodlayıcının I kareye verdiği nicemleme P/B karelerinkinden farklı olabilir, bu yüzden I kare kendiliğinden kaynağa daha yakın sayılmaz.",
        },
        "codec_signature": {
            "block_grid_ratio_8": spread([p["grid8"] for p in grain if p.get("grid8")]),
            "block_grid_ratio_4": spread([p["grid4"] for p in grain if p.get("grid4")]),
            "flat_white_sigma_code": spread(flat_white),
            "note": "Blok ızgarası oranı: 8 (ve 4) piksellik dönüşüm sınırlarında artık adımlarının ortalaması / diğer yerlerdeki ortalama. ≈ 1: artık blok yapısı taşımıyor, codec artefaktı değil. Düz beyaz yamalarda σ: codec'in kendiliğinden doku üretip üretmediğinin denetimi.",
        },
        "codec_calibration": dict(
            cal,
            method="Sentetik: %d×%d, gradyanlı üçgen rampa (filmin beyaza değmeyen gradyanlı yamalarının, varsa gren sınıfındakilerin, medyan seviyesi ve eğimi), her karede yeni beyaz Gauss gren, CAL_SEED tohumu. libx264 preset medium, threads=1, filmin fps'i, B kare sayısı, anahtar kare aralığı ve bit/piksel değeriyle 2 sn. İkinci saniyeden 3 kare çifti, aynı yama analizi." % (CAL_W, CAL_H),
            evidence="çıkarım (kodlayıcı aynı değil; filmin bitleri tüm kareye yayılır, sentetik klip tam ekran gradyan olduğu için en kötü durumu verir)",
            source_bracket={
                "measured_graded_sigma_code": sig(measured),
                "codec_floor_code": cal["rows"][0]["sigma_out_code"],
                "source_sigma_code_min": sig(math.sqrt(max(0.0, measured**2 - cal["rows"][0]["sigma_out_code"] ** 2))) if measured is not None else None,
                "source_sigma_code_max": sig(src_max),
                "note": "Kaynak gren şiddeti için aralık. Alt: ölçülen σ'dan codec tabanı (grensiz girdinin çıktısı: kuantalama merdiveni ve codec kalıntısı) karesel olarak çıkarılır. Üst: kalibrasyonun tersi; ölçülen değer tabanın altındaysa denenen ilk gren seviyesi (daha güçlü bir gren ölçülenden yüksek çıkardı). Üst yoksa ölçülen değer kalibrasyon aralığının dışında.",
            },
        ),
    }


def banding_report(m):
    ps = [p for p in m["patches"] if "runs" in p and p["slope"] >= 1.0 / PATCH]
    rows = []
    for p in ps:
        w_step = 1.0 / p["slope"]
        if w_step < 4.0:
            continue
        index = p["runs"] / min(w_step, PATCH)
        lum = lum_at(p["mean"], p["cb"], p["cr"])
        step = lstar(lum_at(p["mean"] + 0.5, p["cb"], p["cr"])) - lstar(lum_at(p["mean"] - 0.5, p["cb"], p["cr"]))
        rows.append((p, w_step, index, step, lum))
    banded = [r for r in rows if r[2] >= 0.5]
    ex = sorted(banded, key=lambda r: (-r[1] * r[3], r[0]["n"], r[0]["y"], r[0]["x"]))[:5]
    return {
        "method": "Eğimi 1/64 kod/piksel ile 1/4 kod/piksel arasındaki yamalar (bir kod adımı en az 4 piksel geniş). Gradyan yönünde aynı kodun art arda koşu uzunluğu ölçülür; koşu indeksi = ortalama koşu / beklenen adım genişliği. Gürültüsüz kuantalanmış rampada indeks ≈ 1 (bant), gren ya da dither varsa 1'in çok altında. Bant: indeks ≥ 0,5. Adımın görünürlüğü L* farkıyla (bir luma kodu).",
        "frames": frames_text(m),
        "evidence": "ölçüm; codec düşük bit hızında gren silip bant üretebilir, ayrım codec_calibration'daki run_index_out ile",
        "patches": len(rows),
        "banded_share": sig(len(banded) / len(rows)) if rows else None,
        "step_width_px": spread([r[1] for r in rows]),
        "run_index": spread([r[2] for r in rows]),
        "banded_lstar_step": spread([r[3] for r in banded]),
        "by_class": {
            c: {"n": len(sel), "banded_share": sig(sum(1 for r in sel if r[2] >= 0.5) / len(sel))}
            for c in ("clean", "structured", "near_white", "near_edge", "grain")
            for sel in [[r for r in rows if r[0]["class"] == c]]
            if sel
        },
        "examples": [
            {"t_s": sig(r[0]["n"] / m["fps"]), "frame": r[0]["n"], "x": r[0]["x"], "y": r[0]["y"],
             "luma_code": sig(r[0]["mean"]), "step_width_px": sig(r[1]), "run_index": sig(r[2]), "lstar_step": sig(r[3], 3)}
            for r in ex
        ],
    }


def edge_report(m):
    scale = m["scale"]
    ws = [(a / scale, b / scale) for a, b in m["edges"]]
    n = len(ws)
    w1 = [a for a, _ in ws]

    def share(lo, hi):
        return sig(sum(1 for a in w1 if lo <= a < hi) / n) if n else None

    blurred = [(a, b) for a, b in ws if a >= 4.0]
    b1 = sorted(a for a, _ in blurred)
    med = quantile(b1, 0.5) if b1 else None
    return {
        "method": "Örnek karelerde her 8. satır ve sütun (1080p ölçeğinde) boyunca temiz basamak kenarları: iki yanında 4 piksellik düzlük (oynama ≤ 4 kod), yükseklik ≥ 24 kod, aşma yok. Profil doğrusal ışığa çevrilir (nötr varsayımı), %10–90 ve %25–75 genişlikleri ara değerlemeyle. Genişlikler 1080p pikseli.",
        "frames": frames_text(m),
        "evidence": "ölçüm (genişlik); çıkarım (bulanıklık türü)",
        "n_edges": n,
        "w1090_px": spread(w1),
        "classes": {"crisp_lt_1_5": share(0.0, 1.5), "soft_1_5_4": share(1.5, 4.0), "blurred_4_16": share(4.0, 16.0), "wide_ge_16": share(16.0, 1e9)},
        "blurred": {
            "n": len(blurred),
            "w1090_px": spread(b1),
            "gaussian_sigma_px": sig(med / GAUSS_W1090_PER_SIGMA) if med else None,
            "disc_radius_px": sig(med / DISC_W1090_PER_RADIUS) if med else None,
            "shape_ratio": spread([a / b for a, b in blurred if b > 0]),
            "shape_reference": {"gaussian": SHAPE_GAUSS, "disc_bokeh": SHAPE_DISC, "box_motion": SHAPE_BOX},
            "note": "Şekil oranı = %10–90 / %25–75 genişlik. Gauss bulanıklık 1,90, disk (bokeh) 1,70, kutu (hareket bulanıklığı) 1,60. Bu bit hızında ve 8 bitte oran gürültülü; tür ayrımı çıkarımdır. Ayrı nokta ışık kaynakları (bokeh diskleri) aranmadı.",
        },
    }


def build(ref_id, src, sha):
    m = measure(src)
    # Calibrate on the film's own soft gradients: graded patches that stay
    # below white, grain-class ones first. The ramp must fit inside legal range.
    graded = [p for p in m["patches"] if p["range"] >= 2.0 and p["peak"] < 234.5]
    pool = [p for p in graded if p["class"] == "grain"] or graded or m["patches"]
    slope = quantile(sorted(math.hypot(p["gx"], p["gy"]) for p in pool), 0.5)
    half = 64.0 * slope + 8.0
    level = min(max(quantile(sorted(p["mean"] for p in pool), 0.5), 16.0 + half), 235.0 - half)
    cal = calibrate(m, level, slope)
    st = m["stream"]
    types = Counter(m["types"])
    bframes, keyint = gop_shape(m["types"], m["keys"])
    return {
        "id": ref_id,
        "schema_version": SCHEMA_VERSION,
        "source": {
            "file": "source.mp4",
            "sha256": sha,
            "codec": "%s %s" % (st["codec_name"], st.get("profile", "")),
            "width": m["w"],
            "height": m["h"],
            "fps": sig(m["fps"]),
            "frames": m["nb"],
            "duration_s": sig(m["duration"]),
            "bit_rate": int(st["bit_rate"]),
            "bits_per_pixel": sig(int(st["bit_rate"]) / (m["w"] * m["h"] * m["fps"])),
            "pix_fmt": st["pix_fmt"],
            "color": {k: st.get("color_" + k) for k in ("range", "space", "transfer", "primaries")},
            "gop": {"I": types["I"], "P": types["P"], "B": types["B"], "keyframe_interval": keyint, "max_consecutive_b": bframes},
        },
        "pipeline": {
            "tool": "references/_tools/measure_look.py",
            "ffmpeg": ffmpeg_version(),
            "colour": "Sınırlı aralık Y'CbCr, BT.709 matrisi → R'G'B'; BT.1886 EOTF (γ = 2,4, Lw = 1, Lb = 0) → görüntü-doğrusal ışık. Motorun varsayılan çıktı dönüşümünün tersi (render-mimarisi §3).",
            "luminance": "L = 0,2126 R + 0,7152 G + 0,0722 B, doğrusal",
            "overview": "%d×%d, ffmpeg area ölçekleme, Y'CbCr 4:4:4" % (m["ov_w"], OV_H),
            "full_resolution": "Ham 4:2:0 düzlemler, ölçeklemesiz (H.264 çözümü bit bit tanımlı)",
            "evidence_levels": {
                "ölçüm": "Doğrudan veriden; betik aynı girdide aynı sayıyı verir",
                "ölçüm, alt sınır": "Kaynaktaki değer en az bu kadar (codec yalnızca azaltabilir)",
                "ölçüm, üst sınır": "Kaynaktaki değer en fazla bu kadar",
                "çıkarım": "Ölçümlerden akıl yürütme ya da sentetik kalibrasyon modeli",
            },
        },
        "luminance": tone_report(m),
        "highlights": highlight_report(m),
        "neutrals": neutral_report(m),
        "grain": grain_report(m, cal),
        "banding": banding_report(m),
        "edges": edge_report(m),
    }


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("ref_dir", type=Path, help="references/<format>/<id>-<slug>")
    ap.add_argument("--source", type=Path, help="source.mp4 if it is not in ref_dir (videos live outside git)")
    ap.add_argument("--check", action="store_true", help="recompute and fail if the stored file differs")
    args = ap.parse_args()
    ref_dir = args.ref_dir.resolve()
    meta = json.loads((ref_dir / "meta.json").read_text())
    src = (args.source or ref_dir / "source.mp4").resolve()
    rel = "%s/%s/source.mp4" % (ref_dir.parent.name, ref_dir.name)
    expected = None
    for line in (ROOT / "sources.sha256").read_text().splitlines():
        parts = line.split()
        if len(parts) == 2 and parts[1] == rel:
            expected = parts[0]
    sha = sha256(src)
    if sha != expected:
        sys.exit("%s: sha256 %s does not match sources.sha256 (%s)" % (src, sha, expected))
    doc = build(meta["id"], src, sha)
    text = json.dumps(doc, ensure_ascii=False, indent=2) + "\n"
    out = ref_dir / "look-measurements.json"
    if args.check:
        if not out.exists() or out.read_text() != text:
            sys.exit("%s differs from a fresh measurement" % out)
        print("%s: reproduced" % out)
        return
    out.write_text(text)
    print("wrote %s" % out)


if __name__ == "__main__":
    main()
