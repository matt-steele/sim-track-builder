/**
 * The app shell: header with its menu, the track view with the map's edit controls,
 * and the editor panel (M1, PREF-5).
 *
 * @module App
 */
import type { TrackGeometry } from '@core/geometry'
import { TrackView, type BackgroundLayerData, type Projection } from '@render'
import { useBackgroundImage, useScenarioStore, useTrackGeometry, useUiStore } from '@state'
import { BackgroundControl, EditorPanel, MapEditControls, ModeHeader, SettingsPanel, TrackRotateControl, TrackSettings, UndoControls } from '@ui'

/** What the map overlay draws over. */
interface MapOverlayProps {
  /** The track. */
  readonly geometry: TrackGeometry
  /** The view's projection (VIZ-9). */
  readonly projection: Projection
  /** Holds the view still while a gesture changes the track's bounds. */
  readonly pinView: () => void
}

/**
 * Controls drawn over the map: undo, the background image, rotation and the track's edit controls.
 *
 * @param props - See {@link MapOverlayProps}.
 * @param props.geometry - The track.
 * @param props.projection - The view's projection.
 * @param props.pinView - Holds the view still during a bounds-changing gesture.
 * @returns The overlay controls.
 */
function MapOverlay({ geometry, projection, pinView }: MapOverlayProps) {
  // The gear holds the background image (TRK-13); units live in Settings and width presets on the Width slider.
  return (
    <>
      <UndoControls />
      <TrackSettings bounds={geometry.bounds} />
      <BackgroundControl projection={projection} />
      <TrackRotateControl geometry={geometry} projection={projection} pinView={pinView} />
      <MapEditControls geometry={geometry} projection={projection} />
    </>
  )
}

/**
 * The background image to draw under the track, once its pixels have loaded (TRK-13).
 *
 * @returns The image and its placement, or undefined for none, hidden or still loading.
 */
function useBackdrop(): BackgroundLayerData | undefined {
  // The scenario holds the placement; the pixels come from storage by asset id.
  const background = useScenarioStore((s) => s.background)
  const href = useBackgroundImage(background?.assetId ?? null)
  return background && href && !background.hidden ? { ...background, href } : undefined
}

/**
 * Root component of the app.
 *
 * Wires the scenario store to the track view and builder panels. Geometry is derived
 * from the store through the geometry contract.
 *
 * @returns The whole app.
 */
function App() {
  // Step 1: derive geometry from the current track.
  const geometry = useTrackGeometry()
  // Step 2: selection, units and panels for the view.
  const elements = useScenarioStore((s) => s.track.elements)
  const selectedId = useScenarioStore((s) => s.selectedId)
  const units = useScenarioStore((s) => s.units)
  const select = useScenarioStore((s) => s.select)
  const settingsOpen = useUiStore((s) => s.settingsOpen)
  const background = useBackdrop()
  // Step 3: a tap on the map selects the element under it, or clears the selection off the track.
  const selectedIndex = elements.findIndex((e) => e.id === selectedId)
  const onSelect = (i: number) => select(elements[i]?.id ?? null)
  return (
    <div className="app">
      <header className="app-header app-header-editing">
        <ModeHeader />
      </header>
      <main className="app-main app-main-editing">
        <TrackView
          geometry={geometry}
          selectedIndex={selectedIndex}
          units={units}
          onSelect={onSelect}
          background={background}
          overlay={(projection, pinView) => <MapOverlay {...{ geometry, projection, pinView }} />}
        />
        <EditorPanel />
        {settingsOpen && <SettingsPanel />}
      </main>
    </div>
  )
}

export default App
