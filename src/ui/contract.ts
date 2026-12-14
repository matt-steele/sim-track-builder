/**
 * The UI category's contract (NFR-12).
 *
 * Every editor control (slider, segmented picker, chip group, toggle) takes
 * {@link ControlProps}. Panels compose controls only through these props, so
 * any control can be restyled or replaced without touching the panels.
 *
 * @module ui/contract
 */
import type { ComponentType } from 'react'

/** Props every editor control receives. */
export interface ControlProps<Value> {
  /** Current value, in display units where the control shows a number. */
  readonly value: Value
  /** Called with the new value when the user changes it. */
  readonly onChange: (next: Value) => void
  /** Visible, accessible label. */
  readonly label: string
  /** When true, the control is shown but cannot be changed. */
  readonly disabled?: boolean
}

/** An editor control component, possibly with extra props of its own. */
export type Control<Value, Extra = object> = ComponentType<ControlProps<Value> & Extra>
