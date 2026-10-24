// The canvas sheet stand-in (ADR 0043): the film frame with the engine's selection drawing, and
// the floating tool pill under it. In the app the sheet and the pill are engine-drawn; here they
// are a canvas and HTML, labelled as such.
import type { PointerEvent } from "react";
import { Button as AriaButton } from "react-aria-components";
import { Icon, type IconName, Menu, MenuItem, MenuTrigger, Popover, Tip } from "../../src/index";
import { drawFilm, filmBox, readPalette } from "./draw";
import { type Doc, layerState } from "./film";
import { mark } from "./latency";
import { useCanvas } from "./shell";

export type Ground = "checker" | "black" | "white" | "gray";
export const GROUNDS: readonly { id: Ground; label: string }[] = [
  { id: "checker", label: "Dama" },
  { id: "black", label: "Siyah" },
  { id: "white", label: "Beyaz" },
  { id: "gray", label: "%18 gri" },
];

export type Tool = "pointer" | "hand" | "text" | "shape" | "pen";
const TOOLS: readonly { id: Tool; label: string; icon: IconName }[] = [
  { id: "pointer", label: "Seç", icon: "pointer" },
  { id: "hand", label: "El", icon: "hand" },
  { id: "text", label: "Metin", icon: "text" },
  { id: "shape", label: "Şekil", icon: "shape" },
  { id: "pen", label: "Kalem", icon: "pen" },
];

export function Sheet({
  doc,
  frame,
  selected,
  onSelect,
  ground,
  onGround,
  tool,
  onTool,
  showSelection = true,
  interactive = true,
}: {
  readonly doc: Doc;
  readonly frame: number;
  readonly selected: string | null;
  readonly onSelect?: (id: string | null) => void;
  readonly ground: Ground;
  readonly onGround?: (g: Ground) => void;
  readonly tool?: Tool;
  readonly onTool?: (t: Tool) => void;
  readonly showSelection?: boolean;
  readonly interactive?: boolean;
}) {
  const ref = useCanvas(
    (ctx, w, h) => {
      const canvas = ref.current;
      if (!canvas) return;
      drawFilm(ctx, w, h, doc, frame, readPalette(canvas), { selected, showSelection });
    },
    [doc, frame, selected, showSelection],
  );

  const onPointerDown = (e: PointerEvent<HTMLCanvasElement>) => {
    if (!onSelect || e.button !== 0) return;
    const el = e.currentTarget;
    const rect = el.getBoundingClientRect();
    const x = ((e.clientX - rect.left) / rect.width) * el.clientWidth;
    const y = ((e.clientY - rect.top) / rect.height) * el.clientHeight;
    const box = filmBox(el.clientWidth, el.clientHeight);
    const fx = (x - box.x) / box.s;
    const fy = (y - box.y) / box.s;
    // Topmost layer last in the document order wins.
    let found: string | null = null;
    for (const layer of doc.layers) {
      if (layer.role === "audio") continue;
      const st = layerState(layer, frame);
      if (!st.visible) continue;
      const lx = layer.rect.x + st.dx;
      const ly = layer.rect.y + st.dy;
      if (fx >= lx && fx <= lx + layer.rect.w && fy >= ly && fy <= ly + layer.rect.h)
        found = layer.id;
    }
    mark("tuval: katman seç", e);
    onSelect(found);
  };

  return (
    <div className="s-sheet" data-ground={ground}>
      <canvas
        ref={ref}
        className="s-film"
        role="img"
        aria-label={`${doc.title}, kare ${frame}`}
        data-probe="tuval"
        onPointerDown={interactive ? onPointerDown : undefined}
      />
      {interactive && tool && onTool && onGround ? (
        <div className="s-pill" role="toolbar" aria-label="Araçlar">
          {TOOLS.map((t) => (
            <Tip key={t.id} content={t.label}>
              <AriaButton
                className="s-tool"
                data-on={tool === t.id || undefined}
                aria-label={t.label}
                aria-pressed={tool === t.id}
                onPress={() => onTool(t.id)}
              >
                <Icon name={t.icon} />
              </AriaButton>
            </Tip>
          ))}
          <span className="s-pill-div" />
          <span className="s-zoom">%62</span>
          <span className="s-pill-div" />
          <MenuTrigger>
            <Tip content="Tuval zemini">
              <AriaButton className="s-tool" aria-label="Tuval zemini">
                <span className="s-ground-chip" data-ground={ground} />
              </AriaButton>
            </Tip>
            <Popover>
              <Menu
                selectionMode="single"
                selectedKeys={[ground]}
                onSelectionChange={(keys) => {
                  if (keys === "all") return;
                  const [k] = keys;
                  if (k) onGround(k as Ground);
                }}
              >
                {GROUNDS.map((g) => (
                  <MenuItem key={g.id} id={g.id}>
                    {g.label}
                  </MenuItem>
                ))}
              </Menu>
            </Popover>
          </MenuTrigger>
        </div>
      ) : null}
    </div>
  );
}
