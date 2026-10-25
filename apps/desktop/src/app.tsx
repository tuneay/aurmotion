// The editor's panels (tasarim-sistemi.md §9, §14.1) around the engine's surface: the title
// bar, the scenes, the inspector and the status bar, every control a packages/ui component.
// Every edit is a typed command to the shell, which writes it to the document's operation log
// and answers with the projection (ADR 0073); the panel keeps no copy of the document. The
// sidebar also holds the package's versions: name one, look at it beside the current state,
// go back to it (ADR 0094); and the director: ask it on the current state in words or with
// the feel sliders, try its suggestion branches beside the current state, take them whole or
// in part, or turn them down (ADR 0098–0099). Either side panel hides from the title bar
// (ADR 0091 §3). The
// canvas, the timeline and what opens over them (the palette, the card, tips) are the engine's
// and the shell's (ADR 0043, ADR 0068); the holes in the middle and along the bottom are under
// the surface.
import type {
  AccountView,
  CompareView,
  DirectorView,
  DocumentView,
  LayerView,
  Layout,
  MotionView,
  ParamView,
  Projection,
  PropValue,
  ReportView,
  SaveView,
  SuggestionView,
  TextPoint,
} from "@atelier/types/desktop";
import {
  Avatar,
  Button,
  Checkbox,
  EmptyState,
  Icon,
  IconButton,
  Kbd,
  type LayerRole,
  LayerRow,
  List,
  Menu,
  MenuGroup,
  MenuItem,
  MenuSeparator,
  MenuTrigger,
  Notice,
  Popover,
  Progress,
  Proof,
  SceneRow,
  SegmentedControl,
  Slider,
  StatusBar,
  StatusItem,
  StatusSpacer,
  TextArea,
  TextField,
  Toggle,
  ValueField,
  VersionRow,
} from "@atelier/ui";
import {
  type CSSProperties,
  type ReactNode,
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { setInteractionModality } from "react-aria-components";
import { cloudStatus, memberRoleName, personColor } from "./account";
import { onFocusBack, send, useLayout, useProjection } from "./bridge";
import {
  costWords,
  feelRequest,
  framesWords,
  placeWords,
  statusWords,
  stepWords,
  takeable,
  takeWords,
} from "./director";
import { around, command, type DragTarget, focusedKind, inDragRegion } from "./keys";
import { rendered } from "./latency";

const number = new Intl.NumberFormat("tr-TR", { maximumFractionDigits: 3 });
const whole = new Intl.NumberFormat("tr-TR", { maximumFractionDigits: 0 });

/**
 * The keys the panels send to the shell, by where the focus is (keys.ts); the surface has its
 * own. A key a control or an overlay handled itself is left alone.
 */
function useKeys() {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.defaultPrevented || e.isComposing) return;
      const focused = focusedKind(
        document.activeElement === document.body ? null : document.activeElement,
      );
      const sent = command(
        { key: e.key, code: e.code, shift: e.shiftKey, meta: e.metaKey },
        focused,
      );
      if (!sent) return;
      e.preventDefault();
      send(sent);
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, []);
}

/**
 * A double click on the title bar does what the system setting says (findings P2): the shell
 * reads it. Tauri's own script would always zoom, so its mouseup never sees the click.
 */
function useTitleDoubleClick() {
  useEffect(() => {
    const onUp = (e: MouseEvent) => {
      if (e.button !== 0 || e.detail !== 2) return;
      const path: DragTarget[] = e
        .composedPath()
        .filter((t): t is HTMLElement => t instanceof HTMLElement);
      if (!inDragRegion(path)) return;
      e.stopImmediatePropagation();
      send({ kind: "title_double_click" });
    };
    window.addEventListener("mouseup", onUp, true);
    return () => window.removeEventListener("mouseup", onUp, true);
  }, []);
}

/** The controls Tab stops at, in the page's order. */
function tabOrder(): HTMLElement[] {
  const all = document.querySelectorAll<HTMLElement>(
    "button, [href], input, select, textarea, [tabindex]",
  );
  return [...all].filter(
    (el) => el.tabIndex >= 0 && !el.hasAttribute("disabled") && el.getClientRects().length > 0,
  );
}

/**
 * The keyboard comes back from the surface (Tab or ⇧Tab there): the control after the
 * surface's stop, or the one before it, takes the focus and shows its ring.
 */
