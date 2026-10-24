// Reference drawings of the native and engine-drawn elements (tasarim-sistemi.md §12). In the app
// they are drawn by the engine or in a child window, never as HTML over the canvas (ADR 0019,
// ADR 0043); here they are HTML only so the spec can be seen and approved. Same tokens.
import { motion } from "@atelier/tokens";
import { springSettleMs } from "@atelier/tokens/spring";
import { useEffect, useRef, useState } from "react";
import { Button, Icon, isReducedMotion } from "../src/index";

/** 10 s at 24 fps; the ruler shows every second over a 640 px lane. */
const FRAMES = 240;
const FPS = 24;
const LANE = 640;
const px = (frame: number) => (frame / FRAMES) * LANE;
/**
 * The suggestion delays the card 120 ms, 3 frames at 24 fps: its 18-frame entry moves from 58–76
 * to 61–79, so frames 58 to 78 change and the other 219 stay bit for bit the same.
 */
const CHANGED = { from: 58, to: 79 } as const;
const BEATS = Array.from({ length: 21 }, (_, i) => i * 12);
const SECONDS = Array.from({ length: 11 }, (_, s) => s);

type Phase = "idle" | "think" | "move" | "glow" | "proof";

function useSignatureMoment() {
  const [phase, setPhase] = useState<Phase>("idle");
  const timers = useRef<number[]>([]);
  useEffect(() => () => timers.current.forEach(clearTimeout), []);
  const play = () => {
    timers.current.forEach(clearTimeout);
    const reduced = isReducedMotion();
    const steps: [Phase, number][] = reduced
      ? [
          ["glow", 0],
          ["proof", motion.glow.ms],
        ]
      : [
          ["think", springSettleMs(motion.exit)],
          ["move", motion.think.ms],
          ["glow", springSettleMs(motion.move) / 2],
          ["proof", motion.glow.ms],
        ];
    let at = 0;
    timers.current = steps.map(([p, delay]) => {
      at += delay;
      return window.setTimeout(() => setPhase(p), at);
    });
    setPhase("idle");
  };
  return { phase, play };
}

