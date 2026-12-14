/**
 * The app shell: header with its mode switch and menu, the track view with the map's controls,
 * and the panel for the mode: the element editor in Track mode, the racing line in Line mode
 * (M1, PREF-5, LINE-3).
 *
 * @module App
 */
import type { TrackGeometry } from '@core/geometry'
import type { RacingLine } from '@core/line'
import { TrackView, type BackgroundLayerData, type Projection } from '@render'
import { useBackgroundImage, useRacingLine, useScenarioStore, useTrackGeometry, useUiStore } from '@state'
import { AddLineMenu, BackgroundControl, EditorPanel, LineHandles, LinePanel, MapEditControls, ModeHeader, SettingsPanel, TrackRotateControl, TrackSettings, UndoControls, useLineTap } from '@ui'

/** What the map overlay draws over. */
interface MapOverlayProps {
  /** The track. */
  readonly geometry: TrackGeometry
  /** The racing line in Line mode, or null in Track mode. */
  readonly line: RacingLine | null
  /** The view's projection (VIZ-9). */
  readonly projection: Projection
  /** Holds the view still while a gesture changes the track's bounds. */
  readonly pinView: () => void
}

/**
 * Controls drawn over the map: undo, then either the track's edit controls (Track mode)
 * or the racing line's points and the add-point chooser (Line mode).
 *
 * @param props - See {@link MapOverlayProps}.
 * @param props.geometry - The track.
 * @param props.line - The racing line, in Line mode.
 * @param props.projection - The view's projection.
 * @param props.pinView - Holds the view still during a bounds-changing gesture.
 * @returns The overlay controls.
 */
function MapOverlay({ geometry, line, projection, pinView }: MapOverlayProps) {
  // Line mode: the points and the chooser; reset puts the default line back (LINE-5).
  if (line) {
    return (
      <>
        <UndoControls resetLine />
        <LineHandles geometry={geometry} line={line} projection={projection} />
        <AddLineMenu />
      </>
    )
  }
  // Track mode: the gear holds the background image (TRK-13); units live in Settings and width presets on the Width slider.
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
 * Wires the scenario store to the track view and panels. Geometry and, in Line mode, the
 * racing line are derived from the store through the core contracts.
 *
 * @returns The whole app.
 */
function App() {
  // Step 1: derive geometry from the current track, and the racing line only while it is being edited.
  const geometry = useTrackGeometry()
  const mode = useUiStore((s) => s.mode)
  const line = useRacingLine(geometry, mode === 'line')
  // Step 2: selection, units and panels for the view.
  const elements = useScenarioStore((s) => s.track.elements)
  const selectedId = useScenarioStore((s) => s.selectedId)
  const units = useScenarioStore((s) => s.units)
  const select = useScenarioStore((s) => s.select)
  const settingsOpen = useUiStore((s) => s.settingsOpen)
  const background = useBackdrop()
  // Step 3: in Track mode a tap selects the element under it; in Line mode it opens the add-point chooser (LINE-3).
  const selectedIndex = line ? -1 : elements.findIndex((e) => e.id === selectedId)
  const onSelect = (i: number) => !line && select(elements[i]?.id ?? null)
  const lineTap = useLineTap(geometry, line, line !== null)
  return (
    <div className="app">
      <header className="app-header app-header-editing">
        <ModeHeader />
      </header>
      <main className="app-main app-main-editing">
        <TrackView
          geometry={geometry}
          line={line ?? undefined}
          selectedIndex={selectedIndex}
          units={units}
          onSelect={onSelect}
          onTap={lineTap}
          background={background}
          overlay={(projection, pinView) => <MapOverlay {...{ geometry, line, projection, pinView }} />}
        />
        {line ? <LinePanel geometry={geometry} line={line} /> : <EditorPanel />}
        {settingsOpen && <SettingsPanel />}
      </main>
    </div>
  )
}

export default App
