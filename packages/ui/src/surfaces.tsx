// Surfaces the screens are built from (A6.5): tabs, tiles, the empty state, notices, badges,
// progress and meters, a static table, color swatches, a dialog, a drop zone and links. Each is
// React Aria behavior under a `ui-*` class; every value in ui.css is a token.
import type { CSSProperties, ReactNode } from "react";
import {
  Dialog as AriaDialog,
  DropZone as AriaDropZone,
  GridList as AriaGridList,
  GridListItem as AriaGridListItem,
  Link as AriaLink,
  type LinkProps as AriaLinkProps,
  Meter as AriaMeter,
  ProgressBar as AriaProgressBar,
  Tab as AriaTab,
  TabList as AriaTabList,
  TabPanel as AriaTabPanel,
  Tabs as AriaTabs,
  type TabsProps as AriaTabsProps,
  Button,
  FileTrigger,
  Heading,
  type Key,
  Label,
  Modal,
  ModalOverlay,
  Text,
} from "react-aria-components";
import { Icon } from "./icons";

/* ---------- tabs ---------- */

/** Props of {@link Tabs}. */
export interface TabsProps extends Omit<AriaTabsProps, "className" | "style" | "children"> {
  readonly children: ReactNode;
}

/**
 * Sections of a screen. Horizontal: text tabs with a 2 px `text` indicator under the selected
 * one. Vertical: the home window's area list, a 28 px row per area with an icon.
 */
export function Tabs({ children, orientation = "horizontal", ...rest }: TabsProps) {
  return (
    <AriaTabs {...rest} orientation={orientation} className="ui-tabs">
      {children}
    </AriaTabs>
  );
}

/** The list of {@link Tab}s; `label` names it for screen readers. */
export function TabList({
  label,
  children,
}: {
  readonly label: string;
  readonly children: ReactNode;
}) {
  return (
    <AriaTabList aria-label={label} className="ui-tab-list">
      {children}
    </AriaTabList>
  );
}

/** Props of {@link Tab}. */
export interface TabProps {
  readonly id: Key;
  /** Sentence case. */
  readonly children: ReactNode;
  readonly icon?: ReactNode;
  /** A count or state after the label, e.g. a badge. */
  readonly trailing?: ReactNode;
  readonly isDisabled?: boolean;
}

/** One tab; ←→ (or ↑↓ when vertical) move between tabs and select at once. */
export function Tab({ id, children, icon, trailing, isDisabled }: TabProps) {
  return (
    <AriaTab id={id} className="ui-tab" {...(isDisabled ? { isDisabled } : {})}>
      {icon}
      <span className="ui-tab-label">{children}</span>
      {trailing}
    </AriaTab>
  );
}

/** The content of the selected tab. */
export function TabPanel({ id, children }: { readonly id: Key; readonly children: ReactNode }) {
  return (
    <AriaTabPanel id={id} className="ui-tab-panel">
      {children}
    </AriaTabPanel>
  );
}

/* ---------- tiles ---------- */

/** Props of {@link TileGrid}. */
export interface TileGridProps {
  /** Names the grid for screen readers. */
  readonly label: string;
  readonly children: ReactNode;
  /** Opens a tile: ↵ or a double click; a single click selects it. */
  readonly onOpen?: (id: Key) => void;
  readonly selectedKey?: Key | null;
  readonly onSelect?: (id: Key | null) => void;
  readonly renderEmptyState?: () => ReactNode;
}

/** A keyboard-navigable grid of {@link Tile}s, 232 px columns. Arrows move, ↵ opens. */
export function TileGrid({
  label,
  children,
  onOpen,
  selectedKey,
  onSelect,
  renderEmptyState,
}: TileGridProps) {
  return (
    <AriaGridList
      aria-label={label}
      className="ui-tiles"
      layout="grid"
      selectionMode="single"
      selectionBehavior="replace"
      disallowEmptySelection
      {...(selectedKey !== undefined
        ? { selectedKeys: selectedKey === null ? [] : [selectedKey] }
        : {})}
      onSelectionChange={(keys) => {
        if (keys === "all") return;
        const [key] = keys;
        onSelect?.(key ?? null);
      }}
      {...(onOpen ? { onAction: onOpen } : {})}
      {...(renderEmptyState ? { renderEmptyState } : {})}
    >
      {children}
    </AriaGridList>
  );
}

