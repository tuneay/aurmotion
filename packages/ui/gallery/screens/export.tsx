// Export (urun-akisi.md §10): profiles with their estimate, the render queue with the aurora
// progress line (§5.3), the quality check after encoding, and the delivered files.
import { useState } from "react";
import { Badge, Button, Checkbox, EmptyState, Notice, Progress, Table } from "../../src/index";
import { ACCOUNT, AVAILABLE, BALANCE, credits, DOC, FPS, PROFILES } from "./film";
import { type Fill, Page, Section } from "./shell";

/** The running Master 4K render: frames done of the film's frames. */
const RENDERED = 149;

const QC = [
  { id: "banding", check: "Bantlaşma", value: "yok", ok: true },
  { id: "flash", check: "Flaş", value: "0 / sn (sınır 3)", ok: true },
  { id: "loudness", check: "Loudness", value: "−14,0 LUFS (hedef −14)", ok: true },
  { id: "peak", check: "True peak", value: "−1,2 dBTP (sınır −1,0)", ok: true },
  { id: "sync", check: "Ses-görüntü senkronu", value: "0 ms", ok: true },
] as const;

export function ExportScreen({ fill }: { readonly fill: Fill }) {
  const [chosen, setChosen] = useState<ReadonlySet<string>>(
    new Set(fill === "empty" ? [] : ["web", "social"]),
  );
  const estimate = PROFILES.filter((p) => chosen.has(p.id)).reduce((s, p) => s + p.credits, 0);
  const qc =
    fill === "error"
      ? QC.map((q) => (q.id === "peak" ? { ...q, value: "−0,4 dBTP (sınır −1,0)", ok: false } : q))
      : QC;

  return (
    <Page title="Dışa aktarım">
      {fill === "error" ? (
        <Notice state="error" action={<Button variant="ghost">Yeniden dene</Button>}>
          Master 4K ProRes render'ı başarısız: GPU işçisi düştü. {credits.format(ACCOUNT.reserved)}{" "}
          kredi iade edildi; bakiye {credits.format(BALANCE)}.
        </Notice>
      ) : null}
      <div className="s-two">
        <Section title="Çıktı profilleri">
          {fill === "empty" ? (
            <EmptyState title="Bir çıktı profili seç">
              Tahmin önce gösterilir; onaylayınca kredi rezerve edilir, iş bitince kesinleşir,
              kalanı döner.
            </EmptyState>
          ) : null}
          <div className="s-checks">
            {PROFILES.map((p) => (
              <Checkbox
                key={p.id}
                isSelected={chosen.has(p.id)}
                onChange={(on) => {
                  const next = new Set(chosen);
                  if (on) next.add(p.id);
                  else next.delete(p.id);
                  setChosen(next);
                }}
                description={`${p.detail} · ${credits.format(p.credits)} kredi`}
              >
                {p.name}
              </Checkbox>
            ))}
          </div>
          <div className="s-estimate">
            <span>
              Tahmin <b>{credits.format(estimate)} kredi</b> · kullanılabilir{" "}
              {credits.format(AVAILABLE)}
            </span>
            <Button variant="primary" isDisabled={estimate === 0 || estimate > AVAILABLE}>
              Render'a gönder · {credits.format(estimate)} kredi
            </Button>
          </div>
        </Section>
        <Section title="Render kuyruğu">
          {fill === "empty" ? (
            <p className="s-note">Kuyruk boş.</p>
          ) : (
            <div className="s-queue">
              <div className="s-queue-item">
                <span className="s-queue-head">
                  <b>{DOC.title}</b> · Master 4K ProRes · sürüm {DOC.version}
                  {fill === "error" ? (
                    <Badge state="error">başarısız</Badge>
                  ) : (
                    <Badge>rezerve {credits.format(ACCOUNT.reserved)} kredi</Badge>
                  )}
                </span>
                {fill === "error" ? (
                  <Progress
                    label="Render"
                    value={RENDERED}
                    maxValue={DOC.frames}
                    valueText={`${RENDERED} / ${DOC.frames} karede durdu`}
                  />
                ) : (
                  <Progress
                    label="Render"
                    variant="ai"
                    value={RENDERED}
                    maxValue={DOC.frames}
                    valueText={`${RENDERED} / ${DOC.frames} kare`}
                  />
                )}
              </div>
              <div className="s-queue-item">
                <span className="s-queue-head">
                  <b>{DOC.title}</b> · Web 1080p · sürüm {DOC.version}
                  <Badge state={fill === "error" ? "error" : "ok"}>
                    {fill === "error" ? "kalite kontrolü geçmedi" : "teslim edildi"}
                  </Badge>
                </span>
                <Table
                  label="Kodlama sonrası kalite kontrolü"
                  columns={[
                    { id: "check", label: "Kontrol" },
                    { id: "value", label: "Ölçüm" },
                    { id: "state", label: "Durum" },
                  ]}
                  rows={qc.map((q) => ({
                    id: q.id,
                    cells: [
                      q.check,
                      q.value,
                      <Badge key="s" state={q.ok ? "ok" : "error"}>
                        {q.ok ? "geçti" : "geçmedi"}
                      </Badge>,
                    ],
                  }))}
                />
              </div>
            </div>
          )}
        </Section>
      </div>
      <Section title="Teslim edilen dosyalar">
        {fill === "empty" ? (
          <p className="s-note">Henüz teslimat yok.</p>
        ) : (
          <Table
            label="Teslim edilen dosyalar"
            columns={[
              { id: "file", label: "Dosya" },
              { id: "what", label: "İçerik" },
              { id: "detail", label: "Ayrıntı" },
              { id: "act", label: "", align: "end" },
            ]}
            rows={[
              {
                id: "mp4",
                cells: [
                  "lansman-1080p.mp4",
                  "Web 1080p",
                  `1920 × 1080 · ${DOC.frames / FPS} sn · ${DOC.frames} kare`,
                  <Button key="a" variant="ghost">
                    İndir
                  </Button>,
                ],
              },
              {
                id: "srt",
                cells: [
                  "lansman.srt",
                  "altyazı",
                  "otomatik; kopyadan",
                  <Button key="a" variant="ghost">
                    İndir
                  </Button>,
                ],
              },
              {
                id: "stems",
                cells: [
                  "lansman-stems.zip",
                  "ses stem'leri",
                  "müzik, SFX",
                  <Button key="a" variant="ghost">
                    İndir
                  </Button>,
                ],
              },
              {
                id: "poster",
                cells: [
                  "lansman-poster.png",
                  "poster karesi",
                  "kare 100 · 0:04,1",
                  <Button key="a" variant="ghost">
                    İndir
                  </Button>,
                ],
              },
            ]}
          />
        )}
      </Section>
    </Page>
  );
}
