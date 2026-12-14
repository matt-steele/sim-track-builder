/**
 * Editing buttons drawn over the track map in track editor mode (PREF-6):
 * a + at the open end of the track, another before its start and a smaller one at every
 * seam, each offering Straight, Corner or Chicane (the start one builds backwards, a seam one inserts), and a red X beside the selected element that deletes it.
 *
 * @module ui/MapEditControls
 */
import { useRef, useState } from 'react'
import type { TrackElementKind, TrackGeometry } from '@core/geometry'
import type { Projection } from '@render'
import { MIN_ELEMENTS, useScenarioStore } from '@state'
import { KIND_LABELS } from './describe'
import { LoopControl } from './LoopControl'
import { addAnchor, deleteAnchor, seamAnchor, startAddAnchor } from './map-anchors'

/** Gap kept between a map button's centre and the edge of the map, in pixels. */
const EDGE_MARGIN_PX = 28

/**
 * Inline position for a map button, kept inside the map so it can always be tapped.
 *
 * @param at - The button's ideal centre, in pixels from the map's top-left.
 * @param at.x - Pixels from the left.
 * @param at.y - Pixels from the top.
 * @returns Left and top values that clamp the centre to the visible map.
 */
function clampedPosition(at: { x: number; y: number }) {
  // CSS clamp() needs no measuring: the map's own size is 100%.
  const clamp = (px: number) => `clamp(${EDGE_MARGIN_PX}px, ${px}px, calc(100% - ${EDGE_MARGIN_PX}px))`
  return { left: clamp(at.x), top: clamp(at.y) }
}

/** Which way the add menu opens from the + so it stays on the map. */
interface MenuPlacement {
  /** True to open above the button, when it sits in the lower half of the map. */
  readonly up: boolean
  /** Horizontal alignment: towards the middle of the map. */
  readonly align: 'left' | 'centre' | 'right'
}

/**
 * Picks where the add menu opens, towards the middle of the map.
 *
 * @param button - The + button's wrapper, positioned inside the map.
 * @returns The placement; centred and below when the map cannot be measured.
 */
function placeMenu(button: HTMLElement | null): MenuPlacement {
  // Step 1: compare the button's centre with the map's size.
  const map = button?.offsetParent as HTMLElement | null
  if (!button || !map || map.clientWidth === 0) return { up: false, align: 'centre' }
  const x = button.offsetLeft / map.clientWidth
  // Step 2: open up from the lower half; align away from a nearby side edge.
  return { up: button.offsetTop > map.clientHeight / 2, align: x > 0.65 ? 'right' : x < 0.35 ? 'left' : 'centre' }
}

/** Kinds offered by the + button, in order. */
const ADD_KINDS: readonly TrackElementKind[] = ['straight', 'corner', 'chicane']

/** Props for the map editing controls. */
export interface MapEditControlsProps {
  /** The track. */
  readonly geometry: TrackGeometry
  /** The view's projection, so the buttons follow the track (VIZ-9). */
  readonly projection: Projection
}

/** Props for one + button. */
interface AddButtonProps {
  /** The button's centre, in pixels from the map's top-left. */
  readonly at: { readonly x: number; readonly y: number }
  /** Accessible name, also used for the menu. */
  readonly label: string
  /** Test id for end-to-end tests. */
  readonly testId: string
  /** Adds an element of the chosen kind. */
  readonly onChoose: (kind: TrackElementKind) => void
  /** True for a seam's smaller +, which is not pulled back onto the map when its seam is off screen. */
  readonly seam?: boolean
}

/**
 * A + button and its menu of element kinds.
 *
 * @param props - See {@link AddButtonProps}.
 * @param props.at - The button's centre, in pixels.
 * @param props.label - Accessible name.
 * @param props.testId - Test id.
 * @param props.onChoose - Adds the chosen kind.
 * @param props.seam - True for a seam's smaller +.
 * @returns The button, and the menu while it is open.
 */
