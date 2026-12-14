/**
 * Width slider for any element and length slider for straights and chicanes (TRK-2, TRK-3).
 *
 * @module ui/DimensionFields
 */
import { useState } from 'react'
import { defaultLengthM, effectiveLengthM, lengthRangeM, WIDTH_LIMITS, WIDTH_PRESETS, type ChicaneSpec, type StraightSpec, type TrackElementSpec, type WidthPreset } from '@core/geometry'
import { formatLength, fromDisplayLength, lengthUnit, toDisplayLength, type DisplayUnits } from '@render'
import { useScenarioStore } from '@state'
import { SegmentedControl } from './SegmentedControl'
import { SliderControl } from './SliderControl'
import { snapWidth } from './width-snap'

/** Props shared by the dimension fields. */
export interface DimensionFieldProps {
  /** The element being edited. */
  readonly spec: TrackElementSpec
  /** Display units. */
  readonly units: DisplayUnits
  /** Applies a change to the element. */
  readonly onPatch: (patch: Partial<TrackElementSpec>) => void
}

/** Who a width change reaches: the selected element, or every element. */
type WidthScope = 'one' | 'all'

/**
 * The preset a width matches, if any.
 *
 * @param widthM - Width in metres.
 * @returns The matching preset, or undefined.
 */
function presetAt(widthM: number): WidthPreset | undefined {
  // Widths come from sliders and saves, so allow for rounding.
  return WIDTH_PRESETS.find((p) => Math.abs(p.widthM - widthM) < 1e-6)
}

/**
 * Width slider (TRK-2; Matt, Dec 13, option 3A). The circuit presets are marks on the slider that
 * it snaps to, and the readout names the one it sits on. Apply to picks whether a drag
 * changes this element or the whole track; it starts on Whole track while every element shares one width.
 *
 * @param props - See {@link DimensionFieldProps}.
 * @param props.spec - The element being edited.
 * @param props.units - Display units.
 * @param props.onPatch - Applies a change to the element.
 * @returns The width controls.
 */
export function WidthField({ spec, units, onPatch }: DimensionFieldProps) {
  // Step 1: the scope starts from whether the track has one width.
  const elements = useScenarioStore((s) => s.track.elements)
  const setAllWidths = useScenarioStore((s) => s.setAllWidths)
  const [scope, setScope] = useState<WidthScope>(() => (elements.every((e) => e.widthM === spec.widthM) ? 'all' : 'one'))
  // Step 2: the slider works in display units; the store always holds metres.
  const imperial = units === 'imperial'
  const preset = presetAt(spec.widthM)
  const ticks = WIDTH_PRESETS.map((p) => ({ value: toDisplayLength(p.widthM, units), label: String(Number(toDisplayLength(p.widthM, units).toFixed(imperial ? 0 : 1))), on: p === preset }))
  // Dragging snaps to a nearby preset; a typed width is kept exactly as typed.
  const setWidth = (widthM: number) => (scope === 'all' ? setAllWidths(widthM) : onPatch({ widthM }))
  const onChange = (v: number) => setWidth(snapWidth(v, units))
  return (
    <div className="width-field">
      <SliderControl
        label="Width"
        value={toDisplayLength(spec.widthM, units)}
        onChange={onChange}
        onType={(v) => setWidth(fromDisplayLength(v, units))}
        min={toDisplayLength(WIDTH_LIMITS.min, units)}
        max={toDisplayLength(WIDTH_LIMITS.max, units)}
        step={imperial ? 1 : 0.5}
        decimals={imperial ? 0 : 1}
        unit={lengthUnit(units)}
        detail={preset?.label}
        ticks={ticks}
      />
      <SegmentedControl<WidthScope>
        label="Apply to"
        value={scope}
        onChange={setScope}
        options={[
          { value: 'one', label: `This ${spec.kind}` },
          { value: 'all', label: 'Whole track' },
        ]}
      />
    </div>
  )
}

/** Props for the length field: only straights and chicanes have a settable length. */
export interface LengthFieldProps extends DimensionFieldProps {
  /** The straight or chicane being edited; a corner's length follows its radius and degrees (TRK-3). */
  readonly spec: StraightSpec | ChicaneSpec
}

/**
 * Length slider with an "Auto" button that returns to the dynamic default (TRK-3).
 * Straights and chicanes only.
 *
 * @param props - See {@link LengthFieldProps}.
 * @param props.spec - The element being edited.
 * @param props.units - Display units.
 * @param props.onPatch - Applies a change to the element.
 * @returns The length controls.
 */
export function LengthField({ spec, units, onPatch }: LengthFieldProps) {
  // Step 1: the slider range comes from the geometry rules, converted to display units.
  const range = lengthRangeM(spec)
  const auto = spec.lengthM === undefined
  // Step 2: slider plus a toggle back to the automatic length.
  return (
    <div className="length-field">
      <SliderControl
        label={auto ? 'Length (auto)' : 'Length'}
        value={toDisplayLength(effectiveLengthM(spec), units)}
        onChange={(v) => onPatch({ lengthM: fromDisplayLength(v, units) })}
        min={Math.floor(toDisplayLength(range.min, units))}
        max={Math.ceil(toDisplayLength(range.max, units))}
        step={1}
        decimals={0}
        unit={lengthUnit(units)}
      />
      <button type="button" className="text-button" disabled={auto} onClick={() => onPatch({ lengthM: undefined })}>
        Auto ({formatLength(defaultLengthM(spec), units, 0)})
      </button>
    </div>
  )
}
