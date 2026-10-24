// The editor's panels (tasarim-sistemi.md §9, §14.1) around the engine's surface: the title
// bar, the scenes, the inspector and the status bar, every control a packages/ui component.
// Every edit is a typed command to the shell, which writes it to the document's operation log
// and answers with the projection (ADR 0073); the panel keeps no copy of the document. The
// canvas, the timeline and what opens over them (the palette, the card, tips) are the engine's
// and the shell's (ADR 0043, ADR 0068); the holes in the middle and along the bottom are under
// the surface.
import type {
  DocumentView,
  LayerView,
  MotionView,
  ParamView,
  Projection,
  PropValue,
} from "@atelier/types/desktop";
import {
  Button,
  EmptyState,
  Icon,
  IconButton,
  Kbd,
  type LayerRole,
  LayerRow,
  List,
  Menu,
  MenuItem,
  MenuTrigger,
  Popover,
  Proof,
  SceneRow,
  SegmentedControl,
  StatusBar,
  StatusItem,
  StatusSpacer,
  TextField,
  Toggle,
  ValueField,
} from "@atelier/ui";
import { type CSSProperties, useEffect, useLayoutEffect, useState } from "react";
import { send, useLayout, useProjection } from "./bridge";
import { rendered } from "./latency";

const number = new Intl.NumberFormat("tr-TR", { maximumFractionDigits: 3 });
const whole = new Intl.NumberFormat("tr-TR", { maximumFractionDigits: 0 });

/** The keys the panels forward while nothing in them has focus; the surface has its own. */
function useKeys() {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const key = e.key.toLowerCase();
      if (e.metaKey && key === "k") {
        e.preventDefault();
        send({ kind: "open_palette" });
        return;
      }
      if (document.activeElement && document.activeElement !== document.body) return;
      const step = e.shiftKey ? 10 : 1;
      if (e.metaKey && key === "o") send({ kind: "open_dialog" });
      else if (e.metaKey && key === "z") send({ kind: e.shiftKey ? "redo" : "undo" });
      else if (e.key === " ") send({ kind: "toggle_play" });
      else if (e.key === "ArrowLeft") send({ kind: "step", frames: -step });
      else if (e.key === "ArrowRight") send({ kind: "step", frames: step });
      else if (e.key === "Home") send({ kind: "home" });
      else if (e.key === "End") send({ kind: "end" });
      else if (e.key === "Escape") send({ kind: "select" });
      else return;
      e.preventDefault();
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, []);
}

export function App() {
  const projection = useProjection();
  const layout = useLayout();
  useKeys();
  useLayoutEffect(() => rendered(projection), [projection]);
  const doc = projection.document;
  const layer = doc?.layers.find((l) => l.id === projection.edit.selected) ?? null;
  const style = {
    "--visible-width": `${layout.width}px`,
    "--visible-height": `${layout.visible_height}px`,
    "--lights-width": `${layout.lights_width}px`,
  } as CSSProperties;
  return (
    <div className="d-window" style={style}>
      <Titlebar projection={projection} />
      <Scenes doc={doc} frame={projection.playback.frame} />
      <main className="d-canvas" aria-hidden="true" />
      <Inspector doc={doc} layer={layer} />
      <div className="d-timeline" aria-hidden="true" />
      <Status projection={projection} />
    </div>
  );
}

function filmLine(doc: DocumentView): string {
  const { film } = doc;
  const fps =
    film.fps.den === 1 ? String(film.fps.num) : number.format(film.fps.num / film.fps.den);
  return `${film.width_px} × ${film.height_px} · ${fps} fps · ${whole.format(film.end_frame - film.first_frame)} kare`;
}

