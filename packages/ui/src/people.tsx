// People and marks. Color never carries meaning alone (tasarim-sistemi.md §5.2): every mark has
// a shape (sparkle, triangle, initial) and a tooltip that says what it is.
import { type ReactNode, useId } from "react";
import { Button } from "react-aria-components";
import { Icon, SPARKLE_PATH } from "./icons";
import { Tip } from "./overlays";

/** One of the six collaborator colors (`color.person-1` … `person-6`). */
export type PersonColor = 1 | 2 | 3 | 4 | 5 | 6;

/** A collaborator. */
export interface Person {
  readonly name: string;
  readonly color: PersonColor;
}

function initial(name: string): string {
  // The first letter as written; names keep their own case (an avatar is not a label).
  return Array.from(name.trim())[0] ?? "";
}

/** A 22 px circle in the person's color with their initial; the name is its accessible label. */
export function Avatar({ person }: { readonly person: Person }) {
  return (
    <span className="ui-avatar" data-person={person.color} role="img" aria-label={person.name}>
      {initial(person.name)}
    </span>
  );
}

/** Overlapping avatars, each ringed in `frame` so they read apart. */
export function AvatarGroup({
  people,
  label,
}: {
  readonly people: readonly Person[];
  readonly label: string;
}) {
  return (
    <ul className="ui-avatar-group" aria-label={label}>
      {people.map((p) => (
        <li key={p.name}>
          <Avatar person={p} />
        </li>
      ))}
    </ul>
  );
}

/** Props of {@link Marker}. */
export type MarkerProps = {
  /** What the tooltip says, e.g. "0:02,4'te başlık ile kart aynı karede giriyor." */
  readonly message: ReactNode;
  /** Opens the suggestion, the warning or the comment. */
  readonly onPress?: () => void;
} & (
  | {
      /** The director's suggestion. Aurora only while the director is at work (ADR 0025). */
      readonly kind: "director";
      readonly isWorking?: boolean;
    }
  | { readonly kind: "warning" }
  | { readonly kind: "comment"; readonly author: Person }
);

/** The sparkle in the Kutup gradient (`ai-start` → `ai-end`): the director is working. */
function AuroraSparkle() {
  const id = useId();
  return (
    <svg viewBox="0 0 16 16" className="ui-icon" data-filled aria-hidden="true">
      <defs>
        <linearGradient id={id} x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" style={{ stopColor: "var(--color-ai-start)" }} />
          <stop offset="1" style={{ stopColor: "var(--color-ai-end)" }} />
        </linearGradient>
      </defs>
      <path
        d={SPARKLE_PATH}
        strokeWidth="0.92"
        style={{ fill: `url("#${id}")`, stroke: `url("#${id}")` }}
      />
    </svg>
  );
}

const KIND_NAME = { director: "Yönetmen önerisi", warning: "Uyarı", comment: "Yorum" } as const;

/**
 * A 16 px mark on the timeline ruler, a comment list or a review page: the director's sparkle,
 * a warning triangle in `warn`, or a comment in its author's color. The hit area is 24 px.
 */
export function Marker(props: MarkerProps) {
  const { kind, message, onPress } = props;
  const name = kind === "comment" ? `${KIND_NAME.comment}: ${props.author.name}` : KIND_NAME[kind];
  return (
    <Tip content={message}>
      <Button
        className="ui-marker"
        data-kind={kind}
        data-working={(kind === "director" && props.isWorking) || undefined}
        data-person={kind === "comment" ? props.author.color : undefined}
        aria-label={name}
        {...(onPress ? { onPress } : {})}
      >
        {kind === "director" ? props.isWorking ? <AuroraSparkle /> : <Icon name="sparkle" /> : null}
        {kind === "warning" ? <Icon name="warning" /> : null}
        {kind === "comment" ? initial(props.author.name) : null}
      </Button>
    </Tip>
  );
}
