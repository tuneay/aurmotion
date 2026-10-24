// The screens page's application (A6.5): seven screens in both themes with their empty, full
// and error states, the five feel prototypes, and the latency probe. The window is drawn at
// 1280 × 800 and scaled to fit; every number inside it comes from film.ts.
import {
  type CSSProperties,
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import type { Key } from "react-aria-components";
import {
  Button,
  type CommandGroup,
  CommandPalette,
  Dialog,
  Icon,
  Kbd,
  Notice,
  SegmentedControl,
  StatusBar,
  StatusItem,
  StatusSpacer,
  Table,
  Toggle,
  usePaletteShortcut,
} from "../../src/index";
import { AccountScreen } from "./account";
import { BrandScreen } from "./brand";
import { EditorScreen } from "./editor";
import { ExportScreen } from "./export";
import { AVAILABLE, BRAND, credits, DOC, type Doc, PEOPLE } from "./film";
import { type Brief, HomeScreen } from "./home";
import { clear, mark, observeEventTiming, stats, subscribe } from "./latency";
import { LibraryScreen } from "./library";
import { NewFilmFlow } from "./new-film";
import { ReviewScreen } from "./review";
import {
  AREAS,
  type Area,
  AreaNav,
  type Fill,
  RedrawContext,
  type Screen,
  Titlebar,
  Window,
} from "./shell";

type Theme = "system" | "dark" | "light";
type MotionPref = "system" | "full" | "reduced";

const WINDOW = { w: 1280, h: 800 } as const;

const SCREENS: readonly { id: Screen; label: string }[] = [
  ...AREAS.map((a) => ({ id: a.id as Screen, label: a.label })),
  { id: "editor", label: "Editör" },
  { id: "review", label: "İnceleme" },
  { id: "new-film", label: "Yeni film" },
];

const EMPTY_DOC: Doc = {
  title: "Yeni proje",
  version: 1,
  frames: DOC.frames,
  scenes: [{ id: "one", name: "Sahne 1", from: 0, to: DOC.frames }],
  layers: [],
};

const DEFAULT_BRIEF: Brief = {
  text: "Kuzey'in lansman filmi: her kare kanıtla gelir",
  format: "launch",
  seconds: 10,
  aspect: "16:9",
};

function useStageScale(fit: boolean) {
  const ref = useRef<HTMLDivElement>(null);
  const [scale, setScale] = useState(1);
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    const measure = () => setScale(fit ? Math.min(1, el.clientWidth / WINDOW.w) : 1);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, [fit]);
  return { ref, scale };
}

