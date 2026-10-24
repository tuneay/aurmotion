// Our own icons (TYP-18: no stock icon set), built from icons.json, the source the engine reads
// too (tasarim-sistemi.md §12). 16 px grid, 1.5 px stroke (`size.icon`, `size.icon-stroke`),
// round caps and joins; color comes from `currentColor`.
import type { SVGProps } from "react";
import data from "../icons.json";

/** An icon's drawing in icons.json. */
interface IconData {
  readonly doc: string;
  readonly d: readonly string[];
  readonly filled?: boolean;
  readonly stroke?: number;
}

/** The name of an icon in icons.json. */
export type IconName = Exclude<keyof typeof data, "$comment">;

const ICONS = data as unknown as Readonly<Record<IconName, IconData>>;

/** Every icon name, in icons.json order. */
export const ICON_NAMES = Object.keys(data).filter((k) => k !== "$comment") as IconName[];

/** Props every icon takes; icons are decorative unless given a label. */
export type IconProps = Omit<SVGProps<SVGSVGElement>, "children" | "name"> & {
  readonly label?: string;
};

/** One icon by name. */
export function Icon({ name, label, ...rest }: IconProps & { readonly name: IconName }) {
  const icon = ICONS[name];
  return (
    <svg
      viewBox="0 0 16 16"
      className="ui-icon"
      data-icon={name}
      data-filled={icon.filled || undefined}
      role={label ? "img" : undefined}
      aria-label={label}
      aria-hidden={label ? undefined : true}
      {...rest}
    >
      {icon.d.map((d) => (
        <path key={d} d={d} strokeWidth={icon.stroke} />
      ))}
    </svg>
  );
}

/** The logo's 16 px sparkle path (ADR 0023), for drawings that fill it with the Kutup gradient. */
export const SPARKLE_PATH = ICONS.sparkle.d[0] ?? "";
