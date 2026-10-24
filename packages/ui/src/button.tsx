import type { ReactNode } from "react";
import { Button as AriaButton, type ButtonProps as AriaButtonProps } from "react-aria-components";
import { Tip } from "./overlays";

/**
 * - `primary`: the one primary action of a surface (`color.primary`).
 * - `secondary`: an outlined action (`color.edge`).
 * - `ghost`: a quiet action in a toolbar or a row.
 */
export type ButtonVariant = "primary" | "secondary" | "ghost";

/** A button; the label is in sentence case. */
export interface ButtonProps extends Omit<AriaButtonProps, "className" | "style" | "children"> {
  readonly variant?: ButtonVariant;
  readonly children: ReactNode;
}

/** A 28 px button: label in sentence case, an optional leading icon among the children. */
export function Button({ variant = "secondary", children, ...rest }: ButtonProps) {
  return (
    <AriaButton {...rest} className="ui-button" data-variant={variant}>
      {children}
    </AriaButton>
  );
}

/** An icon-only button; its label is read by screen readers and shown as its tooltip. */
export interface IconButtonProps extends Omit<AriaButtonProps, "className" | "style" | "children"> {
  /** What the button does, in sentence case: the accessible name and the tooltip. */
  readonly label: string;
  /** A shortcut shown in the tooltip, as key symbols (`["⌘", "Z"]`). */
  readonly shortcut?: readonly string[];
  readonly children: ReactNode;
}

/** A square 28 px ghost button holding one 16 px icon. */
export function IconButton({ label, shortcut, children, ...rest }: IconButtonProps) {
  return (
    <Tip content={label} shortcut={shortcut}>
      <AriaButton {...rest} aria-label={label} className="ui-icon-button">
        {children}
      </AriaButton>
    </Tip>
  );
}
