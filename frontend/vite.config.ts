import vue from '@vitejs/plugin-vue';
import { defineConfig } from 'vite';
import { VitePWA } from 'vite-plugin-pwa';

export default defineConfig({
  // Relative paths, because GitHub Pages serves the app from /<repository>/.
  base: './',
  plugins: [
    vue(),
    VitePWA({
      // The user decides when to reload, so an update never interrupts an import.
      registerType: 'prompt',
      workbox: { globPatterns: ['**/*.{html,js,mjs,css,wasm,png}'] },
      manifest: {
        name: 'Shiftplanner',
        short_name: 'Shiftplanner',
        description: 'Your shifts, wake-up times and calendar from a schedule PDF.',
        display: 'standalone',
        background_color: '#f3f5f7',
        theme_color: '#f3f5f7',
        icons: [
          { src: 'icon-192.png', sizes: '192x192', type: 'image/png' },
          { src: 'icon-512.png', sizes: '512x512', type: 'image/png' },
          { src: 'icon-512.png', sizes: '512x512', type: 'image/png', purpose: 'maskable' },
        ],
      },
    }),
  ],
  server: {
    // Only the WebAssembly package, not the whole repository: private-data must not be served.
    fs: { allow: ['.', '../crates/shift-wasm/pkg'] },
  },
});
