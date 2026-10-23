import { StrictMode, useEffect, useState } from "react";
import { createRoot } from "react-dom/client";

type Invoke = (cmd: string, args?: Record<string, unknown>) => Promise<unknown>;

declare global {
  interface Window {
    __TAURI__?: { core: { invoke: Invoke } };
  }
}

function invoke(cmd: string, args?: Record<string, unknown>): void {
  void window.__TAURI__?.core.invoke(cmd, args);
}

function log(kind: string, data: Record<string, unknown> = {}): void {
  invoke("log_event", { kind, data: { ...data, perf: performance.now() } });
}

function targetName(target: EventTarget | null): string {
  return target instanceof HTMLElement
    ? target.dataset["name"] || target.tagName.toLowerCase()
    : "none";
}

const items = Array.from({ length: 200 }, (_, i) => `Row ${i + 1}`);

function Panel() {
  const [metrics, setMetrics] = useState({
    dpr: window.devicePixelRatio,
    size: `${window.innerWidth}×${window.innerHeight}`,
  });
  const [focus, setFocus] = useState("none");
  const [lastKey, setLastKey] = useState("none");
  const [wheels, setWheels] = useState(0);
  const [gestures, setGestures] = useState(0);
  const [popover, setPopover] = useState(false);

  useEffect(() => {
    const onResize = () => {
      const next = {
        dpr: window.devicePixelRatio,
        size: `${window.innerWidth}×${window.innerHeight}`,
      };
      setMetrics(next);
      log("resize", { dpr: next.dpr, w: window.innerWidth, h: window.innerHeight });
      // The first animation frame at the new size: how far web layout trails the native resize.
      requestAnimationFrame(() => log("raf", { w: window.innerWidth, h: window.innerHeight }));
    };
    const onFocusIn = (e: FocusEvent) => {
      setFocus(targetName(e.target));
      log("focusin", { target: targetName(e.target) });
    };
    const onFocusOut = (e: FocusEvent) => log("focusout", { target: targetName(e.target) });
    const onWindowFocus = () => log("window_focus", { focused: true });
    const onWindowBlur = () => {
      setFocus("none");
      log("window_focus", { focused: false });
    };
    const onKey = (e: KeyboardEvent) => {
      setLastKey(e.key);
      log("key", { key: e.key, target: targetName(e.target), meta: e.metaKey, repeat: e.repeat });
    };
    const onWheel = (e: WheelEvent) => {
      setWheels((n) => n + 1);
      log("wheel", { dx: e.deltaX, dy: e.deltaY, mode: e.deltaMode, ctrl: e.ctrlKey });
    };
    const onGesture = (e: Event) => {
      e.preventDefault();
      setGestures((n) => n + 1);
      log("gesture", { type: e.type, scale: (e as Event & { scale?: number }).scale ?? null });
    };

    log("ready", { dpr: window.devicePixelRatio, w: window.innerWidth, h: window.innerHeight });
    window.addEventListener("resize", onResize);
    window.addEventListener("focus", onWindowFocus);
    window.addEventListener("blur", onWindowBlur);
    document.addEventListener("focusin", onFocusIn);
    document.addEventListener("focusout", onFocusOut);
    document.addEventListener("keydown", onKey);
    document.addEventListener("wheel", onWheel, { passive: true });
    for (const type of ["gesturestart", "gesturechange", "gestureend"]) {
      document.addEventListener(type, onGesture);
    }
    return () => {
      window.removeEventListener("resize", onResize);
      window.removeEventListener("focus", onWindowFocus);
      window.removeEventListener("blur", onWindowBlur);
      document.removeEventListener("focusin", onFocusIn);
      document.removeEventListener("focusout", onFocusOut);
      document.removeEventListener("keydown", onKey);
      document.removeEventListener("wheel", onWheel);
      for (const type of ["gesturestart", "gesturechange", "gestureend"]) {
        document.removeEventListener(type, onGesture);
      }
    };
  }, []);

  return (
    <div className="panel">
      <dl className="readout">
        <dt>dpr</dt>
        <dd>{metrics.dpr}</dd>
        <dt>size</dt>
        <dd>{metrics.size}</dd>
        <dt>focus</dt>
        <dd>{focus}</dd>
        <dt>key</dt>
        <dd>{lastKey}</dd>
        <dt>wheel</dt>
        <dd>{wheels}</dd>
        <dt>gesture</dt>
        <dd>{gestures}</dd>
      </dl>
      <input data-name="text" placeholder="Type here" />
      <div className="row">
        <button type="button" data-name="focus-canvas" onClick={() => invoke("focus_canvas")}>
          Focus canvas
        </button>
        <button type="button" data-name="popover" onClick={() => setPopover((p) => !p)}>
          HTML popover
        </button>
        {popover && (
          <div className="popover" data-name="popover-body">
            An HTML popover 460 px wide. The panel is 320 px, so its left part would have to draw
            over the canvas.
          </div>
        )}
      </div>
      <select data-name="select" defaultValue="b">
        <option value="a">Native select popup: option A</option>
        <option value="b">Option B</option>
        <option value="c">Option C</option>
      </select>
      <div className="list" data-name="list">
        {items.map((item) => (
          <div key={item}>{item}</div>
        ))}
      </div>
    </div>
  );
}

const root = document.getElementById("root");
if (root) {
  createRoot(root).render(
    <StrictMode>
      <Panel />
    </StrictMode>,
  );
}
