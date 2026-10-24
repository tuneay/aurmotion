// The library (urun-akisi.md §2): the engine's primitives, the user's own references ("the
// technique is taken, never the identity", FELSEFE ilke 8) and the assets with their licenses.
import { useState } from "react";
import type { Key } from "react-aria-components";
import {
  Badge,
  Button,
  DropZone,
  EmptyState,
  Notice,
  Tab,
  TabList,
  Table,
  TabPanel,
  Tabs,
  TextField,
  Tile,
  TileGrid,
} from "../../src/index";
import { PRIMITIVES, REFERENCES } from "./film";
import { type Fill, Page } from "./shell";

const ASSETS = [
  { id: "logo", name: "kuzey-logo.svg", kind: "logo, vektör", license: "marka sahibi", ok: true },
  { id: "music", name: "kuzey-tema.wav", kind: "müzik", license: "lisans belgesi yüklü", ok: true },
  {
    id: "sfx",
    name: "tik-ve-nefes.wav",
    kind: "SFX paleti",
    license: "kütüphane lisansı, kayıtlı",
    ok: true,
  },
] as const;

export function LibraryScreen({ fill }: { readonly fill: Fill }) {
  const [tab, setTab] = useState<Key>("primitives");
  return (
    <Page title="Kütüphane">
      <Tabs selectedKey={tab} onSelectionChange={setTab}>
        <TabList label="Kütüphane bölümleri">
          <Tab id="primitives" trailing={<Badge>{PRIMITIVES.length}</Badge>}>
            Primitifler
          </Tab>
          <Tab id="references" trailing={<Badge>{fill === "empty" ? 0 : REFERENCES.length}</Badge>}>
            Emsaller
          </Tab>
          <Tab
            id="assets"
            trailing={
              <Badge>{fill === "empty" ? 0 : ASSETS.length + (fill === "error" ? 1 : 0)}</Badge>
            }
          >
            Varlıklar
          </Tab>
        </TabList>
        <TabPanel id="primitives">
          <p className="s-note">
            Motorun imzalı primitifleri. Her biri sözleşmeli, altın karelerle testli; kodlu olanlar
            sürümünü içerik hash'iyle taşır. Kendi primitifin ve pazar yeri S2 ve S3'te.
          </p>
          <TileGrid label="Primitifler">
            {PRIMITIVES.map((p) => (
              <Tile
                key={p.id}
                id={p.id}
                name={p.name}
                media={<span className="s-glyph">{p.id}</span>}
                meta={p.about}
                trailing={<Badge state="ok">imzalı</Badge>}
              />
            ))}
          </TileGrid>
        </TabPanel>
        <TabPanel id="references">
          {fill === "error" ? (
            <Notice state="error" action={<Button variant="ghost">Yeniden dene</Button>}>
              Video alınamadı: bağlantı yanıt vermedi. Emsal alım hattı yalnızca indirilebilen
              videoyla çalışır.
            </Notice>
          ) : null}
          {fill === "empty" ? (
            <>
              <EmptyState title="Beğendiğin bir video göster">
                Bağlantı ver ya da dosyayı bırak. Kırılım çıkar: çekim süreleri, metin tutuşu,
                eğriler, kesme-vuruş ilişkisi. Yalnızca zanaat alınır; font, logo ve motif alınmaz.
              </EmptyState>
              <div className="s-two">
                <TextField
                  label="Video bağlantısı"
                  placeholder="https://"
                  leading={<span>https://</span>}
                />
                <DropZone
                  label="Videoyu buraya bırak"
                  accept={["video/mp4", "video/quicktime"]}
                  onFiles={() => {}}
                />
              </div>
            </>
          ) : (
            <TileGrid label="Emsaller">
              {REFERENCES.map((r) => (
                <Tile
                  key={r.id}
                  id={r.id}
                  name={r.name}
                  media={<span className="s-glyph">{r.id} · kırılım</span>}
                  meta={r.meta}
                  trailing={<Badge>A çıtası</Badge>}
                />
              ))}
            </TileGrid>
          )}
        </TabPanel>
        <TabPanel id="assets">
          {fill === "empty" ? (
            <EmptyState title="Henüz varlık yok">
              Marka kiti kurulunca logo, font ve ses buraya lisans kaydıyla gelir. Lisans kaydı
              olmayan hiçbir varlık filmde kullanılmaz.
            </EmptyState>
          ) : (
            <Table
              label="Varlıklar"
              columns={[
                { id: "name", label: "Dosya" },
                { id: "kind", label: "Tür" },
                { id: "license", label: "Lisans kökeni" },
                { id: "state", label: "Durum" },
              ]}
              rows={[
                ...ASSETS.map((a) => ({
                  id: a.id,
                  cells: [
                    a.name,
                    a.kind,
                    a.license,
                    <Badge key="s" state="ok">
                      kullanılabilir
                    </Badge>,
                  ],
                })),
                ...(fill === "error"
                  ? [
                      {
                        id: "photo",
                        cells: [
                          "ekip-foto.jpg",
                          "görsel",
                          "kayıt yok",
                          <Badge key="s" state="error">
                            filmde kullanılamaz
                          </Badge>,
                        ],
                      },
                    ]
                  : []),
              ]}
            />
          )}
        </TabPanel>
      </Tabs>
    </Page>
  );
}