function Titlebar({ projection }: { readonly projection: Projection }) {
  const doc = projection.document;
  const missing = doc?.assets.some((a) => !a.supplied) ?? false;
  return (
    <header className="d-titlebar" data-tauri-drag-region>
      <span className="d-titlebar-side">
        <Button onPress={() => send({ kind: "open_dialog" })}>
          Aç… <Kbd keys={["⌘", "O"]} />
        </Button>
        {missing ? (
          <Button variant="ghost" onPress={() => send({ kind: "add_assets_dialog" })}>
            Varlık ekle…
          </Button>
        ) : null}
        {doc ? (
          <span data-probe="geri-al">
            <IconButton
              label="Geri al"
              shortcut={["⌘", "Z"]}
              isDisabled={!projection.edit.can_undo}
              onPress={() => send({ kind: "undo" })}
            >
              <Icon name="undo" />
            </IconButton>
          </span>
        ) : null}
      </span>
      <span className="d-title">
        <b>{doc ? doc.name : "belge yok"}</b>
        {doc ? <span>{filmLine(doc)}</span> : null}
      </span>
      <span className="d-titlebar-side" data-end>
        {doc ? (
          <Button variant="ghost" onPress={() => send({ kind: "open_palette" })}>
            <Icon name="search" />
            Ara <Kbd keys={["⌘", "K"]} />
          </Button>
        ) : null}
        {doc ? (
          <span data-probe="oynat">
            <IconButton
              label={projection.playback.playing ? "Durdur" : "Oynat"}
              shortcut={["␣"]}
              onPress={() => send({ kind: "toggle_play" })}
            >
              <Icon name={projection.playback.playing ? "pause" : "play"} />
            </IconButton>
          </span>
        ) : null}
      </span>
    </header>
  );
}

function Scenes({
  doc,
  frame,
}: {
  readonly doc: DocumentView | undefined;
  readonly frame: number;
}) {
  const current =
    doc?.scenes.find((s) => frame >= s.first_frame && frame < s.end_frame) ?? doc?.scenes[0];
  return (
    <aside className="d-scenes" data-probe="sahne-sec">
      <header className="d-head">
        <span>Sahneler</span>
      </header>
      {doc ? (
        <List
          aria-label="Sahneler"
          selectedKeys={current ? [current.id] : []}
          onSelect={(k) => {
            const scene = doc.scenes.find((s) => s.id === k);
            if (scene) send({ kind: "go_to", frame: scene.first_frame });
          }}
        >
          {doc.scenes.map((s) => (
            <SceneRow
              key={s.id}
              id={s.id}
              name={s.id}
              span={s.span}
              thumbnail={
                s.thumbnail ? <img src={s.thumbnail} alt="" /> : <span className="d-thumb-wait" />
              }
            />
          ))}
        </List>
      ) : (
        <EmptyState
          title="Bir belge aç"
          actions={
            <Button variant="primary" onPress={() => send({ kind: "open_dialog" })}>
              Aç…
            </Button>
          }
        >
          Niyet belgesini ve varlık dosyalarını birlikte seç; kareleri motor çizer.
        </EmptyState>
      )}
      {doc ? (
        <p className="d-note">
          {doc.scenes[0]?.id === "film"
            ? "Bu belgede sahne düğümü yok; film tek sahne olarak listelenir."
            : "Sahneye tıklamak oynatma kafasını ilk karesine götürür."}
        </p>
      ) : null}
    </aside>
  );
}

function role(layer: LayerView): LayerRole {
  return layer.role === "text" || layer.role === "audio" || layer.role === "media"
    ? layer.role
    : "shape";
}

function roleName(layer: LayerView): string {
  switch (layer.role) {
    case "text":
      return "metin";
    case "media":
      return "medya";
    case "audio":
      return "ses";
    default:
      return "şekil";
  }
}