export function NativeSpec() {
  const { phase, play } = useSignatureMoment();
  const moved = phase === "move" || phase === "glow" || phase === "proof";
  const cardAt = moved ? 61 : 58;
  return (
    <section className="g-section">
      <header>
        <h2>Tuval ve zaman çizelgesi</h2>
        <p>
          Belirtim çizimi. Uygulamada bunlar HTML değildir: tuval ve zaman çizelgesindeki öğeleri
          motor çizer; ipucu, öneri kartı ve tuval üstü komut paleti alt pencerededir
          (tasarim-sistemi.md §12).
        </p>
      </header>
      <div className="g-body">
        <div className="g-row">
          <Button variant="primary" onPress={play}>
            Yönetmen anını oynat
          </Button>
          <span className="g-note">
            Düşünme çizgisi, nesnenin kayması, değişen karelerin parlaması ve kanıt.
          </span>
        </div>

        <div className="n-canvas">
          <div className="n-sheet">
            <div className="n-film">
              <span className="n-film-title">Her kare kanıtla gelir.</span>
              <div className="n-film-card" data-moved={moved || undefined}>
                <div className="n-selection">
                  <i />
                  <i />
                  <i />
                  <i />
                  <span className="n-size-tag">384 × 480</span>
                </div>
              </div>
            </div>
            <div className="n-pill" role="toolbar" aria-label="Araçlar (belirtim)">
              <span className="n-tool" data-on>
                <Icon name="pointer" />
              </span>
              <span className="n-tool">
                <Icon name="hand" />
              </span>
              <span className="n-tool">
                <Icon name="text" />
              </span>
              <span className="n-tool">
                <Icon name="shape" />
              </span>
              <span className="n-tool">
                <Icon name="pen" />
              </span>
              <span className="n-div" />
              <span className="n-zoom">%62</span>
              <span className="n-div" />
              <span className="n-bg" />
            </div>
          </div>
        </div>

        <div className="n-timeline" data-phase={phase}>
          <span className="n-think" />
          <div className="n-bar">
            <span className="n-ctrl">
              <Icon name="start" />
            </span>
            <span className="n-ctrl">
              <Icon name="play" />
            </span>
            <span className="n-tc">
              00:03:18 <span>/ 00:10:00</span>
            </span>
          </div>
          <div className="n-ruler">
            {SECONDS.map((s) => (
              <span key={s} className="n-tick" style={{ left: px(s * FPS) }}>
                <span>{`0:${String(s).padStart(2, "0")}`}</span>
              </span>
            ))}
            <span
              className="n-band"
              data-state={phase === "glow" ? "glow" : phase === "proof" ? "neutral" : undefined}
              style={{ left: px(CHANGED.from), width: px(CHANGED.to - CHANGED.from) }}
            />
            <span className="n-marker" data-kind="director" style={{ left: px(58) }}>
              <Icon name="sparkle" />
            </span>
            <span className="n-marker" data-kind="warning" style={{ left: px(146) }}>
              <Icon name="warning" />
            </span>
            <span className="n-marker" data-kind="comment" style={{ left: px(178) }}>
              E
            </span>
          </div>
          <div className="n-tracks">
            {BEATS.map((b) => (
              <i key={b} className="n-beat" style={{ left: px(b) }} />
            ))}
            <div className="n-track" data-role="text">
              <span className="n-name">
                <Icon name="text" /> Başlık
              </span>
              <span className="n-lane">
                <span className="n-clip" style={{ left: px(12), width: px(100) }} />
                <span className="n-kf" style={{ left: px(12) }} />
                <span className="n-kf" style={{ left: px(36) }} />
              </span>
            </div>
            <div className="n-track" data-role="text">
              <span className="n-name">
                <Icon name="text" /> Alt başlık
              </span>
              <span className="n-lane">
                <span className="n-clip" style={{ left: px(30), width: px(82) }} />
                <span className="n-kf" style={{ left: px(30) }} />
              </span>
            </div>
            <div className="n-track" data-role="shape" data-on>
              <span className="n-name">
                <Icon name="shape" /> Ürün kartı
              </span>
              <span className="n-lane">
                <span className="n-clip n-moves" style={{ left: px(cardAt), width: px(96) }}>
                  <svg
                    className="n-ease"
                    viewBox="0 0 100 20"
                    preserveAspectRatio="none"
                    aria-hidden="true"
                  >
                    <path d="M0 20 C 18 20, 22 0, 40 0 L 100 0" />
                  </svg>
                </span>
                <span className="n-kf n-moves" data-on style={{ left: px(cardAt) }} />
                <span className="n-kf n-moves" style={{ left: px(cardAt + 18) }} />
              </span>
            </div>
            <div className="n-track" data-role="media">
              <span className="n-name">
                <Icon name="media" /> Logo
              </span>
              <span className="n-lane">
                <span className="n-clip" style={{ left: px(150), width: px(90) }} />
                <span className="n-kf" style={{ left: px(150) }} />
              </span>
            </div>
            <div className="n-track" data-role="audio">
              <span className="n-name">
                <Icon name="audio" /> Müzik
              </span>
              <span className="n-lane">
                <span className="n-wave" />
              </span>
            </div>
            <span
              className="n-playhead"
              style={{ left: `calc(var(--size-sidebar) + ${px(90)}px)` }}
            >
              <b>0:03,8</b>
            </span>
          </div>
          <div className="n-card" data-hidden={phase !== "idle" || undefined}>
            <span className="n-card-who">
              <Icon name="sparkle" /> Yönetmen
            </span>
            <p>
              <b>0:02,4</b>'te başlık ile kart aynı karede giriyor. Kartı <b>120 ms</b> geciktir;
              göz önce başlığı okur.
            </p>
            <span className="n-card-acts">
              <span className="n-btn" data-variant="primary">
                Uygula
              </span>
              <span className="n-btn">Dal olarak dene</span>
              <span className="n-sp" />
              <span className="n-btn" data-variant="ghost">
                Geç
              </span>
            </span>
          </div>
          <div className="n-status" data-proof={phase === "proof" || undefined}>
            <Icon name="check" />
            {phase === "proof"
              ? `${CHANGED.to - CHANGED.from} kare değişti · kalan ${FRAMES - (CHANGED.to - CHANGED.from)} kare aynı, hash eşit`
              : "Son düzenlemede değişiklik yok"}
          </div>
        </div>
      </div>
    </section>
  );
}
