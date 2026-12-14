/**
 * Keeps the installed app up to date (NFR-7). The app is cached so it works offline trackside;
 * without this, a phone could keep showing an old version long after a new one is published.
 * Now it looks for a new version when the app opens, every half hour, and whenever it comes back
 * to the screen, and reloads itself as soon as one is ready. The track autosaves, so nothing is lost.
 *
 * @module pwa-update
 */
import { registerSW } from 'virtual:pwa-register'

/** How often an open app looks for a new version, milliseconds. */
const UPDATE_CHECK_MS = 30 * 60 * 1000

/**
 * Registers the offline cache and checks for new versions; the page reloads when one takes over.
 */
export function keepUpToDate(): void {
  // With autoUpdate, a new version takes over at once and registerSW reloads the page.
  registerSW({ immediate: true, onRegisteredSW: (_url, registration) => registration && watchForUpdates(registration) })
}

/**
 * Looks for a new version regularly, and each time the app comes back to the front (phones keep it open for days).
 *
 * @param registration - The app's service worker registration.
 */
function watchForUpdates(registration: ServiceWorkerRegistration): void {
  // Only when online; an offline check would just fail.
  const check = () => {
    if (navigator.onLine) void registration.update()
  }
  setInterval(check, UPDATE_CHECK_MS)
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible') check()
  })
}