function AddButton({ at, label, testId, onChoose, seam = false }: AddButtonProps) {
  // Step 1: the menu opens on tap and closes when a kind is chosen or focus leaves.
  const [open, setOpen] = useState(false)
  const [placement, setPlacement] = useState<MenuPlacement>({ up: false, align: 'centre' })
  const wrapper = useRef<HTMLDivElement>(null)
  const choose = (kind: TrackElementKind) => {
    onChoose(kind)
    setOpen(false)
  }
  const toggle = () => {
    setPlacement(placeMenu(wrapper.current))
    setOpen(!open)
  }
  // Step 2: the anchor is the button's centre; CSS centres the button on it. End buttons stay on the map; seam buttons follow their seam.
  const style = seam ? { left: `${at.x}px`, top: `${at.y}px` } : clampedPosition(at)
  return (
    <div ref={wrapper} className={seam ? 'map-add map-add-seam' : 'map-add'} style={style} onBlur={(e) => !e.currentTarget.contains(e.relatedTarget) && setOpen(false)}>
      <button type="button" className="map-button map-add-button" data-testid={testId} aria-label={label} aria-haspopup="menu" aria-expanded={open} onClick={toggle}>
        <span aria-hidden="true">+</span>
      </button>
      {open && (
        <ul className={`map-add-menu map-add-menu-${placement.up ? 'up' : 'down'} map-add-menu-${placement.align}`} role="menu" aria-label={label}>
          {ADD_KINDS.map((kind) => (
            <li key={kind} role="none">
              <button type="button" role="menuitem" onClick={() => choose(kind)}>
                {KIND_LABELS[kind]}
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  )
}

/**
 * The + buttons: one past the end, one before the start, and a smaller one at every seam (TRK-1, PREF-6).
 *
 * @param props - See {@link MapEditControlsProps}.
 * @param props.geometry - The track.
 * @param props.projection - The view's projection.
 * @returns The + buttons.
 */
function AddButtons({ geometry, projection }: MapEditControlsProps) {
  // Step 1: the store actions for each kind of +.
  const addElement = useScenarioStore((s) => s.addElement)
  const prependElement = useScenarioStore((s) => s.prependElement)
  const insertElement = useScenarioStore((s) => s.insertElement)
  // Step 2: one seam + in front of every element but the first.
  const seams = geometry.elements.slice(1).map((_, i) => ({ index: i + 1, at: seamAnchor(geometry, projection, i + 1) }))
  return (
    <>
      {/* A closed circuit has no open ends to build from (TRK-12). */}
      {!geometry.closed && <AddButton at={startAddAnchor(geometry, projection)} label="Add before start" testId="add-start" onChoose={prependElement} />}
      {seams.map(({ index, at }) =>
        at ? <AddButton key={index} at={at} seam label={`Insert between elements ${index} and ${index + 1}`} testId={`add-seam-${index}`} onChoose={(kind) => insertElement(kind, index)} /> : null,
      )}
      {!geometry.closed && <AddButton at={addAnchor(geometry, projection)} label="Add element" testId="add-end" onChoose={addElement} />}
    </>
  )
}

/**
 * The map editing controls.
 *
 * @param props - See {@link MapEditControlsProps}.
 * @param props.geometry - The track.
 * @param props.projection - The view's projection.
 * @returns The + buttons, and the red X when an element is selected and the track has more than the minimum.
 */
export function MapEditControls({ geometry, projection }: MapEditControlsProps) {
  // Step 1: find the selected element.
  const elements = useScenarioStore((s) => s.track.elements)
  const selectedId = useScenarioStore((s) => s.selectedId)
  const removeElement = useScenarioStore((s) => s.removeElement)
  const index = elements.findIndex((e) => e.id === selectedId)
  // Step 2: the X shows only when deleting would leave at least the minimum.
  const at = elements.length > MIN_ELEMENTS && selectedId ? deleteAnchor(geometry, projection, index) : null
  return (
    <>
      <AddButtons geometry={geometry} projection={projection} />
      <LoopControl geometry={geometry} projection={projection} />
      {at && selectedId && (
        <button type="button" className="map-delete" style={clampedPosition(at)} aria-label={`Delete element ${index + 1}`} onClick={() => removeElement(selectedId)}>
          <span aria-hidden="true">✕</span>
        </button>
      )}
    </>
  )
}
