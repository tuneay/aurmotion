// Floating surfaces in the panels: tooltip, popover and menu. Over the canvas and the timeline
// these are native instead (ADR 0019 rule 4; tasarim-sistemi.md §12).
import { motion, space } from "@atelier/tokens";
import type { ReactElement, ReactNode } from "react";
import {
  Menu as AriaMenu,
  MenuItem as AriaMenuItem,
  type MenuItemProps as AriaMenuItemProps,
  type MenuProps as AriaMenuProps,
  Popover as AriaPopover,
  type PopoverProps as AriaPopoverProps,
  Tooltip as AriaTooltip,
  Header,
  MenuSection,
  MenuTrigger,
  Separator,
  SubmenuTrigger,
  TooltipTrigger,
} from "react-aria-components";
import { Icon } from "./icons";

const KEY_NAMES: Readonly<Record<string, string>> = {
  "⌘": "komut",
  "⌥": "seçenek",
  "⇧": "shift",
  "⌃": "kontrol",
  "↵": "return",
  "⌫": "sil",
  "⎋": "esc",
  "␣": "boşluk",
  "↑": "yukarı",
  "↓": "aşağı",
  "←": "sol",
  "→": "sağ",
};

/** Keys as symbols (⌘, ⌥, ↵), one keycap per shortcut; read aloud by name. */
export function Kbd({ keys }: { readonly keys: readonly string[] }) {
  const spoken = keys.map((k) => KEY_NAMES[k] ?? k.toLowerCase()).join(" ");
  return (
    <kbd className="ui-kbd" aria-label={spoken}>
      {keys.join("")}
    </kbd>
  );
}

/** Props of {@link Tip}. */
export interface TipProps {
  /** The hint, in sentence case. */
  readonly content: ReactNode;
  /** A shortcut after the hint, as key symbols. */
  readonly shortcut?: readonly string[] | undefined;
  /** One focusable trigger, e.g. a React Aria button. */
  readonly children: ReactElement;
}

/**
 * A tooltip: opens after `motion.hint` on hover or at once on keyboard focus, fades in and out
 * with `motion.fade`. No framework delay: both delays are set here.
 */
export function Tip({ content, shortcut, children }: TipProps) {
  return (
    <TooltipTrigger delay={motion.hint.ms} closeDelay={0}>
      {children}
      <AriaTooltip className="ui-tooltip" offset={space.xs}>
        {content}
        {shortcut ? <Kbd keys={shortcut} /> : null}
      </AriaTooltip>
    </TooltipTrigger>
  );
}

/** A popover in the panels: `raised`, `shadow.popover`, opens with `motion.quick`. */
export function Popover({
  children,
  ...rest
}: Omit<AriaPopoverProps, "className" | "style" | "offset">) {
  return (
    <AriaPopover {...rest} className="ui-popover" offset={space.xs}>
      {children}
    </AriaPopover>
  );
}

/** A menu inside a {@link Popover}; open it with {@link MenuTrigger}. */
export function Menu<T extends object>(props: Omit<AriaMenuProps<T>, "className" | "style">) {
  return <AriaMenu {...props} className="ui-menu" />;
}

/** Props of {@link MenuItem}. */
export interface MenuItemProps<T extends object>
  extends Omit<AriaMenuItemProps<T>, "className" | "style" | "children"> {
  /** The action, in sentence case. */
  readonly children: ReactNode;
  readonly icon?: ReactNode;
  /** Letter shortcuts appear only in menus and tooltips, never on a label. */
  readonly shortcut?: readonly string[];
}

/** A 28 px menu item: optional icon, label, shortcut; a check when selected, a chevron for a submenu. */
export function MenuItem<T extends object>({
  children,
  icon,
  shortcut,
  ...rest
}: MenuItemProps<T>) {
  const textValue = rest.textValue ?? (typeof children === "string" ? children : undefined);
  return (
    <AriaMenuItem {...rest} {...(textValue ? { textValue } : {})} className="ui-menu-item">
      {({ isSelected, hasSubmenu, selectionMode }) => (
        <>
          {selectionMode !== "none" ? (
            <span className="ui-menu-check">{isSelected ? <Icon name="check" /> : null}</span>
          ) : null}
          {icon}
          <span className="ui-menu-label">{children}</span>
          {shortcut ? <Kbd keys={shortcut} /> : null}
          {hasSubmenu ? <Icon name="chevron-right" /> : null}
        </>
      )}
    </AriaMenuItem>
  );
}

/** A titled group of menu items; the title is in sentence case. */
export function MenuGroup({
  title,
  children,
}: {
  readonly title: string;
  readonly children: ReactNode;
}) {
  return (
    <MenuSection className="ui-menu-group">
      <Header className="ui-menu-header">{title}</Header>
      {children}
    </MenuSection>
  );
}

/** A hairline between menu groups. */
export function MenuSeparator() {
  return <Separator className="ui-separator" />;
}

export { MenuTrigger, SubmenuTrigger };
