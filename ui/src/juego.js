export const MATERIALES = ['Tierra', 'Rayo', 'Agua', 'Aire', 'Insecto', 'Planta']
export const HUECOS = ['Cabeza', 'Manos', 'Lomo', 'Cola']
/** Estados de combate en el orden del motor: nombre, qué hacen y si son negativos. Lo rellena App.svelte. */
export const ESTADOS = []
export const ACCIONES = { Cuerpo: 'Cuerpo a cuerpo', Distancia: 'A distancia', Apoyo: 'Apoyo' }
/** Tipos con sus estadísticas y ventajas, y barras de last stand según la moral. Lo rellena App.svelte con lo que dice el motor. */
export const TIPOS = { lista: [], barras: [] }
/** Fuera de combate. `duda`: acaba de llegar a cero y el motor aún no ha dicho si cae o resiste. */
export const caido = (c) => !c.vida && !c.barras && !c.duda
export const BOTS = {
  Aprendiz: 'Juega casi al azar',
  Oficial: 'Busca el mejor golpe inmediato',
  Maestra: 'Anticipa tu respuesta',
  Relojera: 'Anticipa mucho más',
}
export const ERRORES = {
  SinEnergia: 'No te queda energía para esa carta.',
  Bloqueada: 'Un estado le impide usar esa carta en esta ronda.',
  DemasiadasCartas: 'Máximo 4 cartas por criatura.',
}
/** Equipos guardados. Los de la versión 1 usaban los materiales antiguos: se convierten. */
export function cargarEquipos() {
  const nuevos = { Barro: 'Tierra', Cobre: 'Rayo', Vidrio: 'Agua', Papel: 'Aire', Hilo: 'Insecto', Musgo: 'Planta' }
  try {
    const v2 = localStorage.getItem('remiendos.equipos.v2')
    if (v2) return JSON.parse(v2)
    const v1 = JSON.parse(localStorage.getItem('remiendos.equipos.v1'))
    const id = (x) => Object.entries(nuevos).reduce((t, [a, b]) => t.replace(a.toLowerCase(), b.toLowerCase()), x)
    return v1.map((e) => e.map((d) => ({ nombre: nuevos[d.nombre] ?? d.nombre, cuerpo: nuevos[d.cuerpo], piezas: d.piezas.map(id), nucleo: id(d.nucleo) })))
  } catch { return null }
}
export const guardarEquipos = (e) => localStorage.setItem('remiendos.equipos.v2', JSON.stringify(e))
export const semilla = () => crypto.getRandomValues(new Uint32Array(1))[0]

const COMBOS = { ObraMaestra: 'Obra maestra' }

const DANOS = ['Golpe', 'Desgaste', 'Espinas', 'Rocas', 'Vapor', 'Descarga', 'Soplo', 'Hilos', 'Esfuerzo']

/** Aplica un evento a las criaturas mostradas. Solo copia resultados: aquí no se calculan reglas. */
export function aplicar(criaturas, e) {
  const c = criaturas[e.lado]?.[e.criatura]
  if (e.tipo === 'Ronda') criaturas.flat().forEach((k) => (k.escudo = 0))
  if (!c) return
  if (e.tipo === 'Escudo') c.escudo = e.cantidad
  if (e.tipo === 'Golpe') c.escudo = e.escudo
  if (DANOS.includes(e.tipo)) { c.duda = c.vida > 0; c.vida = Math.max(0, c.vida - e.dano) }
  if (e.tipo === 'LastStand') { c.vida = 0; c.barras = e.barras; c.duda = false }
  if (e.tipo === 'Barras') c.barras = e.quedan
  if (e.tipo === 'Limpia') ESTADOS.forEach((x, k) => { if (x.negativo) c.estados[k] = 0 })
  if (e.tipo === 'Falla') { const k = ['Aturdido', 'Asustado'].map((n) => ESTADOS.findIndex((x) => x.nombre === n)).find((k) => c.estados[k]); if (k >= 0) c.estados[k]-- }
  if (e.tipo === 'Recompone') c.vida = e.vida
  if (e.tipo === 'Cura') c.vida += e.cantidad
  if (e.tipo === 'Estado') { const k = ESTADOS.findIndex((x) => x.nombre === e.estado); c.estados[k] = Math.min(5, c.estados[k] + e.cantidad) }
  if (e.tipo === 'Caida') { c.vida = 0; c.barras = 0; c.duda = false; c.escudo = 0; c.estados.fill(0) }
}

