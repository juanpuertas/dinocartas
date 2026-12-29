// Sonido del juego: volúmenes guardados, música de fondo y efectos. El navegador solo deja sonar tras el primer clic o tecla.
import { crear } from './sintetizador.js'

const CLAVE = 'remiendos.sonido'
const leer = () => { try { return JSON.parse(localStorage.getItem(CLAVE)) ?? {} } catch { return {} } }
export const S = $state({ musica: 55, efectos: 75, mudo: false, ...leer() })

let ctx, mesa, general, canales
let quiere = '', suena = '', n = 0, proximo = 0, reloj
const ultimo = {}
const curva = (v) => (v / 100) ** 1.6

/** Aplica y guarda los volúmenes. */
export function ajustar(cambios) {
  Object.assign(S, cambios)
  try { localStorage.setItem(CLAVE, JSON.stringify(S)) } catch { /* sin sitio: valen hasta cerrar */ }
  if (!ctx) return
  general.gain.setTargetAtTime(S.mudo ? 0 : 1, ctx.currentTime, 0.03)
  canales.efectos.gain.setTargetAtTime(curva(S.efectos), ctx.currentTime, 0.03)
  canales.musica.gain.setTargetAtTime(curva(S.musica), ctx.currentTime, 0.03)
}
function despertar() {
  if (ctx) { /* el iPhone la deja 'interrupted' tras una llamada */ if (!document.hidden && ctx.state !== 'running') ctx.resume(); return }
  try { ctx = new AudioContext() } catch { return } // sin tarjeta de sonido se juega igual, en silencio
  general = ctx.createGain()
  const limite = ctx.createDynamicsCompressor() // evita que muchos golpes juntos saturen
  limite.threshold.value = -10; limite.ratio.value = 8
  general.connect(limite).connect(ctx.destination)
  canales = { musica: ctx.createGain(), efectos: ctx.createGain() }
  canales.musica.connect(general)
  canales.efectos.connect(general)
  mesa = crear(ctx, canales.musica, canales.efectos)
  ajustar({})
  reloj = setInterval(latir, 200)
}
/** Programa la música con algo de adelanto, compás a compás, y funde al cambiar de canción. */
function latir() {
  if (ctx.state !== 'running') return
  const t = ctx.currentTime
  if (quiere !== suena) {
    mesa.pista()
    suena = quiere; n = 0; proximo = t + 0.25
  }
  if (!suena) return
  if (proximo < t) proximo = t + 0.05 // la ventana estuvo dormida
  while (proximo < t + 0.6) proximo += mesa.compas(suena, n++, proximo)
}

/** Cambia la canción de fondo ('' = silencio). */
export function musica(id) { quiere = id }
/** Toca un efecto. El mismo no se repite antes de 45 ms. */
export function sonar(id) {
  if (!ctx || S.mudo || !S.efectos || ctx.state !== 'running') return
  const t = ctx.currentTime
  if (t - (ultimo[id] ?? -1) < 0.045) return
  ultimo[id] = t
  mesa.tocar(id, t + 0.005)
}

/** Se llama una vez al arrancar: primer gesto, clic de los botones y pausa al ocultar la ventana. */
export function encender() {
  const gesto = () => despertar()
  addEventListener('pointerdown', gesto, true)
  addEventListener('keydown', gesto, true)
  // Los botones con sonido propio llevan data-suena=""; un nombre cambia el efecto.
  addEventListener('click', (e) => {
    const b = e.target.closest?.('button, select, summary')
    if (b && !b.disabled) { const s = b.dataset.suena ?? 'toque'; if (s) sonar(s) }
  }, true)
  document.addEventListener('visibilitychange', () => { if (ctx) document.hidden ? ctx.suspend() : ctx.resume() })
}