function prop(v: PropValue): string {
  if ("px" in v) return `${whole.format(v.px)} px`;
  if ("milli" in v) return number.format(v.milli / 1000);
  if ("mdeg" in v) return `${number.format(v.mdeg / 1000)}°`;
  if ("text" in v) return `“${v.text}”`;
  if ("int" in v) return whole.format(v.int);
  if ("bool" in v) return v.bool ? "evet" : "hayır";
  if ("enum" in v) return v.enum;
  if ("token" in v) return v.token;
  if ("asset" in v) return `varlık ${v.asset}`;
  if ("node" in v) return `düğüm ${v.node}`;
  if ("time" in v) {
    return "ms" in v.time ? `${whole.format(v.time.ms)} ms` : `${v.time.beats}/${v.time.div} vuruş`;
  }
  return v.list.map(prop).join(", ");
}

function Inspector({
  doc,
  layer,
}: {
  readonly doc: DocumentView | undefined;
  readonly layer: LayerView | null;
}) {
  const [tab, setTab] = useState<"design" | "motion">("design");
  if (!doc) return <aside className="d-inspector" />;
  if (!layer) {
    return (
      <aside className="d-inspector" data-probe="katman-sec">
        <header className="d-head">
          <span>Katmanlar</span>
        </header>
        <List
          aria-label="Katmanlar"
          selectedKeys={[]}
          onSelect={(k) => send({ kind: "select", layer: String(k) })}
        >
          {doc.layers.map((l) => (
            <LayerRow key={l.id} id={l.id} name={l.id} type={role(l)} />
          ))}
        </List>
        <p className="d-note">Bir katman seç: tuvalde tıkla ya da zaman çizelgesinde izine.</p>
      </aside>
    );
  }
  return (
    <aside className="d-inspector">
      <header className="d-inspector-head">
        <span className="d-layer-name">
          <b>{layer.id}</b> <span className="d-meta">{roleName(layer)}</span>
        </span>
        <IconButton
          label="Seçimi kaldır"
          shortcut={["esc"]}
          onPress={() => send({ kind: "select" })}
        >
          <Icon name="close" />
        </IconButton>
      </header>
      <span data-probe="sekme">
        <SegmentedControl
          label="Özellik sekmesi"
          segments={[
            { id: "design", label: "Tasarım" },
            { id: "motion", label: "Hareket" },
          ]}
          selected={tab}
          onChange={setTab}
        />
      </span>
      {tab === "design" ? <Design doc={doc} layer={layer} /> : <Motion doc={doc} layer={layer} />}
      <section className="d-group">
        <h4>Kanıt</h4>
        <p className="d-note">
          Her düzenlemeden sonra iki durumun bütün kareleri yeniden çizilir ve hash'lenir; durum
          çubuğu kaç karenin değiştiğini ve kalanların aynı kaldığını yazar.
        </p>
      </section>
    </aside>
  );
}

function Design({ doc, layer }: { readonly doc: DocumentView; readonly layer: LayerView }) {
  const names = Object.keys(layer.params).sort();
  return (
    <section className="d-group" data-probe="deger">
      <h4>
        Özellikler <span className="d-meta">{layer.primitive}</span>
      </h4>
      {names.map((name) => {
        const param = layer.params[name];
        const value = layer.props[name];
        return param && value ? (
          <PropEditor
            key={name}
            layer={layer.id}
            name={name}
            param={param}
            value={value}
            doc={doc}
          />
        ) : null;
      })}
    </section>
  );
}

