// The design file (ADR 0042): every component in both themes, with the keyboard and under
// reduced motion. The numbers are one consistent film: 10 s at 24 fps, 240 frames; the last
// edit delayed the card 3 frames and changed frames 58 to 78 (gallery/native.tsx).
import "@atelier/tokens/tokens.css";
import "../src/ui.css";
import "./gallery.css";
import { type ReactNode, StrictMode, useCallback, useEffect, useState } from "react";
import { I18nProvider } from "react-aria-components";
import { createRoot } from "react-dom/client";
import {
  Avatar,
  AvatarGroup,
  Button,
  type CommandGroup,
  CommandPalette,
  ICON_NAMES,
  Icon,
  IconButton,
  Kbd,
  LayerRow,
  List,
  Marker,
  Menu,
  MenuGroup,
  MenuItem,
  MenuSeparator,
  MenuTrigger,
  type Person,
  Popover,
  Proof,
  SceneRow,
  SegmentedControl,
  Slider,
  StatusBar,
  StatusItem,
  StatusSpacer,
  SubmenuTrigger,
  Toggle,
  usePaletteShortcut,
  ValueField,
} from "../src/index";
import { NativeSpec } from "./native";

type Theme = "system" | "dark" | "light";
type MotionPref = "system" | "full" | "reduced";

const TUNA: Person = { name: "Tuna", color: 2 };
const ECE: Person = { name: "Ece", color: 1 };
const DENIZ: Person = { name: "Deniz", color: 3 };

const COMMANDS: readonly CommandGroup[] = [
  {
    id: "suggest",
    title: "Öneriler",
    commands: [
      { id: "delay-card", label: "Kartı 120 ms geciktir", icon: <Icon name="sparkle" /> },
      { id: "snap-logo", label: "Logoyu vuruşa yapıştır", icon: <Icon name="sparkle" /> },
    ],
  },
  {
    id: "go",
    title: "Git",
    commands: [
      { id: "scene-open", label: "Açılış sahnesi", icon: <Icon name="scenes" /> },
      { id: "export", label: "Dışa aktar", icon: <Icon name="check" />, shortcut: ["⌘", "E"] },
      { id: "undo", label: "Geri al", icon: <Icon name="undo" />, shortcut: ["⌘", "Z"] },
    ],
  },
];

function Section({ title, note, children }: { title: string; note?: string; children: ReactNode }) {
  return (
    <section className="g-section">
      <header>
        <h2>{title}</h2>
        {note ? <p>{note}</p> : null}
      </header>
      <div className="g-body">{children}</div>
    </section>
  );
}

function Thumb({ film, ink }: { film: string; ink: string }) {
  return (
    <svg viewBox="0 0 64 36" aria-hidden="true">
      <rect width="64" height="36" fill={film} />
      <rect x="6" y="9" width="26" height="4" rx="1" fill={ink} />
      <rect x="6" y="16" width="16" height="2" rx="1" fill={ink} opacity="0.6" />
    </svg>
  );
}

