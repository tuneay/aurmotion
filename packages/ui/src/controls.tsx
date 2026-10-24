import type { ReactNode } from "react";
import {
  Slider as AriaSlider,
  type Key,
  Label,
  SliderOutput,
  SliderThumb,
  SliderTrack,
  Switch,
  ToggleButton,
  ToggleButtonGroup,
} from "react-aria-components";

/** One segment of a {@link SegmentedControl}. */
export interface Segment<K extends Key> {
  readonly id: K;
  /** Sentence case. */
  readonly label: ReactNode;
  /** Required when the label is an icon. */
  readonly ariaLabel?: string;
}

/** Props of {@link SegmentedControl}. */
export interface SegmentedControlProps<K extends Key> {
  /** Names the group for screen readers. */
  readonly label: string;
  readonly segments: readonly Segment<K>[];
  readonly selected: K;
  readonly onChange: (id: K) => void;
  readonly isDisabled?: boolean;
}

/**
 * Exactly one of a few options (design / motion, wrap / fill / fixed). The track is `fill`; the
 * selected segment is `raised` with `shadow.control`. Arrow keys move between segments.
 */
export function SegmentedControl<K extends Key>({
  label,
  segments,
  selected,
  onChange,
  isDisabled,
}: SegmentedControlProps<K>) {
  return (
    <ToggleButtonGroup
      aria-label={label}
      className="ui-segmented"
      selectionMode="single"
      disallowEmptySelection
      selectedKeys={[selected]}
      onSelectionChange={(keys) => {
        const [next] = keys;
        const segment = segments.find((s) => s.id === next);
        if (segment) onChange(segment.id);
      }}
      {...(isDisabled ? { isDisabled } : {})}
    >
      {segments.map((s) => (
        <ToggleButton
          key={s.id}
          id={s.id}
          className="ui-segment"
          {...(s.ariaLabel ? { "aria-label": s.ariaLabel } : {})}
        >
          {s.label}
        </ToggleButton>
      ))}
    </ToggleButtonGroup>
  );
}

/** Props of {@link Toggle}. */
export interface ToggleProps {
  /** Shown on the left in `text-secondary`, like a value label. */
  readonly label: string;
  readonly isSelected?: boolean;
  readonly defaultSelected?: boolean;
  readonly onChange?: (isSelected: boolean) => void;
  readonly isDisabled?: boolean;
}

/** An on/off switch on a 28 px row: label left, 30 × 18 track right. */
export function Toggle({ label, ...rest }: ToggleProps) {
  return (
    <Switch {...rest} className="ui-toggle">
      <span className="ui-row-label">{label}</span>
      <span className="ui-toggle-track" aria-hidden="true" />
    </Switch>
  );
}

/** Props of {@link Slider}. */
export interface SliderProps {
  readonly label: string;
  readonly value?: number;
  readonly defaultValue?: number;
  readonly onChange?: (value: number) => void;
  readonly minValue?: number;
  readonly maxValue?: number;
  readonly step?: number;
  /** Formats the value shown on the right, e.g. percent. */
  readonly formatOptions?: Intl.NumberFormatOptions;
  readonly isDisabled?: boolean;
}

/** A 28 px row: label left, a 4 px track with a 14 px knob, the value right in `value` type. */
export function Slider({ label, ...rest }: SliderProps) {
  return (
    <AriaSlider {...rest} className="ui-slider">
      <Label className="ui-row-label">{label}</Label>
      <SliderTrack className="ui-slider-track">
        {({ state }) => (
          <>
            <span
              className="ui-slider-fill"
              style={{ width: `${state.getThumbPercent(0) * 100}%` }}
            />
            <SliderThumb className="ui-slider-thumb" />
          </>
        )}
      </SliderTrack>
      <SliderOutput className="ui-slider-output" />
    </AriaSlider>
  );
}