function useFocusBack() {
  useEffect(
    () =>
      onFocusBack((back) => {
        const stop = document.querySelector<HTMLElement>("[data-surface-stop]");
        const next = stop ? around(tabOrder(), stop, back) : null;
        setInteractionModality("keyboard");
        next?.focus();
      }),
    [],
  );
}

export function App() {
  const projection = useProjection();
  const layout = useLayout();
  useKeys();
  useFocusBack();
  useTitleDoubleClick();
  useLayoutEffect(() => rendered(projection), [projection]);
  const doc = projection.document;
  const layer = doc?.layers.find((l) => l.id === projection.edit.selected) ?? null;
  const style = {
    "--visible-width": `${layout.width}px`,
    "--visible-height": `${layout.visible_height}px`,
    "--lights-width": `${layout.lights_width}px`,
  } as CSSProperties;
  return (
    <div
      className="d-window"
      style={style}
      data-sidebar={layout.sidebar ? "shown" : "hidden"}
      data-inspector={layout.inspector ? "shown" : "hidden"}
    >
      <Titlebar projection={projection} layout={layout} />
      <Sidebar projection={projection} />
      <main className="d-canvas">
        {/* The surface's stop in the Tab order, under the surface: reaching it gives the
            keyboard to the canvas and the timeline, and gives up the page's focus so the web
            view does not hand it back here. */}
        <button
          type="button"
          className="d-surface-stop"
          data-surface-stop
          onFocus={(e) => {
            e.currentTarget.blur();
            send({ kind: "focus_surface" });
          }}
        >
          Tuval ve zaman çizelgesi
        </button>
      </main>
      <Inspector doc={doc} layer={layer} text={projection.text} />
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

function Titlebar({
  projection,
  layout,
}: {
  readonly projection: Projection;
  readonly layout: Layout;
}) {
  const doc = projection.document;
  const missing = doc?.assets.some((a) => !a.supplied) ?? false;
  return (
    // "deep": every part of the bar that is not a control moves the window (findings P1); the
    // buttons stay clicks, as Tauri's drag script leaves clickable elements alone.
    <header className="d-titlebar" data-tauri-drag-region="deep">
      <span className="d-titlebar-side">
        <span>
          <IconButton
            label={layout.sidebar ? "Kenar çubuğunu gizle" : "Kenar çubuğunu göster"}
            shortcut={["⌃", "⌘", "S"]}
            onPress={() => send({ kind: "toggle_panel", panel: "sidebar" })}
          >
            <Icon name="sidebar" />
          </IconButton>
        </span>
        <Button onPress={() => send({ kind: "open_dialog" })}>
          Aç… <Kbd keys={["⌘", "O"]} />
        </Button>
        {missing ? (
          <Button variant="ghost" onPress={() => send({ kind: "add_assets_dialog" })}>
            Varlık ekle…
          </Button>
        ) : null}
        {doc ? (
          <span>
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
          <span>
            <IconButton
              label={projection.playback.playing ? "Durdur" : "Oynat"}
              shortcut={["␣"]}
              onPress={() => send({ kind: "toggle_play" })}
            >
              <Icon name={projection.playback.playing ? "pause" : "play"} />
            </IconButton>
          </span>
        ) : null}
        <Account account={projection.account} />
        <span className="d-mirror">
          <IconButton
            label={layout.inspector ? "Özellikleri gizle" : "Özellikleri göster"}
            shortcut={["⌥", "⌘", "I"]}
            onPress={() => send({ kind: "toggle_panel", panel: "inspector" })}
          >
            <Icon name="sidebar" />
          </IconButton>
        </span>
      </span>
    </header>
  );
}

/**
 * Who is signed in (ADR 0079), at the title bar's end: a menu to sign in or sign up, the wait
 * for the browser, or the person's avatar with their organization, role and sign out. The menu
 * opens down into the inspector's column, never over the canvas.
 */
function Account({ account }: { readonly account: AccountView }) {
  switch (account.state) {
    case "unconfigured":
      return null;
    case "signing_in":
      return (
        <span className="d-account-wait">
          <span>
            {account.screen === "sign_up" ? "Tarayıcıda hesabını oluştur" : "Tarayıcıda giriş yap"}
          </span>
          <Button variant="ghost" onPress={() => send({ kind: "cancel_sign_in" })}>
            Vazgeç
          </Button>
        </span>
      );
    case "signed_out":
      return (
        <MenuTrigger>
          <Button variant="ghost">Giriş yap</Button>
          <Popover placement="bottom end">
            <Menu onAction={(key) => send({ kind: key === "sign_up" ? "sign_up" : "sign_in" })}>
              <MenuItem id="sign_in">Giriş yap…</MenuItem>
              <MenuItem id="sign_up">Hesap oluştur…</MenuItem>
            </Menu>
          </Popover>
        </MenuTrigger>
      );
    case "offline":
      return (
        <MenuTrigger>
          <Button variant="ghost">Çevrimdışı</Button>
          <Popover placement="bottom end">
            <Menu onAction={() => send({ kind: "sign_out" })}>
              <MenuItem id="sign_out">Çıkış yap</MenuItem>
            </Menu>
          </Popover>
        </MenuTrigger>
      );
    case "signed_in": {
      const org = account.organization;
      return (
        <MenuTrigger>
          <Button variant="ghost" aria-label={`Hesap: ${account.name}`}>
            <Avatar person={{ name: account.name, color: personColor(account.email) }} />
          </Button>
          <Popover placement="bottom end">
            <Menu
              disabledKeys={["email", "organization"]}
              onAction={(key) => {
                if (key === "sign_out") send({ kind: "sign_out" });
              }}
            >
              <MenuGroup title={account.name}>
                <MenuItem id="email">{account.email}</MenuItem>
                {org ? (
                  <MenuItem id="organization" textValue={org.name}>
                    {org.name} · {memberRoleName(org.role)}
                  </MenuItem>
                ) : null}
              </MenuGroup>
              <MenuSeparator />
              <MenuItem id="sign_out">Çıkış yap</MenuItem>
            </Menu>
          </Popover>
        </MenuTrigger>
      );
    }
  }
}

/** The left panel: the scenes, the package's versions (ADR 0094) or the director (ADR 0098). */
function Sidebar({ projection }: { readonly projection: Projection }) {
  const [tab, setTab] = useState<"scenes" | "versions" | "director">("scenes");
  const doc = projection.document;
  // A suggestion put beside the current state (its card's "Dal olarak dene", an answer that
  // came) shows the director: the user is looking at it.
  const trying = projection.director.suggestions.find((s) => s.trying)?.index;
  useEffect(() => {
    if (trying !== undefined) setTab("director");
  }, [trying]);
  // The palette's "Yönetmene sor" opens the director's box.
  const focus = projection.director.focus;
  useEffect(() => {
    if (focus > 0) setTab("director");
  }, [focus]);
  return (
    <aside className="d-scenes">
      {doc ? (
        <span data-probe="kenar">
          <SegmentedControl
            label="Kenar çubuğu"
            segments={[
              { id: "scenes", label: "Sahneler" },
              { id: "versions", label: "Sürümler" },
              { id: "director", label: "Yönetmen" },
            ]}
            selected={tab}
            onChange={setTab}
          />
        </span>
      ) : (
        <div className="d-head">
          <span>Sahneler</span>
        </div>
      )}
      {tab === "versions" && doc ? (
        <Versions projection={projection} />
      ) : tab === "director" && doc ? (
        <Director director={projection.director} compare={projection.compare} />
      ) : (
        <Scenes doc={doc} frame={projection.playback.frame} />
      )}
    </aside>
  );
}

/**
 * The package's versions (ADR 0094): a name for the current state, the named ones newest
 * first; choosing one puts it beside the current state on the sheet, where the curtain moves
 * between them; going back to it is one record.
 */
function Versions({ projection }: { readonly projection: Projection }) {
  const { edit, compare } = projection;
  const [name, setName] = useState("");
  if (edit.save.state !== "package") {
    return (
      <EmptyState
        title="Sürümler pakette"
        actions={
          <Button variant="primary" onPress={() => send({ kind: "save_as" })}>
            Paket olarak kaydet…
          </Button>
        }
      >
        Sürüm, günlüğün bir kaydına verilen addır. Paket olmayan belgenin günlüğü bellekte kalır.
      </EmptyState>
    );
  }
  const mark = () => {
    if (name.trim() === "") return;
    send({ kind: "name_version", name });
    setName("");
  };
  return (
    <>
      <div className="d-version-name">
        <TextField
          label="Sürüm adı"
          value={name}
          onChange={setName}
          onKeyDown={(e) => {
            if (e.key === "Enter") mark();
          }}
        />
        <Button isDisabled={name.trim() === ""} onPress={mark}>
          İşaretle
        </Button>
      </div>
      {edit.versions.length > 0 ? (
        <List
          aria-label="Sürümler"
          selectedKeys={compare?.version ? [compare.label] : []}
          onSelect={(k) => send({ kind: "compare_version", name: String(k) })}
        >
          {edit.versions.map((v) => (
            <VersionRow
              key={v.name}
              id={v.name}
              name={v.name}
              meta={`kayıt ${whole.format(v.seq)} · ${v.state.slice(0, 8)}`}
              current={v.current}
            />
          ))}
        </List>
      ) : (
        <p className="d-note">
          Adlı sürüm yok. Bu durumu adlandır; sonra ona bakar, karşılaştırır ya da dönersin.
        </p>
      )}
      {compare ? <Compare compare={compare} /> : null}
      {!compare && edit.proof.state === "ready" ? (
        <Button variant="ghost" onPress={() => send({ kind: "compare_last" })}>
          Önce/sonra: son düzenleme
        </Button>
      ) : null}
      <Button variant="ghost" onPress={() => send({ kind: "hash_report" })}>
        Hash raporu…
      </Button>
    </>
  );
}

/**
 * The director (ADR 0098–0099): click and say on the current state, the feel sliders, and the
 * suggestion branches its answers became, newest first.
 */
function Director({
  director,
  compare,
}: {
  readonly director: DirectorView;
  readonly compare: CompareView | undefined;
}) {
  const [words, setWords] = useState("");
  const [levels, setLevels] = useState({ premium: 0, energetic: 0, calm: 0 });
  const [onScene, setOnScene] = useState<"film" | "scene">("film");
  const asking = director.asking;
  const ask = () => {
    if (words.trim() === "" || asking) return;
    send({ kind: "ask_director", words });
    setWords("");
  };
  const feel = feelRequest(levels);
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (director.focus > 0) box.current?.querySelector("textarea")?.focus();
  }, [director.focus]);
  return (
    <div className="d-director" ref={box}>
      {director.off ? <Notice>{director.off}</Notice> : null}
      <p className="d-note" data-probe="yer">
        {placeWords(director.place)}
      </p>
      <TextArea
        label="Yönetmene söyle"
        placeholder="Bu kelime biraz daha geç gelsin"
        value={words}
        onChange={setWords}
        isDisabled={Boolean(director.off)}
        onKeyDown={(e) => {
          if (e.key === "Enter" && !e.shiftKey) {
            e.preventDefault();
            ask();
          }
        }}
      />
      {asking ? (
        <Asking words={asking.words} seconds={asking.seconds} />
      ) : (
        <span className="d-actions">
          <Button
            variant="primary"
            isDisabled={words.trim() === "" || Boolean(director.off)}
            onPress={ask}
          >
            Sor
          </Button>
        </span>
      )}
      {director.said ? <Notice>{director.said}</Notice> : null}
      <Group title="His" meta={onScene === "film" ? "bütün film" : director.place.scene}>
        {(["premium", "energetic", "calm"] as const).map((key) => (
          <Slider
            key={key}
            label={{ premium: "Daha premium", energetic: "Daha enerjik", calm: "Daha sakin" }[key]}
            value={levels[key]}
            minValue={0}
            maxValue={3}
            step={1}
            isDisabled={Boolean(director.off) || Boolean(asking)}
            onChange={(v) => setLevels((l) => ({ ...l, [key]: v }))}
          />
        ))}
        <p className="d-note">
          {feel.problem ??
            (feel.feels.length === 0
              ? "Bir hissi kaydır; istek yönetmene gider, cevap bir öneri dalıdır."
              : feel.feels
                  .map(
                    (f) =>
                      `${{ premium: "daha premium", energetic: "daha enerjik", calm: "daha sakin" }[f.feel]}: ${stepWords(f.steps)}`,
                  )
                  .join(" · "))}
        </p>
        <SegmentedControl
          label="Kapsam"
          segments={[
            { id: "film", label: "Bütün film" },
            { id: "scene", label: "Bu sahne" },
          ]}
          selected={onScene}
          onChange={setOnScene}
        />
        <span className="d-actions">
          <Button
            isDisabled={feel.feels.length === 0 || Boolean(asking) || Boolean(director.off)}
            onPress={() => {
              send({
                kind: "ask_feel",
                feels: feel.feels,
                scope: onScene === "film" ? "film" : director.place.scene,
              });
              setLevels({ premium: 0, energetic: 0, calm: 0 });
            }}
          >
            Öner
          </Button>
        </span>
      </Group>
      {director.suggestions.length > 0 ? (
        director.suggestions.map((s) => (
          <Suggestion key={s.index} suggestion={s} compare={compare} />
        ))
      ) : (
        <p className="d-note">
          Öneri yok. Tuvalde ya da zaman çizelgesinde bir yer seç ve ne istediğini yaz; ya da ⌘K ile
          “Yönetmene sor”.
        </p>
      )}
    </div>
  );
}

