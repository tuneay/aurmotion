// The new-film flow's first minute (urun-akisi.md §0, §4): B2 short questions, every one
// skippable with a reasoned default; B3 three routes as moving previews, one of them the
// unexpected one; B4 the animatic and the gate with the estimate. The clock in the title bar is
// real elapsed time. The waits for the director are simulated and say so.
import { useEffect, useState } from "react";
import {
  Badge,
  Button,
  Checkbox,
  Dialog,
  Icon,
  IconButton,
  List,
  Notice,
  Progress,
  SceneRow,
  StatusBar,
  StatusItem,
  StatusSpacer,
  TextField,
  Tile,
  TileGrid,
  Toggle,
} from "../../src/index";
import { AVAILABLE, clock, credits, DOC, ESTIMATE, FPS, span } from "./film";
import type { Brief } from "./home";
import { mark } from "./latency";
import { Sheet } from "./sheet";
import { Placeholder, Poster, Preview, Titlebar, Window } from "./shell";

type Step = "questions" | "routing" | "routes" | "animatic";

interface Question {
  readonly id: string;
  readonly label: string;
  readonly fallback: string;
  readonly why: string;
}

const QUESTIONS: readonly Question[] = [
  {
    id: "audience",
    label: "Hedef kitle kim?",
    fallback: "kurucular ve pazarlamacılar",
    why: "markanın önceki iki filminin kitlesi",
  },
  {
    id: "promise",
    label: "Tek cümlelik vaat?",
    fallback: "her kare kanıtla gelir",
    why: "ürün sayfasının ilk cümlesi",
  },
  { id: "tone", label: "Ton?", fallback: "kesin ve sakin", why: "marka kitinin hareket kişiliği" },
  {
    id: "cta",
    label: "İzleyici filmden sonra ne yapsın?",
    fallback: "ücretsiz dene",
    why: "sitedeki birincil düğme",
  },
];

interface Route {
  readonly id: string;
  readonly title: string;
  readonly idea: string;
  readonly music: string;
  readonly variant: "calm" | "bold" | "reverse";
  readonly unexpected?: boolean;
}

const ROUTES: readonly Route[] = [
  {
    id: "proof",
    title: "Kanıt",
    idea: "Bir düzenleme, değişen kareler, hash eşit: ürün kendini kanıtlar.",
    music: "sıcak analog, 120 bpm",
    variant: "calm",
  },
  {
    id: "word",
    title: "Tek kelime",
    idea: "Vaadin bir kelimesi her vuruşta değişir; ürün arkada çalışır.",
    music: "piyano ve tık, 120 bpm",
    variant: "bold",
  },
  {
    id: "reverse",
    title: "Sondan başa",
    idea: "Film bitmiş filmle açılır ve geriye sarar: önce sonuç, sonra nasıl.",
    music: "ters çalınan tema, 120 bpm",
    variant: "reverse",
    unexpected: true,
  },
];

/** Simulated waits for the director; the real durations are measured in A4. */
const SIMULATED_MS = 2200;

function useClock(start: number) {
  const [now, setNow] = useState(start);
  useEffect(() => {
    const id = window.setInterval(() => setNow(Date.now()), 500);
    return () => window.clearInterval(id);
  }, []);
  const s = Math.floor((now - start) / 1000);
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}

