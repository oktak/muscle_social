import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import tailwindcss from '@tailwindcss/vite'
import { fileURLToPath, URL } from 'node:url'

// The single source of truth for content lives one level up, at /shared/muscles.json
const shared = fileURLToPath(new URL('../shared', import.meta.url))
const src = fileURLToPath(new URL('./src', import.meta.url))

export default defineConfig({
  plugins: [react(), tailwindcss()],
  resolve: {
    alias: {
      '@shared': shared,
      '@': src,
    },
  },
  server: {
    fs: { allow: [shared] },
    port: 5173,
    // Dev CORS: the browser only ever talks to this origin, Vite forwards /api to Rust.
    proxy: {
      '/api': {
        target: 'http://localhost:8081',
        changeOrigin: true,
      },
    },
  },
  build: {
    outDir: 'dist',
    chunkSizeWarningLimit: 1500,
  },
})
