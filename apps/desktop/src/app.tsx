// The editor's panels (tasarim-sistemi.md §9, §14.1) around the engine's surface: the title
// bar, the scenes, the inspector and the status bar, every control a packages/ui component.
// Read only in A2.6: no editing, no director. The canvas and the timeline are the engine's
// (ADR 0068); the holes in the middle and along the bottom are under its surface.
import type { DocumentView, LayerView, Projection, PropValue } from "@atelier/types/desktop";
import {
  Button,
  EmptyState,
  Icon,
  IconButton,
  Kbd,
  type LayerRole,
  LayerRow,
  List,
  SceneRow,
  StatusBar,
  StatusItem,
  StatusSpacer,
} from "@atelier/ui";
import { type CSSProperties, useEffect, useState } from "react";
import { send, useLayout, useProjection } from "./bridge";

const number = new Intl.NumberFormat("tr-TR", { maximumFractionDigits: 3 });
const whole = new Intl.NumberFormat("tr-TR", { maximumFractionDigits: 0 });

/** The keys the panels forward while nothing in them has focus; the surface has its own. */
function useKeys() {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (document.activeElement && document.activeElement !== document.body) return;
      const step = e.shiftKey ? 10 : 1;
      if (e.metaKey && e.key.toLowerCase() === "o") send({ kind: "open_dialog" });
      else if (e.key === " ") send({ kind: "toggle_play" });
      else if (e.key === "ArrowLeft") send({ kind: "step", frames: -step });
      else if (e.key === "ArrowRight") send({ kind: "step", frames: step });
      else if (e.key === "Home") send({ kind: "home" });
      else if (e.key === "End") send({ kind: "end" });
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
  const doc = projection.document;
  const [picked, setPicked] = useState<string | null>(null);
  const layer = doc?.layers.find((l) => l.id === picked) ?? doc?.layers[0] ?? null;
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
      <Inspector doc={doc} layer={layer} onPick={setPicked} />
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
      </span>
      <span className="d-title">
        <b>{doc ? doc.name : "belge yok"}</b>
        {doc ? <span>{filmLine(doc)}</span> : null}
      </span>
      <span className="d-titlebar-side" data-end>
        {doc ? (
          <IconButton
            label={projection.playback.playing ? "Durdur" : "Oynat"}
            shortcut={["␣"]}
            onPress={() => send({ kind: "toggle_play" })}
          >
            <Icon name={projection.playback.playing ? "pause" : "play"} />
          </IconButton>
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
    <aside className="d-scenes">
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

function role(primitive: string): LayerRole {
  if (primitive.startsWith("text@")) return "text";
  if (primitive.startsWith("mark@") || primitive.startsWith("solid@")) return "shape";
  return "media";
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
  onPick,
}: {
  readonly doc: DocumentView | undefined;
  readonly layer: LayerView | null;
  readonly onPick: (id: string) => void;
}) {
  return (
    <aside className="d-inspector">
      <header className="d-head">
        <span>Katmanlar</span>
      </header>
      {doc ? (
        <List
          aria-label="Katmanlar"
          selectedKeys={layer ? [layer.id] : []}
          onSelect={(k) => onPick(String(k))}
        >
          {doc.layers.map((l) => (
            <LayerRow key={l.id} id={l.id} name={l.id} type={role(l.primitive)} />
          ))}
        </List>
      ) : null}
      {layer ? (
        <>
          <section className="d-group">
            <h4>
              {layer.id} <span className="d-meta">{layer.primitive}</span>
            </h4>
            <Row
              label="Kareler"
              value={`${whole.format(layer.first_frame)} – ${whole.format(layer.end_frame)}`}
            />
            <Row label="Üst düğüm" value={layer.parent} />
            <Row label="Metin rolü" value={layer.text_role} />
          </section>
          <section className="d-group">
            <h4>Özellikler</h4>
            {Object.entries(layer.props).map(([name, value]) =>
              value ? <Row key={name} label={name} value={prop(value)} /> : null,
            )}
          </section>
          {layer.motions.length > 0 ? (
            <section className="d-group">
              <h4>Hareketler</h4>
              {layer.motions.map((m) => (
                <Row key={m.slot} label={m.slot} value={`${m.role} · ${m.curve}`} />
              ))}
            </section>
          ) : null}
          <p className="d-note">Salt okunur: düzenleme A7'de gelir.</p>
        </>
      ) : null}
    </aside>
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
  const { shown, cached, document: doc, error } = projection;
  return (
    <StatusBar>
      {error ? <StatusItem state="error">{error}</StatusItem> : null}
      {shown ? (
        <StatusItem state="ok">
          kare {whole.format(shown.frame)} ·{" "}
          <span className="d-hash" title={shown.hash}>
            {shown.hash.slice(0, 16)}…
          </span>
        </StatusItem>
      ) : (
        <StatusItem>{doc ? "kare bekleniyor" : "kare yok"}</StatusItem>
      )}
      {shown ? (
        <StatusItem>
          {shown.record.backend} · {shown.record.adapter} · {shown.record.os_build}
        </StatusItem>
      ) : null}
      {shown ? (
        <StatusItem>
          {shown.record.engine} · {shown.record.vector.split(",")[0]} ·{" "}
          {number.format(shown.render_ms)} ms
        </StatusItem>
      ) : null}
      <StatusSpacer />
      {doc ? (
        <StatusItem>
          {whole.format(cached.frames)} kare önbellekte · {whole.format(cached.bytes / 1_048_576)}{" "}
          MB
        </StatusItem>
      ) : null}
    </StatusBar>
  );
}
