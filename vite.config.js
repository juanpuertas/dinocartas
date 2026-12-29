import { defineConfig } from 'vite'
import { svelte } from '@sveltejs/vite-plugin-svelte'

export default defineConfig({
  root: 'ui',
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 5183, strictPort: true },
  // Las fuentes incrustadas como data: las bloquearía la política de seguridad de la ventana.
  build: { outDir: '../dist', emptyOutDir: true, assetsInlineLimit: 0 },
})
