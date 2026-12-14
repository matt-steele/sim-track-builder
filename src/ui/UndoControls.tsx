/**
 * Undo and redo buttons on the map, with Ctrl+Z / Ctrl+Shift+Z (Cmd on a Mac) on desktop (LINE-5, NFR-5).
 *
 * @module ui/UndoControls
 */
import { useEffect } from 'react'
import { useScenarioStore } from '@state'

/**
 * True when a key press is the undo or redo shortcut and not typing in a text field.
 *
 * @param e - The key event.
 * @returns 'undo', 'redo' or null.
 */
function shortcutOf(e: KeyboardEvent): 'undo' | 'redo' | null {
  // Step 1: only with Ctrl or Cmd, and never while typing in a text box (sliders are fine).
  if (!(e.ctrlKey || e.metaKey)) return null
  const target = e.target as HTMLElement | null
  if (target?.isContentEditable || (target instanceof HTMLInputElement && target.type !== 'range') || target instanceof HTMLTextAreaElement) return null
  // Step 2: Z undoes, Shift+Z or Y redoes.
  const key = e.key.toLowerCase()
  if (key === 'z') return e.shiftKey ? 'redo' : 'undo'
  return key === 'y' ? 'redo' : null
}

/**
 * The undo and redo buttons, and their keyboard shortcuts.
 *
 * @returns Round buttons; undo and redo are disabled when there is nothing to step to.
 */
export function UndoControls() {
  // Step 1: what can be stepped to, and the actions.
  const canUndo = useScenarioStore((s) => s.history.past.length > 0)
  const canRedo = useScenarioStore((s) => s.history.future.length > 0)
  const undo = useScenarioStore((s) => s.undo)
  const redo = useScenarioStore((s) => s.redo)
  // Step 2: keyboard shortcuts for desktop users.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const action = shortcutOf(e)
      if (!action) return
      e.preventDefault()
      if (action === 'undo') undo()
      else redo()
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [undo, redo])
  return (
    <div className="undo-controls">
      <button type="button" className="map-round-button" aria-label="Undo" disabled={!canUndo} onClick={undo}>
        <span aria-hidden="true">↶</span>
      </button>
      <button type="button" className="map-round-button" aria-label="Redo" disabled={!canRedo} onClick={redo}>
        <span aria-hidden="true">↷</span>
      </button>
    </div>
  )
}