/** Props of {@link Tile}. */
export interface TileProps {
  readonly id: Key;
  /** The tile's name, in sentence case; also what screen readers say. */
  readonly name: string;
  /** A 16:9 picture: the film's frame, a brand's swatches, a primitive's drawing. */
  readonly media: ReactNode;
  /** One line under the name, `small` in `text-tertiary`: brand, date, duration. */
  readonly meta?: ReactNode;
  /** A badge or mark at the right of the name. */
  readonly trailing?: ReactNode;
}

/** A project, route or asset: media on top, name and meta below. Hover and selection are instant. */
export function Tile({ id, name, media, meta, trailing }: TileProps) {
  return (
    <AriaGridListItem id={id} textValue={name} className="ui-tile">
      <span className="ui-tile-media">{media}</span>
      <span className="ui-tile-text">
        <span className="ui-tile-head">
          <span className="ui-tile-name">{name}</span>
          {trailing}
        </span>
        {meta ? (
          <Text slot="description" className="ui-tile-meta">
            {meta}
          </Text>
        ) : null}
      </span>
    </AriaGridListItem>
  );
}

/* ---------- empty state, notice, badge ---------- */

/** Props of {@link EmptyState}. */
export interface EmptyStateProps {
  /** `display` type: what to do, not what is missing ("İlk filmini anlat", not "Proje yok"). */
  readonly title: string;
  /** One or two sentences, `body` in `text-secondary`. */
  readonly children?: ReactNode;
  /** The suggested start: at most one primary button. */
  readonly actions?: ReactNode;
}

/** No empty screen (urun-akisi.md §0): every empty area suggests a meaningful start. */
export function EmptyState({ title, children, actions }: EmptyStateProps) {
  return (
    <section className="ui-empty">
      <h2 className="ui-empty-title">{title}</h2>
      {children ? <p className="ui-empty-text">{children}</p> : null}
      {actions ? <div className="ui-empty-actions">{actions}</div> : null}
    </section>
  );
}

/** A state, always said in words beside its color. */
export type State = "ok" | "warn" | "error";

/** Props of {@link Notice}. */
export interface NoticeProps {
  /** Without a state the notice is neutral information. */
  readonly state?: State;
  readonly children: ReactNode;
  /** One action at the right, e.g. a ghost button. */
  readonly action?: ReactNode;
}

/** A one-line notice on a `fill` band: a mark in the state color and the message in words. */
export function Notice({ state, children, action }: NoticeProps) {
  return (
    <div className="ui-notice" data-state={state} role={state === "error" ? "alert" : "status"}>
      {state === "ok" ? <Icon name="check" /> : null}
      {state === "warn" || state === "error" ? <Icon name="warning" /> : null}
      <span className="ui-notice-text">{children}</span>
      {action}
    </div>
  );
}

/** Props of {@link Badge}. */
export interface BadgeProps {
  readonly children: ReactNode;
  /** Adds the state's mark; the text still says it. */
  readonly state?: State;
}

/** A short label on `fill`: a quality level, a version, a kind. `small` type, no capitals. */
export function Badge({ children, state }: BadgeProps) {
  return (
    <span className="ui-badge" data-state={state}>
      {state === "ok" ? <Icon name="check" /> : null}
      {state === "warn" || state === "error" ? <Icon name="warning" /> : null}
      {children}
    </span>
  );
}

/* ---------- progress and meter ---------- */

/** Props of {@link Progress}. */
export interface ProgressProps {
  readonly label: string;
  /** 0 to `maxValue`; omit for indeterminate. */
  readonly value?: number;
  readonly maxValue?: number;
  /** Replaces the percentage, e.g. "149 / 240 kare". */
  readonly valueText?: string;
  /** `ai`: the Kutup gradient, only while the director or the render farm works (§5.3). */
  readonly variant?: "neutral" | "ai";
  readonly labelHidden?: boolean;
}

