// The editor (urun-akisi.md §2; tasarim-sistemi.md §9), moved from docs/prototipler/editor.html
// to the components. The canvas sheet and the timeline are canvas stand-ins (ADR 0043) and say
// so. Three of the feel prototypes live here: scrubbing, click-and-edit, and the suggestion
// branch with the director moment (§3.3). Every number in the status bar is computed by hashing
// the frames before and after an edit (film.ts).
import { motion } from "@atelier/tokens";
import { springSettleMs } from "@atelier/tokens/spring";
import { type Key, type ReactNode, useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  Avatar,
  AvatarGroup,
  Badge,
  Button,
  Checkbox,
  type CommandGroup,
  Dialog,
  Icon,
  IconButton,
  Kbd,
  List,
  Menu,
  MenuItem,
  MenuTrigger,
  Notice,
  Popover,
  Proof,
  SceneRow,
  SegmentedControl,
  Slider,
  StatusBar,
  StatusItem,
  StatusSpacer,
  Toggle,
  useReducedMotion,
  ValueField,
} from "../../src/index";
import { bezier, type RulerMarker, type TimelineState, uiSpring } from "./draw";
import {
  AVAILABLE,
  applyOps,
  CARD,
  changedFrames,
  clock,
  credits,
  type Doc,
  FILM_SPRING,
  type FilmSpring,
  FPS,
  type Layer,
  LOGO,
  msBetween,
  nearestBeat,
  OPS,
  type Op,
  PEOPLE,
  timecode,
} from "./film";
import { mark } from "./latency";
import { type Ground, Sheet, type Tool } from "./sheet";
import { type Fill, Placeholder, Poster, Titlebar, Window } from "./shell";
import { Timeline, usePlayhead } from "./timeline";

/** What a proof compares: the document before and after the last edit, and the edit's scope. */
interface Edit {
  readonly before: Doc;
  readonly after: Doc;
  /** Frames the edit meant to change; a changed frame outside them fails the proof. */
  readonly scope: readonly { readonly from: number; readonly to: number }[];
}

function proofOf(edit: Edit) {
  const changed = changedFrames(edit.before, edit.after);
  const inScope = (f: number) => edit.scope.some((r) => f >= r.from && f < r.to);
  const mismatched = changed.filter((f) => !inScope(f)).length;
  return {
    changed: changed.length,
    unchanged: edit.after.frames - changed.length,
    mismatched,
    frames: changed,
  };
}

/** A suggestion's intended scope: the layer's entry window before and after the move. */
function scopeOf(before: Doc, after: Doc, id: string) {
  const a = before.layers.find((l) => l.id === id);
  const b = after.layers.find((l) => l.id === id);
  if (!a || !b) return [];
  return [{ from: Math.min(a.from, b.from), to: Math.max(a.from, b.from) + a.entry + 1 }];
}

/** Contiguous ranges of a sorted frame list, for the change band. */
function ranges(frames: readonly number[]) {
  const out: { from: number; to: number }[] = [];
  for (const f of frames) {
    const last = out.at(-1);
    if (last && last.to === f) last.to = f + 1;
    else out.push({ from: f, to: f + 1 });
  }
  return out;
}

type Phase = "idle" | "closing" | "think" | "move" | "glow" | "proof";
interface Moment {
  readonly phase: Phase;
  readonly start: number;
  readonly ops: readonly Op[];
  readonly before: Doc;
  readonly after: Doc;
  readonly frames: readonly number[];
}

const THINK = bezier(motion.think.curve);
const SPRINGS: readonly { id: FilmSpring; label: string }[] = [
  { id: "smooth", label: "@spring.smooth" },
  { id: "snappy", label: "@spring.snappy" },
  { id: "bouncy", label: "@spring.bouncy" },
];

export interface EditorProps {
  readonly fill: Fill;
  readonly doc: Doc;
  readonly setDoc: (doc: Doc) => void;
  readonly onHome: () => void;
  readonly onReview: () => void;
  readonly onExport: () => void;
  readonly onPalette: () => void;
  /** The editor's commands for the palette, with their runner. */
  readonly onCommands: (groups: readonly CommandGroup[], run: (id: Key) => boolean) => void;
  readonly paletteQuery: string;
}

