import { svelte } from '@sveltejs/vite-plugin-svelte'
import { defineConfig } from 'vite'
import wasm from 'vite-plugin-wasm'

export default defineConfig({
  plugins: [wasm(), svelte()],
  clearScreen: false,
  build: {
    target: 'esnext'
  },
  server: {
    port: 1420,
    strictPort: true
  }
})
