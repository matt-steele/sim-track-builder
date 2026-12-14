/**
 * One-tap preset chips in a wrapping row (UI contract: ControlProps).
 *
 * @module ui/ChipGroup
 */
import type { ControlProps } from './contract'

/** One chip. */
export interface Chip {
  /** Stable id. */
  readonly id: string
  /** Visible text. */
  readonly label: string
  /** Value the chip sets. */
  readonly value: number
  /** Small secondary text, for example the width in the chosen units. */
  readonly detail: string
}

/** Extra props for the chip group. */
export interface ChipGroupExtra {
  /** The chips, in order. */
  readonly chips: readonly Chip[]
}

/**
 * Chip group. The chip whose value equals the current value is highlighted.
 *
 * @param props - Control props plus the chips.
 * @param props.value - Current value.
 * @param props.onChange - Called with a chip's value when tapped.
 * @param props.label - Accessible label for the whole group.
 * @param props.chips - The chips.
 * @returns The chips.
 */
export function ChipGroup({ value, onChange, label, chips }: ControlProps<number> & ChipGroupExtra) {
  // One wrapping row of chips.
  return (
    <div className="chip-group chip-row" role="group" aria-label={label}>
      {chips.map((chip) => (
        <button key={chip.id} type="button" aria-pressed={Math.abs(chip.value - value) < 1e-9} className="chip" onClick={() => onChange(chip.value)}>
          <span>{chip.label}</span> <small>{chip.detail}</small>
        </button>
      ))}
    </div>
  )
}