/** The request on its way: the Kutup line while the director works, and the way to stop it. */
function Asking({ words, seconds }: { readonly words: string; readonly seconds: number }) {
  const [since] = useState(() => performance.now() - seconds * 1000);
  const [now, setNow] = useState(() => performance.now());
  useEffect(() => {
    const t = setInterval(() => setNow(performance.now()), 1000);
    return () => clearInterval(t);
  }, []);
  return (
    <>
      <Progress
        label="Yönetmen çalışıyor"
        variant="ai"
        valueText={`${whole.format(Math.max(0, Math.floor((now - since) / 1000)))} sn`}
      />
      <p className="d-note">«{words}»</p>
      <span className="d-actions">
        <Button variant="ghost" onPress={() => send({ kind: "stop_asking" })}>
          Durdur
        </Button>
      </span>
    </>
  );
}

/**
 * A suggestion branch: what it is, what it cost, each change with the frames it would change
 * (measured while tried), and the ways to try it, take it whole or in part, or turn it down.
 */
function Suggestion({
  suggestion: s,
  compare,
}: {
  readonly suggestion: SuggestionView;
  readonly compare: CompareView | undefined;
}) {
  const offered = takeable(s);
  const [chosen, setChosen] = useState<number[]>(offered);
  const key = offered.join(",");
  // A change the current state comes to refuse leaves the choice.
  useEffect(() => {
    setChosen((c) => c.filter((i) => key.split(",").includes(String(i))));
  }, [key]);
  const open = s.status === "open";
  const all = framesWords(s.frames);
  const meta = [
    s.source === "critique" ? "eleştiri" : "yönetmen",
    s.alternative ? "alternatif" : null,
    statusWords(s.status),
  ]
    .filter(Boolean)
    .join(" · ");
  return (
    <Group title={s.title} meta={meta}>
      {s.ask ? <p className="d-note">«{s.ask}»</p> : null}
      {s.cost ? <p className="d-note">{costWords(s.cost)} · ölçüm, kredi değil</p> : null}
      {open && s.refused ? <Notice state="warn">{s.refused}</Notice> : null}
      {all ? (
        <p className="d-note" data-state={all.error ? "error" : undefined}>
          {all.text}
        </p>
      ) : null}
      {s.changes.map((c, i) => {
        const frames = framesWords(c.frames);
        return open ? (
          <Checkbox
            // biome-ignore lint/suspicious/noArrayIndexKey: a branch's changes never reorder
            key={i}
            isSelected={chosen.includes(i)}
            isDisabled={!offered.includes(i)}
            onChange={(on) =>
              setChosen((prev) =>
                on ? [...prev, i].sort((a, b) => a - b) : prev.filter((x) => x !== i),
              )
            }
            {...(frames ? { description: frames.text } : {})}
          >
            {c.label}
          </Checkbox>
        ) : (
          // biome-ignore lint/suspicious/noArrayIndexKey: a branch's changes never reorder
          <p key={i} className="d-note">
            {c.taken ? "alındı" : "alınmadı"}: {c.label}
          </p>
        );
      })}
      {open ? (
        <span className="d-actions">
          {s.trying ? (
            <Button variant="ghost" onPress={() => send({ kind: "close_compare" })}>
              Perdeyi kapat <Kbd keys={["esc"]} />
            </Button>
          ) : (
            <Button
              variant="ghost"
              isDisabled={Boolean(s.refused)}
              onPress={() => send({ kind: "try_suggestion", index: s.index })}
            >
              Dal olarak dene
            </Button>
          )}
          <Button
            variant="primary"
            isDisabled={
              chosen.length === 0 || Boolean(s.refused && chosen.length === offered.length)
            }
            onPress={() => send({ kind: "take_suggestion", index: s.index, changes: chosen })}
          >
            {takeWords(chosen.length, s.changes.length)}
          </Button>
          <Button
            variant="ghost"
            onPress={() => send({ kind: "reject_suggestion", index: s.index })}
          >
            Reddet
          </Button>
        </span>
      ) : null}
      {s.trying && compare ? (
        <p className="d-note">
          Perdeyi tuvalde sürükle: solda şimdi, sağda öneri. Kare kaydırıcısı zaman çizelgesidir.
        </p>
      ) : null}
    </Group>
  );
}

