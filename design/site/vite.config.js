import { defineConfig } from 'vite';

export default defineConfig({
  // Relative, so that the built site works under any path.
  base: './',
  // All parts are data in one file; it is faster parsed as JSON than as a script.
  json: { stringify: true },
  build: { chunkSizeWarningLimit: 1500 },
});
