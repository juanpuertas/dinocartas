import { createHash } from 'node:crypto'
import { fileURLToPath } from 'node:url'
import { defineConfig } from 'vite'
import { svelte } from '@sveltejs/vite-plugin-svelte'

const aqui = (r) => fileURLToPath(new URL(r, import.meta.url))

// Web: que en la pantalla de inicio del iPhone se abra a pantalla completa y con su icono.
const CABECERA = `
    <meta name="description" content="Patchosaurs, juego de cartas con dinosaurios" /><meta name="theme-color" content="#2c4a2f" />
    <meta name="apple-mobile-web-app-capable" content="yes" /><meta name="mobile-web-app-capable" content="yes" /><meta name="apple-mobile-web-app-title" content="Patchosaurs" />
    <link rel="manifest" href="./manifest.webmanifest" /><link rel="apple-touch-icon" href="./icono-180.png" /><link rel="icon" href="./icono-180.png" />`

// Web: guarda todos los ficheros en el teléfono para jugar sin conexión. Con cada versión cambia el nombre del almacén.
const sinConexion = {
  name: 'sin-conexion',
  generateBundle(_, trozos) {
    const lista = ['./', 'manifest.webmanifest', 'icono-180.png', 'icono-512.png', ...Object.keys(trozos).filter((f) => f !== 'index.html')]
    const v = createHash('sha256').update(JSON.stringify(Object.entries(trozos).map(([k, t]) => [k, createHash('sha256').update(t.code ?? t.source).digest('hex')]))).digest('hex').slice(0, 12)
    this.emitFile({ type: 'asset', fileName: 'sw.js', source: `const V = 'patchosaurs-${v}', TODO = ${JSON.stringify(lista)}
self.addEventListener('install', (e) => e.waitUntil(caches.open(V).then((c) => c.addAll(TODO.map((u) => new Request(u, { cache: 'reload' })))).then(() => self.skipWaiting())))
self.addEventListener('activate', (e) => e.waitUntil(caches.keys().then((ks) => Promise.all(ks.filter((k) => k.startsWith('patchosaurs-') && k !== V).map((k) => caches.delete(k)))).then(() => self.clients.claim())))
self.addEventListener('fetch', (e) => {
  if (e.request.method !== 'GET' || new URL(e.request.url).origin !== location.origin) return
  // La página, de la red si la hay (así llegan las versiones nuevas); lo demás lleva la versión en el nombre.
  if (e.request.mode === 'navigate') e.respondWith(fetch(e.request).catch(() => caches.match('./')))
  else e.respondWith(caches.match(e.request).then((r) => r ?? fetch(e.request)))
})
` })
  },
}

// `--mode web` hace la versión de navegador (dist-web); sin él, la de la app (dist).
export default defineConfig(({ mode }) => {
  const web = mode === 'web'
  return {
    root: 'ui',
    base: web ? './' : '/',
    publicDir: web ? 'publico' : false,
    plugins: [svelte(), web && sinConexion, { name: 'cabecera', transformIndexHtml: { order: 'pre', handler: (h) => h.replace('%CABECERA%', web ? CABECERA : '') } }],
    resolve: { alias: { $puente: aqui(web ? 'ui/src/puente-web.js' : 'ui/src/puente-app.js') } },
    clearScreen: false,
    server: { port: web ? 5184 : 5183, strictPort: true },
    // Las fuentes incrustadas como data: las bloquearía la política de seguridad de la ventana.
    build: { outDir: web ? '../dist-web' : '../dist', emptyOutDir: true, assetsInlineLimit: 0 },
  }
})
