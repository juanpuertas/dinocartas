// Estado de la granja compartido por todas las pantallas. Las reglas viven en Rust: aquí solo se pide y se muestra.
import { invoke } from '@tauri-apps/api/core'
import { I, plato } from './iconos.js'
import { MATERIALES } from './juego.js'
import { sonar } from './sonido.svelte.js'

export const ADULTO = 3
export const PUESTOS = ['Frente', 'Medio', 'Retaguardia']
export const G = $state({ e: null, ocupado: false, aviso: null })
let reloj
export function avisar(texto, tipo = 'bien', botin = null) {
  clearTimeout(reloj)
  if (tipo === 'mal') sonar('error')
  G.aviso = { texto, tipo, botin }
  reloj = setTimeout(() => (G.aviso = null), tipo === 'mal' ? 5200 : 3600)
}
// Qué suena cuando sale bien cada acción.
const SUENA = { Abrir: 'huevo', Carta: 'botin', Cobrar: 'botin', Mision: 'botin', Pase: 'botin', Comer: 'comer', Llenar: 'comer', Comprar: 'comprar', Criar: 'criar', Trabajo: 'trabajo', Equipo: 'trabajo', Vestir: 'aviso', Nombrar: 'aviso', Jugador: 'aviso' }
/** Pide algo a la granja. Devuelve lo ocurrido, o nada si no se pudo (el motivo sale como aviso). */
export async function pedir(que, datos = {}, texto = '') {
  G.ocupado = true
  try {
    const r = await invoke('granja', { accion: { que, ...datos } })
    G.e = r.estado
    if (SUENA[que]) sonar(SUENA[que])
    if (texto || r.hecho.botin) avisar(texto || '¡Recogido!', 'bien', r.hecho.botin)
    return r.hecho
  } catch (e) { avisar(String(e), 'mal') } finally { G.ocupado = false }
}
export const refrescar = () => pedir('Estado', { desfase: new Date().getTimezoneOffset() })

export const buscar = (id) => G.e?.granja.dinos.find((d) => d.id === id)
export const adulto = (d) => d.edad >= ADULTO
export const enEquipo = (d) => G.e.granja.equipo.indexOf(d.id)
export const puestoDe = (d) => G.e.puestos.findIndex((p) => p.trabajadores.includes(d.id))
export const diseno = (d) => ({ nombre: d.nombre, cuerpo: d.genes.cuerpo[0], piezas: d.genes.piezas.map((g) => g[0]), nucleo: d.genes.nucleo[0], skin: d.skin })
export const miEquipo = () => G.e.granja.equipo.map((id) => diseno(buscar(id)))
/** Ataque y escudo de todas sus cartas. */
export const poder = (cat, equipo) => equipo.flatMap((d) => d.piezas).reduce((s, id) => { const c = cat.cartas.find((x) => x.id === id); return s + c.ataque + c.escudo }, 0)

/** Lista de [icono, cantidad, nombre] con lo que trae un botín. */
export const lista = (b) => !b ? [] : [
  [I('conchas'), b.conchas, 'conchas'], [I('ambar'), b.ambar, 'ámbar'], [I('xp'), b.xp, 'experiencia'], [I('energia'), b.energia, 'energía'],
  [I('huevo'), b.huevos, 'huevo'], [I('calor'), b.calor, 'calor para los huevos'], ...MATERIALES.map((m, i) => [plato(m), b.comida[i], `comida de ${m}`]),
].filter((x) => x[1])
