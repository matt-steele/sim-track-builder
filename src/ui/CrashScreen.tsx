/**
 * What shows instead of a blank page when the app fails while drawing (Matt, Dec 14): the error,
 * and ways back in that keep the user's work: download it, or start with the starting track while
 * it is kept aside as a backup.
 *
 * @module ui/CrashScreen
 */
import { Component, type ErrorInfo, type ReactNode } from 'react'
import { setWorkingAside, workingCopyFile, type KeyValueBackend } from '@storage'
import { download } from './use-app-files'

/** Props for {@link CrashBoundary}. */
export interface CrashBoundaryProps {
  /** The app. */
  readonly children: ReactNode
  /** Where the working copy is kept; the device's local storage when left out. */
  readonly backend?: KeyValueBackend
  /** Starts the app again after a recovery step; reloads the page when left out. */
  readonly onRestart?: () => void
}

/** What the boundary remembers: the error that stopped the app, if any. */
interface CrashState {
  /** The error, or null while the app runs. */
  readonly error: Error | null
}

/**
 * Catches an error while the app draws and shows the crash screen instead of a blank page.
 */
export class CrashBoundary extends Component<CrashBoundaryProps, CrashState> {
  /** No error until one is caught. */
  state: CrashState = { error: null }

  /**
   * Remembers the error so the next draw shows the crash screen.
   *
   * @param error - What was thrown.
   * @returns The new state.
   */
  static getDerivedStateFromError(error: unknown): CrashState {
    // Anything thrown is shown as an error.
    return { error: error instanceof Error ? error : new Error(String(error)) }
  }

  /**
   * Writes the error to the console, where the user can copy it from.
   *
   * @param error - What was thrown.
   * @param info - Where in the app it was thrown.
   */
  componentDidCatch(error: unknown, info: ErrorInfo): void {
    // The component stack helps find the cause.
    console.error('The app stopped:', error, info.componentStack)
  }

  /**
   * The app, or the crash screen once it has failed.
   *
   * @returns What to draw.
   */
  render(): ReactNode {
    // Step 1: no error, the app as usual.
    const { error } = this.state
    if (!error) return this.props.children
    // Step 2: the recovery steps, each followed by a fresh start.
    const backend = this.props.backend ?? localStorage
    const restart = this.props.onRestart ?? (() => location.reload())
    const file = workingCopyFile(backend)
    const setAside = () => (setWorkingAside(backend, Date.now()), restart())
    return <CrashScreen error={error} hasCopy={file !== null} onDownload={() => file && download(file.text, file.name)} onSetAside={setAside} />
  }
}

/** Props for {@link CrashScreen}. */
interface CrashScreenProps {
  /** What stopped the app. */
  readonly error: Error
  /** True when there is saved work to recover. */
  readonly hasCopy: boolean
  /** Downloads the saved work. */
  readonly onDownload: () => void
  /** Starts with the starting track, keeping the work as a backup. */
  readonly onSetAside: () => void
}

/**
 * The crash screen itself.
 *
 * @param props - See {@link CrashScreenProps}.
 * @param props.error - What stopped the app.
 * @param props.hasCopy - True when there is saved work to recover.
 * @param props.onDownload - Downloads the saved work.
 * @param props.onSetAside - Starts with the starting track, keeping the work as a backup.
 * @returns The screen.
 */
function CrashScreen({ error, hasCopy, onDownload, onSetAside }: CrashScreenProps) {
  // The error text is shown so it can be copied into a bug report.
  return (
    <main className="crash-screen" role="alert">
      <h1>Something went wrong</h1>
      <p>The track builder stopped while drawing your track. Your work is still saved on this device.</p>
      <pre className="crash-error">{error.message}</pre>
      {hasCopy && (
        <div className="crash-actions">
          <button type="button" onClick={onDownload}>
            Download my track
          </button>
          <button type="button" onClick={onSetAside}>
            Start fresh (my track is kept as a backup)
          </button>
        </div>
      )}
      <button type="button" onClick={() => location.reload()}>
        Reload
      </button>
    </main>
  )
}
