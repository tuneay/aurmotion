#!/usr/bin/env python3
"""Summarises one viewer run log (ATELIER_DESKTOP_LOG=<file>, JSON Lines). Standard library only.

Usage: python3 -I apps/desktop/measure/analyze.py run.jsonl

Every line has `t` (seconds on the presentation clock) and `k` (its kind). `present` lines
come from the surface's presented handler: the frame shown (`n`), the clock's frame (`clock`),
the engine's render time, the upload, the draw, the acquire, `presented` (MTLDrawable.presentedTime)
and, when an input was waiting, its kind and NSEvent timestamp.
"""

import json
import sys
from collections import Counter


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


def frame_report(label, presents, fps=None):
    shown = sorted(p["presented"] for p in presents if p.get("presented", 0) > 0)
    gaps = [(b - a) * 1e3 for a, b in zip(shown, shown[1:])]
    causes = Counter(p["cause"] for p in presents)
    tx = sum(1 for p in presents if p.get("transaction"))
    print(f"  {label}: presents={len(presents)} causes={dict(causes)} transactional={tx}")
    print(f"    present interval: {stats(gaps)}")
    if fps:
        nominal = 1e3 / fps
        late = sum(1 for g in gaps if g > 1.5 * nominal)
        print(f"    intervals over 1.5 × {nominal:.1f} ms: {late}")
    render = [p["render_ms"] for p in presents if p.get("render_ms") is not None]
    upload = [p["upload_ms"] for p in presents if p.get("upload_ms") is not None]
    draw = [p["draw_ms"] for p in presents if p.get("draw_ms") is not None]
    acquire = [p["acquire_ms"] for p in presents if p.get("acquire_ms") is not None]
    print(f"    engine render (per shown frame): {stats(render)}")
    print(f"    upload: {stats(upload)}")
    print(f"    draw: {stats(draw)}")
    print(f"    nextDrawable wait: {stats(acquire)}")
    playing = [p for p in presents if p.get("playing")]
    stale = [p for p in playing if p.get("n") is not None and p.get("clock") is not None and p["n"] != p["clock"]]
    if playing:
        print(f"    presents showing a frame behind the clock: {len(stale)} of {len(playing)}")
    skipped = sum(1 for p in presents if p.get("presented", 0) <= 0)
    print(f"    presents without a presentedTime (not composited): {skipped}")


