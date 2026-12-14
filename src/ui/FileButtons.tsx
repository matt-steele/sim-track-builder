/**
 * Export and import buttons for app files (TRK-19), under a saves section.
 * Track saves offer the whole scenario or the track alone; car saves offer the car.
 *
 * @module ui/FileButtons
 */
import { useRef } from 'react'
import { APP_FILE_EXTENSION, SIMULATOR_FILE_EXTENSION, type AppFileKind } from '@storage'
import { useAppFiles } from './use-app-files'

/** Props for {@link FileButtons}. */
export interface FileButtonsProps {
  /** What can be exported from here, in button order. */
  readonly kinds: readonly AppFileKind[]
}

/** Button words for each kind. */
const LABELS: Readonly<Record<AppFileKind, string>> = { scenario: 'Export scenario', track: 'Export track' }

/**
 * The file buttons and their status note.
 *
 * @param props - See {@link FileButtonsProps}.
 * @param props.kinds - What can be exported here.
 * @returns A row of buttons with a hidden file picker, and a status note once one is used.
 */
export function FileButtons({ kinds }: FileButtonsProps) {
  // Step 1: the actions, and the hidden picker the Import button opens.
  const files = useAppFiles()
  const picker = useRef<HTMLInputElement>(null)
  // Step 2: one button per export kind, then Import; the picker is cleared so the same file can be picked again.
  return (
    <div className="file-buttons">
      <div className="file-buttons-row">
        {kinds.map((kind) => (
          <button key={kind} type="button" className="file-button" onClick={() => void files.exportAs(kind)}>
            {LABELS[kind]}
          </button>
        ))}
        <button type="button" className="file-button" onClick={() => picker.current?.click()}>
          Import file
        </button>
        <input ref={picker} type="file" hidden aria-label="Import file" accept={`${APP_FILE_EXTENSION},${SIMULATOR_FILE_EXTENSION},application/json,.json`}
          onChange={(e) => {
            const file = e.currentTarget.files?.[0]
            e.currentTarget.value = ''
            if (file) void files.importFile(file)
          }} />
      </div>
      {files.status && <p className="saves-status file-status" aria-live="polite">{files.status}</p>}
    </div>
  )
}
