// The window shell the screens share: title bar, the home window's area list, status bar, and
// canvases for film posters and moving previews. Layout only; every control is a component.
import {
  createContext,
  type ReactNode,
  useCallback,
  useContext,
  useEffect,
  useLayoutEffect,
  useRef,
} from "react";
import { Icon, type IconName, Tab, TabList, Tabs, useReducedMotion } from "../../src/index";
import { drawFilm, drawPreview, prepare, readPalette } from "./draw";
import type { Doc } from "./film";

/** Bumps when the theme or motion setting changes so canvases redraw with the new colors. */
export const RedrawContext = createContext(0);

export type Area = "home" | "brand" | "library" | "export" | "account";
export type Screen = Area | "editor" | "review" | "new-film";
export type Fill = "empty" | "full" | "error";

export const AREAS: readonly { id: Area; label: string; icon: IconName }[] = [
  { id: "home", label: "Ana ekran", icon: "scenes" },
  { id: "brand", label: "Marka merkezi", icon: "shape" },
  { id: "library", label: "Kütüphane", icon: "media" },
  { id: "export", label: "Dışa aktarım", icon: "check" },
  { id: "account", label: "Hesap", icon: "comment" },
];

export function Window({
  screen,
  titlebar,
  children,
  statusbar,
}: {
  readonly screen: Screen;
  readonly titlebar: ReactNode;
  readonly children: ReactNode;
  readonly statusbar: ReactNode;
}) {
  return (
    <div className="s-window" data-screen={screen}>
      {titlebar}
      <div className="s-body">{children}</div>
      {statusbar}
    </div>
  );
}

/** 44 px: window lights, leading actions, the title in the middle, trailing actions. */
export function Titlebar({
  leading,
  title,
  subtitle,
  trailing,
}: {
  readonly leading?: ReactNode;
  readonly title: string;
  readonly subtitle?: ReactNode;
  readonly trailing?: ReactNode;
}) {
  return (
    <header className="s-titlebar">
      <span className="s-lights" aria-hidden="true">
        <i />
        <i />
        <i />
      </span>
      <span className="s-titlebar-side">{leading}</span>
      <span className="s-title">
        <b>{title}</b>
        {subtitle ? <span>{subtitle}</span> : null}
      </span>
      <span className="s-titlebar-side" data-end>
        {trailing}
      </span>
    </header>
  );
}

/** The home window's areas (urun-akisi.md §2) as a vertical tab list, 232 px like the sidebar. */
export function AreaNav({
  area,
  onChange,
  trailing,
}: {
  readonly area: Area;
  readonly onChange: (area: Area) => void;
  readonly trailing?: Partial<Record<Area, ReactNode>>;
}) {
  return (
    <nav className="s-areas">
      <Tabs
        orientation="vertical"
        selectedKey={area}
        onSelectionChange={(k) => onChange(k as Area)}
      >
        <TabList label="Alanlar">
          {AREAS.map((a) => (
            <Tab key={a.id} id={a.id} icon={<Icon name={a.icon} />} trailing={trailing?.[a.id]}>
              {a.label}
            </Tab>
          ))}
        </TabList>
      </Tabs>
    </nav>
  );
}

/** A page inside the home window: title row, then sections. */
export function Page({
  title,
  actions,
  children,
}: {
  readonly title: string;
  readonly actions?: ReactNode;
  readonly children: ReactNode;
}) {
  return (
    <main className="s-page">
      <header className="s-page-head">
        <h1>{title}</h1>
        {actions ? <span className="s-page-actions">{actions}</span> : null}
      </header>
      {children}
    </main>
  );
}

export function Section({
  title,
  actions,
  children,
}: {
  readonly title: string;
  readonly actions?: ReactNode;
  readonly children: ReactNode;
}) {
  return (
    <section className="s-section">
      <header className="s-section-head">
        <h2>{title}</h2>
        {actions}
      </header>
      {children}
    </section>
  );
}

/** Redraws a canvas when its size, the theme or `deps` change; observes its size once. */
export function useCanvas(
  draw: (ctx: CanvasRenderingContext2D, w: number, h: number) => void,
  deps: readonly unknown[],
) {
  const ref = useRef<HTMLCanvasElement>(null);
  const redraw = useContext(RedrawContext);
  const latest = useRef(draw);
  latest.current = draw;
  const paint = useCallback(() => {
    const canvas = ref.current;
    if (!canvas) return;
    const ctx = prepare(canvas);
    if (ctx) latest.current(ctx, canvas.clientWidth, canvas.clientHeight);
  }, []);
  useEffect(() => {
    const canvas = ref.current;
    if (!canvas) return;
    const observer = new ResizeObserver(paint);
    observer.observe(canvas);
    return () => observer.disconnect();
  }, [paint]);
  // biome-ignore lint/correctness/useExhaustiveDependencies: the deps are the caller's, by design.
  useLayoutEffect(paint, [paint, redraw, ...deps]);
  return ref;
}

/** A still of the film at `frame`, letterboxed; the brand's colors are the only color. */
export function Poster({
  doc,
  frame,
  label,
}: {
  readonly doc: Doc;
  readonly frame: number;
  readonly label: string;
}) {
  const ref = useCanvas(
    (ctx, w, h) => {
      const canvas = ref.current;
      if (canvas) drawFilm(ctx, w, h, doc, frame, readPalette(canvas));
    },
    [doc, frame],
  );
  return <canvas ref={ref} className="s-poster" role="img" aria-label={label} />;
}

/** A 5 s loop of a route or a motion personality; a still under reduced motion. */
export function Preview({
  variant,
  label,
  playing = true,
}: {
  readonly variant: "calm" | "bold" | "playful" | "reverse";
  readonly label: string;
  readonly playing?: boolean;
}) {
  const ref = useRef<HTMLCanvasElement>(null);
  const reduced = useReducedMotion();
  const live = playing && !reduced;
  useEffect(() => {
    const canvas = ref.current;
    if (!canvas) return;
    const start = performance.now();
    let raf = 0;
    const paint = (now: number) => {
      const ctx = prepare(canvas);
      if (ctx) {
        // A still at the moment both elements have settled.
        const t = live ? (now - start) / 1000 : 2.6;
        drawPreview(ctx, canvas.clientWidth, canvas.clientHeight, t, variant);
      }
      if (live) raf = requestAnimationFrame(paint);
    };
    raf = requestAnimationFrame(paint);
    return () => cancelAnimationFrame(raf);
  }, [variant, live]);
  return <canvas ref={ref} className="s-poster" role="img" aria-label={label} />;
}

/** A line under a stand-in saying what the engine will draw instead (ADR 0043). */
export function Placeholder({ children }: { readonly children: ReactNode }) {
  return <p className="s-placeholder">{children}</p>;
}
