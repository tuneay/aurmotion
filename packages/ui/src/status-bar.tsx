// The status bar: the proof of every edit (FELSEFE ilke 7), the quality gate, credits and the
// save state. Every number comes from the engine; nothing here is typed by hand (GRS-16).
import type { ReactNode } from "react";
import { Button, useLocale } from "react-aria-components";
import { Icon } from "./icons";

/** The 30 px bar along the window's bottom edge, `small` type in `text-tertiary`. */
export function StatusBar({ children }: { readonly children: ReactNode }) {
  return <footer className="ui-status">{children}</footer>;
}

/** Pushes the following items to the right edge. */
export function StatusSpacer() {
  return <span className="ui-status-spacer" />;
}

/** Props of {@link Proof}. */
export interface ProofProps {
  /** Frames the last edit changed. */
  readonly changed: number;
  /** Frames outside the edit whose hashes matched before and after. */
  readonly unchanged: number;
  /** Frames outside the edit whose hashes did not match: the proof failed if any. */
  readonly mismatched: number;
  readonly onUndo?: () => void;
}

/**
 * "21 kare değişti · kalan 219 kare aynı, hash eşit · Geri al". The check is `ok` because the
 * proof passed. A frame outside the edit whose hash changed fails it: `error`, said in words.
 */
export function Proof({ changed, unchanged, mismatched, onUndo }: ProofProps) {
  const { locale } = useLocale();
  const n = new Intl.NumberFormat(locale);
  const passed = mismatched === 0;
  return (
    <span className="ui-proof" data-state={passed ? "ok" : "error"} role="status">
      {passed ? <Icon name="check" label="doğrulandı" /> : <Icon name="error" label="hata" />}
      <span>
        {n.format(changed)} kare değişti ·{" "}
        {passed
          ? `kalan ${n.format(unchanged)} kare aynı, hash eşit`
          : `kapsam dışında ${n.format(mismatched)} karenin hash'i farklı`}
      </span>
      {onUndo ? (
        <Button className="ui-status-action" onPress={onUndo}>
          Geri al
        </Button>
      ) : null}
    </span>
  );
}

/** Props of {@link StatusItem}. */
export interface StatusItemProps {
  readonly children: ReactNode;
  /** A state color for the leading mark; omit for plain text. */
  readonly state?: "ok" | "warn" | "error";
}

/**
 * A plain status text such as "1.240 kredi" or "Kaydedildi", with an optional state mark. Each
 * state has its own shape and its own name for assistive technology; color is never the only
 * difference (§8, findings E7).
 */
export function StatusItem({ children, state }: StatusItemProps) {
  return (
    <span className="ui-status-item" data-state={state}>
      {state === "ok" ? <Icon name="check" label="doğrulandı" /> : null}
      {state === "warn" ? <Icon name="warning" label="uyarı" /> : null}
      {state === "error" ? <Icon name="error" label="hata" /> : null}
      {children}
    </span>
  );
}
