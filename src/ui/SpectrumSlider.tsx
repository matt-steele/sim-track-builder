/**
 * A smooth slider between two named ends, with a plain-words readout of where it sits
 * (UI contract: ControlProps). Used for corner radius, radius change and width change (TRK-4).
 *
 * @module ui/SpectrumSlider
 */
import { useId } from 'react'
import type { ControlProps } from './contract'
import { snapToMiddle } from './slider-math'
import { TypedValue, type TypedEntry } from './TypedValue'

/** Extra props for the spectrum slider. */
export interface SpectrumExtra {
  /** Value at the left end. */
  readonly min: number
  /** Value at the right end. */
  readonly max: number
  /** Word under the left end, for example "Decreasing". Leave out both ends for a slider whose readout says it all. */
  readonly startLabel?: string
  /** Word under the right end, for example "Increasing". */
  readonly endLabel?: string
  /** Word under the middle, for example "Constant". Values near the middle snap to it. */
  readonly middleLabel?: string
  /** Plain-words readout of the current value, shown beside the label. */
  readonly readout: string
  /** When given, the readout can be tapped to type an exact figure, such as a corner's radius in metres (Matt, Dec 14). */
  readonly typed?: TypedEntry
}

/** Slider resolution as a fraction of the range: fine enough to feel continuous. */
const STEPS = 100

/**
 * Spectrum slider control.
 *
 * @param props - Control props plus the range, end labels and readout.
 * @param props.value - Current value.
 * @param props.onChange - Called with the new value while dragging.
 * @param props.label - Visible label.
 * @param props.min - Value at the left end.
 * @param props.max - Value at the right end.
 * @param props.startLabel - Word under the left end, if any.
 * @param props.endLabel - Word under the right end, if any.
 * @param props.middleLabel - Word under the middle, if the middle is special.
 * @param props.readout - Plain-words readout of the current value.
 * @param props.typed - Makes the readout tappable to type an exact figure.
 * @param props.disabled - Disables the slider.
 * @returns The labelled range input with its end labels.
 */
export function SpectrumSlider({ value, onChange, label, min, max, startLabel, endLabel, middleLabel, readout, typed, disabled }: ControlProps<number> & SpectrumExtra) {
  // Step 1: keep the thumb inside the range even if the stored value is not.
  const id = useId()
  const shown = Math.min(max, Math.max(min, value))
  // Step 2: snap to the middle only when the middle means something (for example "constant").
  const handle = (raw: number) => onChange(middleLabel ? snapToMiddle(raw, min, max) : raw)
  return (
    <div className="control spectrum">
      <label htmlFor={id} className="control-label control-label-row">
        <span>{label}</span>
        {typed ? (
          <TypedValue {...typed} label={label} />
        ) : (
          <output htmlFor={id} className="control-value">
            {readout}
          </output>
        )}
      </label>
      <input
        id={id}
        type="range"
        className="slider"
        min={min}
        max={max}
        step={(max - min) / STEPS}
        value={shown}
        disabled={disabled}
        aria-valuetext={readout}
        onChange={(e) => handle(Number(e.currentTarget.value))}
      />
      {(startLabel || endLabel) && (
        <div className="spectrum-ends" aria-hidden="true">
          <span>{startLabel}</span>
          {middleLabel && <span>{middleLabel}</span>}
          <span>{endLabel}</span>
        </div>
      )}
    </div>
  )
}
