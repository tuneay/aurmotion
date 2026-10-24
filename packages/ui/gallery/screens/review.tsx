// Review (urun-akisi.md §2, §5, §7): the player, time-bound comments in their authors' colors
// (§5.3), before/after against the previous version, the hash report and the approval gate.
import { useState } from "react";
import {
  Avatar,
  Badge,
  Button,
  EmptyState,
  Icon,
  IconButton,
  Marker,
  Notice,
  type Person,
  Proof,
  SegmentedControl,
  Slider,
  StatusBar,
  StatusItem,
  StatusSpacer,
  Table,
  TextField,
} from "../../src/index";
import { changedFrames, clock, type Doc, PEOPLE } from "./film";
import { mark } from "./latency";
import { Sheet } from "./sheet";
import { type Fill, Placeholder, Titlebar, Window } from "./shell";

interface Comment {
  readonly id: string;
  readonly author: Person;
  readonly frame: number;
  readonly text: string;
  readonly resolved?: string;
}

const COMMENTS: readonly Comment[] = [
  { id: "tuna", author: PEOPLE.tuna, frame: 12, text: "Açılış başlığı iyi; öyle kalsın." },
  {
    id: "deniz",
    author: PEOPLE.deniz,
    frame: 58,
    text: "Kart biraz daha geç gelsin.",
    resolved: "Yamaya dönüştü: kartı 3 kare geciktir",
  },
  { id: "ece", author: PEOPLE.ece, frame: 158, text: "Kapanışta logo biraz daha uzun kalsın mı?" },
];

/** The previous version: the title entered six frames earlier. The report compares the two. */
function previous(doc: Doc): Doc {
  return {
    ...doc,
    version: doc.version - 1,
    layers: doc.layers.map((l) => (l.id === "title" ? { ...l, from: l.from - 6 } : l)),
  };
}

function rangesOf(frames: readonly number[]) {
  const out: { from: number; to: number }[] = [];
  for (const f of frames) {
    const last = out.at(-1);
    if (last && last.to === f) last.to = f + 1;
    else out.push({ from: f, to: f + 1 });
  }
  return out;
}

