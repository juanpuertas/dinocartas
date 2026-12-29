// El juego dentro del navegador: el motor corre en un hilo aparte (puente-obrero.js) para no parar las animaciones.
import Obrero from './puente-obrero.js?worker'
export const WEB = true
const obrero = new Obrero()
const esperan = new Map()
let n = 0
obrero.onmessage = ({ data: { id, bien, mal } }) => {
  const [si, no] = esperan.get(id)
  esperan.delete(id)
  mal === undefined ? si(bien) : no(mal)
}
obrero.onerror = (e) => { for (const [, no] of esperan.values()) no(`No se pudo cargar el juego: ${e.message ?? 'error desconocido'}`); esperan.clear() }
export const invoke = (nombre, args = {}) => new Promise((si, no) => { esperan.set(++n, [si, no]); obrero.postMessage({ id: n, nombre, args }) })
export const listen = async () => () => {} // solo la red avisa por su cuenta, y en la web no hay

navigator.storage?.persist?.().catch(() => {}) // que el navegador no borre la partida para hacer sitio
if (import.meta.env.PROD) navigator.serviceWorker?.register('sw.js').catch(() => {}) // para jugar sin conexión
