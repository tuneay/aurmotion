// The boxless value (tasarim-sistemi.md §2.5): label left, value right as plain text. The well
// shows only on hover and while editing. Dragging the label scrubs the value, following the
// pointer on `motion.drag`.
import { type MouseEvent, type PointerEvent, useRef, useState } from "react";
import { Group, Input, Label, NumberField } from "react-aria-components";
import { useSpringFollower } from "./motion";

/** Props of {@link ValueField}. */
export interface ValueFieldProps {
  /** Sentence case; drag it to scrub. */
  readonly label: string;
  /**
   * `row`: the label on the left of a 28 px row, the value right.
   * `inline`: a short label inside the well, for pairs such as x and y.
   */
  readonly layout?: "row" | "inline";
  readonly value?: number;
  readonly defaultValue?: number;
  readonly onChange?: (value: number) => void;
  readonly minValue?: number;
  readonly maxValue?: number;
  /** One arrow press and one scrub step. */
  readonly step?: number;
  /** A lowercase unit after the value: px, ms, sn, %. */
  readonly unit?: string;
  /** Digits and style; grouping is off, since a value reads as typed (1284, not 1.284). */
  readonly formatOptions?: Intl.NumberFormatOptions;
  readonly isDisabled?: boolean;
}

/** Pointer travel for one step while scrubbing; ⇧ makes a step ten times larger. */
const PX_PER_STEP = 2;

function clamp(v: number, min: number | undefined, max: number | undefined): number {
  return Math.min(max ?? Number.POSITIVE_INFINITY, Math.max(min ?? Number.NEGATIVE_INFINITY, v));
}

/** A numeric value without a box. ↑↓ step it, ↵ commits a typed value, esc leaves the field. */
export function ValueField({
  label,
  layout = "row",
  value,
  defaultValue = 0,
  onChange,
  minValue,
  maxValue,
  step = 1,
  unit,
  formatOptions,
  isDisabled,
}: ValueFieldProps) {
  const [inner, setInner] = useState(defaultValue);
  const current = value ?? inner;
  const [scrubbing, setScrubbing] = useState(false);
  const drag = useRef({ x: 0, from: 0, pointer: -1, moved: false });

  const emit = (next: number) => {
    if (value === undefined) setInner(next);
    onChange?.(next);
  };
  // Every frame lands on a whole step, so the values the engine sees are values a user could type.
  const follower = useSpringFollower((v) =>
    emit(clamp(Math.round(v / step) * step, minValue, maxValue)),
  );

  const onPointerDown = (e: PointerEvent<HTMLLabelElement>) => {
    if (isDisabled || e.button !== 0) return;
    e.preventDefault();
    e.currentTarget.setPointerCapture(e.pointerId);
    drag.current = { x: e.clientX, from: current, pointer: e.pointerId, moved: false };
    follower.reset(current);
    setScrubbing(true);
  };
  const onPointerMove = (e: PointerEvent<HTMLLabelElement>) => {
    if (drag.current.pointer !== e.pointerId) return;
    if (Math.abs(e.clientX - drag.current.x) >= PX_PER_STEP) drag.current.moved = true;
    const steps = Math.trunc((e.clientX - drag.current.x) / PX_PER_STEP) * (e.shiftKey ? 10 : 1);
    follower.to(clamp(drag.current.from + steps * step, minValue, maxValue), follower.reduced);
  };
  const onPointerEnd = (e: PointerEvent<HTMLLabelElement>) => {
    if (drag.current.pointer !== e.pointerId) return;
    drag.current.pointer = -1;
    setScrubbing(false);
  };
  // A click on the label edits the value; the click that ends a scrub does not.
  const onClick = (e: MouseEvent<HTMLLabelElement>) => {
    if (drag.current.moved) e.preventDefault();
  };

  return (
    <NumberField
      className="ui-value"
      data-layout={layout}
      data-scrubbing={scrubbing || undefined}
      value={current}
      onChange={(v) => {
        if (!Number.isNaN(v)) emit(v);
      }}
      step={step}
      {...(minValue !== undefined ? { minValue } : {})}
      {...(maxValue !== undefined ? { maxValue } : {})}
      formatOptions={{ useGrouping: false, ...formatOptions }}
      {...(isDisabled ? { isDisabled } : {})}
    >
      <Label
        className="ui-value-label"
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={onPointerEnd}
        onPointerCancel={onPointerEnd}
        onClick={onClick}
      >
        {label}
      </Label>
      <Group className="ui-value-well">
        <Input className="ui-value-input" />
        {unit ? <span className="ui-value-unit">{unit}</span> : null}
      </Group>
    </NumberField>
  );
}