/** A 4 px track on `fill`; the fill is `text-secondary`, or the Kutup gradient for AI work. */
export function Progress({
  label,
  value,
  maxValue = 100,
  valueText,
  variant = "neutral",
  labelHidden,
}: ProgressProps) {
  return (
    <AriaProgressBar
      className="ui-progress"
      data-variant={variant}
      {...(value === undefined ? { isIndeterminate: true } : { value })}
      maxValue={maxValue}
      {...(valueText ? { valueLabel: valueText } : {})}
    >
      {({ percentage, valueText: text }) => (
        <>
          <Label className="ui-progress-label" data-hidden={labelHidden || undefined}>
            {label}
          </Label>
          <span className="ui-progress-value">{text}</span>
          <span className="ui-progress-track">
            <span
              className="ui-progress-fill"
              style={percentage === undefined ? undefined : { width: `${percentage}%` }}
            />
          </span>
        </>
      )}
    </AriaProgressBar>
  );
}

/** Props of {@link Meter}. */
export interface MeterProps {
  readonly label: string;
  readonly value: number;
  readonly maxValue: number;
  /** e.g. "1.240 / 3.000 kredi". */
  readonly valueText: string;
}

/** A level that is read, not awaited: credits left this month. Same drawing as Progress. */
export function Meter({ label, value, maxValue, valueText }: MeterProps) {
  return (
    <AriaMeter className="ui-progress" value={value} maxValue={maxValue} valueLabel={valueText}>
      {({ percentage }) => (
        <>
          <Label className="ui-progress-label">{label}</Label>
          <span className="ui-progress-value">{valueText}</span>
          <span className="ui-progress-track">
            <span className="ui-progress-fill" style={{ width: `${percentage}%` }} />
          </span>
        </>
      )}
    </AriaMeter>
  );
}

/* ---------- table ---------- */

/** A column of a {@link Table}. */
export interface Column {
  readonly id: string;
  /** Sentence case. */
  readonly label: string;
  /** Numbers align right, as tabular figures. */
  readonly align?: "start" | "end";
}

/** A row of a {@link Table}; cells follow the columns' order. */
export interface Row {
  readonly id: Key;
  readonly cells: readonly ReactNode[];
}

/** Props of {@link Table}. */
export interface TableProps {
  /** Names the table for screen readers. */
  readonly label: string;
  readonly columns: readonly Column[];
  readonly rows: readonly Row[];
  /** A last row set apart by a hairline, e.g. the total. */
  readonly footer?: readonly ReactNode[];
}

/** A static table: 28 px rows, hairlines, `small` headers in `text-tertiary`. Not interactive. */
export function Table({ label, columns, rows, footer }: TableProps) {
  return (
    <table className="ui-table" aria-label={label}>
      <thead>
        <tr>
          {columns.map((c) => (
            <th key={c.id} scope="col" data-align={c.align}>
              {c.label}
            </th>
          ))}
        </tr>
      </thead>
      <tbody>
        {rows.map((r) => (
          <tr key={r.id}>
            {r.cells.map((cell, i) => (
              <td key={columns[i]?.id ?? i} data-align={columns[i]?.align}>
                {cell}
              </td>
            ))}
          </tr>
        ))}
      </tbody>
      {footer ? (
        <tfoot>
          <tr>
            {footer.map((cell, i) => (
              <td key={columns[i]?.id ?? i} data-align={columns[i]?.align}>
                {cell}
              </td>
            ))}
          </tr>
        </tfoot>
      ) : null}
    </table>
  );
}

/* ---------- swatch ---------- */

