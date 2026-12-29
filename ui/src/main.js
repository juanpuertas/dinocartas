import { mount } from 'svelte'
import '@fontsource/lilita-one/latin-400.css'
import '@fontsource/lilita-one/latin-ext-400.css'
import '@fontsource/nunito/latin-600.css'
import '@fontsource/nunito/latin-700.css'
import '@fontsource/nunito/latin-800.css'
import './estilo.css'
import { WEB } from '$puente'
import App from './App.svelte'
import { encender } from './sonido.svelte.js'

// En el móvil la página mide siempre 540 de alto, así todo cabe igual sea cual sea la pantalla.
// El iPad se presenta como un Mac, pero con pantalla táctil.
const iOS = /iPhone|iPad/.test(navigator.userAgent) || (/Macintosh/.test(navigator.userAgent) && navigator.maxTouchPoints > 1)
if (iOS || /Android/.test(navigator.userAgent)) {
  const [a, b] = [screen.width, screen.height].sort((x, y) => x - y)
  document.querySelector('meta[name=viewport]').content = `width=${Math.round((540 * b) / a)}, user-scalable=no`
  document.documentElement.classList.add('tactil')
}

// En el navegador no se puede obligar a girar el teléfono, así que se pide. Solo se ve en vertical (estilo.css).
if (WEB) {
  document.documentElement.classList.add('web')
  const gira = document.createElement('div')
  gira.id = 'gira'
  const suelta = navigator.standalone || matchMedia('(display-mode: standalone), (display-mode: fullscreen)').matches
  gira.innerHTML = `<img src="icono-512.png" alt="" /><h1>Gira el teléfono</h1><p>Patchosaurs se juega en horizontal. Si no gira, quita el bloqueo de orientación.</p>${iOS && !suelta ? '<p><b>Mejor a pantalla completa:</b> pulsa Compartir y «Añadir a pantalla de inicio». Hazlo antes de empezar: allí se guarda una partida aparte de la de Safari.</p>' : ''}`
  document.body.append(gira)
}

encender()
mount(App, { target: document.getElementById('app') })
