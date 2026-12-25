import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

// Tauri expects a fixed port and ignores the Rust source tree in the watcher.
export default defineConfig({
  plugins: [svelte()],
  // Relative asset URLs: dist/index.html can be opened directly (file://) for a
  // quick UI preview, and also works inside Tauri's custom protocol.
  base: './',
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ['**/src-tauri/**'] }
  },
  envPrefix: ['VITE_', 'TAURI_ENV_*'],
  build: {
    // WebView2 (Chromium 105+) on Windows; Safari 13+ for the future macOS build.
    target: 'chrome105',
    minify: 'esbuild',
    sourcemap: false
  }
});