/** Props of {@link Swatch}. */
export interface SwatchProps {
  /** The brand's own color, as CSS. Content, not chrome: the one place a palette shows (§5.3). */
  readonly color: string;
  /** The brand's name for it, in sentence case. */
  readonly name: string;
  /** The value as written in the kit, e.g. "#0e1726". */
  readonly value: string;
  /** `s`: a 16 px chip in a row. `l`: a 64 px square with the name and value under it. */
  readonly size?: "s" | "l";
}

/** A color of a brand kit; the name and value are read with it. */
export function Swatch({ color, name, value, size = "s" }: SwatchProps) {
  return (
    <span className="ui-swatch" data-size={size} role="img" aria-label={`${name} ${value}`}>
      <span className="ui-swatch-color" style={{ "--swatch": color } as CSSProperties} />
      {size === "l" ? (
        <span className="ui-swatch-text">
          <span>{name}</span>
          <span className="ui-swatch-value">{value}</span>
        </span>
      ) : null}
    </span>
  );
}

/* ---------- dialog ---------- */

/** Props of {@link Dialog}. */
export interface DialogProps {
  readonly isOpen: boolean;
  readonly onOpenChange: (isOpen: boolean) => void;
  /** `title` type, sentence case. */
  readonly title: string;
  readonly children: ReactNode;
  /** Buttons at the bottom right; one primary at most. Each closes the dialog itself. */
  readonly actions?: ReactNode;
  /** `wide`: the width of the command palette, for before/after comparisons. */
  readonly size?: "default" | "wide";
}

/** A modal on `raised` over the `scrim`; opens with `motion.quick`, closes with esc. */
export function Dialog({ isOpen, onOpenChange, title, children, actions, size }: DialogProps) {
  return (
    <ModalOverlay className="ui-scrim" isOpen={isOpen} onOpenChange={onOpenChange} isDismissable>
      <Modal className="ui-dialog" data-size={size}>
        <AriaDialog className="ui-dialog-body">
          <Heading slot="title" className="ui-dialog-title">
            {title}
          </Heading>
          <div className="ui-dialog-content">{children}</div>
          {actions ? <div className="ui-dialog-actions">{actions}</div> : null}
        </AriaDialog>
      </Modal>
    </ModalOverlay>
  );
}

/* ---------- drop zone ---------- */

/** Props of {@link DropZone}. */
export interface DropZoneProps {
  /** What to drop, in sentence case: "Logo, font ve marka rehberini buraya bırak". */
  readonly label: string;
  /** Accepted media types, e.g. `["image/svg+xml", "font/ttf"]`; everything when omitted. */
  readonly accept?: readonly string[];
  readonly onFiles: (files: readonly File[]) => void;
  readonly isDisabled?: boolean;
}

/** A hairline-dashed area that takes dropped files; the button opens the file picker. */
export function DropZone({ label, accept, onFiles, isDisabled }: DropZoneProps) {
  return (
    <AriaDropZone
      className="ui-dropzone"
      aria-label={label}
      {...(isDisabled ? { isDisabled } : {})}
      getDropOperation={(types) =>
        !accept || accept.some((t) => types.has(t)) ? "copy" : "cancel"
      }
      onDrop={async (e) => {
        const files: File[] = [];
        for (const item of e.items) {
          if (item.kind === "file") files.push(await item.getFile());
        }
        if (files.length > 0) onFiles(files);
      }}
    >
      <Icon name="plus" />
      <Text slot="label" className="ui-dropzone-text">
        {label}
      </Text>
      <FileTrigger
        allowsMultiple
        {...(accept ? { acceptedFileTypes: [...accept] } : {})}
        onSelect={(list) => {
          if (list && list.length > 0) onFiles(Array.from(list));
        }}
      >
        <Button className="ui-button" data-variant="ghost" {...(isDisabled ? { isDisabled } : {})}>
          Dosya seç
        </Button>
      </FileTrigger>
    </AriaDropZone>
  );
}

/* ---------- link ---------- */

/** A text link in `text` with an underline; `href` opens, a plain one acts with `onPress`. */
export function Link(props: Omit<AriaLinkProps, "className" | "style">) {
  return <AriaLink {...props} className="ui-link" />;
}
