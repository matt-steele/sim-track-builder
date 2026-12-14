/**
 * Default sizes for each element, derived from width and attributes (TRK-3, TRK-4, TRK-5).
 *
 * Wider track and faster corners give longer elements. The length slider then
 * scales the element from this default.
 *
 * @module core/geometry/defaults
 */
import { degToRad, type Meters, type Radians } from '@core/units'
import type { ChicaneRestriction, ChicaneSpec, CornerSpec, TrackElementSpec } from './spec'

/** Inside edge radius of a corner at the hairpin end of the speed slider, metres (TRK-4). */
export const HAIRPIN_INSIDE_RADIUS_M = 1

/** A radius rule: radius = factor × width + offset. */
interface RadiusRule {
  /** Multiplier on the track width. */
  readonly factor: number
  /** Fixed extra radius in metres. */
  readonly offsetM: Meters
}

/**
 * Radius rules at the fast (tightness 0), medium (0.5) and hairpin (1) points of the
 * corner speed slider. The hairpin rule is half the width plus 1 m, so its
 * inside edge has a 1 m radius on any width (TRK-4).
 */
const RADIUS_ANCHORS: readonly [RadiusRule, RadiusRule, RadiusRule] = [
  { factor: 5, offsetM: 10 },
  { factor: 2.5, offsetM: 5 },
  { factor: 0.5, offsetM: HAIRPIN_INSIDE_RADIUS_M },
]

/** Corner speed slider starting point: a medium corner (TRK-4). */
export const DEFAULT_TIGHTNESS = 0.5

/**
 * Chicane layouts at the open, medium and tight points of the restriction slider (TRK-5), in track widths.
 *
 * Restriction is driven by the sideways offset between the entry and exit
 * sections. Open: the sections overlap, so the line runs almost straight with a
 * small jog (offset about 0.85 widths). Tight: the sections are about 2.3 widths
 * apart, joined by a short sideways link, so the line swings all the way across.
 * Offset = 2 × radius × (1 − cos turn) + link × sin turn.
 */
const CHICANE_ANCHORS: readonly [ChicaneRule, ChicaneRule, ChicaneRule] = [
  { turnDeg: 25, radiusWidths: 4.5, linkWidths: 0 },
  { turnDeg: 45, radiusWidths: 2.4, linkWidths: 0 },
  { turnDeg: 65, radiusWidths: 1.5, linkWidths: 0.63 },
]

/** One chicane layout in track widths: each corner's turn and radius, and the sideways link between them. */
interface ChicaneRule {
  /** Turn of each corner, degrees. */
  readonly turnDeg: number
  /** Radius of each corner, in track widths. */
  readonly radiusWidths: number
  /** Straight link between the corners, in track widths. */
  readonly linkWidths: number
}

/** Named points on the restriction slider (TRK-5). */
export const CHICANE_RESTRICTION = { open: 0, medium: 0.5, tight: 1 } as const

/**
 * The layout at any point on the restriction slider, blended linearly between the
 * open, medium and tight layouts so the chicane changes smoothly (TRK-5).
 *
 * @param restriction - 0 open to 1 tight; anything that is not a number counts as medium.
 * @returns The blended layout.
 */
function chicaneRule(restriction: ChicaneRestriction): ChicaneRule {
  // Step 1: clamp, then pick the two anchors either side and how far between them.
  const t = Number.isFinite(restriction) ? Math.min(1, Math.max(0, restriction)) : CHICANE_RESTRICTION.medium
  const [open, medium, tight] = CHICANE_ANCHORS
  const [from, to, f] = t <= 0.5 ? [open, medium, t / 0.5] : [medium, tight, (t - 0.5) / 0.5]
  // Step 2: blend every field.
  const mix = (a: number, b: number) => a + (b - a) * f
  return { turnDeg: mix(from.turnDeg, to.turnDeg), radiusWidths: mix(from.radiusWidths, to.radiusWidths), linkWidths: mix(from.linkWidths, to.linkWidths) }
}

/** A straight is this many track widths long by default. */
const STRAIGHT_WIDTHS = 6

/** No element's default length is shorter than this, in metres; a straight's slider can go shorter. */
export const MIN_ELEMENT_LENGTH_M = 2

/** Shortest a straight may be set to, metres: short enough for future flexibility, such as tiny joins (TRK-3). */
export const MIN_STRAIGHT_LENGTH_M = 1

/**
 * Default centreline radius of a corner.
 *
 * @param spec - The corner.
 * @returns Radius in metres.
 */
export function defaultCornerRadius(spec: Pick<CornerSpec, 'tightness' | 'widthM'>): Meters {
  // Step 1: clamp the slider to 0..1 (anything that is not a number counts as medium).
  const t = Number.isFinite(spec.tightness) ? Math.min(1, Math.max(0, spec.tightness)) : DEFAULT_TIGHTNESS
  // Step 2: pick the two anchors either side and how far between them the slider sits.
  const [fast, medium, hairpin] = RADIUS_ANCHORS
  const [from, to, f] = t <= 0.5 ? [fast, medium, t / 0.5] : [medium, hairpin, (t - 0.5) / 0.5]
  // Step 3: blend the rule linearly, then apply it to the width.
  const factor = from.factor + (to.factor - from.factor) * f
  const offsetM = from.offsetM + (to.offsetM - from.offsetM) * f
  return factor * spec.widthM + offsetM
}

/** How a chicane's length is shared out: two equal arcs with an optional straight link between. */
export interface ChicaneLayout {
  /** Angle each of the two corners turns, in radians. */
  readonly lobeTurn: Radians
  /** Fraction of the element's length taken by each arc; the rest (1 − 2 × this) is the link. */
  readonly lobeFraction: number
}

/**
 * Turn angle of each corner and how the length is shared between arcs and link.
 *
 * @param restriction - How tight the chicane is.
 * @returns The layout, independent of width and length.
 */
export function chicaneLayout(restriction: ChicaneRestriction): ChicaneLayout {
  // Arc length is radius × angle; the link is a plain length. Both scale with width, so the fraction does not.
  const rule = chicaneRule(restriction)
  const lobeTurn = degToRad(rule.turnDeg)
  const arc = rule.radiusWidths * lobeTurn
  return { lobeTurn, lobeFraction: arc / (2 * arc + rule.linkWidths) }
}

/**
 * Default length of a chicane: two arcs and the link between them.
 *
 * @param spec - The chicane.
 * @returns Length in metres.
 */
function defaultChicaneLength(spec: ChicaneSpec): Meters {
  // Each arc is radius × angle, plus the sideways link, all in track widths.
  const rule = chicaneRule(spec.restriction)
  return (2 * rule.radiusWidths * degToRad(rule.turnDeg) + rule.linkWidths) * spec.widthM
}

/**
 * The dynamic default length of any element (TRK-3).
 *
 * @param spec - The element.
 * @returns Length in metres, never below {@link MIN_ELEMENT_LENGTH_M}.
 */
export function defaultLengthM(spec: TrackElementSpec): Meters {
  // Pick the formula for the element kind.
  let length: Meters
  if (spec.kind === 'straight') length = STRAIGHT_WIDTHS * spec.widthM
  else if (spec.kind === 'chicane') length = defaultChicaneLength(spec)
  else length = defaultCornerRadius(spec) * degToRad(spec.turnDeg)
  // A zero-degree corner would have zero length, so keep a floor.
  return Math.max(MIN_ELEMENT_LENGTH_M, length)
}
