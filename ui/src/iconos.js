// Iconos del menú, en un lienzo de 64 × 64. `I(nombre)` devuelve el SVG completo.
const T = '#3b2618'
const p = (d, f, w = 3, x = '') => `<path d="${d}" fill="${f}" stroke="${T}" stroke-width="${w}" stroke-linejoin="round" stroke-linecap="round" ${x}/>`
const b = (d, c = '#fff', w = 3, o = .7) => `<path d="${d}" fill="none" stroke="${c}" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round" opacity="${o}"/>`
const c = (x, y, r, f, w = 3) => `<circle cx="${x}" cy="${y}" r="${r}" fill="${f}" stroke="${T}" stroke-width="${w}"/>`
const huevo = (x, y, e, f, m, g = 0) => `<g transform="translate(${x} ${y}) rotate(${g}) scale(${e})">${p('M0-17C10-17 15-3 15 5C15 14 8 19 0 19C-8 19-15 14-15 5C-15-3-10-17 0-17Z', f, 3 / e)}<g fill="${m}"><circle cx="-6" cy="-2" r="3.6"/><circle cx="5" cy="-7" r="2.8"/><circle cx="6" cy="7" r="4"/><circle cx="-5" cy="10" r="2.6"/></g>${b('M-8-7Q-5-12-2-13')}</g>`
const pluma = (sg) => [[-26, 0], [-24, 9], [-19, 17]].map(([x, y]) => p(`M${32 + sg * 13} ${38 + y * .5}Q${32 - sg * x * .9} ${20 + y} ${32 - sg * x * 1.12} ${22 + y}Q${32 - sg * x} ${40 + y} ${32 + sg * 12} ${44 + y * .4}Z`, '#ffc94d', 2)).join('')
const diente = Array.from({ length: 8 }, (_, i) => `<rect x="27" y="5" width="10" height="12" rx="2.5" transform="rotate(${i * 45} 32 32)"/>`).join('')

