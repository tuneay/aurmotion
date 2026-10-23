#!/usr/bin/env python3
"""Summarises one P1 run log (runs/<stamp>.jsonl). Standard library only.

Usage: python3 -I analyze.py runs/<stamp>.jsonl
"""

import json
import sys
from collections import Counter

FRAME_120 = 1 / 120


def pct(values, p):
    if not values:
        return float("nan")
    s = sorted(values)
    k = min(len(s) - 1, max(0, round(p / 100 * (len(s) - 1))))
    return s[k]


def stats(values, unit="ms"):
    if not values:
        return "n=0"
    return (
        f"n={len(values)} p50={pct(values, 50):.2f}{unit} p95={pct(values, 95):.2f}{unit} "
        f"p99={pct(values, 99):.2f}{unit} max={max(values):.2f}{unit}"
    )


def segments(events, kind, start_key="start", end_key="end"):
    """[(t0, t1, start_event)] for paired start/end events of one kind."""
    out, open_ = [], None
    for e in events:
        if e["k"] != kind:
            continue
        if e.get("phase") == start_key:
            open_ = e
        elif e.get("phase") == end_key and open_ is not None:
            out.append((open_["t"], e["t"], open_))
            open_ = None
    return out


def within(t, segs):
    return any(t0 <= t <= t1 for t0, t1, _ in segs)


def frame_report(label, presents):
    shown = sorted(p["presented"] for p in presents if p["presented"] > 0)
    dropped = sum(1 for p in presents if p["presented"] <= 0)
    gaps = [(b - a) * 1e3 for a, b in zip(shown, shown[1:])]
    late = sum(1 for g in gaps if g > 1.5 * FRAME_120 * 1e3)
    causes = Counter(p["cause"] for p in presents)
    tx = sum(1 for p in presents if p["transaction"])
    acquire = [p["acquire_ms"] for p in presents]
    print(f"  {label}: presents={len(presents)} dropped={dropped} causes={dict(causes)} transactional={tx}")
    print(f"    present interval: {stats(gaps)}; >12.5 ms: {late}")
    print(f"    nextDrawable wait: {stats(acquire)}")
    on_screen = [p for p in presents if p["presented"] > 0 and p.get("target")]
    if on_screen:
        after_render = [(p["presented"] - p["rendered"]) * 1e3 for p in on_screen]
        after_target = [(p["presented"] - p["target"]) / FRAME_120 for p in on_screen]
        print(f"    render -> on screen: {stats(after_render)}")
        print(f"    on screen vs display-link target: {stats(after_target, ' frames')}")


def main(path):
    events = [json.loads(line) for line in open(path, encoding="utf-8") if line.strip()]
    events.sort(key=lambda e: e["t"])
    t0 = events[0]["t"]
    presents = [e for e in events if e["k"] == "present"]
    stress = segments(events, "stress")
    live = segments(events, "live_resize")

    print(f"run: {path}")
    for e in events:
        if e["k"] in ("install", "backing", "web_ready"):
            fields = {k: v for k, v in e.items() if k not in ("t", "k", "perf")}
            print(f"  {e['k']} @{e['t'] - t0:.2f}s {fields}")

    print("\nframes")
    idle = [p for p in presents if not within(p["t"], stress) and not within(p["t"], live)]
    frame_report("idle", idle)
    for i, (a, b, start) in enumerate(stress):
        seg = [p for p in presents if a <= p["t"] <= b]
        frame_report(f"stress#{i + 1} sync={start.get('sync')}", seg)
    for i, (a, b, start) in enumerate(live):
        seg = [p for p in presents if a <= p["t"] <= b]
        frame_report(f"live_resize#{i + 1} sync={start.get('sync')}", seg)

    print("\nweb layout lag behind native resize (web rAF at new height - native render at it)")
    for label, segs in (("stress", stress), ("live_resize", live)):
        for i, (a, b, start) in enumerate(segs):
            native = sorted(
                (p["rendered"], round(p["view"][1]))
                for p in presents
                if a <= p["t"] <= b + 0.2 and p.get("rendered")
            )
            rafs = [e for e in events if e["k"] == "web_raf" and a <= e["t"] <= b + 0.2]
            lags = []
            for e in rafs:
                # The native frame that first showed this height, in the run of frames
                # that ends just before the web frame.
                before = [(t, h) for t, h in native if t <= e["t"]]
                j = len(before) - 1
                while j >= 0 and before[j][1] != e["h"]:
                    j -= 1
                if j < 0:
                    continue
                while j > 0 and before[j - 1][1] == e["h"]:
                    j -= 1
                lags.append((e["t"] - before[j][0]) * 1e3)
            native_heights = len({h for _, h in native})
            web_heights = len({e["h"] for e in rafs})
            print(
                f"  {label}#{i + 1} sync={start.get('sync')}: native height changes={len(native)} "
                f"distinct={native_heights}, web rAF={len(rafs)} distinct={web_heights}; lag {stats(lags)}"
            )

    print("\ninput-to-photon (MTLDrawable.presentedTime - NSEvent.timestamp)")
    lat = {}
    for p in presents:
        if p.get("input_ts") and p["presented"] > 0:
            lat.setdefault(p["input_kind"], []).append((p["presented"] - p["input_ts"]) * 1e3)
    every = [v for vs in lat.values() for v in vs]
    for kind, values in sorted(lat.items()):
        within16 = 100 * sum(1 for v in values if v <= 16.0) / len(values)
        print(f"  {kind}: {stats(values)}; <=16 ms: {within16:.1f}%")
    if every:
        within16 = 100 * sum(1 for v in every if v <= 16.0) / len(every)
        print(f"  all: {stats(every)}; <=16 ms: {within16:.1f}%")

    print("\ntrackpad and wheel")
    scroll = [e for e in events if e["k"] == "native_scroll"]
    print(
        f"  native scroll: n={len(scroll)} precise={sum(e['precise'] for e in scroll)} "
        f"phases={dict(Counter(e['phase'] for e in scroll))} "
        f"momentum={dict(Counter(e['momentum'] for e in scroll))}"
    )
    mag = [e for e in events if e["k"] == "native_magnify"]
    print(f"  native magnify: n={len(mag)} phases={dict(Counter(e['phase'] for e in mag))}")
    web_wheel = [e for e in events if e["k"] == "web_wheel"]
    print(f"  web wheel: n={len(web_wheel)} ctrl(pinch)={sum(bool(e['ctrl']) for e in web_wheel)}")
    gest = Counter(e["type"] for e in events if e["k"] == "web_gesture")
    print(f"  web gesture events: {dict(gest)}")

    print("\nfocus and keyboard timeline")
    shown = {
        "native_focus",
        "native_mouse",
        "native_key",
        "native_context_menu",
        "focus_canvas_request",
        "web_focusin",
        "web_focusout",
        "web_window_focus",
        "web_key",
    }
    last = None
    for e in events:
        if e["k"] not in shown:
            continue
        fields = {
            k: v
            for k, v in e.items()
            if k in ("focused", "type", "key", "target", "ok", "cmd", "meta", "repeat")
        }
        line = f"{e['k']} {fields}"
        if line != last:
            print(f"  {e['t'] - t0:8.3f}s {line}")
        last = line


if __name__ == "__main__":
    main(sys.argv[1])
