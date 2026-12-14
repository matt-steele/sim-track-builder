/**
 * Conversion from SI to display units (PREF-1). Only rendering and UI call this;
 * the track model never sees display units.
 *
 * @module render/units
 */

/** Display units. Matches the store's `UnitSystem`. */
export type DisplayUnits = 'metric' | 'imperial'

/** Feet per metre. */
const FEET_PER_METRE = 3.280839895

/**
 * Converts a length from metres to display units.
 *
 * @param metres - Length in metres.
 * @param units - Display units.
 * @returns Length in metres or feet.
 */
export function toDisplayLength(metres: number, units: DisplayUnits): number {
  // Imperial lengths are feet.
  return units === 'imperial' ? metres * FEET_PER_METRE : metres
}

/**
 * Converts a length from display units back to metres.
 *
 * @param value - Length in metres or feet.
 * @param units - Display units the value is in.
 * @returns Length in metres.
 */
export function fromDisplayLength(value: number, units: DisplayUnits): number {
  // Undo the feet conversion.
  return units === 'imperial' ? value / FEET_PER_METRE : value
}

/**
 * Short unit label for lengths.
 *
 * @param units - Display units.
 * @returns "m" or "ft".
 */
export function lengthUnit(units: DisplayUnits): string {
  // Metres or feet.
  return units === 'imperial' ? 'ft' : 'm'
}

/**
 * Formats a length for display, for example "8.0 m" or "26 ft".
 *
 * @param metres - Length in metres.
 * @param units - Display units.
 * @param decimals - Decimal places; defaults to 1 for metres and 0 for feet.
 * @returns The formatted text.
 */
export function formatLength(metres: number, units: DisplayUnits, decimals?: number): string {
  // Feet are small enough that whole numbers read best.
  const places = decimals ?? (units === 'imperial' ? 0 : 1)
  return `${toDisplayLength(metres, units).toFixed(places)} ${lengthUnit(units)}`
}