const D = {
  energia: () => p('M38 3L12 36H27L22 61L52 25H36Z', '#ffc637') + b('M35 12L22 31', '#fff3b8', 4, .9),
  ambar: () => p('M32 4L50 15L54 38L40 58L21 55L10 34L17 13Z', '#f9a02c') + `<path d="M32 4L36 24L17 13ZM36 24L50 15L54 38Z" fill="#ffd27a"/><path d="M36 24L10 34L21 55L40 58Z" fill="#e9801a" opacity=".55"/>` + b('M32 4L36 24L54 38M36 24L10 34M36 24L40 58', '#8a4a10', 1.6, .8) + b('M20 17L15 31', '#fff', 3.4, .85),
  conchas: () => p('M34 5C52 5 60 18 60 32C60 50 47 60 31 60C14 60 4 48 4 34C4 17 17 5 34 5Z', '#f3d9b0') + b('M58 40C44 58 12 54 12 32C12 14 46 12 48 32C49 46 26 48 26 34C26 26 38 26 38 33', '#8d6238', 3.4, 1) + b('M12 44L20 40M8 30L15 31M16 15L21 21M34 7L33 15M50 14L45 20M58 30L49 32M52 48L45 42M36 58L34 49', '#b98a58', 2.4, 1),
  ajustes: () => `<g fill="#d9d4cb" stroke="${T}" stroke-width="3" stroke-linejoin="round">${diente}<circle cx="32" cy="32" r="19"/></g><g fill="#d9d4cb">${diente.replaceAll('width="10" height="12"', 'width="10" height="14"')}</g>` + c(32, 32, 8, '#6d6258') + b('M19 26Q23 18 31 17'),
  pase: () => pluma(1) + pluma(-1) + p('M32 6C44 6 51 24 51 36C51 49 43 57 32 57C21 57 13 49 13 36C13 24 20 6 32 6Z', '#ffb52e') + `<path d="M27 22l7 5l-3 8l8 6l-6 8l-9-5l-3-9Z" fill="#c9761a" opacity=".75"/>` + b('M20 28Q23 15 30 12', '#fff', 4, .85),
  eventos: () => p('M8 14H56V52Q56 58 50 58H14Q8 58 8 52Z', '#fff4dc') + p('M8 12Q8 8 12 8H52Q56 8 56 12V24H8Z', '#e0574a') + p('M18 4V14M46 4V14', 'none', 5) + `<g fill="#d8b98a">${[0, 1, 2, 3].map((i) => [0, 1, 2].map((j) => `<rect x="${14 + i * 9.6}" y="${29 + j * 8.6}" width="7" height="6" rx="1.4"/>`).join('')).join('')}</g><rect x="33.2" y="37.6" width="7" height="6" rx="1.4" fill="#f08a1d"/>`,
  buzon: () => p('M24 30H58V56H24Z', '#fbe7bd', 2.6) + b('M25 31L41 45L57 31', T, 2.4, 1) + p('M46 16Q54 8 58 14Q62 18 54 22Q52 34 38 38Q22 42 8 34Q16 32 18 28Q4 26 3 12Q16 22 28 22Q20 12 24 4Q34 14 46 16Z', '#fff') + b('M10 18Q18 26 28 26M14 32Q24 32 32 28', '#9bb6cf', 2.4, 1) + p('M57 13L63 16L56 18Z', '#f5a32b', 2) + `<circle cx="51" cy="15.5" r="1.9" fill="${T}"/>`,
  tienda: () => p('M9 28H55V57H9Z', '#fbe3b6') + p('M14 36H31V48H14Z', '#8fd6e6') + p('M37 36H50V57H37Z', '#a8663a') + p('M7 9H57L62 26H2Z', '#fff4e2') + `<g fill="#e0574a">${['M7 9H17L14 26H2Z', 'M27 9H37V26H26Z', 'M47 9H57L62 26H50Z'].map((d) => `<path d="${d}"/>`).join('')}</g>` + p('M2 26Q8 35 14 26Q20 35 26 26Q32 35 38 26Q44 35 50 26Q56 35 62 26L57 9H7Z', 'none'),
  inventario: () => p('M23 14Q23 4 32 4Q41 4 41 14', 'none', 4.4) + p('M12 26Q12 12 32 12Q52 12 52 26V54Q52 60 46 60H18Q12 60 12 54Z', '#b5743f') + p('M8 34H14V54H10Q6 54 6 48V38ZM56 34H50V54H54Q58 54 58 48V38Z', '#8f552b') + p('M14 26Q14 14 32 14Q50 14 50 26V32Q32 40 14 32Z', '#cf8f55') + p('M20 42H44V56H20Z', '#cf8f55') + p('M29 32H35V42H29Z', '#ffd062', 2.4) + b('M19 22Q22 18 28 17'),
  dinos: () => p('M9 28L4 18L15 19L14 7L26 13L32 3L39 13L50 9L49 21Z', '#4d9a4a') + p('M6 40Q4 20 28 16Q50 14 57 32Q62 46 48 54Q26 62 12 54Q6 50 6 40Z', '#8ccb62') + `<ellipse cx="28" cy="50" rx="16" ry="6" fill="#d8efb0"/><circle cx="24" cy="35" r="4.6" fill="${T}"/><circle cx="46" cy="33" r="4.6" fill="${T}"/><circle cx="25.5" cy="33.4" r="1.7" fill="#fff"/><circle cx="47.5" cy="31.4" r="1.7" fill="#fff"/><circle cx="16" cy="43" r="3.6" fill="#f6a08e"/><circle cx="53" cy="41" r="3.2" fill="#f6a08e"/>` + b('M31 43Q37 48 43 42', T, 2.8, 1),
  mazos: () => p('M6 16L26 9L37 44L17 51Z', '#6f63b8') + p('M20 11L42 9L45 47L23 49Z', '#d9594c') + p('M32 13L58 19L49 58L23 52Z', '#fff4dc') + p('M36 19L53 23L45 52L28 48Z', '#4fa8c9', 2) + `<path d="M42 27Q50 34 46 40Q43 42 41 39L40 45L36 44L39 38Q35 39 34 36Q33 30 42 27Z" fill="#fff4dc"/>`,
  crianza: () => huevo(22, 28, 1.05, '#fdf0d6', '#e58b52', -8) + huevo(44, 30, .95, '#d6f0ee', '#4fa8b9', 10) + p('M4 40Q32 50 60 40Q58 60 32 60Q6 60 4 40Z', '#c58b4a') + b('M8 46L24 54M14 44L38 57M28 47L52 53M44 46L24 58M56 45L38 58', '#7d4f25', 2.6, 1) + b('M2 41L14 47M62 41L50 47', T, 3, 1),
  tabla: () => p('M10 56H54V61H10Z', '#8d8073') + p('M16 56L15 20Q16 4 32 4Q48 4 49 20L48 56Z', '#b9ac9b') + b('M22 21Q23 11 32 11Q41 11 42 21', '#e9dfce', 3, .9) + b('M32 17L34.5 22L40 22.5L36 26L37 31.5L32 28.5L27 31.5L28 26L24 22.5L29.5 22Z', '#5d5148', 2.6, 1) + b('M23 39H41M23 46H41', '#5d5148', 3, 1),
  misiones: () => p('M10 10H54V52L46 60H10Z', '#fff4dc') + p('M54 52H46V60Z', '#e2c795') + p('M17 5V15M28 5V15M39 5V15', 'none', 4) + b('M16 25L20 29L27 21M16 39L20 43L27 35', '#4f9a3c', 4, 1) + b('M33 26H47M33 40H47M18 52H34', '#a3794a', 3.4, 1),
  aventura: () => p('M6 16Q12 8 18 16V50Q12 58 6 50Z', '#dcb77c') + p('M16 14L54 20V56L16 52Z', '#f6e2b3') + b('M22 44Q28 34 34 42T48 34', '#c0693a', 3, 1) + b('M44 48L52 52M52 48L44 52', '#d6493c', 3.4, 1) + `<path d="M22 24q6-5 12 0q4 6-4 7q-8 0-8-7Z" fill="#8fc26a"/>` + huevo(46, 20, .95, '#fdf0d6', '#a7b86a', 10),
  arena: () => ['', 'matrix(-1 0 0 1 64 0)'].map((g) => `<g transform="${g}">${p('M8 4L20 7L48 39L42 45L10 14Z', '#dfe8ee')}${b('M13 9L42 39', '#8ba0ae', 2.4, 1)}${p('M36 49L52 33L56 37L40 53Z', '#f2ad3c')}${p('M49 46L58 55L54 60L45 50Z', '#8a5230')}</g>`).join(''),
  trabajo: () => p('M29 22L37 24L33 60L25 59Z', '#b5743f') + p('M8 14Q20 4 40 8L58 14L56 26L38 24Q22 20 10 28Q5 21 8 14Z', '#b9c2c9') + b('M14 15Q24 10 38 13', '#fff', 3.4, .8),
  xp: () => p('M32 4L40 23L60 25L45 39L49 59L32 49L15 59L19 39L4 25L24 23Z', '#b78bea') + b('M31 14L26 27L14 28', '#fff', 3.4, .75),
  calor: () => p('M32 3Q52 22 50 40Q48 60 32 61Q16 60 14 42Q14 32 22 24Q24 32 28 33Q26 16 32 3Z', '#f0703a') + `<path d="M33 30Q43 40 41 48Q39 56 32 56Q24 56 24 47Q26 40 33 30Z" fill="#ffd45e"/>`,
  comida: () => p('M10 46Q4 14 48 8Q56 50 16 48Z', '#8ccb62') + b('M10 56Q20 34 40 20', T, 3.4, 1) + b('M18 30Q24 20 36 16'),
  huevo: () => huevo(32, 31, 1.5, '#fdf0d6', '#e58b52'),
  ataque: () => p('M10 4L24 8L50 37L41 46L12 20Z', '#e8eef2') + p('M34 51L53 32L58 37L39 56Z', '#f2ad3c') + p('M50 48L60 57L55 62L45 53Z', '#8a5230'),
  escudo: () => p('M32 4L56 12Q58 44 32 60Q6 44 8 12Z', '#5fa9d8') + `<path d="M32 10V53Q13 40 14 17Z" fill="#a5d6f2"/>`,
  volver: () => b('M40 10L18 32L40 54', T, 15, 1) + b('M40 10L18 32L40 54', '#fff4dc', 8, 1),
  cerrar: () => b('M16 16L48 48M48 16L16 48', T, 15, 1) + b('M16 16L48 48M48 16L16 48', '#fff4dc', 8, 1),
  hecho: () => b('M12 34L27 48L52 16', T, 15, 1) + b('M12 34L27 48L52 16', '#9be05c', 8, 1),
  candado: () => p('M19 30V20Q19 7 32 7Q45 7 45 20V30', 'none', 6) + p('M12 28H52V58H12Z', '#d9a441') + c(32, 41, 4.5, T, 0),
}
export const I = (id) => `<svg viewBox="0 0 64 64" class="icono" aria-hidden="true">${D[id]()}</svg>`

