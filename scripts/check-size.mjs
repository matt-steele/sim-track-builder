// Bundle size check (NFR-9): the initial download must stay under 500 KB gzipped.
//
// "Initial download" means index.html plus every script, stylesheet and
// modulepreload it references. Icons and the service worker load later, so
// they are not counted. Run after `npm run build`.

import { readFileSync, existsSync } from 'node:fs'
import { join } from 'node:path'
import { gzipSync } from 'node:zlib'

const DIST = 'dist'
const BUDGET_BYTES = 500 * 1024

// Step 1: make sure a build exists.
const indexPath = join(DIST, 'index.html')
if (!existsSync(indexPath)) {
  console.error('dist/index.html not found. Run `npm run build` first.')
  process.exit(1)
}

// Step 2: collect index.html and every local asset it links to.
const html = readFileSync(indexPath, 'utf8')
const linked = [...html.matchAll(/(?:src|href)="\/?([^"]+\.(?:js|css))"/g)].map((m) => m[1])
const files = ['index.html', ...new Set(linked)]

// Step 3: gzip each file and add up the sizes.
let total = 0
for (const file of files) {
  const size = gzipSync(readFileSync(join(DIST, file)), { level: 9 }).length
  total += size
  console.log(`${(size / 1024).toFixed(1).padStart(8)} KB  ${file}`)
}

// Step 4: report against the budget and fail the build if it is over.
const pct = ((total / BUDGET_BYTES) * 100).toFixed(1)
console.log(`${(total / 1024).toFixed(1).padStart(8)} KB  total gzipped (${pct}% of 500 KB budget)`)
if (total > BUDGET_BYTES) {
  console.error('Initial download is over the 500 KB gzipped budget (NFR-9).')
  process.exit(1)
}
