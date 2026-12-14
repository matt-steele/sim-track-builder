/**
 * A labelled slider with a large thumb and a live value readout (UI contract: ControlProps).
 *
 * @module ui/SliderControl
 */
import { useId } from 'react'
import type { ControlProps } from './contract'
import { TypedValue } from './TypedValue'

/** Extra props for the slider. */
export interface SliderExtra {
  /** Smallest value. */
  readonly min: number
  /** Largest value. */
  readonly max: number
  /** Step between values. */
  readonly step: number
  /** Unit text shown after the value, for example "m" or "°". */
  readonly unit: string
  /** Decimal places in the readout; left out, a typeable readout shows up to two (dropping trailing zeros) and a plain one none. */
  readonly decimals?: number
  /** Extra words after the readout, for example the name of a preset the value matches. */
  readonly detail?: string
  /** Marks under the slider, at values in the units it shows; `on` highlights one. */
  readonly ticks?: readonly SliderTick[]
  /** False keeps the readout as plain text; by default the user can tap it and type any value in the range, finer than the slider's steps (Matt, Dec 14). */
  readonly typeable?: boolean
  /** Called with a typed value instead of onChange, for a slider that rounds or snaps what it is dragged to. */
  readonly onType?: (value: number) => void
}

/** A mark under the slider. */
export interface SliderTick {
  /** Where, in the units the slider shows. */
  readonly value: number
  /** The text under the mark. */
  readonly label: string
  /** True highlights it, for example when the slider sits on it. */
  readonly on?: boolean
}

/**
 * Slider control. Values are in the units it shows.
 *
 * @param props - Control props plus range and unit.
 * @param props.value - Current value.
 * @param props.onChange - Called with the new value while dragging.
 * @param props.label - Visible label.
 * @param props.min - Smallest value.
 * @param props.max - Largest value.
 * @param props.step - Step between values.
 * @param props.unit - Unit text.
 * @param props.decimals - Decimal places in the readout.
 * @param props.detail - Extra words after the readout.
 * @param props.ticks - Marks under the slider.
 * @param props.typeable - False keeps the readout as plain text.
 * @param props.onType - Called with a typed value instead of onChange.
 * @param props.disabled - Disables the slider.
 * @returns The labelled range input with its readout.
 */
export function SliderControl({ value, onChange, label, min, max, step, unit, decimals, detail, ticks, typeable = true, onType, disabled }: ControlProps<number> & SliderExtra) {
  // Show the value next to the label so it is readable while a thumb covers the track.
  const id = useId()
  const shown = Math.min(max, Math.max(min, value))
  return (
    <div className="control">
      <label htmlFor={id} className="control-label control-label-row">
        <span>{label}</span>
        <span className="control-readout">
          {typeable ? (
            <TypedValue value={shown} unit={unit} min={min} max={max} label={label} decimals={decimals} onCommit={onType ?? onChange} />
          ) : (
            <output htmlFor={id} className="control-value">
              {shown.toFixed(decimals ?? 0)} {unit}
            </output>
          )}
          {detail && <span className="control-detail"> · {detail}</span>}
        </span>
      </label>
      <input
        id={id}
        type="range"
        className="slider"
        min={min}
        max={max}
        step={step}
        value={shown}
        disabled={disabled}
        onChange={(e) => onChange(Number(e.currentTarget.value))}
      />
      {ticks && (
        // The marks sit under the thumb's centre, which travels half a thumb in from each end.
        <div className="slider-ticks" aria-hidden="true">
          {ticks.map((t) => (
            <span key={t.value} className={t.on ? 'slider-tick slider-tick-on' : 'slider-tick'} style={{ left: `${((t.value - min) / (max - min)) * 100}%` }}>
              {t.label}
            </span>
          ))}
        </div>
      )}
    </div>
  )
}