/** Comida preferida de cada elemento. */
export const COMIDAS = { Tierra: 'Tubérculo', Rayo: 'Maíz chispa', Agua: 'Alga dulce', Aire: 'Algodón de nube', Insecto: 'Néctar', Planta: 'Hoja tierna' }
const PLATO = {
  Tierra: '<path d="M8 20Q5 10 14 8Q26 6 27 16Q27 27 17 27Q10 27 8 20Z" fill="#c9835f"/><path d="M14 8Q12 3 16 2M16 8Q19 3 22 4" fill="none"/><path d="M13 15h3M19 20h3" fill="none"/>',
  Rayo: '<path d="M16 3Q24 9 22 21Q20 28 16 29Q12 28 10 21Q8 9 16 3Z" fill="#f9cf5f"/><path d="M16 29Q5 25 7 13Q13 17 16 29ZM16 29Q27 25 25 13Q19 17 16 29Z" fill="#8fcb80"/><path d="M13 10h.1M18 9h.1M15 15h.1M19 15h.1" fill="none"/>',
  Agua: '<path d="M11 29Q5 22 11 16Q16 10 11 3Q21 6 18 15Q14 22 19 29Z" fill="#5fc0b0"/><path d="M20 29Q18 23 22 19Q26 14 23 9Q30 14 27 21Q24 25 26 29Z" fill="#74c0ea"/>',
  Aire: '<path d="M9 20Q3 19 5 13Q7 9 11 10Q13 3 19 5Q25 6 24 11Q30 13 28 18Q26 22 21 20Q15 24 9 20Z" fill="#fff"/><path d="M16 21L16 30" fill="none"/>',
  Insecto: '<path d="M7 12H25L23 27Q16 31 9 27Z" fill="#f6b84f"/><path d="M6 7H26V12H6Z" fill="#c096e4"/><path d="M12 17Q16 21 20 17" fill="none" stroke="#fff"/>',
  Planta: '<path d="M5 26Q3 9 26 5Q28 25 9 25Z" fill="#86cb80"/><path d="M6 28Q12 16 21 11" fill="none"/>',
}
export const plato = (m) => `<svg viewBox="0 0 32 32" class="icono" stroke="${T}" stroke-width="1.8" stroke-linejoin="round" stroke-linecap="round" aria-hidden="true">${PLATO[m]}</svg>`
export const NOMBRES_ICONO = Object.keys(D)