/** `nombres` son los de cada lado, p. ej. ['Tu equipo', 'Rival']. */
export function contar(e, criaturas, nombres) {
  const q = e.criatura === undefined ? '' : `${criaturas[e.lado][e.criatura].nombre} (${nombres[e.lado]})`
  const bando = nombres[e.lado]
  switch (e.tipo) {
    case 'Ronda': return `Ronda ${e.numero}`
    case 'Juega': return `${q} usa ${e.carta}`
    case 'Falla': return `${q} no logra usar ${e.carta}`
    case 'Golpe': return `${q} recibe ${e.dano}${e.bloqueado ? `, bloquea ${e.bloqueado}` : ''}${e.critico ? ', ¡crítico!' : ''}${e.ventaja > 100 ? ' (tipo fuerte)' : e.ventaja < 100 ? ' (tipo débil)' : ''}`
    case 'Combo': return `Combo de ${q}: ${COMBOS[e.combo] ?? e.combo}`
    case 'Estado': return `${q}: ${e.estado} +${e.cantidad}`
    case 'Cura': return `${q} recupera ${e.cantidad}`
    case 'Desgaste': return `${q} pierde ${e.dano} por desgaste`
    case 'Espinas': return `${q} se pincha y pierde ${e.dano}`
    case 'Esfuerzo': return `${q} se deja la piel y pierde ${e.dano}`
    case 'Descarta': return `${bando} pierde ${e.cantidad === 1 ? 'una carta' : `${e.cantidad} cartas`} de la mano`
    case 'Rocas': return `Caen rocas sobre ${q}: pierde ${e.dano}`
    case 'Vapor': return `El vapor quema a ${q}: pierde ${e.dano}`
    case 'Descarga': return `Demasiada energía guardada: ${q} pierde ${e.dano}`
    case 'Presion': return `La presión sube a ${e.nivel} de ${e.tope}`
    case 'Valvula': return `Válvula abierta: gastas ${e.energia} de energía y la presión no sube`
    case 'Apagon': return 'Se va la luz: los dos equipos pierden energía'
    case 'Viento': return e.contra ? 'El viento gira en contra: los lentos irán primero' : 'El viento vuelve a favor: los rápidos irán primero'
    case 'Soplo': return `Una ráfaga golpea a ${q}: pierde ${e.dano}`
    case 'Vuela': return `${bando}: el viento se lleva ${e.cantidad} carta(s)`
    case 'Marea': return 'La marea cambia las filas: los que iban delante pasan al fondo'
    case 'RompeCalma': return `Se rompe la calma de ${q}: la próxima ronda empieza sin escudo`
    case 'Hilos': return `Los hilos del telar azotan a ${q}: pierde ${e.dano}`
    case 'Nudos': return e.combos < e.meta ? `Solo ${e.combos} de ${e.meta} combos distintos: la Reina aprieta el nudo` : `${e.combos} combos distintos: el nudo se afloja`
    case 'Grieta': return `${q} se agrieta`
    case 'Recompone': return `${q} vuelve a levantarse`
    case 'Limpia': return `${q} se quita los estados negativos`
    case 'Energia': return e.cambio ? `${bando}: ${e.cambio > 0 ? '+' : ''}${e.cambio} de energía` : ''
    case 'Roba': return e.cantidad ? `${bando} roba ${e.cantidad}` : ''
    case 'LastStand': return `¡${q} entra en last stand con ${e.barras} ${e.barras === 1 ? 'barra' : 'barras'}!`
    case 'Barras': return e.quedan ? `A ${q} le ${e.quedan === 1 ? 'queda 1 barra' : `quedan ${e.quedan} barras`}` : ''
    case 'Caida': return `${q} se descose`
    case 'Fin': return final(e.resultado, nombres)
    default: return ''
  }
}
export const final = (r, nombres) => (r === 'Empate' ? 'Empate' : `Victoria: ${nombres[r.Gana]}`)
