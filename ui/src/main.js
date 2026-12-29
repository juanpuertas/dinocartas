import { mount } from 'svelte'
import '@fontsource/lilita-one/latin-400.css'
import '@fontsource/lilita-one/latin-ext-400.css'
import '@fontsource/nunito/latin-600.css'
import '@fontsource/nunito/latin-700.css'
import '@fontsource/nunito/latin-800.css'
import './estilo.css'
import App from './App.svelte'
import { encender } from './sonido.svelte.js'

// En el móvil la página mide siempre 540 de alto, así todo cabe igual sea cual sea la pantalla.
if (/Android|iPhone|iPad/.test(navigator.userAgent)) {
  const [a, b] = [screen.width, screen.height].sort((x, y) => x - y)
  document.querySelector('meta[name=viewport]').content = `width=${Math.round((540 * b) / a)}, user-scalable=no`
  document.documentElement.classList.add('tactil')
}

encender()
mount(App, { target: document.getElementById('app') })
