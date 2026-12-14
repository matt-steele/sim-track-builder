/**
 * A slider's readout that can be tapped to type an exact value (Matt, Dec 14), such as a
 * corner's degrees to a fraction of a degree, when the slider's steps are too coarse.
 *
 * @module ui/TypedValue
 */
import { useState, type KeyboardEvent } from 'react'
import { formatTyped, parseTyped } from './slider-math'

/** Props for {@link TypedValue}. */
export interface TypedValueProps {
  /** The current value, in the units shown. */
  readonly value: number
  /** Unit text shown after the value, for example "°". */
  readonly unit: string
  /** Smallest value accepted; a lower one is raised to it. */
  readonly min: number
  /** Largest value accepted; a higher one is lowered to it. */
  readonly max: number
  /** What the value is, for the field's accessible name. */
  readonly label: string
  /** Fixed decimal places for the readout; left out, it shows up to two and drops trailing zeros. */
  readonly decimals?: number
  /** Called with the typed value, held within the range. */
  readonly onCommit: (value: number) => void
}

/** A typed value without its label, for a slider to pass in when its readout can be typed. */
export type TypedEntry = Omit<TypedValueProps, 'label'>

/**
 * The tappable readout: a button showing the value, which turns into a text field while typing.
 *
 * @param props - See {@link TypedValueProps}.
 * @param props.value - The current value.
 * @param props.unit - Unit text.
 * @param props.min - Smallest value.
 * @param props.max - Largest value.
 * @param props.label - What the value is.
 * @param props.decimals - Fixed decimal places for the readout.
 * @param props.onCommit - Called with the typed value.
 * @returns The readout button, or the field while editing.
 */
export function TypedValue({ value, unit, min, max, label, decimals, onCommit }: TypedValueProps) {
  // Step 1: the text being typed, or null when not editing.
  const [text, setText] = useState<string | null>(null)
  // Step 2: Enter or leaving the field keeps a valid number; Escape or anything else puts the old value back.
  const finish = (keep: boolean) => {
    const typed = text === null ? null : parseTyped(text, min, max)
    if (keep && typed !== null && typed !== value) onCommit(typed)
    setText(null)
  }
  const onKeyDown = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === 'Enter') finish(true)
    if (e.key === 'Escape') finish(false)
  }
  if (text === null) {
    const shown = decimals === undefined ? formatTyped(value) : value.toFixed(decimals)
    return (
      <button type="button" className="control-value typed-value" aria-label={`${label}: ${shown} ${unit}. Tap to type a value`} onClick={() => setText(formatTyped(value))}>
        {shown} {unit}
      </button>
    )
  }
  return (
    <span className="control-value typed-value-edit">
      <input aria-label={`Type ${label.toLowerCase()}`} className="typed-value-input" inputMode="decimal" autoFocus value={text} onChange={(e) => setText(e.currentTarget.value)} onKeyDown={onKeyDown} onBlur={() => finish(true)} onFocus={(e) => e.currentTarget.select()} />
      {unit}
    </span>
  )
}
