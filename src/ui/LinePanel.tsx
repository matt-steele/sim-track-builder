/**
 * The panel shown in Line mode (LINE-1 to LINE-5): how to place points, what the line
 * measures, and the saves, which keep the line with the track.
 *
 * @module ui/LinePanel
 */
import type { TrackGeometry } from '@core/geometry'
import { aiLineOf, type RacingLine } from '@core/line'
import { formatLength } from '@render'
import { useScenarioStore } from '@state'
import { SavesPanel } from './SavesPanel'

/** Props for the line panel. */
export interface LinePanelProps {
  /** The track. */
  readonly geometry: TrackGeometry
  /** The racing line. */
  readonly line: RacingLine
}

/**
 * The line panel.
 *
 * @param props - See {@link LinePanelProps}.
 * @param props.geometry - The track.
 * @param props.line - The racing line.
 * @returns The scrolling line pane.
 */
export function LinePanel({ geometry, line }: LinePanelProps) {
  // Step 1: the numbers worth knowing: the line's length, its points, and how many AI line points the export will write.
  const units = useScenarioStore((s) => s.units)
  const points = line.handles.filter((h) => h.trackS >= 0 && h.trackS <= geometry.totalLengthM).length
  const aiPoints = aiLineOf(geometry, line).points.length
  // Step 2: the help, the numbers, then the saves.
  return (
    <aside className="panel" aria-label="Racing line">
      <div className="pane-scroll">
        <section className="panel-section" aria-label="Racing line">
          <h2 className="editor-title">Racing line</h2>
          <p className="hint line-hint">Tap the track to add an entry, apex or exit point. Tap a point to move it or remove it. The line takes the gentlest path through every point.</p>
          <p className="hint line-hint">This line is exported as the track's AI line, which guides AI drivers and driving aids in Formula Libre. Solo driving works without one.</p>
          <dl className="line-stats">
            <dt>Length</dt>
            <dd>{formatLength(line.lengthM, units)}</dd>
            <dt>Points</dt>
            <dd>{points}</dd>
            <dt>AI line points</dt>
            <dd>{aiPoints}</dd>
          </dl>
        </section>
        <SavesPanel />
      </div>
    </aside>
  )
}
