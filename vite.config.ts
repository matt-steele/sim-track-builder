import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'
import { VitePWA } from 'vite-plugin-pwa'

// Cloudflare Pages sets these during its builds; locally they fall back to "local".
const branch = process.env.CF_PAGES_BRANCH ?? 'local'
const commit = (process.env.CF_PAGES_COMMIT_SHA ?? 'local').slice(0, 7)

// https://vite.dev/config/
export default defineConfig({
  define: {
    __BUILD_BRANCH__: JSON.stringify(branch),
    __BUILD_COMMIT__: JSON.stringify(commit),
  },
  // Resolves the @core/*, @render, @ui, @state and @storage aliases from tsconfig.app.json.
  resolve: { tsconfigPaths: true },
  plugins: [
    react(),
    // Caches the app on first visit so it keeps working offline (NFR-7).
    VitePWA({
      registerType: 'autoUpdate',
      includeAssets: ['favicon.svg', 'apple-touch-icon.png'],
      manifest: {
        name: 'Sim Track Builder',
        short_name: 'Track Builder',
        description: 'Build physically accurate track layouts from straights, corners and chicanes.',
        theme_color: '#111827',
        background_color: '#111827',
        display: 'standalone',
        icons: [
          { src: 'icon-192.png', sizes: '192x192', type: 'image/png' },
          { src: 'icon-512.png', sizes: '512x512', type: 'image/png' },
          { src: 'icon-512.png', sizes: '512x512', type: 'image/png', purpose: 'maskable' },
        ],
      },
      workbox: {
        globPatterns: ['**/*.{js,css,html,svg,png,woff2}'],
      },
    }),
  ],
})
