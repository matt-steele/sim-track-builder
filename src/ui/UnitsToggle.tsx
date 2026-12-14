/**
 * Metric or imperial switch (PREF-1).
 *
 * @module ui/UnitsToggle
 */
import { useScenarioStore, type UnitSystem } from '@state'
import { SegmentedControl } from './SegmentedControl'

/**
 * The units toggle.
 *
 * @returns A two-option segmented control bound to the store.
 */
export function UnitsToggle() {
  // Only the display changes; the track stays in SI.
  const units = useScenarioStore((s) => s.units)
  const setUnits = useScenarioStore((s) => s.setUnits)
  return (
    <SegmentedControl<UnitSystem>
      label="Units"
      value={units}
      onChange={setUnits}
      options={[
        { value: 'metric', label: 'm · km/h' },
        { value: 'imperial', label: 'ft · mph' },
      ]}
    />
  )
}
