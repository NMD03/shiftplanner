import vue from '@vitejs/plugin-vue';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [vue()],
  server: {
    // Only the WebAssembly package, not the whole repository: private-data must not be served.
    fs: { allow: ['.', '../crates/shift-wasm/pkg'] },
  },
});
