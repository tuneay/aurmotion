// The brand center (urun-akisi.md §2, §3): the kit a film starts from. §5.3: the color here is
// the customer's, in large swatches; the frame steps back.
import {
  Badge,
  Button,
  type Column,
  DropZone,
  EmptyState,
  Notice,
  Swatch,
  Table,
  TextField,
  Tile,
  TileGrid,
  Toggle,
} from "../../src/index";
import { BPM, BRAND, PROJECTS } from "./film";
import { type Fill, Page, Preview, Section } from "./shell";

const PERSONALITIES = [
  {
    id: "calm",
    name: "Kesin ve sakin",
    about: "@spring.smooth ve @ease.glide; sert kesme yok",
    variant: "calm" as const,
  },
  {
    id: "bold",
    name: "Cesur ve editoryal",
    about: "@spring.snappy; vuruşta sert kesme",
    variant: "bold" as const,
  },
  {
    id: "playful",
    name: "Sıcak ve oyuncu",
    about: "@spring.bouncy, sahne başına en çok bir kez",
    variant: "playful" as const,
  },
];

const FONT_COLUMNS: readonly Column[] = [
  { id: "family", label: "Aile" },
  { id: "role", label: "Rol" },
  { id: "license", label: "Lisans" },
];

export function BrandScreen({ fill }: { readonly fill: Fill }) {
  if (fill === "empty") {
    return (
      <Page title="Marka merkezi">
        <EmptyState title="Markanı kur">
          Ürün adresini yaz ya da dosyaları bırak. Renkler, fontlar, logo ve kopyanın tonu
          çıkarılır; sonra üç hareket kişiliği kendi logonla hareketli önizlenir.
        </EmptyState>
        <div className="s-two">
          <TextField label="Ürün adresi" placeholder="kuzey.app" leading={<span>https://</span>} />
          <DropZone label="Logo, font ve marka rehberini buraya bırak" onFiles={() => {}} />
        </div>
      </Page>
    );
  }
  const error = fill === "error";
  return (
    <Page
      title={BRAND.name}
      actions={
        <>
          <Badge>
            sürüm {BRAND.version} · kilitli · {BRAND.lockedOn}
          </Badge>
          <Badge>{BRAND.note}</Badge>
          <Button>Yeni sürüm</Button>
        </>
      }
    >
      {error ? (
        <>
          <Notice state="error" action={<Button variant="ghost">Yeniden tara</Button>}>
            kuzey.app taranamadı: site yanıt vermedi. Kit son taramadan (22 Ekim) kaldı.
          </Notice>
          <Notice state="warn" action={<Button variant="ghost">Lisans kaydı yükle</Button>}>
            Fraunces için lisans kaydı yok; kayıt gelmeden filmde kullanılmaz.
          </Notice>
          <Notice state="warn" action={<Button variant="ghost">SVG yükle</Button>}>
            Logonun vektör hali yok; taranan PNG büyük karelerde yumuşar.
          </Notice>
        </>
      ) : null}
      <div className="s-two">
        <Section title="Renk">
          <div className="s-swatches">
            {BRAND.colors.map((c) => (
              <Swatch key={c.value} color={c.value} name={c.name} value={c.value} size="l" />
            ))}
          </div>
        </Section>
        <Section title="Yazı">
          <Table
            label="Fontlar"
            columns={FONT_COLUMNS}
            rows={BRAND.fonts.map((f) => ({
              id: f.family,
              cells: [
                f.family,
                f.role,
                error && f.family === "Fraunces" ? (
                  <Badge key="license" state="warn">
                    kayıt yok
                  </Badge>
                ) : (
                  f.license
                ),
              ],
            }))}
          />
        </Section>
      </div>
      <Section title="Hareket kimliği" actions={<Badge>{BPM} bpm · imza geçişi: köşe ışığı</Badge>}>
        <TileGrid label="Hareket kişiliği" selectedKey="calm" onSelect={() => {}}>
          {PERSONALITIES.map((p) => (
            <Tile
              key={p.id}
              id={p.id}
              name={p.name}
              media={<Preview variant={p.variant} label={`${p.name} önizlemesi`} />}
              meta={p.about}
              trailing={p.id === "calm" ? <Badge state="ok">seçili</Badge> : undefined}
            />
          ))}
        </TileGrid>
        <p className="s-note">
          Önizlemeler markanın kendi işareti ve kartıyla, 5 saniyelik döngü. Değerler aralık ve
          davranış kuralı olarak saklanır, sabit sayı değil.
        </p>
      </Section>
      <div className="s-two">
        <Section title="Ses kimliği">
          <Table
            label="Ses kimliği"
            columns={[
              { id: "k", label: "Öğe" },
              { id: "v", label: "Seçim" },
            ]}
            rows={[
              { id: "music", cells: ["Müzik karakteri", "sıcak, analog, sözsüz"] },
              { id: "sfx", cells: ["SFX paleti", "yumuşak tık ve nefes; whoosh yok"] },
              { id: "sonic", cells: ["Sonik logo", "yok"] },
            ]}
          />
        </Section>
        <Section title="Proje kuralları">
          <div className="s-rules">
            <Toggle label="Zıplama kullanmaz (b ≤ 0,15)" defaultSelected />
            <Toggle label="Logo her filmde son 2 saniyede görünür" defaultSelected />
            <Toggle label="Metin okunma süresi: karakter ÷ 17, en az 0,833 sn" defaultSelected />
            <Toggle label="Kademe içerikten; sabit ofset yok" defaultSelected />
          </div>
        </Section>
      </div>
      <Section title="Ürün arayüzü kaynakları">
        <Table
          label="Arayüz kaynakları"
          columns={[
            { id: "src", label: "Kaynak" },
            { id: "state", label: "Durum" },
            { id: "films", label: "Kullanan film", align: "end" },
          ]}
          rows={[
            {
              id: "figma",
              cells: [
                "Figma: Kuzey tasarım dosyası",
                <Badge key="s" state="ok">
                  bağlı · bileşenler çıkarıldı
                </Badge>,
                "2",
              ],
            },
            {
              id: "shots",
              cells: [
                "3 ekran görüntüsü",
                <Badge key="s" state="ok">
                  ustalaştırıldı 3 / 3
                </Badge>,
                "1",
              ],
            },
            {
              id: "missing",
              cells: [
                "Ayarlar ekranı",
                error ? (
                  <Badge key="s" state="warn">
                    eksik; uydurulmaz, istenir
                  </Badge>
                ) : (
                  <Badge key="s">istenmedi</Badge>
                ),
                "0",
              ],
            },
          ]}
        />
      </Section>
      <p className="s-note">
        Bu kite {PROJECTS.length} film bağlı. Kit güncellenince eski filmler eski sürümde kalır;
        "yeni sürüme yükselt" önce/sonra karşılaştırmasıyla tek tıktır.
      </p>
    </Page>
  );
}