export function NewFilmFlow({
  brief,
  startedAt,
  onCancel,
  onDone,
}: {
  readonly brief: Brief;
  readonly startedAt: number;
  readonly onCancel: () => void;
  readonly onDone: () => void;
}) {
  const [step, setStep] = useState<Step>("questions");
  const [answers, setAnswers] = useState<Readonly<Record<string, string>>>({});
  const [skipped, setSkipped] = useState<ReadonlySet<string>>(new Set());
  const [chosen, setChosen] = useState<ReadonlySet<string>>(new Set());
  const [silent, setSilent] = useState(false);
  const [gate, setGate] = useState(false);
  const elapsed = useClock(startedAt);
  const seconds = brief.seconds;

  useEffect(() => {
    if (step !== "routing") return;
    const id = window.setTimeout(() => setStep("routes"), SIMULATED_MS);
    return () => window.clearTimeout(id);
  }, [step]);

  const answered = QUESTIONS.every(
    (q) => (answers[q.id] ?? "").trim().length > 0 || skipped.has(q.id),
  );

  const titlebar = (
    <Titlebar
      leading={
        <IconButton label="Vazgeç" onPress={onCancel}>
          <Icon name="close" />
        </IconButton>
      }
      title="Yeni film"
      subtitle={`${brief.format === "launch" ? "lansman" : brief.format === "explainer" ? "açıklayıcı" : brief.format === "feature" ? "özellik" : "kısa reklam"} · ${seconds} sn · ${brief.aspect}`}
      trailing={
        <>
          <Badge>geçen süre {elapsed}</Badge>
          <Badge>kullanılabilir {credits.format(AVAILABLE)} kredi</Badge>
        </>
      }
    />
  );

  const steps: readonly { id: Step | "brief"; label: string }[] = [
    { id: "brief", label: "Anlat" },
    { id: "questions", label: "Kısa görüşme" },
    { id: "routes", label: "Rota" },
    { id: "animatic", label: "Animatik" },
  ];
  const order = ["brief", "questions", "routing", "routes", "animatic"];
  const at = order.indexOf(step);

  const statusbar = (
    <StatusBar>
      {steps.map((s) => (
        <StatusItem key={s.id} {...(order.indexOf(s.id) < at ? { state: "ok" as const } : {})}>
          {s.label}
        </StatusItem>
      ))}
      <StatusSpacer />
      <StatusItem>
        {step === "questions" || step === "routing"
          ? `Rotalar ${credits.format(ESTIMATE.routes)} kredi`
          : step === "routes"
            ? `Animatik ${credits.format(ESTIMATE.animatic)} kredi`
            : `Üretim tahmini ${credits.format(ESTIMATE.production)} kredi`}
      </StatusItem>
    </StatusBar>
  );

  return (
    <Window screen="new-film" titlebar={titlebar} statusbar={statusbar}>
      <main className="s-page s-flow">
        <Notice>
          <b>Brief:</b> {brief.text}
        </Notice>

        {step === "questions" ? (
          <>
            <header className="s-flow-head">
              <h1>Kısa görüşme</h1>
              <p className="s-note">
                Dört soru, hepsi atlanabilir. Atlanan her soru için yönetmen gerekçeli bir
                varsayılan koyar.
              </p>
            </header>
            <div className="s-questions">
              {QUESTIONS.map((q) => {
                const isSkipped = skipped.has(q.id);
                return (
                  <div key={q.id} className="s-question">
                    <TextField
                      label={q.label}
                      value={isSkipped ? q.fallback : (answers[q.id] ?? "")}
                      isDisabled={isSkipped}
                      onChange={(v) => setAnswers({ ...answers, [q.id]: v })}
                      description={isSkipped ? `Varsayılan: ${q.fallback} (${q.why})` : undefined}
                    />
                    <Button
                      variant="ghost"
                      onPress={() => {
                        const next = new Set(skipped);
                        if (isSkipped) next.delete(q.id);
                        else next.add(q.id);
                        setSkipped(next);
                      }}
                    >
                      {isSkipped ? "Yanıtla" : "Atla"}
                    </Button>
                  </div>
                );
              })}
            </div>
            <div className="s-estimate">
              <span>
                Rota üretimi <b>{credits.format(ESTIMATE.routes)} kredi</b> · üç rota, her biri 5
                saniyelik hareketli önizlemeyle
              </span>
              <Button
                variant="ghost"
                onPress={() => {
                  setSkipped(new Set(QUESTIONS.map((q) => q.id)));
                }}
              >
                Hepsini atla
              </Button>
              <Button
                variant="primary"
                isDisabled={!answered}
                data-probe="rotalari-uret"
                onPress={(e) => {
                  mark("yeni film: rotaları üret", e as unknown as { timeStamp: number });
                  setStep("routing");
                }}
              >
                Rotaları üret · {credits.format(ESTIMATE.routes)} kredi
              </Button>
            </div>
          </>
        ) : null}

        {step === "routing" ? (
          <section className="s-routing">
            <Progress label="Yönetmen üç rota kuruyor" variant="ai" />
            <p className="s-note">
              Anlatı sözleşmesi taslaklanıyor, kütüphaneden emsal seçiliyor, üç rota için stil
              kareleri ve önizlemeler render ediliyor. Slop elemesinden, ürün takası testinden ve
              marka testinden geçmeyen rota hiç gösterilmez. Bu bekleme örnektir (
              {SIMULATED_MS / 1000} sn); gerçek süre A4'te ölçülür.
            </p>
          </section>
        ) : null}

        {step === "routes" ? (
          <>
            <header className="s-flow-head">
              <h1>Rota seç</h1>
              <p className="s-note">
                Üç rota; biri bilinçli olarak beklenmedik. Birini seç ya da ikisini karıştır.
                Önizlemeler markanın kendi işaretiyle, 5 saniyelik döngü.
              </p>
            </header>
            <div className="s-routes">
              <TileGrid
                label="Rotalar"
                onSelect={(k) => {
                  if (k) setChosen(new Set([String(k)]));
                }}
                selectedKey={chosen.size === 1 ? ([...chosen][0] ?? null) : null}
              >
                {ROUTES.map((r) => (
                  <Tile
                    key={r.id}
                    id={r.id}
                    name={r.title}
                    media={<Preview variant={r.variant} label={`${r.title} önizlemesi`} />}
                    meta={`${r.idea} Müzik: ${r.music}.`}
                    trailing={r.unexpected ? <Badge>beklenmedik rota</Badge> : undefined}
                  />
                ))}
              </TileGrid>
            </div>
            <div className="s-checks s-mix">
              <span className="ui-row-label">Karıştır:</span>
              {ROUTES.map((r) => (
                <Checkbox
                  key={r.id}
                  isSelected={chosen.has(r.id)}
                  onChange={(on) => {
                    const next = new Set(chosen);
                    if (on) next.add(r.id);
                    else next.delete(r.id);
                    setChosen(next);
                  }}
                >
                  {r.title}
                </Checkbox>
              ))}
            </div>
            <div className="s-estimate">
              <span>
                Animatik <b>{credits.format(ESTIMATE.animatic)} kredi</b> · müzik bu adımda seçilir,
                vuruş ızgarası çıkar
              </span>
              <Button
                variant="primary"
                isDisabled={chosen.size === 0 || chosen.size > 2}
                onPress={() => setStep("animatic")}
              >
                Animatik yap · {credits.format(ESTIMATE.animatic)} kredi
              </Button>
            </div>
          </>
        ) : null}

        {step === "animatic" ? (
          <>
            <header className="s-flow-head">
              <h1>Animatik</h1>
              <p className="s-note">
                Müzikli, gerçek zamanlamalı kaba film. Hikâye panosunda çekim sırasını, kopyayı ve
                süreyi değiştirebilirsin.
              </p>
            </header>
            <div className="s-animatic">
              <div>
                <Sheet
                  doc={DOC}
                  frame={100}
                  selected={null}
                  ground="black"
                  showSelection={false}
                  interactive={false}
                />
                <div className="s-player-bar">
                  <IconButton label="Oynat" shortcut={["␣"]}>
                    <Icon name="play" />
                  </IconButton>
                  <span className="s-timecode">
                    {clock(100)} <span>/ {clock(DOC.frames)}</span>
                  </span>
                  <span className="s-spacer" />
                  <Toggle label="Sessiz izle" isSelected={silent} onChange={setSilent} />
                </div>
                <Placeholder>
                  Animatik yer tutucudur; örnek film {DOC.frames / FPS} saniye. Prototipte ses yok;
                  "sessiz izle" hikâyenin sessizde çalıştığını denetler.
                </Placeholder>
              </div>
              <aside className="s-storyboard">
                <h2>Hikâye panosu</h2>
                <List aria-label="Çekimler" defaultSelectedKeys={[DOC.scenes[0]?.id ?? ""]}>
                  {DOC.scenes.map((s) => (
                    <SceneRow
                      key={s.id}
                      id={s.id}
                      name={s.name}
                      span={span(s.from, s.to)}
                      thumbnail={
                        <Poster
                          doc={DOC}
                          frame={Math.min(s.to - 1, s.from + 30)}
                          label={`${s.name} karesi`}
                        />
                      }
                    />
                  ))}
                </List>
                <p className="s-note">
                  Anlatı sözleşmesi:{" "}
                  <b>
                    kullanıcı bir kelimeyi değiştirir, ürün yalnızca o kareleri değiştirir, kanıt
                    gelir.
                  </b>
                </p>
              </aside>
            </div>
            <div className="s-estimate">
              <span>
                Üretim tahmini <b>{credits.format(ESTIMATE.production)} kredi</b> · kullanılabilir{" "}
                {credits.format(AVAILABLE)}
              </span>
              <Button variant="primary" onPress={() => setGate(true)}>
                Hikâye ve tempo tamam
              </Button>
            </div>
          </>
        ) : null}
      </main>

      <Dialog
        isOpen={gate}
        onOpenChange={setGate}
        title="Hikâye ve tempo tamam mı?"
        actions={
          <>
            <Button variant="ghost" onPress={() => setGate(false)}>
              Animatiğe dön
            </Button>
            <Button variant="primary" autoFocus onPress={onDone}>
              Üretimi başlat · {credits.format(ESTIMATE.production)} kredi
            </Button>
          </>
        }
      >
        <p>
          Kapı soruları: hikâye sessizde çalışıyor mu, ton brief'le uyumlu mu, anlatı sözleşmesi her
          çekimde ilerliyor mu? Üçü de animatikte geçti.
        </p>
        <p>
          Onaylayınca {credits.format(ESTIMATE.production)} kredi rezerve edilir; üretim bitince
          kesinleşir, kalanı geri döner. L3'ü geçemeyen çekim gösterilmez.
        </p>
      </Dialog>
    </Window>
  );
}