/** One parameter, edited as its contract says: numbers scrub, symbols and tokens choose. */
function PropEditor({
  layer,
  name,
  param,
  value,
}: {
  readonly layer: string;
  readonly name: string;
  readonly param: ParamView;
  readonly value: PropValue;
  readonly doc: DocumentView;
}) {
  const set = (v: PropValue) => send({ kind: "set_prop", layer, prop: name, value: v });
  const bounds = {
    ...(param.min !== undefined ? { minValue: param.min } : {}),
    ...(param.max !== undefined ? { maxValue: param.max } : {}),
  };
  if ("px" in value) {
    return (
      <ValueField
        label={name}
        value={value.px}
        unit="px"
        onChange={(px) => set({ px })}
        {...bounds}
      />
    );
  }
  if ("int" in value) {
    return (
      <ValueField label={name} value={value.int} onChange={(int) => set({ int })} {...bounds} />
    );
  }
  if ("milli" in value) {
    const scaled = {
      ...(param.min !== undefined ? { minValue: param.min / 1000 } : {}),
      ...(param.max !== undefined ? { maxValue: param.max / 1000 } : {}),
    };
    return (
      <ValueField
        label={name}
        value={value.milli / 1000}
        step={0.001}
        formatOptions={{ maximumFractionDigits: 3 }}
        onChange={(v) => set({ milli: Math.round(v * 1000) })}
        {...scaled}
      />
    );
  }
  if ("mdeg" in value) {
    return (
      <ValueField
        label={name}
        value={value.mdeg / 1000}
        step={0.001}
        unit="°"
        formatOptions={{ maximumFractionDigits: 3 }}
        onChange={(v) => set({ mdeg: Math.round(v * 1000) })}
      />
    );
  }
  if ("bool" in value) {
    return <Toggle label={name} isSelected={value.bool} onChange={(on) => set({ bool: on })} />;
  }
  if ("enum" in value || "token" in value) {
    const current = "enum" in value ? value.enum : value.token;
    return (
      <div className="d-row">
        <span className="ui-row-label">{name}</span>
        <MenuTrigger>
          <Button variant="ghost">
            <span className="d-token">{current}</span>
            <Icon name="chevron-down" />
          </Button>
          <Popover placement="bottom end">
            <Menu
              selectionMode="single"
              selectedKeys={[current]}
              onSelectionChange={(keys) => {
                if (keys === "all") return;
                const [k] = keys;
                if (k === undefined) return;
                set("enum" in value ? { enum: String(k) } : { token: String(k) });
              }}
            >
              {param.options.map((o) => (
                <MenuItem key={o} id={o}>
                  {o}
                </MenuItem>
              ))}
            </Menu>
          </Popover>
        </MenuTrigger>
      </div>
    );
  }
  if ("text" in value) {
    return <TextProp label={name} value={value.text} onCommit={(text) => set({ text })} />;
  }
  return <Row label={name} value={prop(value)} />;
}

/** A text parameter: edited in place, written on ↵ or when the field lets go of the focus. */
function TextProp({
  label,
  value,
  onCommit,
}: {
  readonly label: string;
  readonly value: string;
  readonly onCommit: (text: string) => void;
}) {
  const [draft, setDraft] = useState(value);
  useEffect(() => setDraft(value), [value]);
  const commit = () => {
    if (draft !== value) onCommit(draft);
  };
  return (
    <TextField
      label={label}
      value={draft}
      onChange={setDraft}
      onBlur={commit}
      onKeyDown={(e) => {
        if (e.key === "Enter") commit();
      }}
    />
  );
}

function Motion({ doc, layer }: { readonly doc: DocumentView; readonly layer: LayerView }) {
  const curves = doc.tokens.filter((t) =>
    ["spring", "bezier", "exp_in", "linear"].includes(t.kind),
  );
  const { timing } = layer;
  return (
    <>
      <section className="d-group" data-probe="deger">
        <h4>Zamanlama</h4>
        <Row
          label="Boyut"
          value={timing.mode === "hug" ? "sar" : timing.mode === "fill" ? "doldur" : "sabit"}
        />
        {timing.mode === "fixed" && timing.duration_ms !== undefined ? (
          <ValueField
            label="Süre"
            value={timing.duration_ms}
            unit="ms"
            minValue={0}
            onChange={(ms) => send({ kind: "set_duration", node: layer.id, ms })}
          />
        ) : null}
        <Row
          label="Kareler"
          value={`${whole.format(layer.first_frame)} – ${whole.format(layer.end_frame)}`}
        />
      </section>
      {layer.motions.length > 0 ? (
        <section className="d-group" data-probe="deger">
          <h4>Hareketler</h4>
          {layer.motions.map((m) => (
            <MotionRow key={m.slot} layer={layer.id} motion={m} curves={curves.map((c) => c.id)} />
          ))}
        </section>
      ) : (
        <section className="d-group">
          <h4>Hareketler</h4>
          <p className="d-note">Bu katmanın hareket niyeti yok.</p>
        </section>
      )}
    </>
  );
}