function Gallery() {
  const [theme, setTheme] = useState<Theme>("system");
  const [motion, setMotion] = useState<MotionPref>("system");
  const [palette, setPalette] = useState(false);
  const [last, setLast] = useState("henüz yok");
  const [x, setX] = useState(1284);
  const [y, setY] = useState(612);
  const [opacity, setOpacity] = useState(62);
  const [tab, setTab] = useState<"design" | "motion">("motion");
  const [timing, setTiming] = useState<"wrap" | "fill" | "fixed">("wrap");

  useEffect(() => {
    const root = document.documentElement;
    if (theme === "system") delete root.dataset.theme;
    else root.dataset.theme = theme;
    if (motion === "system") delete root.dataset.motion;
    else root.dataset.motion = motion;
  }, [theme, motion]);

  usePaletteShortcut(useCallback(() => setPalette(true), []));

  return (
    <main className="g-page">
      <header className="g-head">
        <h1>Bileşenler</h1>
        <p>
          React Aria'nın davranışı, token'ların görünüşü. Her bileşen iki temada, klavyeyle ve
          azaltılmış harekette çalışır. Tab ile gez; <Kbd keys={["⌘", "K"]} /> komut paletini açar.
        </p>
        <div className="g-switches">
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
        </div>
      </header>

      <Section
        title="Düğmeler"
        note="Yüzey başına tek birincil düğme. Simge düğmesinin adı ipucunda görünür."
      >
        <div className="g-row">
          <Button variant="primary">Dışa aktar</Button>
          <Button>Paylaş</Button>
          <Button variant="ghost">
            <Icon name="search" />
            Ara
          </Button>
          <Button isDisabled>Uygula</Button>
        </div>
        <div className="g-row">
          <IconButton label="Kenar çubuğu" shortcut={["⌘", "\\"]}>
            <Icon name="sidebar" />
          </IconButton>
          <IconButton label="Geri al" shortcut={["⌘", "Z"]}>
            <Icon name="undo" />
          </IconButton>
          <IconButton label="Oynat" shortcut={["␣"]}>
            <Icon name="play" />
          </IconButton>
          <IconButton label="Sahne ekle">
            <Icon name="plus" />
          </IconButton>
        </div>
      </Section>

      <Section
        title="Seçim denetimleri"
        note="Kesimli denetim, anahtar ve kaydırıcı. Ok tuşları değeri değiştirir."
      >
        <div className="g-panel">
          <SegmentedControl
            label="Özellik sekmesi"
            segments={[
              { id: "design", label: "Tasarım" },
              { id: "motion", label: "Hareket" },
            ]}
            selected={tab}
            onChange={setTab}
          />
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
          <Toggle label="Vuruşa yapıştır" defaultSelected />
          <Toggle label="Döngü" />
          <Slider
            label="Opaklık"
            value={opacity}
            onChange={setOpacity}
            minValue={0}
            maxValue={100}
            formatOptions={{ style: "unit", unit: "percent" }}
          />
        </div>
      </Section>

      <Section
        title="Değerler"
        note="Kutusuz: kutu yalnızca üstüne gelince ve düzenlerken görünür. Etiketi sürükle (⇧ ile on kat); ↑↓ adım, ↵ onay."
      >
        <div className="g-panel">
          <div className="g-pair">
            <span className="ui-row-label">Konum</span>
            <span className="g-pair-values">
              <ValueField label="x" layout="inline" value={x} onChange={setX} />
              <ValueField label="y" layout="inline" value={y} onChange={setY} />
            </span>
          </div>
          <ValueField label="Ölçek" defaultValue={100} minValue={0} unit="%" />
          <ValueField label="Döndürme" defaultValue={0} unit="°" />
          <ValueField
            label="Süre"
            defaultValue={0.5}
            step={0.05}
            minValue={0}
            unit="sn"
            formatOptions={{ minimumFractionDigits: 2 }}
          />
        </div>
      </Section>

      <Section
        title="Menü, açılır pencere, ipucu"
        note="Açılış motion.quick, kapanış motion.exit; ipucu motion.fade ile."
      >
        <div className="g-row">
          <MenuTrigger>
            <Button>
              Görünüm
              <Icon name="chevron-down" />
            </Button>
            <Popover>
              <Menu onAction={(k) => setLast(String(k))}>
                <MenuGroup title="Tuval zemini">
                  <MenuItem id="checker">Dama</MenuItem>
                  <MenuItem id="black">Siyah</MenuItem>
                  <MenuItem id="gray">%18 gri</MenuItem>
                </MenuGroup>
                <MenuSeparator />
                <MenuItem id="zoom-fit" shortcut={["⇧", "1"]}>
                  Sığdır
                </MenuItem>
                <SubmenuTrigger>
                  <MenuItem id="zoom">Yakınlaştır</MenuItem>
                  <Popover>
                    <Menu onAction={(k) => setLast(String(k))}>
                      <MenuItem id="50">%50</MenuItem>
                      <MenuItem id="100">%100</MenuItem>
                      <MenuItem id="200">%200</MenuItem>
                    </Menu>
                  </Popover>
                </SubmenuTrigger>
                <MenuItem id="delete" isDisabled>
                  Sil
                </MenuItem>
              </Menu>
            </Popover>
          </MenuTrigger>
          <span className="g-note">Son seçim: {last}</span>
        </div>
      </Section>

      <Section
        title="Satırlar"
        note="Sahne ve katman satırı. ↑↓ gez; seçim ve üstüne gelme anlıktır."
      >
        <div className="g-columns">
          <div className="g-panel g-side">
            <List aria-label="Sahneler" defaultSelectedKeys={["product"]}>
              <SceneRow
                id="open"
                name="Açılış"
                span="0:00 – 0:02"
                thumbnail={<Thumb film="#0e1726" ink="#f3ead8" />}
              />
              <SceneRow
                id="product"
                name="Ürün"
                span="0:02 – 0:06"
                thumbnail={<Thumb film="#1b1b1b" ink="#ff6a3d" />}
              />
              <SceneRow
                id="close"
                name="Kapanış"
                span="0:06 – 0:10"
                thumbnail={<Thumb film="#f3ead8" ink="#0e1726" />}
              />
            </List>
          </div>
          <div className="g-panel g-side">
            <List aria-label="Katmanlar" defaultSelectedKeys={["card"]}>
              <LayerRow id="title" name="Başlık" type="text" />
              <LayerRow id="subtitle" name="Alt başlık" type="text" />
              <LayerRow id="card" name="Ürün kartı" type="shape" />
              <LayerRow id="logo" name="Logo" type="media" />
              <LayerRow id="music" name="Müzik" type="audio" />
            </List>
          </div>
        </div>
      </Section>

      <Section
        title="Kişiler ve işaretler"
        note="Renk tek başına bilgi taşımaz: her işaretin bir biçimi ve bir ipucu vardır. Aurora yalnızca yönetmen çalışırken."
      >
        <div className="g-row">
          <AvatarGroup label="Ortak çalışanlar" people={[TUNA, ECE, DENIZ]} />
          <Avatar person={ECE} />
        </div>
        <div className="g-row">
          <Marker
            kind="director"
            message={
              <>
                <b>0:02,4</b>'te başlık ile kart aynı karede giriyor. Kartı 120 ms geciktir.
              </>
            }
          />
          <Marker kind="director" isWorking message="Yönetmen çalışıyor" />
          <Marker
            kind="warning"
            message={
              <>
                <b>0:06,1</b>'de logo vuruştan 133 ms önce giriyor.
              </>
            }
          />
          <Marker
            kind="comment"
            author={ECE}
            message={
              <>
                <b>Ece</b> · Kart biraz daha geç gelsin.
              </>
            }
          />
        </div>
      </Section>

      <Section
        title="Komut paleti"
        note="Her eylem buradan. Yazınca süzülür; ↑↓ gez, ↵ seç, esc kapat."
      >
        <div className="g-row">
          <Button onPress={() => setPalette(true)}>
            Paleti aç <Kbd keys={["⌘", "K"]} />
          </Button>
          <span className="g-note">Son komut: {last}</span>
        </div>
        <CommandPalette
          isOpen={palette}
          onOpenChange={setPalette}
          groups={COMMANDS}
          onAction={(id) => setLast(String(id))}
          placeholder="Bir şey yaz ya da yönetmene sor"
        />
      </Section>

      <Section
        title="Durum çubuğu"
        note="Kanıt her düzenlemeden sonra: değişen kareler, aynı kalanlar ve hash."
      >
        <div className="g-panel g-flush">
          <StatusBar>
            <Proof changed={21} unchanged={219} mismatched={0} onUndo={() => setLast("undo")} />
            <StatusItem state="ok">Kalite kapısı geçti</StatusItem>
            <StatusSpacer />
            <StatusItem>1.240 kredi</StatusItem>
            <StatusItem>Kaydedildi</StatusItem>
          </StatusBar>
        </div>
        <div className="g-panel g-flush">
          <StatusBar>
            <Proof changed={21} unchanged={216} mismatched={3} />
            <StatusItem state="warn">1 uyarı</StatusItem>
          </StatusBar>
        </div>
      </Section>

      <Section
        title="Simgeler"
        note="Bizim çizimimiz: 16 px ızgara, 1,5 px çizgi. Motor da aynı dosyayı okur (icons.json)."
      >
        <ul className="g-icons">
          {ICON_NAMES.map((name) => (
            <li key={name}>
              <Icon name={name} />
              <span>{name}</span>
            </li>
          ))}
        </ul>
      </Section>

      <NativeSpec />
    </main>
  );
}

const root = document.getElementById("root");
if (root) {
  createRoot(root).render(
    <StrictMode>
      <I18nProvider locale="tr-TR">
        <Gallery />
      </I18nProvider>
    </StrictMode>,
  );
}
