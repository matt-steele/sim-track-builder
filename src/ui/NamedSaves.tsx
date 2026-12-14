/**
 * A saves section (PREF-2): a name field with Save or Update, a status line, and the
 * list of saves to open, rename or delete. Used for track saves and car saves.
 *
 * @module ui/NamedSaves
 */
import { useState, type FormEvent } from 'react'
import { MAX_NAME_LENGTH } from '@storage'
import { SaveRow } from './SaveRow'
import type { Saves } from './use-saves'

/** Props for {@link NamedSaves}. */
export interface NamedSavesProps {
  /** What is saved, in lower case: "track" or "car". */
  readonly noun: string
  /** The list and its actions. */
  readonly saves: Saves
  /** Id of the save open now, if any. */
  readonly openId?: string
  /** The name field's starting text. */
  readonly initialName?: string
  /** True when saving under this name updates a save rather than making a new one. */
  readonly updates: (name: string) => boolean
}

/**
 * The saves form and list.
 *
 * @param props - See {@link NamedSavesProps}.
 * @param props.noun - What is saved.
 * @param props.saves - The list and its actions.
 * @param props.openId - The open save's id.
 * @param props.initialName - The name field's starting text.
 * @param props.updates - Whether a name updates an existing save.
 * @returns The form, the status line and the list.
 */
export function NamedSaves({ noun, saves, openId, initialName = '', updates }: NamedSavesProps) {
  // Step 1: the name field.
  const [name, setName] = useState(initialName)
  const submit = (e: FormEvent) => {
    e.preventDefault()
    void saves.save(name)
  }
  // Step 2: form, status, then the list; an empty list says how to start.
  return (
    <>
      <form className="saves-form" onSubmit={submit}>
        <input aria-label="Save name" placeholder={`Name this ${noun}`} value={name} maxLength={MAX_NAME_LENGTH} onChange={(e) => setName(e.target.value)} />
        <button type="submit" className="saves-save">{updates(name) ? 'Update' : 'Save'}</button>
      </form>
      <p className="saves-status" role="status">{saves.status || (noun === 'track' ? 'Your work also saves itself as you go.' : 'Saved cars open on any track.')}</p>
      {saves.list?.length === 0 && <p className="saves-empty">No saves yet. Name this {noun} and tap Save.</p>}
      <ul className="saves-list">
        {saves.list?.map((s) => (
          <SaveRow key={s.id} save={s} open={s.id === openId} onLoad={(id) => void saves.load(id)} onRename={(id, n) => void saves.rename(id, n)} onRemove={(id) => void saves.remove(id)} />
        ))}
      </ul>
    </>
  )
}
