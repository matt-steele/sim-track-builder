import react from '@vitejs/plugin-react'
import { defineConfig } from 'vitest/config'

// Unit, property and component tests (NFR-10). E2E tests live in e2e/ and run with Playwright.
export default defineConfig({
  // Resolves the @core/*, @render, @ui, @state and @storage aliases from tsconfig.app.json.
  resolve: { tsconfigPaths: true },
  plugins: [react()],
  define: {
    __BUILD_BRANCH__: JSON.stringify('test'),
    __BUILD_COMMIT__: JSON.stringify('test'),
  },
  test: {
    environment: 'jsdom',
    setupFiles: ['./src/test/setup.ts'],
    include: ['src/**/*.test.{ts,tsx}', 'scripts/**/*.test.{ts,mjs}'],
    coverage: {
      provider: 'v8',
      reporter: ['text-summary', 'html'],
      // The geometry core must stay at or above 90% line coverage (NFR-10).
      include: ['src/core/**/*.ts'],
      exclude: ['src/core/**/*.test.ts', 'src/core/**/*.suite.ts'],
      thresholds: { lines: 90 },
    },
  },
})
