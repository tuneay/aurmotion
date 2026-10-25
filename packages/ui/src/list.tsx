// Rows of the scene sidebar and of the layer list. Selection is `selected`, hover `hover`; both
// are instant (motion.instant). ↑↓ move, ↵ and space select.
import type { ReactNode } from "react";
import {
  type Key,
  ListBox,
  ListBoxItem,
  type ListBoxProps,
  type Selection,
  Text,
} from "react-aria-components";
import { Icon } from "./icons";

/** Props of {@link List}. */
export interface ListProps<T extends object>
  extends Omit<ListBoxProps<T>, "className" | "style" | "selectionMode" | "onSelectionChange"> {
  /** Names the list for screen readers. */
  readonly "aria-label": string;
  readonly onSelect?: (key: Key) => void;
}

/** A single-selection list of {@link SceneRow}s or {@link LayerRow}s; the selection follows ↑↓. */
export function List<T extends object>({ onSelect, ...rest }: ListProps<T>) {
  return (
    <ListBox
      {...rest}
      className="ui-list"
      selectionMode="single"
      selectionBehavior="replace"
      disallowEmptySelection
      onSelectionChange={(keys: Selection) => {
        if (keys === "all") return;
        const [key] = keys;
        if (key !== undefined) onSelect?.(key);
      }}
    />
  );
}

/** Props of {@link SceneRow}. */
export interface SceneRowProps {
  readonly id: Key;
  readonly name: string;
  /** The scene's span, e.g. "0:00 – 0:02"; computed from the document, never typed. */
  readonly span: string;
  /** The scene's first frame, 64 px wide at 16:9. */
  readonly thumbnail: ReactNode;
}

/** A scene: thumbnail, name and span. */
export function SceneRow({ id, name, span, thumbnail }: SceneRowProps) {
  return (
    <ListBoxItem id={id} textValue={name} className="ui-row" data-kind="scene">
      <span className="ui-thumb">{thumbnail}</span>
      <span className="ui-row-text">
        <Text slot="label" className="ui-row-name">
          {name}
        </Text>
        <Text slot="description" className="ui-row-meta">
          {span}
        </Text>
      </span>
    </ListBoxItem>
  );
}

/** The role of a layer; it picks the icon here and the clip tint on the timeline. */
export type LayerRole = "text" | "shape" | "media" | "audio";

/** Props of {@link LayerRow}. */
export interface LayerRowProps {
  readonly id: Key;
  readonly name: string;
  readonly type: LayerRole;
  /** Trailing marks, e.g. a warning; not interactive, since an option cannot hold controls. */
  readonly trailing?: ReactNode;
}

/** A layer: role icon, name and optional trailing content on a 28 px row. */
export function LayerRow({ id, name, type, trailing }: LayerRowProps) {
  return (
    <ListBoxItem id={id} textValue={name} className="ui-row" data-kind="layer" data-role={type}>
      <Icon name={type} />
      <span className="ui-row-name">{name}</span>
      {trailing ? <span className="ui-row-trailing">{trailing}</span> : null}
    </ListBoxItem>
  );
}

/** Props of {@link VersionRow}. */
export interface VersionRowProps {
  readonly id: Key;
  readonly name: string;
  /** Where it is in the log, e.g. "kayıt 12"; computed from the project, never typed. */
  readonly meta: string;
  /** It is the current state: a check after it, named for screen readers. */
  readonly current?: boolean;
}

/** A named version of the project (ADR 0094): its name and its place in the log. */
export function VersionRow({ id, name, meta, current }: VersionRowProps) {
  return (
    <ListBoxItem id={id} textValue={name} className="ui-row" data-kind="version">
      <span className="ui-row-text">
        <Text slot="label" className="ui-row-name">
          {name}
        </Text>
        <Text slot="description" className="ui-row-meta">
          {meta}
        </Text>
      </span>
      {current ? (
        <span className="ui-row-trailing">
          <Icon name="check" label="şimdiki durum" />
        </span>
      ) : null}
    </ListBoxItem>
  );
}
