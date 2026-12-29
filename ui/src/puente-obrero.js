// Hilo del motor: carga crates/web y guarda la partida en IndexedDB. Una orden cada vez, en su orden.
import ruta from '../web/juego.wasm?url'

const pedido = (r) => new Promise((si, no) => { r.onsuccess = () => si(r.result); r.onerror = () => no(r.error) })
let base, motor, datos

async function abrir() {
  // Dos pestañas a la vez se pisarían la partida.
  if (navigator.locks) await new Promise((si, no) => {
    const corte = new AbortController()
    const t = setTimeout(() => corte.abort(), 3000) // al recargar, la página vieja tarda un poco en soltarla
    navigator.locks.request('patchosaurs', { signal: corte.signal }, () => { clearTimeout(t); si(); return new Promise(() => {}) })
      .catch(() => no('El juego ya está abierto en otra pestaña. Ciérrala y recarga esta.'))
  })
  const r = indexedDB.open('patchosaurs', 1)
  r.onupgradeneeded = () => r.result.createObjectStore('partida')
  base = await pedido(r)
}
async function arrancar() {
  if (!base) await abrir()
  const t = base.transaction('partida').objectStore('partida')
  const [claves, valores] = await Promise.all([pedido(t.getAllKeys()), pedido(t.getAll())])
  datos = Object.fromEntries(claves.map((k, i) => [k, valores[i]]))
  const res = await fetch(ruta)
  if (!res.ok) throw `No se pudo descargar el juego (${res.status}).`
  motor = (await WebAssembly.instantiate(await res.arrayBuffer(), {})).instance.exports
}
function llamar(x) {
  const b = new TextEncoder().encode(JSON.stringify(x))
  const p = motor.reservar(b.length)
  new Uint8Array(motor.memory.buffer, p, b.length).set(b)
  const q = motor.orden(p, b.length)
  const largo = new DataView(motor.memory.buffer).getUint32(q, true)
  const r = JSON.parse(new TextDecoder().decode(new Uint8Array(motor.memory.buffer, q + 4, largo)))
  motor.soltar(q, largo + 4)
  return r
}
function guardar(cambios) {
  return new Promise((si, no) => {
    const t = base.transaction('partida', 'readwrite')
    for (const [k, v] of Object.entries(cambios)) t.objectStore('partida').put(v, k)
    t.oncomplete = si
    t.onabort = () => no('No se pudo guardar la partida: el navegador no tiene sitio.')
  })
}
async function atender({ id, nombre, args }) {
  try {
    if (!motor) await arrancar()
    let r
    try { r = llamar({ nombre, args, ms: Date.now(), datos }); datos = undefined } catch (e) {
      motor = null // un fallo interno deja el motor inservible: la próxima orden lo arranca desde lo guardado
      throw `Algo ha fallado dentro del juego (${e.message ?? e}). Tu partida está guardada: recarga la página.`
    }
    if (Object.keys(r.cambios ?? {}).length) await guardar(r.cambios)
    postMessage(r.mal === undefined ? { id, bien: r.bien ?? null } : { id, mal: r.mal })
  } catch (e) { postMessage({ id, mal: String(e.message ?? e) }) }
}
let cola = Promise.resolve()
onmessage = ({ data }) => { cola = cola.then(() => atender(data)) }
