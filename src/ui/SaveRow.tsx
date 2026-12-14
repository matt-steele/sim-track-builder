/**
 * One named save in the saves panel (PREF-2): tap to open, pencil to rename,
 * bin to delete with a second tap to confirm.
 *
 * @module ui/SaveRow
 */
import { useEffect, useState } from 'react'
import type { SaveSummary } from '@storage'
import { savedWhen } from './saved-when'

/** How long the delete button waits for its confirming tap, in milliseconds. */
export const CONFIRM_MS = 3000

/** Props for {@link SaveRow}. */
export interface SaveRowProps {
  /** The save. */
  readonly save: SaveSummary
  /** True if it is the save currently open. */
  readonly open: boolean
  /** Called with the save's id to open it. */
  readonly onLoad: (id: string) => void
  /** Called with the save's id and new name. */
  readonly onRename: (id: string, name: string) => void
  /** Called with the save's id to delete it. */
  readonly onRemove: (id: string) => void
}

/**
 * One row of the saves list.
 *
 * @param props - See {@link SaveRowProps}.
 * @param props.save - The save.
 * @param props.open - True if it is the save currently open.
 * @param props.onLoad - Opens it.
 * @param props.onRename - Renames it.
 * @param props.onRemove - Deletes it.
 * @returns The row, or its rename field while renaming.
 */
export function SaveRow({ save, open, onLoad, onRename, onRemove }: SaveRowProps) {
  // Step 1: the row is either showing, renaming, or waiting for a delete to be confirmed.
  const [renaming, setRenaming] = useState(false)
  const [confirming, setConfirming] = useState(false)
  useEffect(() => {
    // An unconfirmed delete quietly cancels itself.
    if (!confirming) return
    const timer = setTimeout(() => setConfirming(false), CONFIRM_MS)
    return () => clearTimeout(timer)
  }, [confirming])
  // Step 2: renaming swaps the row for a text field; Enter or leaving it keeps the name, Escape cancels.
  if (renaming) {
    const finish = (name: string | null) => {
      setRenaming(false)
      if (name !== null && name.trim() && name !== save.name) onRename(save.id, name)
    }
    return (
      <li className="save-row">
        <input className="save-rename" aria-label={`New name for ${save.name}`} defaultValue={save.name} autoFocus maxLength={60}
          onBlur={(e) => finish(e.currentTarget.value)}
          onKeyDown={(e) => (e.key === 'Enter' ? e.currentTarget.blur() : e.key === 'Escape' && finish(null))} />
      </li>
    )
  }
  // Step 3: the normal row.
  return (
    <li className={open ? 'save-row save-row-open' : 'save-row'}>
      <button type="button" className="save-load" onClick={() => onLoad(save.id)} aria-label={`Open ${save.name}`}>
        <span className="save-name">{save.name}</span>
        <small>{open ? 'Open now · ' : ''}{savedWhen(save.savedAt)}</small>
      </button>
      <button type="button" className="save-icon" aria-label={`Rename ${save.name}`} onClick={() => setRenaming(true)}>✎</button>
      <button type="button" className={confirming ? 'save-icon save-delete-confirm' : 'save-icon'} aria-label={confirming ? `Confirm delete ${save.name}` : `Delete ${save.name}`}
        onClick={() => (confirming ? onRemove(save.id) : setConfirming(true))}>
        {confirming ? 'Delete?' : '🗑'}
      </button>
    </li>
  )
}
