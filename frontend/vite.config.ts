import vue from '@vitejs/plugin-vue';
import { defineConfig } from 'vite';

export default defineConfig({
  // Relative paths, because GitHub Pages serves the app from /<repository>/.
  base: './',
  plugins: [vue()],
  server: {
    // Only the WebAssembly package, not the whole repository: private-data must not be served.
    fs: { allow: ['.', '../crates/shift-wasm/pkg'] },
  },
});
