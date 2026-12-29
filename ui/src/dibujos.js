// Arte original de Remiendos: dinosaurios de juguete articulados, dibujados por capas.
// Cada especie define sus formas y unos anclajes; así cualquier pieza encaja en cualquier cuerpo.
import { variantes } from './variantes.js'
import { pintura } from './acabados.js'
import { TONOS, campo, cuerpo } from './especies.js'
import { LOMOS } from './lomos.js'

const T = 'var(--tinta)'
const col = (m) => `var(--${m})`
const osc = (m, p = 72) => `color-mix(in oklab, var(--${m}) ${p}%, #16202a)`
const cla = (m, p = 62) => `color-mix(in oklab, var(--${m}) ${p}%, #fff6e0)`

const p = (d, fill, extra = '') => `<path d="${d}" fill="${fill}" stroke="${T}" stroke-width="2.6" stroke-linejoin="round" stroke-linecap="round" ${extra}/>`
// Un degradado no se ve en un trazo recto: ahí se usa el color plano.
const plano = (c) => c.replace(/^url\(#tono-(\w+)\)$/, 'var(--$1)')
const l = (d, color = T, w = 2.5, extra = '') => `<path d="${d}" fill="none" stroke="${plano(color)}" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round" ${extra}/>`
const o = (x, y, r, fill, w = 2.6) => `<circle cx="${x}" cy="${y}" r="${r}" fill="${fill}" stroke="${T}" stroke-width="${w}"/>`

// Piezas con origen en su anclaje. Cabeza y Lomo crecen hacia arriba, Manos a la derecha, Cola a la izquierda.
const PIEZAS = {
  tierra_cabeza: () => p('M-19 11 L-20 2 L-13 -4 L-6 2 L-7 11Z', '#e9b873') + p('M20 11 L21 3 L14 -3 L7 3 L8 11Z', '#e9b873') + p('M-8 11 L-9 -17 L0 -30 L10 -17 L8 11Z', '#fbdf9f') + `<path d="M1 -28 L9 -17 L7 10 L1 10Z" fill="#d99a55" opacity=".45"/>` + l('M-9 -17 L0 -12 L10 -17 M0 -12 L0 10', T, 1.5) + l('M-5 -12 L-5 2', '#fff', 2.4),
  rayo_cabeza: () => p('M2 -36 L-15 -8 L-4 -8 L-11 13 L16 -15 L5 -15 L15 -36Z', '#fff3a0') + l('M4 -30 L-6 -13', '#fff', 3),
  agua_cabeza: (c) => p('M-20 8 Q-30 -26 2 -33 Q28 -34 25 -13 Q16 -23 7 -14 Q2 -5 20 8Z', c) + l('M-11 2 Q-14 -18 5 -24', cla('Agua', 35), 3) + o(26, -26, 3, cla('Agua', 35), 2),
  aire_cabeza: (c) => p('M8 8 Q-20 6 -34 -10 Q-12 -14 8 8Z', c) + p('M12 8 Q-12 -8 -20 -28 Q6 -24 12 8Z', cla('Aire', 40)) + p('M16 8 Q4 -14 8 -36 Q24 -16 16 8Z', c),
  insecto_cabeza: (c) => l('M-5 8 Q-6 -18 -18 -26 M7 8 Q9 -18 22 -26', T, 6.4) + l('M-5 8 Q-6 -18 -18 -26 M7 8 Q9 -18 22 -26', c, 2.4) + o(-19, -28, 7, '#f7b7cf') + o(23, -28, 7, '#f7b7cf') + `<circle cx="-21" cy="-31" r="2" fill="#fff"/><circle cx="21" cy="-31" r="2" fill="#fff"/>` + p('M-13 11 Q0 -4 15 11Z', c),
  planta_cabeza: (c) => `<path d="M-17 11 Q-21 5 -14 3 Q-15 -4 -8 -2 Q-5 -9 0 -3 Q6 -9 8 -2 Q16 -4 14 3 Q21 5 17 11 Q0 16 -17 11Z" fill="#9ed06b"/>` + l('M1 5 Q4 -4 1 -12', T, 6.4) + l('M1 5 Q4 -4 1 -12', '#7fc76b', 2.4) + p('M2 -11 Q8 -23 24 -20 Q20 -6 2 -11Z', c) + p('M0 -12 Q-14 -16 -7 -34 Q8 -28 0 -12Z', c) + l('M5 -12 Q12 -16 18 -17 M-1 -16 Q-3 -23 -4 -28', '#3f7f48', 1.5),

  tierra_manos: (c) => p('M-13 -14 Q8 -20 19 -9 Q23 6 11 12 L-13 11 Z', c) + l('M7 -6 L20 -5 M8 2 L20 3', T, 2),
  rayo_manos: (c) => p('M-10 -11 L13 -15 L8 -4 L31 -6 L5 17 L10 5 L-10 9Z', c) + l('M-3 -9 L-3 6', T, 2),
  agua_manos: (c) => p('M-4 -8 L24 -17 L4 1Z', c) + p('M-4 -2 L30 0 L0 7Z', cla('Agua')) + p('M-6 4 L20 15 L-6 12Z', c),
  aire_manos: (c) => p('M-6 0 Q2 -22 18 -26 Q18 -8 -2 5Z', cla('Aire', 40)) + p('M-6 2 Q12 -14 32 -10 Q22 6 -2 8Z', c) + p('M-6 5 Q14 2 28 12 Q12 20 -6 10Z', cla('Aire', 40)) + l('M0 0 L13 -18 M4 3 L24 -7', T, 1.8),
  insecto_manos: (c) => p('M-8 -4 Q4 -26 30 -16 Q14 -12 7 0Z', c) + p('M-8 4 Q4 26 30 16 Q14 12 7 0Z', c) + o(-5, 0, 7, cla('Insecto')),
  planta_manos: (c) => l('M-6 -4 Q14 -18 25 -2 M-6 2 Q12 -2 22 12 M-8 6 Q2 8 7 18', T, 9.5) + l('M-6 -4 Q14 -18 25 -2 M-6 2 Q12 -2 22 12 M-8 6 Q2 8 7 18', '#9b7650', 5) + o(-4, 0, 6, c),


  tierra_cola: () => p('M-27 -9 Q-22 -20 -11 -19 Q2 -20 5 -9 Q9 3 3 12 Q-7 20 -17 17 Q-28 14 -30 4 Q-31 -4 -27 -9Z', '#cf7a5e') + l('M-27 -8 L-15 -5 L-9 -18 M-15 -5 L-12 7 L4 10 M-12 7 L-22 14 M-9 -6 L4 -9', T, 1.6) + l('M-21 -13 Q-17 -16 -13 -16', '#fff', 2.4, 'opacity=".5"'),
  rayo_cola: () => `<path d="M5 5 L-10 -13 L-13 -3 L-36 -24 L-24 14 L-14 3 L2 12Z" fill="#fff3a0" stroke="${T}" stroke-width="2.6" stroke-linejoin="round"/>` + l('M-29 -14 L-21 6', '#fff', 2.4),
  agua_cola: (c) => p('M5 -7 Q-12 -6 -30 -24 Q-31 -8 -20 0 Q-32 8 -28 22 Q-12 6 5 7Z', c) + l('M-6 -1 L-18 -9 M-6 2 L-18 10', T, 2),
  aire_cola: (c) => l('M-28 6 Q-36 18 -28 24 Q-22 30 -30 36', T, 2.5) + p('M4 0 L-13 -20 L-34 4 L-12 14Z', c) + p('M4 0 L-13 -20 L-12 14Z', col('acento')) + p('M-36 20 L-22 27 L-23 18 L-34 28Z', col('Rayo'), 'stroke-width="2"'),
  insecto_cola: (c) => o(-4, 0, 11, c) + o(-17, -4, 9, cla('Insecto')) + p('M-20 -12 Q-34 -16 -40 2 Q-30 -4 -20 3Z', '#46525b') + p('M-41 9 Q-47 18 -41 21 Q-35 18 -41 9Z', col('Planta'), 'stroke-width="2"'),
  planta_cola: () => p(Array.from({ length: 22 }, (_, i) => { const a = i * Math.PI / 11, r = i % 2 ? 13.5 : 18; return `${i ? 'L' : 'M'}${(-13 + r * Math.cos(a)).toFixed(1)} ${(r * Math.sin(a)).toFixed(1)}` }).join(' ') + 'Z', '#bd7753') + l('M-20 -5 q2 -4 5 -1 M-11 -7 q3 -3 5 1 M-15 3 q3 -4 6 0 M-23 5 q2 -3 5 0 M-8 7 q2 -3 5 0', '#7a4530', 1.8) + p('M-15 -17 Q-27 -20 -26 -31 Q-14 -30 -15 -17Z', '#7fc76b') + p('M-14 -17 Q-13 -29 -2 -31 Q-1 -20 -14 -17Z', '#7fc76b'),
}

Object.assign(PIEZAS, variantes({ p, l, o, cla, osc, col, T }))

// El signo del núcleo dice su material; el marco, cuál de las cuatro variantes es.
const MARCOS = [
  '', 'M-8.5 -8.5 L8.5 -8.5 L8.5 8.5 L-8.5 8.5Z', 'M0 -12.5 L12.5 0 L0 12.5 L-12.5 0Z',
  'M0 -13 L3.6 -8.2 L9.4 -9 L8.4 -3.2 L13 0 L8.4 3.2 L9.4 9 L3.6 8.2 L0 13 L-3.6 8.2 L-9.4 9 L-8.4 3.2 L-13 0 L-8.4 -3.2 L-9.4 -9 L-3.6 -8.2Z',
]
const SIGNOS = {
  Tierra: 'M-6 4 L-1 -5 L2 0 L4 -3 L7 4Z', Rayo: 'M1 -6 L-4 1 L0 1 L-1 6 L4 -1 L0 -1Z', Agua: 'M0 -6 Q6 1 3 4 Q0 7 -3 4 Q-6 1 0 -6Z',
  Aire: 'M-6 -2 L2 -2 Q5 -2 4 -5 M-6 2 L4 2 Q7 3 4 6', Insecto: 'M0 -4 L0 5 M-5 -5 L0 -1 L5 -5 M-6 1 L6 1 M-5 6 L0 3 L5 6', Planta: 'M0 6 Q-7 -1 0 -6 Q7 -1 0 6',
}

const material = (id) => { const m = id.replace('nucleo_', '').split('_')[0]; return m[0].toUpperCase() + m.slice(1) }
/** Icono de un elemento para las etiquetas de vida. */
export const signo = (m) => `<path d="${SIGNOS[m]}" fill="none" stroke="#1b2226" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>`
const pieza = (id) => PIEZAS[id]?.(`url(#tono-${material(id)})`) ?? ''
const en = ([x, y, s, g], dentro, clase) => `<g transform="translate(${x} ${y}) rotate(${g}) scale(${s})"><g class="${clase}">${dentro}</g></g>`

export function dibujarPieza(id) {
  if (LOMOS[id]) return `<g transform="scale(.122) rotate(20) translate(-425 ${/^(tierra_lomo|insecto_lomo|insecto_lomo_3|agua_lomo_4)$/.test(id) ? -365 : -285})">${LOMOS[id](TONOS[material(id)]).join('')}</g>`
  const [dx, dy] = { cabeza: [0, 14], manos: [-9, 1], lomo: [0, 12], cola: [15, 0] }[id.split('_')[1]]
  return `<g transform="translate(${dx} ${dy})">${pieza(id)}</g>`
}

/** Un dinosaurio entero. Las piezas pequeñas van en sus anclajes; el lomo sigue la espalda. */
export function dibujarDino(m, piezas, nucleo, caido, acabado = '') {
  const [cabeza, manos, , cola] = piezas
  const [trama, pintado] = pintura(acabado, m)
  const c = cuerpo(m, trama ? pintado : '', caido, piezas)
  const nm = material(nucleo)
  const marco = MARCOS[(+nucleo.split('_')[2] || 1) - 1]
  return `${trama}<g class="sombra" style="transform-origin:112px 154px">${campo(c.sombra)}</g>
    <g class="torso" style="transform-origin:112px 156px">
      <g class="cola" style="transform-origin:52px 116px">${en([19, 107, 0.86, 14], pieza(cola), 'pz')}${campo(c.cola)}</g>
      ${en([174, 146, 0.84, 6], pieza(manos), 'garra')}${campo(c.detras + c.adornos + c.lejos + c.tronco + c.delante)}
      <g transform="translate(76 122) scale(.6)">${marco ? `<path d="${marco}" fill="${TONOS[nm].claro}" stroke="${TONOS[nm].claro}" stroke-width="3" stroke-linejoin="round"/>` : `<circle r="10.5" fill="${TONOS[nm].claro}"/>`}${l(SIGNOS[nm], TONOS[nm].tinta, 2)}</g>
      ${campo(c.cerca + c.cara)}${en([141, 44, 0.94, 6], pieza(cabeza), 'copete')}
    </g>`
}