export function ReviewScreen({
  fill,
  doc,
  onBack,
}: {
  readonly fill: Fill;
  readonly doc: Doc;
  readonly onBack: () => void;
}) {
  const [frame, setFrame] = useState(90);
  const [side, setSide] = useState<"before" | "after">("after");
  const [approved, setApproved] = useState(false);
  const before = previous(doc);
  const changed = changedFrames(before, doc);
  // The error state: a frame outside the title's entry changed too, so the proof fails.
  const mismatched = fill === "error" ? 3 : 0;
  const comments = fill === "empty" ? [] : COMMENTS;
  const shown = side === "after" ? doc : before;
  const gateOpen = mismatched === 0;

  return (
    <Window
      screen="review"
      titlebar={
        <Titlebar
          leading={
            <IconButton label="Editöre dön" onPress={onBack}>
              <Icon name="chevron-right" style={{ rotate: "180deg" }} />
            </IconButton>
          }
          title={doc.title}
          subtitle={`inceleme · sürüm ${doc.version}`}
          trailing={
            <>
              <Button variant="ghost">
                <Icon name="comment" />
                Bağlantıyı kopyala
              </Button>
              <Button
                variant="primary"
                isDisabled={!gateOpen || approved}
                onPress={() => setApproved(true)}
              >
                {approved ? "Onaylandı" : "Müşteri onayladı"}
              </Button>
            </>
          }
        />
      }
      statusbar={
        <StatusBar>
          <Proof
            changed={changed.length}
            unchanged={doc.frames - changed.length}
            mismatched={mismatched}
          />
          {approved ? (
            <StatusItem state="ok">Sürüm {doc.version} onaylandı ve kilitlendi</StatusItem>
          ) : null}
          <StatusSpacer />
          <StatusItem>
            {comments.length} yorum · {comments.filter((c) => c.resolved).length} çözüldü
          </StatusItem>
          <StatusItem>Giriş gerektirmeyen bağlantı</StatusItem>
        </StatusBar>
      }
    >
      <div className="s-review">
        <section className="s-player">
          {!gateOpen ? (
            <Notice state="error">
              Onay kapısı kapalı: kapsam dışında {mismatched} karenin hash'i farklı. Kanıt
              sağlanmadan sürüm kilitlenmez.
            </Notice>
          ) : null}
          <Sheet
            doc={shown}
            frame={frame}
            selected={null}
            ground="black"
            showSelection={false}
            interactive={false}
          />
          <div className="s-player-bar">
            <IconButton label="Oynat" shortcut={["␣"]}>
              <Icon name="play" />
            </IconButton>
            <Slider
              label="Kare"
              value={frame}
              minValue={0}
              maxValue={doc.frames - 1}
              onChange={(f) => {
                mark("inceleme: kare");
                setFrame(f);
              }}
              formatOptions={{ maximumFractionDigits: 0 }}
            />
            <span className="s-timecode">{clock(frame)}</span>
            <span className="s-spacer" />
            <SegmentedControl
              label="Önce ve sonra"
              segments={[
                { id: "before", label: `Önce · sürüm ${before.version}` },
                { id: "after", label: `Sonra · sürüm ${doc.version}` },
              ]}
              selected={side}
              onChange={(s) => {
                mark("inceleme: önce/sonra");
                setSide(s);
              }}
            />
          </div>
          <Placeholder>
            Oynatıcı yer tutucudur (canvas 2D); uygulamada kareyi motor sunar.
          </Placeholder>
          <section className="s-section">
            <header className="s-section-head">
              <h2>Hash raporu</h2>
              <Badge {...(gateOpen ? { state: "ok" as const } : { state: "error" as const })}>
                {gateOpen ? "kanıt sağlandı" : "kanıt sağlanmadı"}
              </Badge>
            </header>
            <Table
              label="Değişen kareler"
              columns={[
                { id: "range", label: "Kare aralığı" },
                { id: "count", label: "Kare", align: "end" },
                { id: "what", label: "Ne değişti" },
              ]}
              rows={rangesOf(changed).map((r) => ({
                id: `${r.from}`,
                cells: [
                  `${r.from}–${r.to - 1} · ${clock(r.from)} – ${clock(r.to - 1)}`,
                  String(r.to - r.from),
                  "başlığın girişi 6 kare erkenden şimdiki yerine",
                ],
              }))}
              footer={[
                "Kalan",
                String(doc.frames - changed.length),
                mismatched === 0 ? "hash eşit" : `${mismatched} karenin hash'i farklı`,
              ]}
            />
          </section>
        </section>

        <aside className="s-comments">
          <header className="s-section-head">
            <h2>Yorumlar</h2>
            <Badge>{comments.length}</Badge>
          </header>
          {comments.length === 0 ? (
            <EmptyState title="Henüz yorum yok">
              Oynatıcıda bir ana gel ve yaz; yorum o kareye bağlanır ve tek tıkla yama önerisine
              döner.
            </EmptyState>
          ) : (
            <ul className="s-comment-list">
              {comments.map((c) => (
                <li key={c.id} className="s-comment">
                  <Marker
                    kind="comment"
                    author={c.author}
                    message={`${c.author.name} · ${clock(c.frame)}`}
                    onPress={() => setFrame(c.frame)}
                  />
                  <div className="s-comment-body">
                    <span className="s-comment-head">
                      <b>{c.author.name}</b>
                      <Button variant="ghost" onPress={() => setFrame(c.frame)}>
                        {clock(c.frame)}
                      </Button>
                    </span>
                    <p>{c.text}</p>
                    {c.resolved ? (
                      <Badge state="ok">{c.resolved}</Badge>
                    ) : (
                      <span className="s-comment-acts">
                        <Button variant="ghost">
                          <Icon name="sparkle" />
                          Yamaya dönüştür
                        </Button>
                        <Button variant="ghost">Çözüldü</Button>
                      </span>
                    )}
                  </div>
                </li>
              ))}
            </ul>
          )}
          <div className="s-comment-new">
            <Avatar person={PEOPLE.tuna} />
            <TextField
              label={`${clock(frame)} anına yorum`}
              labelHidden
              placeholder={`${clock(frame)} anına yorum yaz`}
            />
          </div>
        </aside>
      </div>
    </Window>
  );
}