/** Two states on the sheet: what the hashes say, the way back, the way out. */
function Compare({ compare }: { readonly compare: CompareView }) {
  return (
    <Group title="Önce/sonra" meta={compare.label}>
      <p className="d-note">
        {compare.changed !== undefined && compare.unchanged !== undefined
          ? `${whole.format(compare.changed)} kare değişti · kalan ${whole.format(compare.unchanged)} kare aynı, hash eşit`
          : `kareler hash'leniyor · ${whole.format(compare.done)} / ${whole.format(compare.total)}`}
      </p>
      <p className="d-note">Perdeyi tuvalde sürükle: solda {compare.label}, sağda şimdi.</p>
      <span className="d-actions">
        {compare.version ? (
          <Button onPress={() => send({ kind: "restore_version", name: compare.label })}>
            Bu sürüme dön
          </Button>
        ) : null}
        <Button variant="ghost" onPress={() => send({ kind: "close_compare" })}>
          Kapat <Kbd keys={["esc"]} />
        </Button>
      </span>
    </Group>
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
    <>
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
    </>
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
  text,
}: {
  readonly doc: DocumentView | undefined;
  readonly layer: LayerView | null;
  readonly text: TextPoint | undefined;
}) {
  const [tab, setTab] = useState<"design" | "motion">("design");
  if (!doc) return <aside className="d-inspector" />;
  if (text) {
    return (
      <aside className="d-inspector">
        <NewText at={text} />
      </aside>
    );
  }
  if (!layer) {
    return (
      <aside className="d-inspector">
        <div className="d-head">
          <span>Katmanlar</span>
        </div>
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
      <div className="d-inspector-head">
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
      </div>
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
      <Group title="Kanıt">
        <p className="d-note">
          Her düzenlemeden sonra iki durumun bütün kareleri yeniden çizilir ve hash'lenir; durum
          çubuğu kaç karenin değiştiğini ve kalanların aynı kaldığını yazar.
        </p>
      </Group>
    </aside>
  );
}

/**
 * The words of a new text layer where the text tool was pressed (ADR 0093): ↵ adds it, esc
 * lets it go. Its type, color and alignment are the ones the document's text layers use most.
 */
function NewText({ at }: { readonly at: TextPoint }) {
  const [words, setWords] = useState("");
  const add = () => {
    if (words.trim() !== "") send({ kind: "insert_text", text: words });
  };
  return (
    <Group title="Yeni metin" meta={`${whole.format(at.x)}, ${whole.format(at.y)} px`}>
      <TextField
        label="Metin"
        value={words}
        onChange={setWords}
        autoFocus
        onKeyDown={(e) => {
          if (e.key === "Enter") add();
          if (e.key === "Escape") send({ kind: "cancel_text" });
        }}
      />
      <span className="d-actions">
        <Button variant="primary" isDisabled={words.trim() === ""} onPress={add}>
          Ekle
        </Button>
        <Button variant="ghost" onPress={() => send({ kind: "cancel_text" })}>
          Vazgeç <Kbd keys={["esc"]} />
        </Button>
      </span>
      <p className="d-note">
        Belgenin metin katmanlarının yazısı, rengi ve hizasıyla, sahnesini doldurarak eklenir.
      </p>
    </Group>
  );
}

/** A titled part of the inspector: a region named by its heading (findings E8). */
function Group({
  title,
  meta,
  children,
}: {
  readonly title: string;
  readonly meta?: string;
  readonly children: ReactNode;
}) {
  const id = useId();
  return (
    <section className="d-group" aria-labelledby={id}>
      <h4 id={id}>
        {title}
        {meta ? <span className="d-meta"> {meta}</span> : null}
      </h4>
      {children}
    </section>
  );
}

function Design({ doc, layer }: { readonly doc: DocumentView; readonly layer: LayerView }) {
  const names = Object.keys(layer.params).sort();
  return (
    <Group title="Özellikler" meta={layer.primitive}>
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
    </Group>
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
      <Group title="Zamanlama">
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
      </Group>
      {layer.motions.length > 0 ? (
        <Group title="Hareketler">
          {layer.motions.map((m) => (
            <MotionRow key={m.slot} layer={layer.id} motion={m} curves={curves.map((c) => c.id)} />
          ))}
        </Group>
      ) : (
        <Group title="Hareketler">
          <p className="d-note">Bu katmanın hareket niyeti yok.</p>
        </Group>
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

/** The render record behind a frame's hash, for its tooltip: the proof's detail (findings G4). */
function recordLines(shown: NonNullable<Projection["shown"]>): string {
  const r = shown.record;
  return [
    shown.hash,
    `${r.backend} · ${r.adapter}`,
    `${r.engine} · ${r.vector} · ${r.text}`,
    `${r.working_space} → ${r.output}`,
    r.os_build,
  ].join("\n");
}

/**
 * Where the log is kept (ADR 0090): a package saves each record as it is accepted; a JSON
 * document's edits stay in memory until it is saved as a package, and the JSON never changes.
 */
function Saved({ save }: { readonly save: SaveView }) {
  if (save.state === "package") {
    return (
      <StatusItem>
        <span title={`${save.name} · ${whole.format(save.versions)} adlı sürüm`}>
          pakette · kayıt {whole.format(save.written)}
        </span>
      </StatusItem>
    );
  }
  if (save.state === "memory") {
    return (
      <>
        <StatusItem {...(save.records > 0 ? { state: "warn" as const } : {})}>
          {save.records > 0
            ? `${whole.format(save.records)} düzenleme kaydedilmedi`
            : "paket değil"}
        </StatusItem>
        <Button variant="ghost" onPress={() => send({ kind: "save_as" })}>
          Paket olarak kaydet
        </Button>
      </>
    );
  }
  return null;
}

/** The hash report on its way or written (ADR 0094); the file's path behind it. */
function Reported({ report }: { readonly report: ReportView }) {
  if (report.state === "writing") {
    return (
      <StatusItem>
        hash raporu · {whole.format(report.done)} / {whole.format(report.total)} kare
      </StatusItem>
    );
  }
  if (report.state === "written") {
    const file = report.path.split("/").pop() ?? report.path;
    return (
      <StatusItem state="ok">
        <span title={report.path}>
          hash raporu yazıldı · {whole.format(report.frames)} kare, {whole.format(report.checked)}{" "}
          kanıtla aynı · {file}
        </span>
      </StatusItem>
    );
  }
  return null;
}

function Status({ projection }: { readonly projection: Projection }) {
  const { shown, document: doc, error, edit, findings } = projection;
  const { proof } = edit;
  const director = findings.filter((f) => f.source === "director").length;
  const lint = findings.filter((f) => f.source === "lint");
  const cloud = cloudStatus(projection.account);
  return (
    <StatusBar>
      {error ? (
        <StatusItem state="error">
          <span title={error.detail}>{error.text}</span>
        </StatusItem>
      ) : null}
      {error ? (
        <Button
          variant="ghost"
          onPress={() => {
            navigator.clipboard.writeText(error.detail).catch(() => undefined);
          }}
        >
          Kopyala
        </Button>
      ) : null}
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
      <Reported report={projection.report} />
      <Saved save={edit.save} />
      {cloud ? (
        <StatusItem {...(cloud.error ? { state: "error" as const } : {})}>
          <span title={cloud.detail}>{cloud.text}</span>
        </StatusItem>
      ) : null}
      {shown ? (
        <StatusItem>
          kare {whole.format(shown.frame)} ·{" "}
          <span className="d-hash" title={recordLines(shown)}>
            {shown.hash.slice(0, 12)}…
          </span>
        </StatusItem>
      ) : doc ? (
        <StatusItem>kare bekleniyor</StatusItem>
      ) : null}
    </StatusBar>
  );
}