function MotionRow({
  layer,
  motion,
  curves,
}: {
  readonly layer: string;
  readonly motion: MotionView;
  readonly curves: readonly string[];
}) {
  return (
    <>
      <div className="d-row">
        <span className="ui-row-label">
          {motion.slot} <span className="d-meta">{motion.role}</span>
        </span>
        <MenuTrigger>
          <Button variant="ghost">
            <span className="d-token">{motion.curve}</span>
            <Icon name="chevron-down" />
          </Button>
          <Popover placement="bottom end">
            <Menu
              selectionMode="single"
              selectedKeys={[motion.curve]}
              onSelectionChange={(keys) => {
                if (keys === "all") return;
                const [k] = keys;
                if (k !== undefined) {
                  send({ kind: "set_curve", layer, slot: motion.slot, curve: String(k) });
                }
              }}
            >
              {curves.map((c) => (
                <MenuItem key={c} id={c}>
                  {c}
                </MenuItem>
              ))}
            </Menu>
          </Popover>
        </MenuTrigger>
      </div>
      <Row
        label="Kareler"
        value={`${whole.format(motion.start_frame)} – ${whole.format(motion.end_frame)}${
          motion.duration_ms !== undefined ? ` · ${whole.format(motion.duration_ms)} ms` : ""
        }`}
      />
      <p className="d-note">{motion.cause}</p>
    </>
  );
}

function Row({ label, value }: { readonly label: string; readonly value: string }) {
  return (
    <div className="d-row">
      <span className="ui-row-label">{label}</span>
      <span className="d-value">{value}</span>
    </div>
  );
}

function Status({ projection }: { readonly projection: Projection }) {
  const { shown, cached, document: doc, error, edit, findings } = projection;
  const { proof } = edit;
  const director = findings.filter((f) => f.source === "director").length;
  const lint = findings.filter((f) => f.source === "lint");
  return (
    <StatusBar>
      {error ? <StatusItem state="error">{error}</StatusItem> : null}
      {proof.state === "ready" ? (
        <Proof
          changed={proof.changed}
          unchanged={proof.unchanged}
          mismatched={proof.mismatched}
          {...(edit.can_undo ? { onUndo: () => send({ kind: "undo" }) } : {})}
        />
      ) : proof.state === "computing" ? (
        <StatusItem>
          kanıt hesaplanıyor · {whole.format(proof.done)} / {whole.format(proof.total)} kare
        </StatusItem>
      ) : doc ? (
        <StatusItem>Henüz düzenleme yok</StatusItem>
      ) : null}
      {director > 0 ? <StatusItem>{whole.format(director)} yönetmen önerisi</StatusItem> : null}
      {lint.map((f) => (
        <StatusItem key={`${f.rule}-${f.frame}`} state={f.level === "error" ? "error" : "warn"}>
          {f.rule}
        </StatusItem>
      ))}
      <StatusSpacer />
      {shown ? (
        <StatusItem>
          kare {whole.format(shown.frame)} ·{" "}
          <span className="d-hash" title={shown.hash}>
            {shown.hash.slice(0, 12)}…
          </span>{" "}
          · {shown.record.backend}
        </StatusItem>
      ) : doc ? (
        <StatusItem>kare bekleniyor</StatusItem>
      ) : null}
      {doc ? (
        <StatusItem>
          {whole.format(cached.frames)} kare önbellekte · kayıt {whole.format(edit.seq)}
        </StatusItem>
      ) : null}
    </StatusBar>
  );
}
