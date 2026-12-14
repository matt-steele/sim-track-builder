import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import './index.css'
import App from './App.tsx'
import { startPersistence } from '@state'
import { createDeviceStorage } from '@storage'
import { CrashBoundary } from '@ui'
import { keepUpToDate } from './pwa-update'

// Pick up new versions of the app as soon as they are published (NFR-7).
keepUpToDate()

// Put back the last visit's track before the first paint, then autosave as the user edits (PREF-2).
void startPersistence(createDeviceStorage()).finally(() =>
  createRoot(document.getElementById('root')!).render(
    <StrictMode>
      {/* A failure while drawing shows a way back in instead of a blank page (Matt, Dec 14). */}
      <CrashBoundary>
        <App />
      </CrashBoundary>
    </StrictMode>,
  ),
)
