// El juego dentro de la app (PC y Android). En la web se usa puente-web.js en su lugar: lo elige vite.config.js.
import { invoke as pedir } from '@tauri-apps/api/core'
export { listen } from '@tauri-apps/api/event'
export const WEB = false
const PROPIAS = ['crear_sala', 'buscar_salas', 'unirse', 'red_plan', 'red_revancha', 'red_salir'] // red: van directas a la app
export const invoke = (nombre, args = {}) => (PROPIAS.includes(nombre) ? pedir(nombre, args) : pedir('orden', { nombre, args }))
