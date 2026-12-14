// Racing line authoring end to end on every layout (LINE-3, LINE-5): Line mode, point cards and adding points by tapping the track.
import { expect, test } from '@playwright/test'

test.beforeEach(async ({ page }) => {
  await page.goto('/')
  await page.getByRole('radio', { name: 'Line' }).click()
})

test('Line mode draws the line and its points, and a point card moves a point', async ({ page }) => {
  await expect(page.getByTestId('racing-line')).toBeAttached()
  const apex = page.getByRole('button', { name: 'Apex point, corner 1' })
  await apex.click()
  await expect(apex).toHaveAttribute('aria-pressed', 'true')
  const before = await apex.boundingBox()
  await page.getByRole('slider', { name: /Left/ }).fill('-1')
  await expect.poll(async () => JSON.stringify(await apex.boundingBox())).not.toBe(JSON.stringify(before))
  await expect(page.getByRole('button', { name: 'Reset line' })).toBeVisible()
})

test('a tap on the track offers Entry, Apex and Exit, and adds the point picked', async ({ page }) => {
  // Tap a third of the way along the first straight, on the centreline.
  await page.waitForTimeout(300)
  const track = (await page.getByTestId('track-surface').boundingBox())!
  const svg = (await page.getByTestId('track-svg').boundingBox())!
  await page.getByTestId('track-svg').click({ position: { x: track.x - svg.x + track.width * 0.2, y: track.y - svg.y + 8 } })
  await page.getByRole('button', { name: 'Exit', exact: true }).click()
  await expect(page.getByRole('button', { name: 'Added exit point' })).toBeVisible()
  await expect(page.getByRole('group', { name: 'Added exit point position' })).toBeVisible()
})
