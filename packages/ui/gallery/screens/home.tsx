// The home screen (urun-akisi.md §2): the "new film" entry with the app icon's corner light,
// recent projects as film frames, the brands, and the credit state. §5.3: medium color, all of
// it the films' and the brand's own.
import { type Key, useState } from "react";
import {
  Badge,
  Button,
  EmptyState,
  Icon,
  Notice,
  SegmentedControl,
  Swatch,
  TextArea,
  Tile,
  TileGrid,
  ValueField,
} from "../../src/index";
import { BRAND, credits, ESTIMATE, FPS, PROJECTS } from "./film";
import { mark } from "./latency";
import { type Fill, Poster, Section } from "./shell";

export type Format = "explainer" | "launch" | "feature" | "ad";
export type Aspect = "16:9" | "9:16" | "1:1";

export interface Brief {
  readonly text: string;
  readonly format: Format;
  readonly seconds: number;
  readonly aspect: Aspect;
}

export const FORMATS: readonly { id: Format; label: string }[] = [
  { id: "explainer", label: "Açıklayıcı" },
  { id: "launch", label: "Lansman" },
  { id: "feature", label: "Özellik" },
  { id: "ad", label: "Kısa reklam" },
];

const EXAMPLES = [
  "Kuzey'in paylaşım özelliğini 20 saniyede anlat",
  "Yeni sürüm için 10 saniyelik lansman filmi",
  "Karşılama akışını gösteren dikey bir reklam",
];

/** The one entry: a brief, its format, length and aspect, and the estimate before any spend. */
export function Composer({
  onStart,
  initial,
}: {
  readonly onStart: (brief: Brief) => void;
  readonly initial?: string;
}) {
  const [text, setText] = useState(initial ?? "");
  const [format, setFormat] = useState<Format>("launch");
  const [seconds, setSeconds] = useState(10);
  const [aspect, setAspect] = useState<Aspect>("16:9");
  const ready = text.trim().length > 0;
  return (
    <section className="s-composer" aria-label="Yeni film">
      <TextArea
        label="Ne anlatmak istiyorsun?"
        labelHidden
        size="query"
        placeholder="Ne anlatmak istiyorsun?"
        value={text}
        onChange={setText}
        rows={2}
      />
      <div className="s-composer-row">
        <SegmentedControl
          label="Format"
          segments={FORMATS}
          selected={format}
          onChange={setFormat}
        />
        <ValueField
          label="Süre"
          value={seconds}
          onChange={setSeconds}
          minValue={5}
          maxValue={90}
          step={5}
          unit="sn"
          layout="inline"
        />
        <SegmentedControl
          label="Oran"
          segments={[
            { id: "16:9", label: "16:9" },
            { id: "9:16", label: "9:16" },
            { id: "1:1", label: "1:1" },
          ]}
          selected={aspect}
          onChange={setAspect}
        />
        <span className="s-spacer" />
        <Button variant="ghost">
          <Icon name="media" />
          Beğendiğin bir video göster
        </Button>
        <Button
          variant="primary"
          isDisabled={!ready}
          data-probe="rotalari-uret"
          onPress={(e) => {
            mark("yeni film: rotaları üret", e as unknown as { timeStamp: number });
            onStart({ text: text.trim(), format, seconds, aspect });
          }}
        >
          Rotaları üret · {credits.format(ESTIMATE.routes)} kredi
        </Button>
      </div>
      {!ready ? (
        <div className="s-examples">
          <span className="ui-row-label">Örnek:</span>
          {EXAMPLES.map((ex) => (
            <Button key={ex} variant="ghost" onPress={() => setText(ex)}>
              {ex}
            </Button>
          ))}
        </div>
      ) : null}
    </section>
  );
}

export function HomeScreen({
  fill,
  onOpenProject,
  onStart,
  onBrand,
}: {
  readonly fill: Fill;
  readonly onOpenProject: (id: Key) => void;
  readonly onStart: (brief: Brief) => void;
  readonly onBrand: () => void;
}) {
  if (fill === "empty") {
    return (
      <main className="s-page">
        <EmptyState title="İlk filmini anlat">
          Bir cümle yeter. Üç rota hareketli önizlemeyle gelir; kredi yalnızca seçtiğin rotada
          harcanır. Marka kiti yoksa yönetmen önce onu çıkarır.
        </EmptyState>
        <Composer onStart={onStart} />
        <Section title="Marka">
          <Notice action={<Button onPress={onBrand}>Markanı kur</Button>}>
            Henüz marka kiti yok. Ürün adresini ver; renk, font, logo ve ton çıkarılır.
          </Notice>
        </Section>
      </main>
    );
  }
  return (
    <main className="s-page">
      {fill === "error" ? (
        <Notice state="error" action={<Button variant="ghost">Yeniden dene</Button>}>
          Bağlantı yok. Projeler bu cihazdan açılıyor; değişiklikler bağlantı gelince eşitlenir.
        </Notice>
      ) : null}
      <Composer onStart={onStart} />
      <Section title="Son projeler">
        <TileGrid label="Son projeler" onOpen={onOpenProject}>
          {PROJECTS.map((p) => {
            const failed = fill === "error" && p.id === "launch";
            return (
              <Tile
                key={p.id}
                id={p.id}
                name={p.doc.title}
                media={
                  <Poster doc={p.doc} frame={p.poster} label={`${p.doc.title}, kare ${p.poster}`} />
                }
                meta={`${BRAND.name} · ${p.doc.frames / FPS} sn · sürüm ${p.doc.version} · ${p.edited}`}
                trailing={
                  failed ? (
                    <Badge state="error">render başarısız</Badge>
                  ) : (
                    <Badge {...(p.state.level ? { state: p.state.level } : {})}>
                      {p.state.label}
                    </Badge>
                  )
                }
              />
            );
          })}
        </TileGrid>
      </Section>
      <Section
        title="Markalar"
        actions={
          <Button variant="ghost" onPress={onBrand}>
            Marka merkezi
          </Button>
        }
      >
        <TileGrid label="Markalar" onOpen={onBrand}>
          <Tile
            id="kuzey"
            name={BRAND.name}
            media={
              <span className="s-swatch-strip" role="img" aria-label="Kuzey paleti">
                {BRAND.colors.map((c) => (
                  <i key={c.value} style={{ background: c.value }} />
                ))}
              </span>
            }
            meta={`sürüm ${BRAND.version} · kilitli · ${PROJECTS.length} film · ${BRAND.note}`}
            trailing={
              <span className="s-inline-swatches">
                {BRAND.colors.map((c) => (
                  <Swatch key={c.value} color={c.value} name={c.name} value={c.value} />
                ))}
              </span>
            }
          />
        </TileGrid>
      </Section>
    </main>
  );
}
