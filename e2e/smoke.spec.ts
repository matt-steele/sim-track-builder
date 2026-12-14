// M1 end-to-end flows on phone portrait, phone landscape, tablet and desktop (NFR-2, NFR-3).
import { expect, test, type Page } from '@playwright/test'

/** Scale (pixels per metre) of the world transform, read from its SVG matrix. */
async function worldScale(page: Page): Promise<number> {
  const transform = await page.getByTestId('world').getAttribute('transform')
  return Number(/matrix\(([-\d.e]+)/.exec(transform ?? '')?.[1])
}

/** Sends a two-finger pinch to the track view by dispatching touch pointer events. */
async function pinch(page: Page, spreadFrom: number, spreadTo: number) {
  await page.getByTestId('track-svg').evaluate(
    (svg, [from, to]) => {
      const r = svg.getBoundingClientRect()
      const cx = r.left + r.width / 2
      const cy = r.top + r.height / 2
      const fire = (type: string, id: number, x: number) =>
        svg.dispatchEvent(new PointerEvent(type, { pointerId: id, pointerType: 'touch', clientX: x, clientY: cy, bubbles: true }))
      fire('pointerdown', 1, cx - from / 2)
      fire('pointerdown', 2, cx + from / 2)
      for (let k = 1; k <= 10; k++) {
        const spread = from + ((to - from) * k) / 10
        fire('pointermove', 1, cx - spread / 2)
        fire('pointermove', 2, cx + spread / 2)
      }
      fire('pointerup', 1, cx - to / 2)
      fire('pointerup', 2, cx + to / 2)
    },
    [spreadFrom, spreadTo],
  )
}

/** Taps the first element, which starts at the top-left of the starting track. */
async function tapTrackStart(page: Page) {
  await page.waitForTimeout(300)
  const track = (await page.getByTestId('track-surface').boundingBox())!
  const svg = (await page.getByTestId('track-svg').boundingBox())!
  await page.getByTestId('track-svg').click({ position: { x: track.x - svg.x + track.width * 0.25, y: track.y - svg.y + 8 } })
}

test.beforeEach(async ({ page }) => {
  await page.goto('/')
})

test('shows the starting track in the editor (PREF-5)', async ({ page }) => {
  await expect(page.getByRole('heading', { name: 'Sim Track Builder' })).toBeVisible()
  await expect(page.getByTestId('track-surface')).toBeVisible()
  await expect(page.getByRole('region', { name: 'Edit element 2' })).toBeVisible()
})

test('adds, retypes and deletes elements on the map, keeping at least two (TRK-1, PREF-6)', async ({ page }) => {
  await page.getByRole('button', { name: 'Add element' }).click()
  await page.getByRole('menuitem', { name: 'Chicane' }).click()
  await expect(page.getByRole('region', { name: 'Edit element 4' })).toBeVisible()
  // Change its type to a straight and back: the chicane's settings return.
  const editor = page.getByRole('region', { name: 'Edit element 4' })
  const restriction = editor.getByRole('slider', { name: /Restriction/ })
  await restriction.fill('1')
  await editor.getByRole('radio', { name: 'Straight' }).click()
  await expect(editor.getByRole('slider', { name: /Restriction/ })).toHaveCount(0)
  await editor.getByRole('radio', { name: 'Chicane' }).click()
  await expect(restriction).toHaveAttribute('aria-valuetext', 'Tight')
  // Delete with the red X beside the selection until two are left; then the X is hidden.
  await page.getByRole('button', { name: 'Delete element 4' }).click()
  await expect(page.getByRole('button', { name: /Delete element/ })).toHaveCount(0)
  await page.getByRole('button', { name: 'Fit track to screen' }).click()
  await tapTrackStart(page)
  await page.getByRole('button', { name: 'Delete element 1' }).click()
  await expect(page.getByTestId('track-surface')).toBeVisible()
  await tapTrackStart(page)
  await expect(page.getByRole('region', { name: 'Edit element 1' })).toBeVisible()
  await expect(page.getByRole('button', { name: /Delete element/ })).toHaveCount(0)
})

test('the editor pane leaves most of a phone screen to the track (PREF-5)', async ({ page }, info) => {
  test.skip(!info.project.name.includes('portrait'), 'Phone portrait only')
  const viewport = page.viewportSize()!
  const pane = (await page.getByRole('complementary', { name: 'Track editor' }).boundingBox())!
  expect(pane.height).toBeLessThanOrEqual(viewport.height * 0.41)
})

test('corner attributes redraw the track (TRK-4)', async ({ page }) => {
  const before = await page.getByTestId('track-surface').innerHTML()
  await page.getByRole('radio', { name: 'Left', exact: true }).click()
  await expect.poll(() => page.getByTestId('track-surface').innerHTML()).not.toBe(before)
})

test('switches between metric and imperial (PREF-1)', async ({ page }) => {
  const widthReadout = page.locator('label', { hasText: 'Width' }).first().locator('.control-value')
  await expect(widthReadout).toHaveText('8.0 m')
  await page.getByRole('button', { name: 'Menu' }).click()
  await page.getByRole('menuitem', { name: /Settings/ }).click()
  await page.getByRole('dialog', { name: 'Settings' }).getByRole('radio', { name: 'ft · mph' }).click()
  await expect(widthReadout).toHaveText('26 ft')
  await expect(page.getByTestId('scale-label')).toContainText('ft')
})

test('pinch zooms, and fit restores the whole track (VIZ-1)', async ({ page }) => {
  // Wait for the first layout so the fitted scale is the real one.
  await page.waitForFunction(() => document.querySelector('[data-testid=world]')?.getAttribute('transform') !== null)
  await page.waitForTimeout(300)
  const fitted = await worldScale(page)
  await pinch(page, 80, 240)
  await expect.poll(() => worldScale(page)).toBeGreaterThan(fitted * 2)
  await page.getByRole('button', { name: 'Fit track to screen' }).click()
  await expect.poll(() => worldScale(page)).toBeCloseTo(fitted, 3)
})

test('tapping a piece of track selects it', async ({ page }) => {
  await page.getByRole('region', { name: 'Edit element 2' }).waitFor()
  await tapTrackStart(page)
  await expect(page.getByRole('region', { name: 'Edit element 1' })).toBeVisible()
})

test('arrows on the track show the direction of travel (VIZ-1)', async ({ page }) => {
  await page.goto('/')
  await expect(page.getByTestId('direction-arrows').locator('path').first()).toBeAttached()
  expect(await page.getByTestId('direction-arrows').locator('path').count()).toBeGreaterThanOrEqual(3)
})