function LatencyPanel({
  isOpen,
  onOpenChange,
}: {
  readonly isOpen: boolean;
  readonly onOpenChange: (o: boolean) => void;
}) {
  const [, force] = useState(0);
  useEffect(() => subscribe(() => force((n) => n + 1)), []);
  const rows = stats();
  const ms = (v: number) => `${v.toFixed(1).replace(".", ",")} ms`;
  return (
    <Dialog
      isOpen={isOpen}
      onOpenChange={onOpenChange}
      title="Panel gecikmesi"
      size="wide"
      actions={
        <>
          <Button variant="ghost" onPress={clear}>
            Temizle
          </Button>
          <Button onPress={() => onOpenChange(false)}>Kapat</Button>
        </>
      }
    >
      <p>
        Bütçe 100 ms (teknoloji-yigini.md §4.2). "tarayıcı" satırları Event Timing API'nin girdiden
        sonraki boyamaya ölçtüğü süredir (8 ms'lik adımlarla); "ui" satırları işleyicinin başından
        boyamadan sonraki ilk göreve. Her ikisi gerçek girdiyle dolar; sentetik olay sayılmaz.
      </p>
      <Table
        label="Gecikme ölçümleri"
        columns={[
          { id: "probe", label: "Etkileşim" },
          { id: "n", label: "n", align: "end" },
          { id: "p50", label: "p50", align: "end" },
          { id: "p95", label: "p95", align: "end" },
          { id: "max", label: "en çok", align: "end" },
        ]}
        rows={rows.map((r) => ({
          id: r.probe,
          cells: [r.probe, String(r.n), ms(r.p50), ms(r.p95), ms(r.max)],
        }))}
      />
      {rows.length === 0 ? (
        <p>Henüz ölçüm yok. Pencerede tıkla ve yaz; ölçümler burada toplanır.</p>
      ) : null}
    </Dialog>
  );
}

export function App() {
  const [screen, setScreen] = useState<Screen>("home");
  const [fill, setFill] = useState<Fill>("full");
  const [theme, setTheme] = useState<Theme>("system");
  const [motion, setMotion] = useState<MotionPref>("system");
  const [fitStage, setFitStage] = useState(true);
  const [redraw, setRedraw] = useState(0);
  const [palette, setPalette] = useState(false);
  const [query, setQuery] = useState("");
  const [latency, setLatency] = useState(false);
  const [doc, setDoc] = useState<Doc>(DOC);
  const [brief, setBrief] = useState<{ brief: Brief; startedAt: number }>({
    brief: DEFAULT_BRIEF,
    startedAt: Date.now(),
  });
  const [toast, setToast] = useState<string | null>(null);
  const editorCommands = useRef<{ groups: readonly CommandGroup[]; run: (id: Key) => boolean }>({
    groups: [],
    run: () => false,
  });
  const [, bump] = useState(0);
  const { ref: stageRef, scale } = useStageScale(fitStage);

  useEffect(() => {
    observeEventTiming();
  }, []);

  useEffect(() => {
    const root = document.documentElement;
    if (theme === "system") delete root.dataset.theme;
    else root.dataset.theme = theme;
    if (motion === "system") delete root.dataset.motion;
    else root.dataset.motion = motion;
    // Canvases read their colors from the computed style; give them a tick to repaint.
    const id = requestAnimationFrame(() => setRedraw((n) => n + 1));
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    const onChange = () => setRedraw((n) => n + 1);
    media.addEventListener("change", onChange);
    return () => {
      cancelAnimationFrame(id);
      media.removeEventListener("change", onChange);
    };
  }, [theme, motion]);

  // Each state is its own document; switching resets the editor.
  useEffect(() => {
    setDoc(fill === "empty" ? EMPTY_DOC : DOC);
  }, [fill]);

  useEffect(() => {
    if (!toast) return;
    const id = window.setTimeout(() => setToast(null), 4000);
    return () => window.clearTimeout(id);
  }, [toast]);

  const openPalette = useCallback(() => {
    mark("komut paleti aç");
    setPalette(true);
  }, []);
  usePaletteShortcut(openPalette);

  const go = useCallback((s: Screen) => setScreen(s), []);
  const startFilm = (b: Brief) => {
    setBrief({ brief: b, startedAt: Date.now() });
    setScreen("new-film");
  };

  const groups = useMemo<readonly CommandGroup[]>(() => {
    const out: CommandGroup[] = [];
    const q = query.trim();
    if (q.length > 0) {
      out.push({
        id: "director",
        title: "Yönetmen",
        commands: [{ id: `ask:${q}`, label: `Yönetmene sor: ${q}`, icon: <Icon name="sparkle" /> }],
      });
    }
    if (screen === "editor") out.push(...editorCommands.current.groups);
    out.push({
      id: "go",
      title: "Git",
      commands: SCREENS.filter((s) => s.id !== screen && s.id !== "new-film").map((s) => ({
        id: `go:${s.id}`,
        label: s.label,
        icon: (
          <Icon
            name={
              s.id === "editor"
                ? "scenes"
                : s.id === "review"
                  ? "comment"
                  : (AREAS.find((a) => a.id === s.id)?.icon ?? "scenes")
            }
          />
        ),
        ...(s.id === "home" ? { shortcut: ["⌘", "⇧", "H"] } : {}),
      })),
    });
    out.push({
      id: "theme",
      title: "Görünüm",
      commands: [
        { id: "theme:dark", label: "Koyu tema", icon: <Icon name="media" /> },
        { id: "theme:light", label: "Açık tema", icon: <Icon name="media" /> },
        { id: "theme:system", label: "Sistem teması", icon: <Icon name="media" /> },
        { id: "latency", label: "Gecikme ölçümlerini göster", icon: <Icon name="check" /> },
      ],
    });
    return out;
  }, [query, screen]);

  const onAction = (id: Key) => {
    const k = String(id);
    if (k.startsWith("ask:")) {
      setToast(
        `Yönetmen soruyu aldı: "${k.slice(4)}". Yanıt ve öneri dalı A4'ün işidir; burada yalnızca giriş.`,
      );
      return;
    }
    if (k.startsWith("go:")) {
      mark(`git: ${k.slice(3)}`);
      go(k.slice(3) as Screen);
      return;
    }
    if (k.startsWith("theme:")) {
      setTheme(k.slice(6) as Theme);
      return;
    }
    if (k === "latency") {
      setLatency(true);
      return;
    }
    if (screen === "editor") editorCommands.current.run(id);
  };

  const areaWindow = (area: Area, content: React.ReactNode) => (
    <Window
      screen={area}
      titlebar={
        <Titlebar
          title={`${BRAND.name} · çalışma alanı`}
          subtitle={BRAND.note}
          trailing={
            <Button variant="ghost" onPress={openPalette} data-probe="palet-ac">
              <Icon name="search" />
              Ara <Kbd keys={["⌘", "K"]} />
            </Button>
          }
        />
      }
      statusbar={
        <StatusBar>
          {fill === "error" ? (
            <StatusItem state="warn">Çevrimdışı; değişiklikler cihazda</StatusItem>
          ) : (
            <StatusItem state="ok">Eşitlendi</StatusItem>
          )}
          <StatusSpacer />
          <StatusItem>{credits.format(AVAILABLE)} kredi kullanılabilir</StatusItem>
          <StatusItem>{PEOPLE.tuna.name}</StatusItem>
        </StatusBar>
      }
    >
      <div className="s-home">
        <AreaNav area={area} onChange={go} />
        {content}
      </div>
    </Window>
  );

  let view: React.ReactNode;
  switch (screen) {
    case "home":
      view = areaWindow(
        "home",
        <HomeScreen
          fill={fill}
          onOpenProject={() => go("editor")}
          onStart={startFilm}
          onBrand={() => go("brand")}
        />,
      );
      break;
    case "brand":
      view = areaWindow("brand", <BrandScreen fill={fill} />);
      break;
    case "library":
      view = areaWindow("library", <LibraryScreen fill={fill} />);
      break;
    case "export":
      view = areaWindow("export", <ExportScreen fill={fill} />);
      break;
    case "account":
      view = areaWindow("account", <AccountScreen fill={fill} />);
      break;
    case "editor":
      view = (
        <EditorScreen
          fill={fill}
          doc={doc}
          setDoc={setDoc}
          onHome={() => go("home")}
          onReview={() => go("review")}
          onExport={() => go("export")}
          onPalette={openPalette}
          paletteQuery={query}
          onCommands={(g, run) => {
            editorCommands.current = { groups: g, run };
            bump((n) => n + 1);
          }}
        />
      );
      break;
    case "review":
      view = <ReviewScreen fill={fill} doc={doc} onBack={() => go("editor")} />;
      break;
    case "new-film":
      view = (
        <NewFilmFlow
          brief={brief.brief}
          startedAt={brief.startedAt}
          onCancel={() => go("home")}
          onDone={() => {
            setToast(
              `Üretim başladı; ${credits.format(620)} kredi rezerve edildi. Çekimler L3'ü geçtikçe dolar.`,
            );
            go("editor");
          }}
        />
      );
      break;
    default:
      view = null;
  }

  return (
    <RedrawContext.Provider value={redraw}>
      <div className="s-dev">
        <div className="s-dev-row">
          <SegmentedControl label="Ekran" segments={SCREENS} selected={screen} onChange={go} />
          <SegmentedControl
            label="Durum"
            segments={[
              { id: "empty", label: "Boş" },
              { id: "full", label: "Dolu" },
              { id: "error", label: "Hata" },
            ]}
            selected={fill}
            onChange={setFill}
          />
        </div>
        <div className="s-dev-row">
          <SegmentedControl
            label="Tema"
            segments={[
              { id: "system", label: "Sistem" },
              { id: "dark", label: "Koyu" },
              { id: "light", label: "Açık" },
            ]}
            selected={theme}
            onChange={setTheme}
          />
          <SegmentedControl
            label="Hareket"
            segments={[
              { id: "system", label: "Sistem" },
              { id: "full", label: "Tam" },
              { id: "reduced", label: "Azaltılmış" },
            ]}
            selected={motion}
            onChange={setMotion}
          />
          <Toggle label="Pencereyi sığdır" isSelected={fitStage} onChange={setFitStage} />
          <Button variant="ghost" onPress={() => setLatency(true)}>
            Gecikme ölçümleri
          </Button>
          <span className="s-dev-note">
            Örnek veri: marka, proje ve kişiler örnektir; kareler, süreler, vuruşlar ve hash'ler
            modelden hesaplanır. Pencere {WINDOW.w} × {WINDOW.h}.
          </span>
        </div>
      </div>
      <div
        className="s-stage"
        ref={stageRef}
        style={
          {
            "--stage-w": `${WINDOW.w}px`,
            "--stage-h": `${WINDOW.h}px`,
            "--stage-scale": scale,
          } as CSSProperties
        }
      >
        <div className="s-scaled">
          {view}
          {toast ? (
            <div className="s-toast">
              <Notice
                action={
                  <Button variant="ghost" onPress={() => setToast(null)}>
                    Kapat
                  </Button>
                }
              >
                {toast}
              </Notice>
            </div>
          ) : null}
          <CommandPalette
            isOpen={palette}
            onOpenChange={(open) => {
              setPalette(open);
              if (!open) setQuery("");
            }}
            groups={groups}
            onAction={onAction}
            onQueryChange={setQuery}
            placeholder="Bir komut, ekran ya da yönetmene bir soru"
          />
          <LatencyPanel isOpen={latency} onOpenChange={setLatency} />
        </div>
      </div>
    </RedrawContext.Provider>
  );
}
