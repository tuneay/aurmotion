// Text entry and checks for the panels and the home screen: brand URL, the film's brief, a
// project name. Values that are numbers use ValueField instead. React Aria carries the
// labelling, validation and keyboard; the look is `fill` with `ring` on focus.
import type { ReactNode } from "react";
import {
  Checkbox as AriaCheckbox,
  type CheckboxProps as AriaCheckboxProps,
  TextArea as AriaTextArea,
  TextField as AriaTextField,
  type TextFieldProps as AriaTextFieldProps,
  FieldError,
  Input,
  Label,
  Text,
} from "react-aria-components";
import { Icon } from "./icons";

/** Props shared by {@link TextField} and {@link TextArea}. */
interface TextProps
  extends Omit<AriaTextFieldProps, "className" | "style" | "children" | "isInvalid"> {
  /** Sentence case. Always present for screen readers; `labelHidden` keeps it off the screen. */
  readonly label: string;
  readonly labelHidden?: boolean;
  readonly placeholder?: string;
  /** A hint under the field, `small` in `text-tertiary`. */
  readonly description?: ReactNode;
  /** Said in words, with the warning mark, in `error`; it also marks the field invalid. */
  readonly errorMessage?: ReactNode;
}

/** Props of {@link TextField}. */
export interface TextFieldProps extends TextProps {
  /** An icon or a short text before the input, e.g. "https://". */
  readonly leading?: ReactNode;
}

/** A single-line text field on a 28 px row: `fill` well, `radius.m`, `ring` on focus. */
export function TextField({
  label,
  labelHidden,
  placeholder,
  description,
  errorMessage,
  leading,
  ...rest
}: TextFieldProps) {
  return (
    <AriaTextField {...rest} className="ui-field" isInvalid={Boolean(errorMessage)}>
      <Label className="ui-field-label" data-hidden={labelHidden || undefined}>
        {label}
      </Label>
      <div className="ui-field-well">
        {leading ? <span className="ui-field-leading">{leading}</span> : null}
        <Input className="ui-field-input" {...(placeholder ? { placeholder } : {})} />
      </div>
      {description ? (
        <Text slot="description" className="ui-field-note">
          {description}
        </Text>
      ) : null}
      <FieldError className="ui-field-error">
        <Icon name="warning" />
        {errorMessage}
      </FieldError>
    </AriaTextField>
  );
}

/** Props of {@link TextArea}. */
export interface TextAreaProps extends TextProps {
  /** `body`: a note. `query`: the film's brief, in `query` type and two rows tall. */
  readonly size?: "body" | "query";
  readonly rows?: number;
}

/** A multi-line text field; the brief on the home screen is its `query` size. */
export function TextArea({
  label,
  labelHidden,
  placeholder,
  description,
  errorMessage,
  size = "body",
  rows = 2,
  ...rest
}: TextAreaProps) {
  return (
    <AriaTextField
      {...rest}
      className="ui-field"
      data-size={size}
      isInvalid={Boolean(errorMessage)}
    >
      <Label className="ui-field-label" data-hidden={labelHidden || undefined}>
        {label}
      </Label>
      <div className="ui-field-well">
        <AriaTextArea
          className="ui-field-input"
          rows={rows}
          {...(placeholder ? { placeholder } : {})}
        />
      </div>
      {description ? (
        <Text slot="description" className="ui-field-note">
          {description}
        </Text>
      ) : null}
      <FieldError className="ui-field-error">
        <Icon name="warning" />
        {errorMessage}
      </FieldError>
    </AriaTextField>
  );
}

/** Props of {@link Checkbox}. */
export interface CheckboxProps extends Omit<AriaCheckboxProps, "className" | "style" | "children"> {
  /** Sentence case. */
  readonly children: ReactNode;
  /** A second line under the label, `small` in `text-tertiary`. */
  readonly description?: ReactNode;
}

/** A 16 px box with the label at its right; selected is `text` with a `frame` check. */
export function Checkbox({ children, description, ...rest }: CheckboxProps) {
  return (
    <AriaCheckbox {...rest} className="ui-checkbox">
      {({ isSelected, isIndeterminate }) => (
        <>
          <span className="ui-checkbox-box" aria-hidden="true">
            {isIndeterminate ? <Icon name="minus" /> : isSelected ? <Icon name="check" /> : null}
          </span>
          <span className="ui-checkbox-text">
            <span>{children}</span>
            {description ? <span className="ui-field-note">{description}</span> : null}
          </span>
        </>
      )}
    </AriaCheckbox>
  );
}