def main(path):
    events = [json.loads(line) for line in open(path, encoding="utf-8") if line.strip()]
    events.sort(key=lambda e: e["t"])
    t0 = events[0]["t"]
    presents = [e for e in events if e["k"] == "present"]
    opens = [e for e in events if e["k"] == "open"]
    fps = None
    print(f"run: {path}")
    for e in events:
        if e["k"] in ("install", "backing", "open", "shown", "script", "layout", "fatal"):
            fields = {k: v for k, v in e.items() if k not in ("t", "k")}
            print(f"  {e['k']} @{e['t'] - t0:.3f}s {fields}")
    if opens:
        frames = opens[-1]["frames"]
        print(f"  film: frames {frames}")

    # Rule 3: the window shows after the first present. The first frame is presented to a
    # hidden layer, which reports no presentedTime; the first frame on screen is the first
    # present after the show with one.
    shown = [e for e in events if e["k"] == "shown"]
    firsts = [p for p in presents if p["cause"] == "first"]
    if shown and firsts:
        first = firsts[0]
        on_screen = [p for p in presents if p.get("presented", 0) > 0 and p["t"] >= shown[0]["t"]]
        after = (
            f"first on-screen present #{on_screen[0]['frame']} @{on_screen[0]['presented'] - t0:.3f}s "
            f"({(on_screen[0]['presented'] - shown[0]['t']) * 1e3:+.1f} ms after show)"
            if on_screen
            else "no present reported a presentedTime (window occluded?)"
        )
        print(
            f"\nfirst present issued @{first['rendered'] - t0:.3f}s (hidden window); "
            f"window shown @{shown[0]['t'] - t0:.3f}s; {after}"
        )
    # The numbers are valid only while the window is on screen and key (P1's env check).
    env = [e for e in events if e["k"] == "env"]
    if env:
        bad = [e for e in env if not (e.get("visible") and e.get("active"))]
        print(f"window state samples: {len(env)}, not visible or app inactive: {len(bad)}")

    print("\nframes")
    plays = segments(events, "script", "start", "end")
    play_segs = [(a, b, s) for a, b, s in plays if s.get("stage", "").startswith("Play")]
    scrub_segs = [(a, b, s) for a, b, s in plays if s.get("stage", "").startswith("Scrub")]
    stress_segs = [(a, b, s) for a, b, s in plays if s.get("stage", "").startswith("Stress")]
    live = segments(events, "live_resize")
    playing = [p for p in presents if p.get("playing")]
    if playing:
        clocks = sorted(p["clock"] for p in playing if p.get("clock") is not None)
        if clocks and opens:
            total = opens[-1]["frames"][1] - opens[-1]["frames"][0]
            distinct = len(set(clocks))
            print(f"  playback: distinct clock frames presented {distinct} of {total} in the film")
    for i, (a, b, s) in enumerate(play_segs):
        seg = [p for p in presents if a <= p["t"] <= b]
        frame_report(f"play#{i + 1}", seg, fps)
    for i, (a, b, s) in enumerate(scrub_segs):
        seg = [p for p in presents if a <= p["t"] <= b]
        frame_report(f"scrub#{i + 1}", seg)
    for i, (a, b, s) in enumerate(stress_segs):
        seg = [p for p in presents if a <= p["t"] <= b]
        frame_report(f"stress#{i + 1}", seg)
    for i, (a, b, s) in enumerate(live):
        seg = [p for p in presents if a <= p["t"] <= b]
        frame_report(f"live_resize#{i + 1}", seg)
    idle = [p for p in presents if not any(within(p["t"], segs) for segs in (play_segs, scrub_segs, stress_segs, live))]
    frame_report("other", idle)

    print("\nweb layout lag behind native resize (web rAF at new height − native present at it)")
    for label, segs in (("stress", stress_segs), ("live_resize", live)):
        for i, (a, b, start) in enumerate(segs):
            native = sorted(
                (p["rendered"], round(p["view"][1]))
                for p in presents
                if a <= p["t"] <= b + 0.2 and p.get("rendered")
            )
            rafs = [e for e in events if e["k"] == "web_raf" and a <= e["t"] <= b + 0.2]
            lags = []
            for e in rafs:
                before = [(t, h) for t, h in native if t <= e["t"]]
                j = len(before) - 1
                while j >= 0 and before[j][1] != e["h"]:
                    j -= 1
                if j < 0:
                    continue
                while j > 0 and before[j - 1][1] == e["h"]:
                    j -= 1
                lags.append((e["t"] - before[j][0]) * 1e3)
            print(
                f"  {label}#{i + 1}: native height changes={len(native)} distinct={len({h for _, h in native})}, "
                f"web rAF={len(rafs)} distinct={len({e['h'] for e in rafs})}; lag {stats(lags)}"
            )

    # Findings G5: the processor time of each idle stage, the display link's pauses and the
    # delay of the first tick after it was let run again.
    idles = [(a, b, s) for a, b, s in plays if s.get("stage", "").startswith("Idle")]
    if idles:
        print("\nidle (display link paused while nothing moves)")
        starts = {e["t"]: e for e in events if e["k"] == "script" and e.get("phase") == "start"}
        ends = {e["t"]: e for e in events if e["k"] == "script" and e.get("phase") == "end"}
        for i, (a, b, s) in enumerate(idles):
            cpu = ends[b].get("cpu_s", 0) - starts[a].get("cpu_s", 0)
            ticks = [e for e in events if e["k"] == "link" and a <= e["t"] <= b and "first_tick_ms" in e]
            seg = [p for p in presents if a <= p["t"] <= b]
            print(
                f"  idle#{i + 1}: {b - a:.1f} s, CPU {cpu:.3f} s ({100 * cpu / (b - a):.2f} %), "
                f"presents {len(seg)}, link resumed {len(ticks)} times"
            )
        firsts = [e["first_tick_ms"] for e in events if e["k"] == "link" and "first_tick_ms" in e]
        pauses = [e for e in events if e["k"] == "link" and e.get("paused") is True]
        print(f"  pauses {len(pauses)}; first tick after a resume {stats(firsts)}")
    saves = [e["save_ms"] for e in events if e["k"] == "edit" and e.get("save_ms") is not None]
    if saves:
        print(f"\npackage: save per edit {stats(saves)}")
    for e in opens:
        print(f"open: {e.get('open_ms', 0):.1f} ms")

    # A7.3 (ADR 0093, 0094): a drag step's record, the engine's frame of the dragged state,
    # the proof of a change, a version's open and the hash report.
    edits = [e["edit_ms"] for e in events if e["k"] == "edit" and e.get("edit_ms") is not None]
    if edits:
        print(f"\nedit: record and take, per edit {stats(edits)}")
    frames = [e["ms"] for e in events if e["k"] == "drag_frame"]
    if frames:
        share = 100 * sum(1 for v in frames if v <= 16.0) / len(frames)
        print(f"drag: input to the engine's frame of its state on the sheet {stats(frames)}; ≤16 ms: {share:.1f}%")
    proofs = [e for e in events if e["k"] == "proof"]
    for e in proofs:
        print(f"proof: {e['ms']:.1f} ms for {e['frames']} frames, {e['changed']} changed ({e['label']})")
    for e in events:
        if e["k"] == "version_open":
            print(f"version open: state from the log {e['state_at_ms']:.2f} ms ({e['name']})")
        if e["k"] == "version_frame":
            print(f"version open: its frame on the sheet {e['ms']:.1f} ms after asking")
        if e["k"] == "hash_report":
            print(f"hash report: {e['frames']} frames in {e['ms']:.1f} ms, {e['checked']} checked against the proofs")

    # A7.4 (ADR 0098–0099): the director's requests, its answers as suggestion branches, a
    # suggestion tried beside the current state and its proofs, taking one.
    for e in events:
        if e["k"] == "director_ask":
            print(f"\ndirector: asked «{e['words']}» at frame {e['frame']} (layer {e.get('layer')})")
        if e["k"] == "director_answer":
            if "error" in e:
                print(f"director: no answer after {e['ms']:.0f} ms: {e['error']}")
                continue
            what = (
                f"{e.get('branches')} suggestion branches, changes {e.get('changes')}"
                if "branches" in e
                else e.get("declined") or e.get("failed") or e.get("refused")
            )
            print(
                f"director: answer {e['ms']:.0f} ms round trip (brain {e['brain_ms']:.0f} ms), "
                f"{e['calls']} calls, {e['usd']:.4f} USD list price, tokens in {e['input_tokens']} "
                f"out {e['output_tokens']} cache read {e['cache_read_tokens']} "
                f"written {e['cache_write_tokens']}: {what}"
            )
            if "branch_ms" in e:
                print(f"director: its records on branches, checked by the pipeline {e['branch_ms']:.1f} ms")
        if e["k"] == "suggestion_try":
            print(f"suggestion {e['branch']}: tried beside the current state in {e['ms']:.1f} ms")
        if e["k"] == "suggestion_proof":
            print(
                f"suggestion {e['branch']}: its proofs {e['ms']:.1f} ms after trying: "
                f"{e['changed']} changed, {e['unchanged']} the same, {e['outside']} outside; "
                f"each change alone {e['pieces']}"
            )
        if e["k"] == "edit" and e.get("moment"):
            took = f" in {e['ms']:.2f} ms" if e.get("ms") is not None else ""
            print(f"suggestion taken by the director moment{took}: {e['label']} (seq {e['seq']})")
        if e["k"] == "suggestion_reject":
            print(f"suggestion {e['branch']}: turned down")

    print("\ninput-to-photon (MTLDrawable.presentedTime − NSEvent.timestamp)")
    # An input is on screen at the first composited present from the one that drew it on. A
    # present the compositor passed over (a newer one came within its pass) shows nothing: its
    # input carries to that newer present, if it came within two 120 Hz intervals. Otherwise
    # the present was shown without a presentedTime (it happens with the refresh off) and the
    # input is not measured. Counting only inputs whose own present has a presentedTime picks
    # the fast ones (A7.3 report §4.3).
    lat = {}
    carried = 0
    unmeasured = 0
    waiting = []
    for p in sorted(presents, key=lambda p: p["frame"]):
        if waiting and p.get("rendered", 0) - waiting[0][2] > 2 / 120:
            unmeasured += len(waiting)
            waiting = []
        if p.get("input_ts"):
            waiting.append((p["input_kind"], p["input_ts"], p.get("rendered", 0)))
        if p.get("presented", 0) > 0 and waiting:
            for kind, ts, _ in waiting:
                lat.setdefault(kind, []).append((p["presented"] - ts) * 1e3)
            carried += len(waiting) - (1 if p.get("input_ts") else 0)
            waiting = []
    unmeasured += len(waiting)
    if carried or unmeasured:
        print(
            f"  inputs carried to the next present: {carried}; "
            f"not measured (shown without a presentedTime): {unmeasured}"
        )
    every = [v for vs in lat.values() for v in vs]
    for kind, values in sorted(lat.items()):
        within16 = 100 * sum(1 for v in values if v <= 16.0) / len(values)
        print(f"  {kind}: {stats(values)}; ≤16 ms: {within16:.1f}%")
    if every:
        within16 = 100 * sum(1 for v in every if v <= 16.0) / len(every)
        print(f"  all: {stats(every)}; ≤16 ms: {within16:.1f}%")


if __name__ == "__main__":
    main(sys.argv[1])