export function EditorScreen(props: EditorProps) {
  const { fill, doc, setDoc } = props;
  const reduced = useReducedMotion();
  const [history, setHistory] = useState<readonly Doc[]>([]);
  const [edit, setEdit] = useState<Edit | null>(null);
  const [scene, setScene] = useState<string>(doc.scenes[1]?.id ?? doc.scenes[0]?.id ?? "");
  const [selected, setSelected] = useState<string | null>(fill === "empty" ? null : "card");
  const [tab, setTab] = useState<"design" | "motion">("motion");
  const [timing, setTiming] = useState<"wrap" | "fill" | "fixed">("wrap");
  const [ground, setGround] = useState<Ground>("black");
  const [tool, setTool] = useState<Tool>("pointer");
  const [roleTints, setRoleTints] = useState(true);
  const [playing, setPlaying] = useState(false);
  const [applied, setApplied] = useState<ReadonlySet<string>>(new Set());
  const [card, setCard] = useState<{ marker: RulerMarker; x: number } | null>(null);
  const [branch, setBranch] = useState<{
    ops: readonly Op[];
    chosen: ReadonlySet<string>;
    frame: number;
  } | null>(null);
  const [moment, setMoment] = useState<Moment | null>(null);
  const [anim, setAnim] = useState<{
    think: TimelineState["think"];
    moving: TimelineState["moving"];
  }>({ think: undefined, moving: undefined });
  const playhead = usePlayhead(fill === "empty" ? 0 : 90);
  const cardRef = useRef<HTMLDivElement>(null);
  const timelineBox = useRef<HTMLDivElement>(null);

  // The card (a child window in the app) closes on esc, on a press outside it, and with
  // motion.exit when its suggestion is applied. The listener is added after the opening press.
  useEffect(() => {
    if (!card) return;
    const onDown = (e: PointerEvent) => {
      if (cardRef.current && !cardRef.current.contains(e.target as Node)) setCard(null);
    };
    // React flushes this effect inside the opening press's own event; listen from the next task
    // so that press does not close what it opened.
    const id = window.setTimeout(() => document.addEventListener("pointerdown", onDown), 0);
    return () => {
      window.clearTimeout(id);
      document.removeEventListener("pointerdown", onDown);
    };
  }, [card]);
  const cardLeft = (x: number) => {
    const width = timelineBox.current?.clientWidth ?? 0;
    return Math.max(0, Math.min(x - 24, width - 300 - 12));
  };

  // The error state: an edit that leaked outside its scope. The card's whole clip moved while
  // the suggestion meant only its entry, so three frames at the clip's end changed too.
  // biome-ignore lint/correctness/useExhaustiveDependencies: runs once for the error fill.
  useEffect(() => {
    if (fill !== "error") return;
    const leaked: Doc = {
      ...doc,
      layers: doc.layers.map((l) =>
        l.id === "card" ? { ...l, from: l.from + 3, to: l.to + 3 } : l,
      ),
    };
    setDoc(leaked);
    setEdit({ before: doc, after: leaked, scope: scopeOf(doc, leaked, "card") });
    setApplied(new Set(["delay-card"]));
  }, [fill]);

  /* ---------- playback ---------- */
  // biome-ignore lint/correctness/useExhaustiveDependencies: the loop reads the playhead through refs.
  useEffect(() => {
    if (!playing) return;
    let raf = 0;
    let last = performance.now();
    let acc = playhead.target.current;
    const tick = (now: number) => {
      acc += ((now - last) / 1000) * FPS;
      last = now;
      if (acc >= doc.frames) acc = 0;
      playhead.set(Math.floor(acc));
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [playing, doc.frames]);

  const frame = Math.min(doc.frames - 1, Math.max(0, Math.round(playhead.shown)));

  /* ---------- edits ---------- */
  const commit = useCallback(
    (next: Doc, scope: Edit["scope"]) => {
      setHistory((h) => [...h, doc]);
      setEdit({ before: doc, after: next, scope });
      setDoc(next);
    },
    [doc, setDoc],
  );
  // A scrub emits a value per frame; the run is one edit. Changes to the same property of the
  // same layer within half a second share one history entry, and the proof compares against the
  // document the run started from. An emit that changes nothing is dropped.
  const run = useRef<{ key: string; at: number; before: Doc } | null>(null);
  const updateLayer = (id: string, patch: Partial<Layer>) => {
    const a = doc.layers.find((l) => l.id === id);
    if (!a) return;
    const changed = { ...a, ...patch };
    if (JSON.stringify(changed) === JSON.stringify(a)) return;
    const next: Doc = { ...doc, layers: doc.layers.map((l) => (l.id === id ? changed : l)) };
    const scope = [{ from: Math.min(a.from, changed.from), to: Math.max(a.to, changed.to) + 1 }];
    const key = `${id}:${Object.keys(patch).join(",")}`;
    const now = performance.now();
    const last = run.current;
    if (last && last.key === key && now - last.at < 500) {
      run.current = { ...last, at: now };
      setEdit({ before: last.before, after: next, scope });
      setDoc(next);
      return;
    }
    run.current = { key, at: now, before: doc };
    commit(next, scope);
  };
  const undo = useCallback(() => {
    const prev = history.at(-1);
    if (!prev) return;
    setHistory((h) => h.slice(0, -1));
    setEdit({ before: doc, after: prev, scope: [{ from: 0, to: doc.frames }] });
    setDoc(prev);
    setApplied(new Set());
  }, [history, doc, setDoc]);

  /* ---------- the director moment ---------- */
  const startMoment = useCallback(
    (ops: readonly Op[]) => {
      const after = applyOps(doc, ops);
      const frames = changedFrames(doc, after);
      setBranch(null);
      setMoment({ phase: "closing", start: performance.now(), ops, before: doc, after, frames });
    },
    [doc],
  );

  // The moment's clock. The document is committed once, on entering the move phase (or the glow
  // phase under reduced motion); `committed` remembers which moment did it, since the effect
  // re-runs on every phase change and StrictMode mounts it twice.
  const committed = useRef(0);
  useEffect(() => {
    if (!moment || moment.phase === "idle" || moment.phase === "proof") return;
    let raf = 0;
    let phase: Phase = moment.phase;
    const closing = reduced ? 0 : springSettleMs(motion.exit);
    const think = reduced ? 0 : motion.think.ms;
    const move = reduced ? 0 : springSettleMs(motion.move);
    const layerOf = (op: Op) => (op.id === "delay-card" ? "card" : "logo");
    const deltas = Object.fromEntries(
      moment.ops.map((op) => {
        const a = moment.before.layers.find((l) => l.id === layerOf(op));
        const b = moment.after.layers.find((l) => l.id === a?.id);
        return [a?.id ?? op.id, (b?.from ?? 0) - (a?.from ?? 0)];
      }),
    );
    const commitOnce = () => {
      if (committed.current === moment.start) return;
      committed.current = moment.start;
      setHistory((h) => [...h, moment.before]);
      setDoc(moment.after);
      setApplied((s) => new Set([...s, ...moment.ops.map((o) => o.id)]));
    };
    const enter = (next: Phase) => {
      if (phase === next) return;
      phase = next;
      setMoment((m) => (m ? { ...m, phase: next } : m));
    };
    const tick = (now: number) => {
      const t = now - moment.start;
      if (t < closing) {
        raf = requestAnimationFrame(tick);
        return;
      }
      if (t < closing + think) {
        setCard(null);
        enter("think");
        setAnim({
          think: { progress: THINK((t - closing) / think), opacity: 1 },
          moving: undefined,
        });
        raf = requestAnimationFrame(tick);
        return;
      }
      if (t < closing + think + move) {
        const u = t - closing - think;
        setCard(null);
        commitOnce();
        enter("move");
        const p = uiSpring("move", u);
        setAnim({
          think: { progress: 1, opacity: Math.max(0, 1 - uiSpring("exit", u)) },
          moving: Object.fromEntries(Object.entries(deltas).map(([id, d]) => [id, -d * (1 - p)])),
        });
        raf = requestAnimationFrame(tick);
        return;
      }
      if (t < closing + think + move + motion.glow.ms) {
        setCard(null);
        commitOnce();
        enter("glow");
        setAnim({ think: undefined, moving: undefined });
        raf = requestAnimationFrame(tick);
        return;
      }
      commitOnce();
      enter("proof");
      setEdit({
        before: moment.before,
        after: moment.after,
        scope: moment.ops.flatMap((op) => scopeOf(moment.before, moment.after, layerOf(op))),
      });
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [moment, reduced, setDoc]);

  /* ---------- derived ---------- */
  const current = doc.scenes.find((s) => s.id === scene) ?? doc.scenes[0];
  const tracks = useMemo(
    () => doc.layers.filter((l) => l.scene === current?.id || l.scene === "film"),
    [doc.layers, current?.id],
  );
  const layer = doc.layers.find((l) => l.id === selected) ?? null;
  const cardLayer = doc.layers.find((l) => l.id === "card");
  const logoLayer = doc.layers.find((l) => l.id === "logo");
  const markers: RulerMarker[] = [];
  if (fill !== "empty") {
    if (cardLayer && !applied.has("delay-card")) {
      markers.push({
        id: "delay-card",
        kind: "director",
        frame: cardLayer.from,
        working: moment?.phase === "think",
      });
    }
    if (logoLayer && !applied.has("snap-logo") && logoLayer.from !== nearestBeat(logoLayer.from)) {
      markers.push({ id: "snap-logo", kind: "warning", frame: logoLayer.from });
    }
    markers.push({
      id: "comment-ece",
      kind: "comment",
      frame: 158,
      initial: "E",
      color: PEOPLE.ece.color,
    });
  }
  const proof = edit ? proofOf(edit) : null;
  const band: TimelineState["band"] =
    moment && (moment.phase === "glow" || moment.phase === "proof")
      ? { ranges: ranges(moment.frames), state: moment.phase === "glow" ? "glow" : "neutral" }
      : proof && proof.frames.length > 0 && !moment
        ? { ranges: ranges(proof.frames), state: "neutral" }
        : undefined;
  const openOps = OPS.filter((op) => !applied.has(op.id));

  /* ---------- commands ---------- */
  const togglePlay = useCallback(() => setPlaying((p) => !p), []);
  // biome-ignore lint/correctness/useExhaustiveDependencies: registered on every render that changes what the commands say or do.
  useEffect(() => {
    const groups: CommandGroup[] = [];
    if (openOps.length > 0) {
      groups.push({
        id: "suggest",
        title: "Öneriler",
        commands: openOps.map((op) => ({
          id: `op:${op.id}`,
          label: op.label,
          icon: <Icon name="sparkle" />,
        })),
      });
    }
    groups.push({
      id: "edit",
      title: "Düzenle",
      commands: [
        { id: "undo", label: "Geri al", icon: <Icon name="undo" />, shortcut: ["⌘", "Z"] },
        {
          id: "add-text",
          label: "Metin katmanı ekle",
          icon: <Icon name="text" />,
          shortcut: ["T"],
        },
        {
          id: "add-shape",
          label: "Şekil katmanı ekle",
          icon: <Icon name="shape" />,
          shortcut: ["R"],
        },
        { id: "delete", label: "Seçili katmanı sil", icon: <Icon name="close" />, shortcut: ["⌫"] },
      ],
    });
    groups.push({
      id: "playback",
      title: "Oynat",
      commands: [
        {
          id: "play",
          label: playing ? "Durdur" : "Oynat",
          icon: <Icon name={playing ? "pause" : "play"} />,
          shortcut: ["␣"],
        },
        { id: "start", label: "Başa dön", icon: <Icon name="start" />, shortcut: ["↖"] },
        ...markers
          .filter((m) => m.kind === "director")
          .map((m) => ({
            id: `go:${m.id}`,
            label: "Yönetmen önerisine git",
            icon: <Icon name="sparkle" />,
          })),
        { id: "review", label: "İncelemeyi aç", icon: <Icon name="comment" /> },
      ],
    });
    groups.push({
      id: "view",
      title: "Görünüm",
      commands: [
        {
          id: "tints",
          label: roleTints ? "Rol tonlarını kapat" : "Rol tonlarını aç",
          icon: <Icon name="media" />,
        },
        { id: "ground:checker", label: "Tuval zemini: dama", icon: <Icon name="shape" /> },
        { id: "ground:black", label: "Tuval zemini: siyah", icon: <Icon name="shape" /> },
        { id: "ground:white", label: "Tuval zemini: beyaz", icon: <Icon name="shape" /> },
        { id: "ground:gray", label: "Tuval zemini: %18 gri", icon: <Icon name="shape" /> },
      ],
    });
    const run = (id: Key): boolean => {
      const k = String(id);
      if (k.startsWith("op:")) {
        const op = OPS.find((o) => `op:${o.id}` === k);
        if (op) startMoment([op]);
        return true;
      }
      if (k.startsWith("go:")) {
        const m = markers.find((x) => `go:${x.id}` === k);
        if (m) {
          playhead.to(m.frame, true);
          setCard({ marker: m, x: 0 });
        }
        return true;
      }
      if (k.startsWith("ground:")) {
        setGround(k.slice(7) as Ground);
        return true;
      }
      switch (k) {
        case "undo":
          undo();
          return true;
        case "add-text":
        case "add-shape": {
          const role = k === "add-text" ? "text" : "shape";
          const id = `${role}-${doc.layers.length + 1}`;
          const from = Math.max(current?.from ?? 0, frame);
          const next: Layer = {
            id,
            name:
              role === "text"
                ? `Metin ${doc.layers.filter((l) => l.role === "text").length + 1}`
                : `Şekil ${doc.layers.filter((l) => l.role === "shape").length + 1}`,
            role,
            scene: current?.id ?? "film",
            from,
            to: current?.to ?? doc.frames,
            entry: 18,
            spring: "smooth",
            rect:
              role === "text"
                ? { x: 160, y: 800, w: 600, h: 80 }
                : { x: 760, y: 300, w: 400, h: 400 },
            travel: role === "text" ? { x: 0, y: 32 } : { x: 160, y: 0 },
          };
          commit({ ...doc, layers: [...doc.layers, next] }, [{ from, to: next.to }]);
          setSelected(id);
          return true;
        }
        case "delete":
          if (layer && layer.role !== "audio") {
            commit({ ...doc, layers: doc.layers.filter((l) => l.id !== layer.id) }, [
              { from: layer.from, to: layer.to },
            ]);
            setSelected(null);
          }
          return true;
        case "play":
          togglePlay();
          return true;
        case "start":
          playhead.to(0, true);
          return true;
        case "review":
          props.onReview();
          return true;
        case "tints":
          setRoleTints((v) => !v);
          return true;
        default:
          return false;
      }
    };
    props.onCommands(groups, run);
  }, [
    openOps.length,
    playing,
    roleTints,
    markers.length,
    doc,
    layer,
    frame,
    current?.id,
    undo,
    startMoment,
    togglePlay,
  ]);

  /* ---------- the suggestion card (a child window in the app) ---------- */
  const cardBody = (m: RulerMarker): ReactNode => {
    if (m.kind === "director") {
      const op = OPS[0];
      return (
        <>
          <span className="s-card-who">
            <Icon name="sparkle" /> Yönetmen
          </span>
          <p>
            <b>{clock(CARD.from)}</b>'te başlık ile kart aynı karede giriyor. Kartı{" "}
            <b>{msBetween(0, 3)} ms</b> geciktir; göz önce başlığı okur.
          </p>
          <span className="s-card-acts">
            <Button variant="primary" autoFocus onPress={() => startMoment(op ? [op] : [])}>
              Uygula
            </Button>
            <Button
              onPress={() =>
                setBranch({
                  ops: OPS,
                  chosen: new Set(OPS.map((o) => o.id)),
                  frame: CARD.from + 10,
                })
              }
            >
              Dal olarak dene
            </Button>
            <span className="s-spacer" />
            <Button variant="ghost" onPress={() => setCard(null)}>
              Geç
            </Button>
          </span>
        </>
      );
    }
    if (m.kind === "warning") {
      const op = OPS[1];
      const late = logoLayer ? msBetween(nearestBeat(logoLayer.from), logoLayer.from) : 0;
      return (
        <>
          <span className="s-card-who">
            <Icon name="warning" /> Uyarı
          </span>
          <p>
            <b>{clock(LOGO.from)}</b>'de logo vuruştan <b>{late} ms</b> sonra giriyor. En yakın
            vuruş <b>{clock(nearestBeat(LOGO.from))}</b>.
          </p>
          <span className="s-card-acts">
            <Button variant="primary" autoFocus onPress={() => startMoment(op ? [op] : [])}>
              Vuruşa yapıştır
            </Button>
            <span className="s-spacer" />
            <Button variant="ghost" onPress={() => setCard(null)}>
              Geç
            </Button>
          </span>
        </>
      );
    }
    return (
      <>
        <span className="s-card-who">
          <Avatar person={PEOPLE.ece} /> {PEOPLE.ece.name} · {clock(m.frame)}
        </span>
        <p>Kapanışta logo biraz daha uzun kalsın mı?</p>
        <span className="s-card-acts">
          <Button autoFocus onPress={props.onReview}>
            İncelemede aç
          </Button>
          <span className="s-spacer" />
          <Button variant="ghost" onPress={() => setCard(null)}>
            Kapat
          </Button>
        </span>
      </>
    );
  };

  const branchDoc = branch
    ? applyOps(
        doc,
        branch.ops.filter((o) => branch.chosen.has(o.id)),
      )
    : doc;
  const branchChanges = branch
    ? branch.ops.map((op) => ({ op, frames: changedFrames(doc, applyOps(doc, [op])).length }))
    : [];
  const branchAll = branch ? changedFrames(doc, branchDoc) : [];

  /* ---------- layout ---------- */
  const titlebar = (
    <Titlebar
      leading={
        <>
          <IconButton label="Ana ekran" shortcut={["⌘", "⇧", "H"]} onPress={props.onHome}>
            <Icon name="sidebar" />
          </IconButton>
          <IconButton
            label="Geri al"
            shortcut={["⌘", "Z"]}
            onPress={undo}
            isDisabled={history.length === 0}
          >
            <Icon name="undo" />
          </IconButton>
        </>
      }
      title={doc.title}
      subtitle={
        <MenuTrigger>
          <Button
            variant="ghost"
            data-probe="surum-menusu"
            onPressStart={(e) => mark("sürüm menüsü", e as unknown as { timeStamp: number })}
          >
            sürüm {doc.version}
            <Icon name="chevron-down" />
          </Button>
          <Popover>
            <Menu onAction={(k) => (k === "review" ? props.onReview() : undefined)}>
              <MenuItem id="tree">Sürüm ağacı</MenuItem>
              <MenuItem id="compare">Sürüm 11 ile karşılaştır</MenuItem>
              <MenuItem id="review">İncelemeye gönder</MenuItem>
            </Menu>
          </Popover>
        </MenuTrigger>
      }
      trailing={
        <>
          <Button variant="ghost" onPress={props.onPalette} data-probe="palet-ac">
            <Icon name="search" />
            Ara <Kbd keys={["⌘", "K"]} />
          </Button>
          <AvatarGroup label="Ortak çalışanlar" people={[PEOPLE.tuna, PEOPLE.ece]} />
          <Button onPress={props.onReview}>Paylaş</Button>
          <Button variant="primary" onPress={props.onExport}>
            Dışa aktar
          </Button>
        </>
      }
    />
  );

  const statusbar = (
    <StatusBar>
      {proof ? (
        <Proof
          changed={proof.changed}
          unchanged={proof.unchanged}
          mismatched={proof.mismatched}
          onUndo={undo}
        />
      ) : (
        <StatusItem>Henüz düzenleme yok</StatusItem>
      )}
      {fill === "error" ? (
        <StatusItem state="error">Kalite kapısı: çekim 2 L3'ün altında</StatusItem>
      ) : fill === "full" ? (
        <StatusItem state="ok">Kalite kapısı geçti</StatusItem>
      ) : null}
      <StatusSpacer />
      <StatusItem>{credits.format(AVAILABLE)} kredi</StatusItem>
      <StatusItem>{history.length > 0 || moment ? "Kaydedildi" : "Değişiklik yok"}</StatusItem>
    </StatusBar>
  );

  return (
    <Window screen="editor" titlebar={titlebar} statusbar={statusbar}>
      <div className="s-editor">
        <aside className="s-scenes">
          <header className="s-scenes-head">
            <span>Sahneler</span>
            <IconButton label="Sahne ekle">
              <Icon name="plus" />
            </IconButton>
          </header>
          {doc.scenes.length > 0 ? (
            <List
              aria-label="Sahneler"
              selectedKeys={current ? [current.id] : []}
              onSelect={(k) => {
                mark("sahne seç");
                const s = doc.scenes.find((x) => x.id === k);
                if (s) {
                  setScene(s.id);
                  playhead.to(s.from, true);
                }
              }}
            >
              {doc.scenes.map((s) => (
                <SceneRow
                  key={s.id}
                  id={s.id}
                  name={s.name}
                  span={`${clock(s.from).slice(0, -2)} – ${clock(s.to).slice(0, -2)}`}
                  thumbnail={
                    <Poster
                      doc={doc}
                      frame={Math.min(s.to - 1, s.from + 30)}
                      label={`${s.name} karesi`}
                    />
                  }
                />
              ))}
            </List>
          ) : null}
          <p className="s-note s-scenes-note">
            {fill === "empty"
              ? "Boş proje. Yeni film akışı sahneleri hikâye sözleşmesinden kurar; buradan da ⌘K ile katman eklenebilir."
              : "Yönetmen bu sahneleri hikâye sözleşmesinden kurdu."}
          </p>
        </aside>

        <section className="s-center">
          {fill === "error" ? (
            <Notice
              state="error"
              action={
                <Button variant="ghost" onPress={undo}>
                  Geri al
                </Button>
              }
            >
              Son düzenleme kapsam dışında 3 kareyi değiştirdi; kanıt sağlanamadı. Çekim 2, L3'ün
              altında olduğu için gösterilmiyor ve yeniden üretiliyor.
            </Notice>
          ) : null}
          <Sheet
            doc={doc}
            frame={frame}
            selected={selected}
            onSelect={(id) => setSelected(id)}
            ground={ground}
            onGround={setGround}
            tool={tool}
            onTool={setTool}
          />
          <Placeholder>
            Tuval ve zaman çizelgesi yer tutucudur (canvas 2D); uygulamada ikisini de motor çizer,
            araç hapı, kart ve ipuçları alt penceredir (ADR 0043).
          </Placeholder>
        </section>

        <aside className="s-inspector">
          {layer ? (
            <>
              <header className="s-inspector-head">
                <span>
                  <b>{layer.name}</b> <span className="s-role">{roleName(layer.role)}</span>
                </span>
                <SegmentedControl
                  label="Özellik sekmesi"
                  segments={[
                    { id: "design", label: "Tasarım" },
                    { id: "motion", label: "Hareket" },
                  ]}
                  selected={tab}
                  onChange={(t) => {
                    mark("özellik sekmesi");
                    setTab(t);
                  }}
                />
              </header>
              {tab === "design" ? (
                <section className="s-group">
                  <h4>Dönüşüm</h4>
                  <div className="s-pair">
                    <span className="ui-row-label">Konum</span>
                    <span className="s-pair-values" data-probe="deger-surukle">
                      <ValueField
                        label="x"
                        layout="inline"
                        value={layer.rect.x}
                        step={1}
                        onChange={(x) => updateLayer(layer.id, { rect: { ...layer.rect, x } })}
                      />
                      <ValueField
                        label="y"
                        layout="inline"
                        value={layer.rect.y}
                        step={1}
                        onChange={(y) => updateLayer(layer.id, { rect: { ...layer.rect, y } })}
                      />
                    </span>
                  </div>
                  <div className="s-pair">
                    <span className="ui-row-label">Boyut</span>
                    <span className="s-pair-values">
                      <ValueField
                        label="g"
                        layout="inline"
                        value={layer.rect.w}
                        minValue={8}
                        onChange={(w) => updateLayer(layer.id, { rect: { ...layer.rect, w } })}
                      />
                      <ValueField
                        label="y"
                        layout="inline"
                        value={layer.rect.h}
                        minValue={8}
                        onChange={(h) => updateLayer(layer.id, { rect: { ...layer.rect, h } })}
                      />
                    </span>
                  </div>
                </section>
              ) : (
                <>
                  <section className="s-group">
                    <h4>
                      Giriş
                      <IconButton label="Daha fazla">
                        <Icon name="more" />
                      </IconButton>
                    </h4>
                    <div className="s-row">
                      <span className="ui-row-label">Yay</span>
                      <MenuTrigger>
                        <Button variant="ghost" data-probe="yay-menusu">
                          <span className="s-token">
                            {SPRINGS.find((s) => s.id === layer.spring)?.label}
                          </span>
                          <Icon name="chevron-down" />
                        </Button>
                        <Popover>
                          <Menu
                            selectionMode="single"
                            selectedKeys={[layer.spring]}
                            onSelectionChange={(keys) => {
                              if (keys === "all") return;
                              const [k] = keys;
                              if (k) updateLayer(layer.id, { spring: k as FilmSpring });
                            }}
                          >
                            {SPRINGS.map((s) => (
                              <MenuItem key={s.id} id={s.id} textValue={s.label}>
                                {s.label}
                                <span className="ui-row-meta">
                                  {" "}
                                  T {String(FILM_SPRING[s.id].response).replace(".", ",")} sn · b{" "}
                                  {String(FILM_SPRING[s.id].bounce).replace(".", ",")}
                                </span>
                              </MenuItem>
                            ))}
                          </Menu>
                        </Popover>
                      </MenuTrigger>
                    </div>
                    <ValueField
                      label="Başlangıç"
                      value={layer.from}
                      minValue={current?.from ?? 0}
                      maxValue={layer.to - 1}
                      unit="kare"
                      onChange={(from) => updateLayer(layer.id, { from })}
                    />
                    <ValueField
                      label="Süre"
                      value={layer.entry}
                      minValue={0}
                      maxValue={layer.to - layer.from}
                      unit="kare"
                      onChange={(entry) => updateLayer(layer.id, { entry })}
                    />
                    <div className="s-row">
                      <span className="ui-row-label">Zaman</span>
                      <span className="s-value-text">
                        {clock(layer.from)} · {timecode(layer.from)}
                      </span>
                    </div>
                  </section>
                  <section className="s-group">
                    <h4>Zamanlama</h4>
                    <div className="s-row">
                      <span className="ui-row-label">Boyut</span>
                      <SegmentedControl
                        label="Zamanlama"
                        segments={[
                          { id: "wrap", label: "Sar" },
                          { id: "fill", label: "Doldur" },
                          { id: "fixed", label: "Sabit" },
                        ]}
                        selected={timing}
                        onChange={setTiming}
                      />
                    </div>
                    <Toggle
                      label="Vuruşa yapıştır"
                      isSelected={layer.from === nearestBeat(layer.from)}
                      onChange={(on) => {
                        if (on) updateLayer(layer.id, { from: nearestBeat(layer.from) });
                      }}
                    />
                  </section>
                </>
              )}
              <section className="s-group">
                <h4>Kanıt</h4>
                <p className="s-note">
                  Her düzenlemeden sonra kareler yeniden hash'lenir; durum çubuğu kaç karenin
                  değiştiğini ve kalanların aynı kaldığını yazar.
                </p>
              </section>
            </>
          ) : (
            <div className="s-group">
              <h4>Özellikler</h4>
              <p className="s-note">
                {fill === "empty"
                  ? "Henüz katman yok. ⌘K ile metin ya da şekil katmanı ekle."
                  : "Bir katman seç: tuvalde tıkla ya da zaman çizelgesinde izine."}
              </p>
            </div>
          )}
        </aside>

        <section className="s-tl" aria-label="Zaman çizelgesi" ref={timelineBox}>
          <div className="s-transport">
            <IconButton label="Başa dön" onPress={() => playhead.to(0, true)}>
              <Icon name="start" />
            </IconButton>
            <IconButton
              label={playing ? "Durdur" : "Oynat"}
              shortcut={["␣"]}
              onPress={togglePlay}
              data-probe="oynat"
            >
              <Icon name={playing ? "pause" : "play"} />
            </IconButton>
            <span className="s-timecode">
              {timecode(frame)} <span>/ {timecode(doc.frames)}</span>
            </span>
            <span className="s-spacer" />
            {applied.size > 0 || proof ? <Badge>{history.length} düzenleme</Badge> : null}
            <Toggle label="Rol tonları" isSelected={roleTints} onChange={setRoleTints} />
          </div>
          <div className="s-tl-canvas" data-card={card?.marker.id}>
            <Timeline
              doc={doc}
              tracks={tracks}
              selected={selected}
              frame={playhead.shown}
              onScrubStart={() => {
                setPlaying(false);
                playhead.start();
              }}
              onScrub={(f, immediate) => playhead.to(f, immediate)}
              onSelectLayer={(id) => setSelected(id)}
              onMarker={(m, x) => {
                playhead.to(m.frame, true);
                setCard({ marker: m, x });
              }}
              onTogglePlay={togglePlay}
              markers={markers}
              band={band}
              think={anim.think}
              moving={anim.moving}
              roleTints={roleTints}
            />
            {card ? (
              <div
                ref={cardRef}
                className="s-card"
                role="dialog"
                aria-label={
                  card.marker.kind === "director"
                    ? "Yönetmen önerisi"
                    : card.marker.kind === "warning"
                      ? "Uyarı"
                      : "Yorum"
                }
                data-exiting={moment?.phase === "closing" || undefined}
                style={{ left: cardLeft(card.x) }}
                onKeyDown={(e) => {
                  if (e.key === "Escape") {
                    e.stopPropagation();
                    setCard(null);
                  }
                }}
              >
                {cardBody(card.marker)}
              </div>
            ) : null}
          </div>
        </section>
      </div>

      <Dialog
        isOpen={branch !== null}
        onOpenChange={(open) => {
          if (!open) setBranch(null);
        }}
        title="Öneri dalı · yönetmen"
        size="wide"
        actions={
          branch ? (
            <>
              <Button variant="ghost" onPress={() => setBranch(null)}>
                Reddet
              </Button>
              <Button
                isDisabled={branch.chosen.size === 0 || branch.chosen.size === branch.ops.length}
                onPress={() => startMoment(branch.ops.filter((o) => branch.chosen.has(o.id)))}
              >
                Seçilenleri al
              </Button>
              <Button variant="primary" onPress={() => startMoment(branch.ops)} autoFocus>
                Kabul et
              </Button>
            </>
          ) : null
        }
      >
        {branch ? (
          <div className="s-branch">
            <div className="s-branch-sheets">
              <figure>
                <Sheet
                  doc={doc}
                  frame={branch.frame}
                  selected={null}
                  ground="black"
                  showSelection={false}
                  interactive={false}
                />
                <figcaption>Şampiyon · sürüm {doc.version}</figcaption>
              </figure>
              <figure>
                <Sheet
                  doc={branchDoc}
                  frame={branch.frame}
                  selected={null}
                  ground="black"
                  showSelection={false}
                  interactive={false}
                />
                <figcaption>Dal · {branch.chosen.size} değişiklik</figcaption>
              </figure>
            </div>
            <Slider
              label="Kare"
              value={branch.frame}
              minValue={0}
              maxValue={doc.frames - 1}
              onChange={(f) => setBranch({ ...branch, frame: f })}
              formatOptions={{ maximumFractionDigits: 0 }}
            />
            <div className="s-branch-ops">
              {branchChanges.map(({ op, frames }) => (
                <Checkbox
                  key={op.id}
                  isSelected={branch.chosen.has(op.id)}
                  onChange={(on) => {
                    const chosen = new Set(branch.chosen);
                    if (on) chosen.add(op.id);
                    else chosen.delete(op.id);
                    setBranch({ ...branch, chosen });
                  }}
                  description={`${op.why} ${frames} kare değişir.`}
                >
                  {op.label}
                </Checkbox>
              ))}
            </div>
            <p className="s-note">
              Seçili değişikliklerle {branchAll.length} kare değişir; kalan{" "}
              {doc.frames - branchAll.length} karenin hash'i aynı kalır. Kabul edince yönetmen anı
              oynar ve kanıt durum çubuğuna yazılır.
            </p>
          </div>
        ) : null}
      </Dialog>
    </Window>
  );
}

function roleName(role: Layer["role"]): string {
  switch (role) {
    case "text":
      return "metin";
    case "shape":
      return "şekil";
    case "media":
      return "medya";
    default:
      return "ses";
  }
}
