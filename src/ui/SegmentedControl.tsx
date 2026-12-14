/**
 * A row of big, thumb-friendly buttons for picking one option (UI contract: ControlProps).
 *
 * @module ui/SegmentedControl
 */
import { useId } from 'react'
import type { ControlProps } from './contract'

/** One choice in a segmented control. */
export interface SegmentOption<V extends string> {
  /** The value this choice stands for. */
  readonly value: V
  /** Visible text. */
  readonly label: string
}

/** Extra props for the segmented control. */
export interface SegmentedExtra<V extends string> {
  /** The choices, in display order. */
  readonly options: readonly SegmentOption<V>[]
}

/**
 * Segmented control.
 *
 * @param props - Control props plus the options.
 * @param props.value - Selected value.
 * @param props.onChange - Called with the newly picked value.
 * @param props.label - Visible group label.
 * @param props.options - The choices.
 * @param props.disabled - Disables every choice.
 * @returns A labelled radio group of buttons.
 */
export function SegmentedControl<V extends string>({ value, onChange, label, options, disabled }: ControlProps<V> & SegmentedExtra<V>) {
  // Each option is a radio-style button; the group is labelled for screen readers.
  const labelId = useId()
  return (
    <div className="control">
      <span id={labelId} className="control-label">
        {label}
      </span>
      <div role="radiogroup" aria-labelledby={labelId} className="segmented">
        {options.map((o) => (
          <button
            key={o.value}
            type="button"
            role="radio"
            aria-checked={o.value === value}
            disabled={disabled}
            className={o.value === value ? 'segment segment-on' : 'segment'}
            onClick={() => onChange(o.value)}
          >
            {o.label}
          </button>
        ))}
      </div>
    </div>
  )
}
